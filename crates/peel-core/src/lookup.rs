//! The lookup box: any champion and bot-lane matchup, in a game or not. Data
//! first; Claude is asked only when the player presses the button. No I/O.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::{
    catalog::Catalog,
    engine::matchups_query,
    live::{items::ItemBook, plan, ItemIcon},
    role::{Role, ADC, SUPPORT},
    runes::SHARDS,
    stats::{self, Data, Facts, Query, Row, ENOUGH_GAMES},
    traits::Traits,
    view::{Champ, Icon},
};

/// How many of the best and worst matchups are listed.
const LISTED: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Request {
    pub champion: u32,
    pub enemy_adc: Option<u32>,
    pub enemy_support: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Fetch { version: u64, query: Query },
    Explain { version: u64, context: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct Matchup {
    pub champion: Champ,
    /// The looked-up champion's, percent.
    pub win_rate: f32,
    pub games: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct LookupView {
    pub champion: Champ,
    /// "adc", "support", "mid", "top" or "jungle". In a lane of one, `enemy_adc` is the opponent.
    pub position: String,
    pub patch: String,
    pub enemy_adc: Option<u32>,
    pub enemy_support: Option<u32>,
    pub loading: bool,
    /// Against the lane opponent named, when there are enough games.
    pub matchup: Option<Matchup>,
    pub best: Vec<Matchup>,
    pub worst: Vec<Matchup>,
    /// Keystone first, then the rest of the page and the shards.
    pub runes: Vec<Icon>,
    pub spells: Vec<Icon>,
    pub rune_games: u32,
    /// Core items in order, then the boots.
    pub items: Vec<ItemIcon>,
    pub item_games: u32,
    /// How the lane is likely to go, from what the champions do.
    pub advice: Vec<String>,
    pub notes: Vec<String>,
    pub explanation: Vec<String>,
    pub explaining: bool,
    pub can_explain: bool,
    pub error: Option<String>,
}

struct Current {
    request: Request,
    position: &'static str,
    queries: Vec<Query>,
    explaining: bool,
    explanation: Vec<String>,
    error: Option<String>,
}

pub struct Lookup {
    catalog: Arc<Catalog>,
    book: Arc<ItemBook>,
    traits: Traits,
    has_ai: bool,
    facts: Facts,
    version: u64,
    current: Option<Current>,
    stale: bool,
    /// The usual position: a lane of one is looked up as such.
    role: &'static Role,
}

impl Lookup {
    pub fn new(catalog: Arc<Catalog>, book: Arc<ItemBook>, traits: Traits, has_ai: bool) -> Self {
        Lookup {
            catalog,
            book,
            traits,
            has_ai,
            facts: Facts::default(),
            version: 0,
            current: None,
            stale: false,
            role: &ADC,
        }
    }

    pub fn set_role(&mut self, usual: &str) {
        self.role = Role::of(None, usual);
    }

    pub fn set_ai(&mut self, has_ai: bool) {
        self.has_ai = has_ai;
    }

    pub fn close(&mut self) {
        self.version += 1;
        self.current = None;
        self.facts = Facts::default();
        self.stale = false;
    }

    pub fn start(&mut self, request: Request) -> Vec<Effect> {
        self.close();
        let Some(champion) = self.catalog.champion(request.champion) else {
            return Vec::new();
        };
        let name = champion.name.clone();
        let support = self.traits.get(&name).is_some_and(|t| t.support && !t.adc);
        let position = if !self.role.duo() {
            self.role.stats_position
        } else if support {
            SUPPORT.stats_position
        } else {
            ADC.stats_position
        };
        let queries = vec![
            matchups_query(&name, position),
            Query::Build {
                champion: name.clone(),
                position: position.into(),
            },
            Query::Items {
                champion: name,
                position: position.into(),
            },
        ];
        self.current = Some(Current {
            request,
            position,
            queries: queries.clone(),
            explaining: false,
            explanation: Vec::new(),
            error: None,
        });
        let version = self.version;
        queries
            .into_iter()
            .map(|query| Effect::Fetch { version, query })
            .collect()
    }

    pub fn on_data(&mut self, version: u64, query: Query, data: Data) {
        if version == self.version {
            self.facts.insert(query, data);
        }
    }

    /// An answer for this lookup came from an earlier visit's cache.
    pub fn on_stale(&mut self, version: u64) {
        self.stale |= version == self.version;
    }

    /// The "Ask Claude" button.
    pub fn explain(&mut self) -> Vec<Effect> {
        let Some(view) = self.view() else {
            return Vec::new();
        };
        if !view.can_explain {
            return Vec::new();
        }
        let context = self.describe(&view);
        if let Some(current) = &mut self.current {
            current.explaining = true;
            current.error = None;
        }
        vec![Effect::Explain {
            version: self.version,
            context,
        }]
    }

    pub fn on_explanation(&mut self, version: u64, answer: Result<Vec<String>, String>) {
        let Some(current) = self.current.as_mut().filter(|_| version == self.version) else {
            return;
        };
        current.explaining = false;
        match answer {
            Ok(lines) => current.explanation = lines,
            Err(why) => current.error = Some(why),
        }
    }

    fn name(&self, id: Option<u32>) -> Option<&str> {
        Some(self.catalog.champion(id?)?.name.as_str())
    }

    fn champ(&self, id: u32) -> Champ {
        self.catalog.champion(id).map_or_else(
            || Champ {
                id,
                name: format!("Unknown champion {id}"),
                image: String::new(),
            },
            |c| Champ {
                id,
                name: c.name.clone(),
                image: format!("champion/{}", c.key),
            },
        )
    }

    fn matchup(&self, row: &Row) -> Option<Matchup> {
        let id = self.catalog.by_name(&row.champion)?.id;
        Some(Matchup {
            champion: self.champ(id),
            win_rate: row.win_rate(),
            games: row.games,
        })
    }

    fn rune(&self, id: u32) -> Icon {
        let shard = SHARDS.iter().find(|s| s.id == id);
        let name = shard.map(|s| s.name.to_owned()).or_else(|| {
            self.catalog
                .runes
                .iter()
                .flat_map(|t| &t.slots)
                .flat_map(|s| &s.runes)
                .find(|r| r.id == id)
                .map(|r| r.name.clone())
        });
        let kind = if shard.is_some() { "shard" } else { "rune" };
        Icon {
            id,
            name: name.unwrap_or_else(|| format!("Rune {id}")),
            image: format!("{kind}/{id}"),
            changed: false,
        }
    }

    pub fn view(&self) -> Option<LookupView> {
        let current = self.current.as_ref()?;
        let request = current.request;
        let champion = self.champ(request.champion);
        let loading = current.queries.iter().any(|q| !self.facts.has(q));
        let support = current.position == SUPPORT.stats_position;
        // Only the same position has numbers: the other one is judged by what it does.
        let (opponent, other) = if support {
            (request.enemy_support, request.enemy_adc)
        } else {
            (request.enemy_adc, request.enemy_support)
        };
        let rows = self
            .facts
            .matchups(&champion.name, current.position)
            .unwrap_or_default();
        let mut listed: Vec<&Row> = rows.iter().filter(|r| r.games >= ENOUGH_GAMES).collect();
        listed.sort_by(|a, b| b.win_rate().total_cmp(&a.win_rate()));
        let record = self
            .name(opponent)
            .and_then(|n| stats::find(rows, n))
            .filter(|r| r.games >= ENOUGH_GAMES);

        let mut notes = Vec::new();
        if let (false, None, Some(name)) = (loading, record, self.name(opponent)) {
            notes.push(format!("Too few games against {name} for a number."));
        }
        if other.is_some() {
            let what = if support { "an ADC" } else { "a support" };
            notes.push(format!(
                "Statistics have no numbers against {what}: that part is reasoning from what the champions do."
            ));
        }
        if current
            .queries
            .iter()
            .any(|q| self.facts.missing(q).is_some())
        {
            notes.push("Some of this could not be loaded from OP.GG.".into());
        }
        if self.stale {
            notes.push(crate::STALE.into());
        }

        let page = self
            .facts
            .pages(&current.queries[1])
            .and_then(|pages| pages.first());
        let build = self.facts.items(&current.queries[2]);
        let advice = if opponent.is_some() || other.is_some() {
            let mut lines = plan::lines(
                &plan::Lane {
                    adc: &champion.name,
                    support: None,
                    enemy_adc: self.name(request.enemy_adc),
                    enemy_support: self.name(request.enemy_support),
                    enemy_jungler: None,
                    win_rate: record.map(Row::win_rate),
                },
                &self.traits,
            );
            // The last line is about a jungler, and none was named.
            lines.pop();
            lines
        } else {
            Vec::new()
        };
        Some(LookupView {
            position: current.position.into(),
            patch: self.catalog.patch.clone(),
            enemy_adc: request.enemy_adc,
            enemy_support: request.enemy_support,
            loading,
            matchup: record.and_then(|r| self.matchup(r)),
            best: listed
                .iter()
                .filter(|r| r.win_rate() > 50.0)
                .filter_map(|r| self.matchup(r))
                .take(LISTED)
                .collect(),
            worst: listed
                .iter()
                .rev()
                .filter(|r| r.win_rate() < 50.0)
                .filter_map(|r| self.matchup(r))
                .take(LISTED)
                .collect(),
            runes: page.map_or_else(Vec::new, |p| {
                p.page
                    .primary
                    .iter()
                    .chain(&p.page.secondary)
                    .chain(&p.page.shards)
                    .map(|&id| self.rune(id))
                    .collect()
            }),
            spells: page.map_or_else(Vec::new, |p| {
                p.spells
                    .iter()
                    .map(|&id| Icon {
                        id,
                        name: self
                            .catalog
                            .spell(id)
                            .map_or_else(|| format!("Spell {id}"), |s| s.name.clone()),
                        image: format!("spell/{id}"),
                        changed: false,
                    })
                    .collect()
            }),
            rune_games: page.map_or(0, |p| p.games),
            items: build.map_or_else(Vec::new, |b| {
                b.core
                    .iter()
                    .chain(b.boots.first())
                    .map(|&id| ItemIcon {
                        id,
                        name: self
                            .book
                            .get(id)
                            .map_or_else(|| format!("Item {id}"), |i| i.name.clone()),
                        image: format!("item/{id}"),
                    })
                    .collect()
            }),
            item_games: build.map_or(0, |b| b.games),
            advice,
            notes,
            explanation: current.explanation.clone(),
            explaining: current.explaining,
            can_explain: self.has_ai && !current.explaining && current.explanation.is_empty(),
            error: current.error.clone(),
            champion,
        })
    }

    fn describe(&self, view: &LookupView) -> String {
        let name = |id| self.name(id).unwrap_or("unknown");
        let mut context = format!(
            "Patch {}. The player is looking up a matchup, not in champion select.\n\
             Champion: {} ({}).\n",
            view.patch, view.champion.name, view.position,
        );
        if self.role.duo() {
            context.push_str(&format!(
                "Enemy bot lane: {} and {}.\n",
                name(view.enemy_adc),
                name(view.enemy_support),
            ));
        } else {
            context.push_str(&format!("Enemy opponent: {}.\n", name(view.enemy_adc)));
        }
        match &view.matchup {
            Some(m) => context.push_str(&format!(
                "{} wins {:.0}% of {} games against {}.\n",
                view.champion.name, m.win_rate, m.games, m.champion.name
            )),
            None => context.push_str("No reliable matchup numbers.\n"),
        }
        if !view.items.is_empty() {
            let items: Vec<&str> = view.items.iter().map(|i| i.name.as_str()).collect();
            context.push_str(&format!("Usual items: {}.\n", items.join(", ")));
        }
        context.push_str(
            "Explain how to play this matchup in up to five short lines, each under 90 characters.",
        );
        context
    }
}
