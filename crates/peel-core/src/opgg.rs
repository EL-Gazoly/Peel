//! Statistics from OP.GG's MCP server: JSON-RPC over HTTPS, cached on disk.

use std::{
    collections::HashMap,
    hash::{Hash, Hasher},
    path::PathBuf,
    time::{Duration, SystemTime},
};

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::{
    mode::ARAM_POSITION,
    role::SUPPORT,
    runes::RunePage,
    sites::{Site, Wanted, READERS},
    stats::{Augment, BuildPage, Choice, Data, ItemBuild, Query, Row, TopBuilds},
};

pub const URL: &str = "https://mcp-api.op.gg/mcp";

/// Augments shown for a champion.
const SHOWN_AUGMENTS: usize = 6;

/// ARAM has no lanes, but the tool wants a position: any one gives the same answer.
fn champion_analysis(champion: &str, position: &str, fields: &[&str]) -> (&'static str, Value) {
    let (mode, position) = if position == ARAM_POSITION {
        ("aram", "mid")
    } else {
        ("ranked", position)
    };
    (
        "lol_get_champion_analysis",
        json!({"game_mode": mode, "champion": champion_key(champion), "position": position,
               "desired_output_fields": fields}),
    )
}

/// "Kai'Sa" -> "KAISA", "Nunu & Willump" -> "NUNU_WILLUMP".
pub fn champion_key(name: &str) -> String {
    name.replace(['\'', '.'], "")
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("_")
        .to_uppercase()
}

/// Most tools reply in a compact form: `class Name: field,field` headers, then one
/// expression such as `Name("a",[1,2],Other(3))`.
pub fn parse_compact(text: &str) -> Option<Value> {
    let (header, body) = text.split_once("\n\n")?;
    let classes: HashMap<&str, Vec<&str>> = header
        .lines()
        .filter_map(|l| l.strip_prefix("class ")?.split_once(": "))
        .map(|(name, fields)| (name, fields.split(',').collect()))
        .collect();
    let mut rest = body.trim();
    let value = expression(&mut rest, &classes, 0)?;
    rest.is_empty().then_some(value)
}

fn expression(rest: &mut &str, classes: &HashMap<&str, Vec<&str>>, depth: u8) -> Option<Value> {
    if depth > 16 {
        return None;
    }
    *rest = rest.trim_start();
    if let Some(after) = rest.strip_prefix('[') {
        *rest = after;
        return list(rest, ']', classes, depth).map(Value::Array);
    }
    let name_end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(rest.len());
    if rest[name_end..].starts_with('(') && name_end > 0 {
        let fields = classes.get(&rest[..name_end])?;
        *rest = &rest[name_end + 1..];
        let values = list(rest, ')', classes, depth)?;
        let object: Map<String, Value> = fields.iter().map(|f| f.to_string()).zip(values).collect();
        return Some(Value::Object(object));
    }
    // A JSON literal: a string, or a bare number, true, false or null.
    let end = if let Some(quoted) = rest.strip_prefix('"') {
        let mut escaped = false;
        let close = quoted.char_indices().find(|&(_, c)| {
            let ends = c == '"' && !escaped;
            escaped = c == '\\' && !escaped;
            ends
        })?;
        close.0 + 2
    } else {
        rest.find([',', ')', ']']).unwrap_or(rest.len())
    };
    let value = serde_json::from_str(rest[..end].trim()).ok()?;
    *rest = &rest[end..];
    Some(value)
}

fn list(
    rest: &mut &str,
    close: char,
    classes: &HashMap<&str, Vec<&str>>,
    depth: u8,
) -> Option<Vec<Value>> {
    let mut values = Vec::new();
    loop {
        *rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix(close) {
            *rest = after;
            return Some(values);
        }
        values.push(expression(rest, classes, depth + 1)?);
        *rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix(',') {
            *rest = after;
        }
    }
}

/// The reply text of a tool call, from plain JSON or an event stream.
fn reply_text(body: &str) -> Result<String, String> {
    let json = body
        .lines()
        .find_map(|l| l.strip_prefix("data: "))
        .unwrap_or(body);
    let v: Value = serde_json::from_str(json).map_err(|_| "unreadable reply".to_owned())?;
    if let Some(message) = v["error"]["message"].as_str() {
        return Err(message.to_owned());
    }
    let text = v["result"]["content"][0]["text"].as_str().unwrap_or("");
    if v["result"]["isError"].as_bool() == Some(true) {
        return Err(text.to_owned());
    }
    Ok(text.to_owned())
}

fn tool_call(query: &Query) -> Option<(&'static str, Value)> {
    Some(match query {
        Query::SiteBuild { .. } => return None,
        // Only the list of players: `top_builds` asks for each one's games.
        Query::TopBuilds { champion, .. } => (
            "lol_list_champion_leaderboard",
            json!({"region": TOP_REGION, "champion": champion_key(champion),
                   "desired_output_fields": ["leaderboard[].summoner.{game_name,tagline}"]}),
        ),
        Query::Matchups {
            champion,
            position,
            opponent,
        }
        | Query::MatchupBuild {
            champion,
            opponent,
            position,
        }
        | Query::MatchupItems {
            champion,
            opponent,
            position,
        } => (
            "lol_get_lane_matchup_guide",
            json!({"position": position, "my_champion": champion_key(champion),
                   "opponent_champion": champion_key(opponent)}),
        ),
        Query::Synergies {
            champion,
            position,
            partner,
        } => (
            "lol_get_champion_synergies",
            json!({"champion": champion_key(champion), "my_position": position,
                   "synergy_position": partner,
                   "desired_output_fields": ["data.synergies[].{synergy_champion_name,play,win}"]}),
        ),
        Query::Build { champion, position } => champion_analysis(
            champion,
            position,
            &[
                "data.runes.{primary_page_id,primary_rune_ids[],secondary_page_id,secondary_rune_ids[],stat_mod_ids[],play,win}",
                "data.summoner_spells.{ids[],play,win}",
            ],
        ),
        // ARAM core sets are played too rarely to trust, so single items are asked for.
        Query::Items { champion, position } if single(position) => champion_analysis(
            champion,
            position,
            &[
                "data.starter_items.{ids[],play,win}",
                "data.boots.{ids[],play,win}",
                "data.last_items[].{ids[],play,win}",
                "data.fourth_items[].{ids[],play,win,pick_rate}",
                "data.fifth_items[].{ids[],play,win,pick_rate}",
                "data.sixth_items[].{ids[],play,win,pick_rate}",
            ],
        ),
        Query::Items { champion, position } => champion_analysis(
            champion,
            position,
            &[
                "data.starter_items.{ids[],play,win}",
                "data.boots.{ids[],play,win}",
                "data.core_items.{ids[],play,win}",
                "data.fourth_items[].{ids[],play,win,pick_rate}",
                "data.fifth_items[].{ids[],play,win,pick_rate}",
                "data.sixth_items[].{ids[],play,win,pick_rate}",
            ],
        ),
        Query::Skills { champion, position } => champion_analysis(
            champion,
            position,
            &["data.skill_masteries.{ids[],play,win}"],
        ),
        // The type is the champion's own, so any position answers.
        Query::Damage { champion } => champion_analysis(champion, "mid", &["data.damage_type"]),
        Query::AramRecord { champion } => champion_analysis(
            champion,
            ARAM_POSITION,
            &["data.summary.average_stats.{play,win_rate}"],
        ),
        Query::Augments { champion_id } => (
            "lol_list_aram_augments",
            json!({"champion_id": champion_id, "lang": "en_US",
                   "desired_output_fields": ["data.augments[].{name,desc,popular}"]}),
        ),
        Query::LaneShares { position } => (
            "lol_list_lane_meta_champions",
            json!({"position": position,
                   "desired_output_fields": [format!("data.positions.{position}[].{{champion,role_rate}}")]}),
        ),
        Query::Pool { riot_id, region } => {
            let (name, tag) = riot_id.rsplit_once('#')?;
            (
                "lol_get_summoner_profile",
                json!({"game_name": name.trim(), "tag_line": tag.trim(), "region": region,
                       "desired_output_fields": ["data.summoner.most_champions.champion_stats[].{champion_name,play,win}"]}),
            )
        }
    })
}

/// Where the best players are looked for, and how many of them: one request each.
const TOP_REGION: &str = "KR";
const TOP_PLAYERS: usize = 10;

fn most_first(counts: HashMap<u32, u32>) -> Vec<(u32, u32)> {
    let mut list: Vec<(u32, u32)> = counts.into_iter().collect();
    list.sort_by_key(|&(id, n)| (std::cmp::Reverse(n), id));
    list
}

/// Counts the ranked games on `champion` in match lists. Names and ids stay behind.
fn count_builds(lists: &[Value], champion: &str, position: &str) -> Option<TopBuilds> {
    let champion = crate::name_key(champion);
    let (mut games, mut wins) = (0, 0);
    let (mut items, mut keystones) = (HashMap::new(), HashMap::new());
    let played = lists
        .iter()
        .filter_map(|l| l["data"]["game_history"].as_array())
        .flatten()
        .filter(|g| {
            g["game_type"]
                .as_str()
                .is_some_and(|q| q.contains("RANKED"))
        })
        .filter_map(|g| g["participants"].as_array())
        .flatten();
    for p in played {
        let here = p["champion_name"]
            .as_str()
            .is_some_and(|n| crate::name_key(n) == champion)
            && p["position"]
                .as_str()
                .is_some_and(|at| at.eq_ignore_ascii_case(position));
        // A remake is neither won nor lost.
        let won = match p["stats"]["result"].as_str() {
            Some("WIN") => 1,
            Some("LOSE") => 0,
            _ => continue,
        };
        if !here {
            continue;
        }
        games += 1;
        wins += won;
        let held = p["items"].as_array().into_iter().flatten();
        let held: std::collections::HashSet<u32> = held.filter_map(number).collect();
        for id in held {
            *items.entry(id).or_insert(0) += 1;
        }
        if let Some(id) = number(&p["rune"]["primary_rune_id"]) {
            *keystones.entry(id).or_insert(0) += 1;
        }
    }
    (games > 0).then(|| TopBuilds {
        games,
        wins,
        items: most_first(items),
        keystones: most_first(keystones),
    })
}

fn number(v: &Value) -> Option<u32> {
    v.as_u64().and_then(|n| u32::try_from(n).ok())
}

fn numbers<const N: usize>(v: &Value) -> Option<[u32; N]> {
    let list: Vec<u32> = v.as_array()?.iter().map(number).collect::<Option<_>>()?;
    list.try_into().ok()
}

fn rows(list: &Value, name: &str) -> Option<Vec<Row>> {
    Some(
        list.as_array()?
            .iter()
            .filter_map(|r| {
                Some(Row {
                    champion: r[name].as_str()?.to_owned(),
                    games: number(&r["play"]).filter(|&n| n > 0)?,
                    wins: number(&r["win"])?,
                })
            })
            .collect(),
    )
}

fn ids(v: &Value) -> Vec<u32> {
    v["ids"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(number)
        .collect()
}

/// The first item of each listed choice.
fn choices(v: &Value) -> Vec<u32> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| ids(c).first().copied())
        .collect()
}

fn counted(list: &Value) -> Vec<Choice> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            Some(Choice {
                id: *ids(c).first()?,
                games: number(&c["play"]).filter(|&n| n > 0)?,
                wins: number(&c["win"])?,
                picked: c["pick_rate"].as_f64().unwrap_or(0.0) as f32,
            })
        })
        .collect()
}

/// The later slots, each choice with the numbers behind it.
fn slots(data: &Value) -> Vec<Vec<Choice>> {
    ["fourth_items", "fifth_items", "sixth_items"]
        .iter()
        .map(|slot| counted(&data[*slot]))
        .collect()
}

fn items(data: &Value) -> Option<ItemBuild> {
    let core = ids(&data["core_items"]);
    (!core.is_empty()).then(|| ItemBuild {
        starter: ids(&data["starter_items"]),
        boots: ids(&data["boots"]),
        fourth: choices(&data["fourth_items"]),
        fifth: choices(&data["fifth_items"]),
        sixth: choices(&data["sixth_items"]),
        games: number(&data["core_items"]["play"]).unwrap_or(0),
        slots: slots(data),
        core,
    })
}

/// ARAM's answer: each item on its own, most built first, then each later slot's.
fn single_items(data: &Value) -> Option<ItemBuild> {
    let core: Vec<u32> = choices(&data["last_items"]).into_iter().take(5).collect();
    (!core.is_empty()).then(|| ItemBuild {
        starter: ids(&data["starter_items"]),
        boots: ids(&data["boots"]),
        games: number(&data["last_items"][0]["play"]).unwrap_or(0),
        core,
        fourth: choices(&data["fourth_items"]),
        fifth: choices(&data["fifth_items"]),
        sixth: choices(&data["sixth_items"]),
        slots: slots(data),
    })
}

/// Core sets played too rarely to trust: on the Howling Abyss and as support.
fn single(position: &str) -> bool {
    position == ARAM_POSITION || position == SUPPORT.stats_position
}

const WORLD_ATLAS: u32 = 3865;
/// What the quest turns World Atlas into, for free: never something to buy.
pub(crate) const QUEST_UPGRADES: std::ops::RangeInclusive<u32> = 3866..=3877;
const POTION: u32 = 2003;

fn support_items(mut build: ItemBuild) -> ItemBuild {
    let bought = |id: u32| id != WORLD_ATLAS && !QUEST_UPGRADES.contains(&id);
    for list in [
        &mut build.core,
        &mut build.fourth,
        &mut build.fifth,
        &mut build.sixth,
    ] {
        list.retain(|&id| bought(id));
    }
    for slot in &mut build.slots {
        slot.retain(|c| bought(c.id));
    }
    build.starter = vec![WORLD_ATLAS, POTION, POTION];
    build
}

/// Game markup to plain words. A text with a number missing is dropped.
fn plain(markup: &str) -> String {
    let mut text = String::new();
    let mut tag = false;
    for c in markup.replace("<br>", " ").chars() {
        match c {
            '<' => tag = true,
            '>' => tag = false,
            _ if !tag => text.push(c),
            _ => {}
        }
    }
    if text.contains('?') {
        return String::new();
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn augments(data: &Value) -> Option<Vec<Augment>> {
    let mut list: Vec<(f64, Augment)> = data["augments"]
        .as_array()?
        .iter()
        .filter_map(|a| {
            Some((
                a["popular"].as_f64().unwrap_or(0.0),
                Augment {
                    name: a["name"].as_str()?.to_owned(),
                    text: plain(a["desc"].as_str().unwrap_or_default()),
                },
            ))
        })
        .collect();
    list.sort_by(|a, b| b.0.total_cmp(&a.0));
    Some(list.into_iter().take(SHOWN_AUGMENTS).map(|a| a.1).collect())
}

fn page(runes: &Value, spells: &Value) -> Option<BuildPage> {
    Some(BuildPage {
        page: RunePage {
            primary_tree: number(&runes["primary_page_id"])?,
            primary: numbers(&runes["primary_rune_ids"])?,
            secondary_tree: number(&runes["secondary_page_id"])?,
            secondary: numbers(&runes["secondary_rune_ids"])?,
            shards: numbers(&runes["stat_mod_ids"])?,
        },
        spells: numbers(&spells["ids"])?,
        games: number(&runes["play"])?,
        wins: number(&runes["win"])?,
    })
}

fn interpret(query: &Query, text: &str) -> Option<Data> {
    let value = match query {
        Query::Matchups { .. } | Query::MatchupBuild { .. } | Query::MatchupItems { .. } => {
            serde_json::from_str(text).ok()?
        }
        _ => parse_compact(text)?,
    };
    let data = &value["data"];
    Some(match query {
        Query::TopBuilds { .. } | Query::SiteBuild { .. } => return None,
        Query::LaneShares { position } => Data::Shares(
            data["positions"][position.as_str()]
                .as_array()?
                .iter()
                .filter_map(|c| {
                    Some((
                        c["champion"].as_str()?.to_owned(),
                        c["role_rate"].as_f64()? as f32,
                    ))
                })
                .collect(),
        ),
        Query::Matchups { .. } => Data::Rows(rows(&data["counters"], "champion_name")?),
        Query::Synergies { .. } => Data::Rows(rows(&data["synergies"], "synergy_champion_name")?),
        Query::Pool { .. } => Data::Rows(rows(
            &data["summoner"]["most_champions"]["champion_stats"],
            "champion_name",
        )?),
        Query::Items { position, .. } if position == SUPPORT.stats_position => {
            Data::Items(support_items(single_items(data)?))
        }
        Query::Items { position, .. } if single(position) => Data::Items(single_items(data)?),
        Query::Items { .. } => Data::Items(items(data)?),
        Query::Augments { .. } => Data::Augments(augments(data)?),
        Query::AramRecord { champion } => {
            let stats = &data["summary"]["average_stats"];
            let games = number(&stats["play"]).filter(|&n| n > 0)?;
            let wins = (f64::from(games) * stats["win_rate"].as_f64()?).round() as u32;
            Data::Rows(vec![Row {
                champion: champion.clone(),
                games,
                wins,
            }])
        }
        Query::Skills { .. } => {
            let order: Vec<String> = data["skill_masteries"]["ids"]
                .as_array()?
                .iter()
                .filter_map(|k| k.as_str().filter(|k| ["Q", "W", "E"].contains(k)))
                .map(str::to_owned)
                .collect();
            (!order.is_empty()).then_some(Data::Skills(order))?
        }
        Query::Damage { .. } => {
            let kind = data["damage_type"].as_str()?;
            ["AD", "AP", "BOTH"]
                .contains(&kind)
                .then(|| Data::Damage(kind.to_owned()))?
        }
        Query::Build { .. } => Data::Pages(vec![page(&data["runes"], &data["summoner_spells"])?]),
        Query::MatchupItems { .. } => {
            let slots = data["single_items"].as_array()?;
            let first = slots.iter().find(|s| s["depth"].as_u64() == Some(1))?;
            Data::Choices(counted(&first["items"]))
        }
        Query::MatchupBuild { .. } => {
            // Runes and spells are listed separately; pair them so that every one of each appears.
            let runes = data["runes"].as_array()?;
            let spells = data["summoner_spells"].as_array()?;
            let longest = runes.len().max(spells.len());
            Data::Pages(
                (0..longest)
                    .filter_map(|i| {
                        page(
                            runes.get(i).or(runes.last())?,
                            spells.get(i).or(spells.last())?,
                        )
                    })
                    .collect(),
            )
        }
    })
}

#[derive(Serialize, Deserialize)]
struct Cached {
    at: u64,
    query: Query,
    data: Data,
}

pub struct Fetched {
    pub data: Data,
    /// From the cache because OP.GG could not be reached.
    pub stale: bool,
}

#[derive(Clone)]
pub struct Opgg {
    url: String,
    http: reqwest::Client,
    cache: Option<PathBuf>,
    max_age: Duration,
    /// Other sites that may be read, by name.
    sites: Vec<(&'static str, Site)>,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl Opgg {
    pub fn new(url: &str, cache: Option<PathBuf>) -> Self {
        Opgg {
            url: url.to_owned(),
            http: crate::https_client(Duration::from_secs(8)),
            cache,
            max_age: Duration::from_secs(12 * 60 * 60),
            sites: Vec::new(),
        }
    }

    /// Also reads these sites, each a name from `sites::READERS` and an address.
    pub fn reading(mut self, sites: &[(&'static str, String)]) -> Self {
        self.sites = sites
            .iter()
            .map(|(name, url)| (*name, Site::new(url)))
            .collect();
        self
    }

    pub fn max_age(mut self, age: Duration) -> Self {
        self.max_age = age;
        self
    }

    fn cache_file(&self, query: &Query) -> Option<PathBuf> {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        query.hash(&mut hasher);
        Some(
            self.cache
                .as_ref()?
                .join(format!("{:016x}.json", hasher.finish())),
        )
    }

    pub async fn fetch(&self, query: &Query) -> Fetched {
        let file = self.cache_file(query);
        let cached: Option<Cached> = file
            .as_ref()
            .and_then(|f| std::fs::read(f).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .filter(|c: &Cached| c.query == *query);
        // A dozen requests or a large page, for something that changes with the patch.
        let max_age = match query {
            Query::TopBuilds { .. } | Query::SiteBuild { .. } => self.max_age * 6,
            _ => self.max_age,
        };
        let fresh = cached
            .as_ref()
            .is_some_and(|c| now().saturating_sub(c.at) < max_age.as_secs());
        if let (true, Some(c)) = (fresh, &cached) {
            return Fetched {
                data: c.data.clone(),
                stale: false,
            };
        }
        match self.ask(query).await {
            Ok(data) => {
                if let Some(file) = file {
                    let entry = Cached {
                        at: now(),
                        query: query.clone(),
                        data: data.clone(),
                    };
                    if let Ok(bytes) = serde_json::to_vec(&entry) {
                        // A cache that cannot be written only costs a repeat call.
                        let _ = crate::write_atomic(&file, &bytes);
                    }
                }
                Fetched { data, stale: false }
            }
            Err(why) => match cached {
                Some(c) => Fetched {
                    data: c.data,
                    // The note is about OP.GG.
                    stale: !matches!(query, Query::SiteBuild { .. }),
                },
                None => Fetched {
                    data: Data::Missing(why),
                    stale: false,
                },
            },
        }
    }

    async fn read_site(&self, name: &str, wanted: &Wanted) -> Result<Data, String> {
        let reader = READERS.iter().find(|r| r.name == name);
        let site = self.sites.iter().find(|(n, _)| *n == name);
        let (Some(reader), Some((_, site))) = (reader, site) else {
            return Err(format!("{name} is not read"));
        };
        let page = site.page(&(reader.path)(wanted)).await?;
        (reader.read)(&page, wanted)
            .map(Data::Site)
            .ok_or(format!("{name} has nothing for this champion yet"))
    }

    async fn ask(&self, query: &Query) -> Result<Data, String> {
        if let Query::SiteBuild { site, wanted, .. } = query {
            return self.read_site(site, wanted).await;
        }
        let (name, arguments) = tool_call(query).ok_or("the Riot ID needs a #tag")?;
        let text = self.call(name, arguments).await?;
        let data = match query {
            Query::TopBuilds { champion, position } => {
                self.top_builds(&text, champion, position).await
            }
            _ => interpret(query, &text),
        };
        data.ok_or_else(|| "OP.GG has no usable data for this".into())
    }

    /// Reads the recent games of each listed player, a few at a time.
    async fn top_builds(&self, players: &str, champion: &str, position: &str) -> Option<Data> {
        let listed = parse_compact(players)?;
        let mut waiting: Vec<Value> = listed["leaderboard"]
            .as_array()?
            .iter()
            .map(|e| &e["summoner"])
            .filter(|s| s["game_name"].is_string() && s["tagline"].is_string())
            .take(TOP_PLAYERS)
            .map(|s| {
                json!({"game_name": s["game_name"], "tag_line": s["tagline"],
                       "region": TOP_REGION, "limit": 20,
                       "desired_output_fields": ["data.game_history"]})
            })
            .collect();
        let mut running = tokio::task::JoinSet::new();
        let mut lists = Vec::new();
        loop {
            while running.len() < 4 {
                let Some(arguments) = waiting.pop() else {
                    break;
                };
                let opgg = self.clone();
                running.spawn(async move {
                    let text = opgg.call("lol_list_summoner_matches", arguments).await;
                    parse_compact(&text.ok()?)
                });
            }
            // One player who cannot be read is no reason to drop the others.
            match running.join_next().await {
                Some(list) => lists.extend(list.ok().flatten()),
                None => break,
            }
        }
        count_builds(&lists, champion, position).map(Data::Top)
    }

    /// One tool call, down to the text of its reply.
    async fn call(&self, name: &str, arguments: Value) -> Result<String, String> {
        let body = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
                          "params": {"name": name, "arguments": arguments}});
        let response = self
            .http
            .post(&self.url)
            .header("content-type", "application/json")
            .header("accept", "application/json, text/event-stream")
            .body(body.to_string())
            .send()
            .await
            .map_err(|_| "OP.GG could not be reached".to_owned())?;
        if !response.status().is_success() {
            return Err(format!("OP.GG answered {}", response.status().as_u16()));
        }
        let body = response
            .text()
            .await
            .map_err(|_| "OP.GG's reply was cut off".to_owned())?;
        reply_text(&body)
    }
}
