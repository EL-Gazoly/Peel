//! Public web pages, read politely: `robots.txt` is obeyed under Peel's own name, and a site
//! that refuses is left alone. No bot check, login or paywall is ever worked around.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use tokio::sync::OnceCell;

use crate::{
    catalog::Catalog,
    stats::{Choice, Query, SiteBuild, SitePage},
};

/// The name `robots.txt` rules can call Peel by. The user agent starts with it.
const NAME: &str = "peel";

#[derive(Debug, Clone, Default)]
pub struct Robots {
    /// Whether a match allows, and its pattern.
    rules: Vec<(bool, String)>,
}

/// `*` stands for anything, and a closing `$` for the end of the path.
fn matches(pattern: &str, path: &str) -> bool {
    let (pattern, whole) = match pattern.strip_suffix('$') {
        Some(p) => (p, true),
        None => (pattern, false),
    };
    let mut parts = pattern.split('*');
    let Some(mut rest) = path.strip_prefix(parts.next().unwrap_or_default()) else {
        return false;
    };
    let mut parts = parts.peekable();
    if parts.peek().is_none() {
        return !whole || rest.is_empty();
    }
    while let Some(part) = parts.next() {
        if whole && parts.peek().is_none() {
            return rest.ends_with(part);
        }
        match rest.find(part) {
            Some(at) => rest = &rest[at + part.len()..],
            None => return false,
        }
    }
    true
}

impl Robots {
    pub fn parse(text: &str) -> Robots {
        let (mut named, mut everyone) = (None::<Vec<_>>, Vec::new());
        let (mut for_peel, mut for_all, mut naming) = (false, false, false);
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or_default();
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            let value = value.trim();
            let allow = match key.trim().to_ascii_lowercase().as_str() {
                "user-agent" => {
                    if !naming {
                        (for_peel, for_all) = (false, false);
                    }
                    naming = true;
                    for_all |= value == "*";
                    if value.eq_ignore_ascii_case(NAME) {
                        for_peel = true;
                        named.get_or_insert_with(Vec::new);
                    }
                    continue;
                }
                "allow" => true,
                "disallow" => false,
                _ => continue,
            };
            naming = false;
            if value.is_empty() {
                continue;
            }
            if for_all {
                everyone.push((allow, value.to_owned()));
            }
            if let Some(rules) = named.as_mut().filter(|_| for_peel) {
                rules.push((allow, value.to_owned()));
            }
        }
        Robots {
            rules: named.unwrap_or(everyone),
        }
    }

    /// The longest matching rule decides; between equals, the one that allows.
    pub fn allows(&self, path: &str) -> bool {
        self.rules
            .iter()
            .filter(|(_, pattern)| matches(pattern, path))
            .max_by_key(|(allow, pattern)| (pattern.len(), *allow))
            .is_none_or(|(allow, _)| *allow)
    }
}

#[derive(Clone)]
pub struct Site {
    base: String,
    http: reqwest::Client,
    robots: Arc<OnceCell<Option<Robots>>>,
    refused: Arc<AtomicBool>,
}

impl Site {
    pub fn new(base: &str) -> Site {
        Site {
            base: base.to_owned(),
            // Another address may have other rules, so a redirect is not followed.
            http: crate::https_builder(std::time::Duration::from_secs(8))
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .expect("the TLS backend is built in"),
            robots: Arc::default(),
            refused: Arc::default(),
        }
    }

    /// No rules at all is a yes; rules that cannot be read are a no.
    async fn read_robots(&self) -> Option<Robots> {
        let reply = self
            .http
            .get(format!("{}/robots.txt", self.base))
            .send()
            .await
            .ok()?;
        match reply.status().as_u16() {
            200..=299 => Some(Robots::parse(&reply.text().await.ok()?)),
            // Refusing to say is refusing.
            401 | 403 | 429 => None,
            400..=499 => Some(Robots::default()),
            _ => None,
        }
    }

    /// `path` starts with a slash.
    pub async fn page(&self, path: &str) -> Result<String, String> {
        let base = &self.base;
        if self.refused.load(Ordering::Relaxed) {
            return Err(format!("{base} refused Peel."));
        }
        let robots = self.robots.get_or_init(|| self.read_robots()).await;
        if !robots.as_ref().is_some_and(|r| r.allows(path)) {
            return Err(format!("{base} does not allow this page to be read."));
        }
        let reply = self
            .http
            .get(format!("{base}{path}"))
            .send()
            .await
            .map_err(|_| format!("{base} could not be reached."))?;
        let status = reply.status().as_u16();
        if matches!(status, 401 | 402 | 403 | 429 | 503) {
            self.refused.store(true, Ordering::Relaxed);
        }
        if status != 200 {
            return Err(format!("{base} answered {status}."));
        }
        reply
            .text()
            .await
            .map_err(|_| format!("{base} stopped half way."))
    }
}

/// Which build page to look for.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Wanted {
    /// Data Dragon's name for the champion, in lower case: "monkeyking".
    pub key: String,
    pub champion_id: u32,
    pub position: String,
    /// "16.24". A page about another patch is not used.
    pub patch: String,
}

/// How one site is read. Only numbers and ids are taken, never its text.
pub struct Reader {
    pub name: &'static str,
    pub url: &'static str,
    pub path: fn(&Wanted) -> String,
    /// `None` when the page is not about `Wanted`, or is not laid out as expected.
    pub read: fn(&str, &Wanted) -> Option<SiteBuild>,
    /// Its page has runes too.
    pub runes: bool,
}

/// Every site Peel reads. To drop one, delete its line.
pub const READERS: [Reader; 2] = [
    Reader {
        name: "U.GG",
        url: "https://u.gg",
        path: |w| format!("/lol/champions/{}/build", w.key),
        read: read_ugg,
        runes: true,
    },
    Reader {
        name: "Skill Capped",
        url: "https://www.skill-capped.com",
        path: |w| format!("/lol/guides/builds/{}/{}", w.key, w.position),
        read: read_skill_capped,
        runes: false,
    },
];

/// The real addresses, for `Opgg::reading`.
pub fn public() -> Vec<(&'static str, String)> {
    READERS.iter().map(|r| (r.name, r.url.to_owned())).collect()
}

/// What to ask every site about a champion.
pub fn queries(catalog: &Catalog, champion: u32, position: &str) -> Vec<Query> {
    let Some(known) = catalog.champion(champion) else {
        return Vec::new();
    };
    let patch: Vec<&str> = catalog.patch.split('.').take(2).collect();
    READERS
        .iter()
        .map(|r| Query::SiteBuild {
            site: r.name.to_owned(),
            champion: known.name.clone(),
            wanted: Wanted {
                key: known.key.to_lowercase(),
                champion_id: champion,
                position: position.to_owned(),
                patch: patch.join("."),
            },
        })
        .collect()
}

/// The page carries every role's numbers as JSON, under the address they came from.
fn read_ugg(page: &str, wanted: &Wanted) -> Option<SiteBuild> {
    let (_, data) = page.split_once("window.__SSR_DATA__ = ")?;
    let data: Value = serde_json::Deserializer::from_str(data)
        .into_iter()
        .next()?
        .ok()?;
    let patch = wanted.patch.replace('.', "_");
    let source = format!("/{patch}/ranked_solo_5x5/{}/", wanted.champion_id);
    let (_, found) = data
        .as_object()?
        .iter()
        .find(|(k, _)| k.contains("_recommended::") && k.contains(&source))?;
    let build = &found["data"][format!("world_emerald_plus_{}", wanted.position)];
    let number = |v: &Value| v.as_u64().and_then(|n| u32::try_from(n).ok());
    let ids = |v: &Value| -> Vec<u32> {
        v.as_array()
            .into_iter()
            .flatten()
            .filter_map(number)
            .collect()
    };
    let core = ids(&build["rec_core_items"]["ids"]);
    if core.is_empty() {
        return None;
    }
    let runes = &build["rec_runes"];
    let page = || {
        Some(SitePage {
            trees: [
                number(&runes["primary_style"])?,
                number(&runes["sub_style"])?,
            ],
            runes: ids(&runes["active_perks"]),
            shards: ids(&build["stat_shards"]["active_shards"])
                .try_into()
                .ok()?,
            spells: ids(&build["rec_summoner_spells"]["ids"]).try_into().ok()?,
            games: number(&runes["matches"])?,
            wins: number(&runes["wins"])?,
        })
    };
    let options = |v: &Value| {
        v.as_array()
            .into_iter()
            .flatten()
            .filter_map(|o| {
                Some(Choice {
                    id: number(&o["id"])?,
                    games: number(&o["matches"])?,
                    wins: number(&o["wins"])?,
                    picked: 0.0,
                })
            })
            .collect()
    };
    Some(SiteBuild {
        page: page(),
        core,
        lists: (1..=4)
            .map(|n| options(&build[format!("item_options_{n}")]))
            .collect(),
    })
}

/// Item pictures under a heading for each place, each followed by its numbers.
fn read_skill_capped(page: &str, wanted: &Wanted) -> Option<SiteBuild> {
    // A role the champion has no guide for is answered with some other page.
    let own = format!("/lol/guides/builds/{}/{}\"", wanted.key, wanted.position);
    let canonical = page.split_once("rel=\"canonical\"")?.1;
    let canonical = canonical.split_once('>')?.0;
    if !canonical.contains(&own) || !page.contains(&format!("/cdn/{}.", wanted.patch)) {
        return None;
    }
    // The site says itself when what its writers picked is out of date.
    let current = page.contains("\"productionOutOfDate\": \"still-valid\"");
    let under = |heading: &str| -> Vec<(u32, Option<Choice>)> {
        let section = page.split("<h3").skip(1).find_map(|part| {
            let (title, rest) = part.split_once("</h3>")?;
            let title = title.split_once('>')?.1;
            title.starts_with(heading).then_some(rest)
        });
        let section = section.unwrap_or_default();
        let section = section.split("<h4").next().unwrap_or_default();
        section
            .split("<img ")
            .skip(1)
            .filter_map(|picture| {
                let (_, id) = picture.split_once("/img/item/")?;
                let id = id.split_once(".png")?.0.parse().ok()?;
                let before = |mark: &str| {
                    let text = picture.split_once(mark)?.0;
                    Some(text.rsplit_once('>')?.1.replace(',', ""))
                };
                let counted = || {
                    let rate: f32 = before("%<!-- --> WR")?.parse().ok()?;
                    let games: u32 = before("<!-- --> Matches")?.parse().ok()?;
                    Some((games, (games as f32 * rate / 100.0).round() as u32))
                };
                let by_hand = current && picture.contains(">Hand Picked<");
                let numbers = counted().or(by_hand.then_some((0, 0)));
                Some((
                    id,
                    numbers.map(|(games, wins)| Choice {
                        id,
                        games,
                        wins,
                        picked: 0.0,
                    }),
                ))
            })
            .collect()
    };
    let core: Vec<u32> = under("Core Build").iter().take(3).map(|c| c.0).collect();
    (core.len() == 3).then(|| SiteBuild {
        page: None,
        core,
        lists: ["Fourth Item", "Fifth Item", "Sixth"]
            .map(|h| under(h).into_iter().filter_map(|c| c.1).collect())
            .into(),
    })
}
