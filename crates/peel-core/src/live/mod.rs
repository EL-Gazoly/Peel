//! Help during a game. `Session` does no I/O, like the champion select engine:
//! it takes what arrives and says what to fetch.

pub mod abilities;
pub mod alerts;
pub mod feed;
pub mod items;
pub mod order;
pub mod phase;
pub mod plan;
pub mod whereabouts;

use self::phase::Phase;
use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
    sync::Arc,
};

use serde::Serialize;

use crate::{
    ai::{BuildAdvice, BuildRequest},
    catalog::Catalog,
    draft::{Draft, Player},
    engine::matchups_query,
    engine::ALT_POSITION,
    lane::{self, Correction},
    mode::{Mode, ARAM_POSITION},
    role::{Role, ADC},
    settings::Switches,
    sites,
    stats::{self, Data, Facts, ItemBuild, Query},
    traits::Traits,
    view::{Champ, Slot},
};
use abilities::Ability;
use alerts::{Alert, Watcher};
use feed::Game;
use items::ItemBook;
use order::{Build, Threats};

/// Claude's first plan is asked for only this early, once the picks are certain.
const PLAN_UNTIL: f64 = 300.0;
/// And again this long after the last question, by the game clock.
const PLAN_EVERY: f64 = 300.0;
/// By about now the bot quest is done for someone in lane, and boots that are nowhere
/// to be seen are taken to be in its slot.
const QUEST_DONE: f64 = 840.0;
/// The starting items are the next buy until here.
const START: f64 = 90.0;
/// The longest next-item line the narrowest strip shows in its larger type.
const NEXT_LINE: usize = 40;
const STRIP_ALERTS: usize = 2;
/// Items the review looks at.
const FOLLOWED: usize = 4;

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Fetch(Query),
    Abilities {
        champion: u32,
        key: String,
    },
    AskPlan {
        version: u64,
        context: String,
    },
    /// What to buy from here on, now that someone is ahead.
    AskItems {
        version: u64,
        request: BuildRequest,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct ItemIcon {
    pub id: u32,
    pub name: String,
    pub image: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct StepView {
    pub item: ItemIcon,
    pub owned: bool,
    pub next: bool,
    pub reason: Option<String>,
    pub alternative: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ItemsView {
    pub starter: Vec<ItemIcon>,
    pub steps: Vec<StepView>,
    /// What else can go in the places still to fill.
    pub slots: Vec<Slot>,
    pub next: Option<String>,
    /// What the player's own purchases changed.
    pub notes: Vec<String>,
    pub games: u32,
    /// "ai" when Claude ordered them, else "data".
    pub source: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanView {
    /// "early", "mid" or "late".
    pub phase: &'static str,
    pub lines: Vec<String>,
    /// "rules" or "ai".
    pub source: String,
    /// Games behind the matchup number; `None` if the plan uses none.
    pub games: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WatchView {
    pub champion: Champ,
    pub key: char,
    pub ability: String,
    pub text: String,
    pub image: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlayerView {
    pub champion: Champ,
    pub enemy: bool,
    pub score: String,
    pub note: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct StripView {
    pub next: Option<String>,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct LiveView {
    pub patch: String,
    /// The player's own champion.
    pub champion: Option<Champ>,
    /// The player's skin as a picture, e.g. "splash/Jinx_4".
    pub art: Option<String>,
    pub message: Option<String>,
    /// Known from champion select; the game has not reported yet.
    pub loading: bool,
    pub items: Option<ItemsView>,
    pub plan: Option<PlanView>,
    pub watch_out: Vec<WatchView>,
    /// ARAM or Mayhem: the items are not adjusted to the enemy.
    pub abyss: bool,
    /// Mayhem only.
    pub augments: Vec<crate::stats::Augment>,
    pub players: Vec<PlayerView>,
    pub alerts: Vec<Alert>,
    /// Where their jungler, mid and support probably are.
    pub whereabouts: Vec<whereabouts::Where>,
    pub strip: StripView,
    pub notices: Vec<String>,
}

/// Who is in this game, as far as it matters.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Matchup {
    me: u32,
    support: Option<u32>,
    enemy_adc: Option<u32>,
    enemy_support: Option<u32>,
    enemy_jungler: Option<u32>,
    /// The opponent in a lane of one.
    solo: Option<u32>,
}

#[derive(Debug, Default)]
struct PlanAsk {
    version: u64,
    /// The game time and phase of the last question, or of the first look at a game
    /// that was already too far on to ask about at once.
    asked: Option<(f64, Phase)>,
    answer: Option<Vec<String>>,
    failed: Option<String>,
}

/// Nobody is ahead this early. A game first seen later may have had its paid question already,
/// before Peel or the League client restarted.
const ASKED_BY: f64 = 180.0;

#[derive(Debug, Default)]
struct ItemsAsk {
    version: u64,
    /// Asked because an enemy was ahead, and because the lane was over.
    asked_ahead: bool,
    asked_later: bool,
    /// The enemies who were ahead when Claude was asked.
    told: Vec<String>,
    /// The same for the question still out; `told` only once it is answered.
    asking: Vec<String>,
    /// What Claude could choose from.
    offered: Vec<u32>,
    answered: bool,
    failed: Option<String>,
}

/// Whether the lane is over now and was not then, or the other way about.
fn lane_ended(then: Phase, now: Phase) -> bool {
    (then == Phase::Early) != (now == Phase::Early)
}

pub struct Session {
    switches: Switches,
    joined_late: bool,
    catalog: Arc<Catalog>,
    book: Arc<ItemBook>,
    traits: Traits,
    has_ai: bool,
    fix: Correction,
    drafted: Option<Matchup>,
    game: Option<Game>,
    facts: Facts,
    requested: HashSet<Query>,
    abilities: HashMap<u32, Vec<Ability>>,
    asked_abilities: HashSet<u32>,
    ai_plan: PlanAsk,
    ai_items: ItemsAsk,
    /// Some numbers are from an earlier visit, because OP.GG was unreachable.
    stale: bool,
    watcher: Watcher,
    alerts: Vec<Alert>,
    /// Claude's item order from champion select, and whose it is.
    chosen: Option<(u32, Vec<(u32, String)>)>,
    alt: Option<u32>,
    /// The kind of game champion select was for.
    drafted_mode: Mode,
    drafted_role: &'static Role,
    /// Played where the game gives no position.
    usual_role: String,
    /// The player has been seen with boots in this game.
    seen_boots: bool,
}

impl Session {
    pub fn new(
        switches: Switches,
        catalog: Arc<Catalog>,
        book: Arc<ItemBook>,
        traits: Traits,
        has_ai: bool,
    ) -> Self {
        Session {
            switches,
            catalog,
            book,
            traits,
            has_ai,
            fix: Correction::default(),
            drafted: None,
            game: None,
            facts: Facts::default(),
            requested: HashSet::new(),
            abilities: HashMap::new(),
            asked_abilities: HashSet::new(),
            ai_plan: PlanAsk::default(),
            ai_items: ItemsAsk::default(),
            stale: false,
            watcher: Watcher::default(),
            alerts: Vec::new(),
            seen_boots: false,
            joined_late: false,
            chosen: None,
            alt: None,
            drafted_mode: Mode::Rift,
            drafted_role: &ADC,
            usual_role: ADC.name.into(),
        }
    }

    pub fn set_usual_role(&mut self, role: &str) {
        self.usual_role = role.into();
    }

    pub fn role(&self) -> &'static Role {
        if self.mode().abyss() {
            return &ADC;
        }
        match &self.game {
            Some(game) => Role::of(game.mine().position.as_deref(), &self.usual_role),
            None => self.drafted_role,
        }
    }

    pub fn set_goal(&mut self, habit: Option<String>) {
        self.watcher.goal = habit;
    }

    pub fn set_switches(&mut self, switches: Switches, has_ai: bool) {
        self.switches = switches;
        self.has_ai = has_ai;
        self.alerts.clear();
        self.refresh();
    }

    /// Game over or lobby dodged.
    pub fn clear(&mut self) {
        self.fix = Correction::default();
        self.drafted = None;
        self.drafted_mode = Mode::Rift;
        self.drafted_role = &ADC;
        self.game = None;
        self.facts = Facts::default();
        self.requested.clear();
        self.abilities.clear();
        self.asked_abilities.clear();
        self.ai_plan = PlanAsk {
            version: self.ai_plan.version + 1,
            ..PlanAsk::default()
        };
        self.ai_items = ItemsAsk {
            version: self.ai_items.version + 1,
            ..ItemsAsk::default()
        };
        self.watcher = Watcher::default();
        self.alerts.clear();
        self.stale = false;
        self.seen_boots = false;
        self.chosen = None;
        self.alt = None;
    }

    /// Remembers champion select, for the loading screen. Nothing is kept of a
    /// game Peel stays quiet in.
    pub fn on_draft(&mut self, draft: &Draft, fix: &Correction, mode: Mode) {
        self.fix = *fix;
        self.drafted_mode = mode;
        let mine = draft.mine.iter().find(|p| p.cell_id == draft.my_cell);
        let role = Role::of(mine.and_then(|p| p.position.as_deref()), &self.usual_role);
        self.drafted_role = role;
        let Some(me) = mine
            .and_then(|p| p.champion_id)
            .filter(|_| mode != Mode::Other)
        else {
            self.drafted = None;
            return;
        };
        if mode.abyss() {
            self.drafted = Some(Matchup {
                me,
                ..Matchup::default()
            });
            return;
        }
        let at = |players: &[Player], position: &str| {
            players
                .iter()
                .find(|p| p.position.as_deref() == Some(position))
                .and_then(|p| p.champion_id)
        };
        let lane = self.lane(&draft.theirs, role, fix);
        self.drafted = Some(Matchup {
            me,
            support: role.partner_position.and_then(|p| at(&draft.mine, p)),
            enemy_adc: lane.adc,
            enemy_support: lane.support,
            enemy_jungler: at(&draft.theirs, "jungle"),
            solo: lane.solo,
        });
    }

    fn lane(&self, theirs: &[Player], role: &'static Role, fix: &Correction) -> lane::Lane {
        if role.duo() {
            let mut lane = lane::guess(theirs, &self.catalog, &self.traits, fix);
            lane.role = role;
            lane
        } else {
            let shares = self.facts.shares(role.stats_position);
            lane::solo(theirs, &self.catalog, role, shares, fix)
        }
    }

    /// `None` when the feed could not be read this time: keep what is known.
    pub fn on_feed(&mut self, game: Option<Game>) {
        let Some(game) = game else {
            return;
        };
        self.seen_boots |= self.wears_boots(&game);
        if self.switches.any() {
            self.watcher.role = Role::of(game.mine().position.as_deref(), &self.usual_role);
            self.watcher.observe(&game, &self.book);
        }
        if self.game.is_none() {
            self.joined_late = game.time > ASKED_BY;
        }
        self.game = Some(game);
        self.refresh();
    }

    /// The champion being built as ability power this game, if any.
    pub fn set_alt(&mut self, champion: Option<u32>) {
        self.alt = champion;
    }

    pub fn set_chosen(&mut self, champion: u32, order: Vec<(u32, String)>) {
        self.chosen = Some((champion, order));
        self.refresh();
    }

    fn wears_boots(&self, game: &Game) -> bool {
        let mut items = game.mine().items.iter();
        items.any(|i| self.book.is_boots(i.id))
    }

    pub fn on_data(&mut self, query: Query, data: Data) {
        self.facts.insert(query, data);
        self.refresh();
    }

    pub fn on_stale(&mut self) {
        self.stale = true;
    }

    pub fn on_abilities(&mut self, champion: u32, abilities: Vec<Ability>) {
        self.abilities.insert(champion, abilities);
    }

    pub fn on_plan_advice(&mut self, version: u64, advice: Result<Vec<String>, String>) {
        if version == self.ai_plan.version {
            match advice {
                Ok(lines) => self.ai_plan.answer = Some(lines),
                Err(why) => self.ai_plan.failed = Some(why),
            }
        }
    }

    pub fn on_items_advice(&mut self, version: u64, advice: Result<BuildAdvice, String>) {
        if version != self.ai_items.version {
            return;
        }
        let kept = advice.and_then(|advice| {
            let held = self.held();
            let ids: Vec<u32> = advice.items.iter().map(|i| i.0).collect();
            // A clashing item is only left out of the plan, by `plan` below.
            let holds = |(i, id): (usize, &u32)| {
                self.ai_items.offered.contains(id) && !ids[..i].contains(id)
            };
            let usable = (1..=6).contains(&ids.len()) && ids.iter().enumerate().all(holds);
            let me = self.matchup().map(|m| m.me).filter(|_| usable);
            let me = me.ok_or("the answer did not hold up")?;
            // What is bought stays in the plan, before what is still to come.
            let finished = |id: &u32| {
                self.book
                    .get(*id)
                    .is_some_and(|i| i.total >= order::FINISHED)
            };
            let bought = held.iter().copied().filter(finished);
            let mut seen = HashSet::new();
            let order: Vec<(u32, String)> = bought
                .map(|id| (id, String::new()))
                .chain(advice.items)
                // The player may have bought some of it since the question; `plan` drops
                // what cannot be held beside the rest.
                .filter(|(id, _)| seen.insert(*id))
                .collect();
            Ok((me, order))
        });
        match kept {
            Ok((me, order)) => {
                self.ai_items.answered = true;
                self.ai_items.told = std::mem::take(&mut self.ai_items.asking);
                self.set_chosen(me, order);
            }
            Err(why) => self.ai_items.failed = Some(why),
        }
    }

    fn held(&self) -> Vec<u32> {
        self.game
            .iter()
            .flat_map(|g| g.mine().items.iter().map(|i| i.id))
            .collect()
    }

    /// The candidates for the places still to fill.
    fn slots(&self, matchup: &Matchup, data: &ItemBuild, steps: &[order::Step]) -> Vec<Slot> {
        // ARAM's lists are single items, not a core and what follows it.
        if self.mode().abyss() {
            return Vec::new();
        }
        let first = self.first_items_query(matchup).and_then(|query| {
            let opponent = self.name(self.opponent(matchup))?;
            let listed = self.facts.choices(&query);
            order::first_item(&self.book, listed, data, steps, opponent)
        });
        let sites = self
            .name(Some(matchup.me))
            // Those lists are the lane's build.
            .filter(|_| self.alt != Some(matchup.me))
            .map(|me| self.facts.sites(me, self.role().stats_position))
            .unwrap_or_default();
        let later = order::options(&self.book, data, &sites, steps, &self.held());
        first.into_iter().chain(later).collect()
    }

    fn enemies_ahead(&self, game: &Game) -> Vec<String> {
        let fed = self.watcher.fed(game, &self.book, &self.traits);
        fed.into_iter()
            .filter(|f| f.enemy)
            .map(|f| f.name)
            .collect()
    }

    /// The question of what to buy from here on. `None` when there is nothing to choose.
    fn items_request(&self) -> Option<BuildRequest> {
        let (game, matchup) = (self.game.as_ref()?, self.matchup()?);
        let data = self.facts.items(&self.items_query(&matchup)?)?;
        let steps = self.build()?.steps;
        let slots = self.slots(&matchup, data, &steps);
        let held = self.held();
        let me = self.catalog.champion(matchup.me)?;
        let kit = order::Kit::of(self.role(), self.traits.get(&me.name));
        let options = slots.iter().flat_map(|s| &s.options).map(|o| o.item.id);
        let to_buy = steps.iter().filter(|s| !s.owned).map(|s| s.id);
        let mut items: Vec<u32> = to_buy
            .clone()
            .chain(options)
            .chain(kit.counters())
            .filter(|&id| self.book.get(id).is_some() && !self.book.owns(id, &held))
            .collect();
        items.sort_unstable();
        items.dedup();
        if items.len() < 2 {
            return None;
        }
        let named = |ids: &mut dyn Iterator<Item = u32>| {
            let list: Vec<String> = ids
                .filter_map(|id| Some(format!("{id} {}", self.book.get(id)?.name)))
                .collect();
            if list.is_empty() {
                "nothing".to_owned()
            } else {
                list.join(", ")
            }
        };
        let fed = self.enemies_ahead(game);
        let ahead: Vec<String> = game
            .enemies()
            .filter(|p| p.names.iter().any(|n| fed.contains(n)))
            .map(|p| self.english(p))
            .collect();
        let context = format!(
            "Patch {}. The game is {} minutes old and I play {} ({}).\n\
             {}Ahead: {}.\n\
             I have: {}.\nThe order the fixed rules give from here: {}.\n\
             Candidates, with the games behind each. A win rate only compares within its place.\n{}\
             Items you may use: {}.\n\
             Give the items I should still buy, in order, one to six by id. {} \
             For each item that changes the order give one short reason in plain English; leave the \
             reason empty for the others.",
            self.catalog.patch,
            (game.time / 60.0) as u32,
            me.name,
            self.role().label,
            self.scoreboard(game),
            if ahead.is_empty() {
                "nobody".to_owned()
            } else {
                ahead.join(", ")
            },
            named(&mut held.iter().copied()),
            named(&mut to_buy.clone()),
            order::describe(&slots),
            named(&mut items.iter().copied()),
            crate::ai::BUILD_ADVICE,
        );
        Some(BuildRequest { context, items })
    }

    /// At most two paid questions a game on what to buy: the first time an enemy is ahead,
    /// and once the lane is over, when their items show.
    fn ask_items(&mut self) -> Option<Effect> {
        let wanted = self.has_ai && self.switches().items && !self.mode().abyss();
        if !wanted
            || self.joined_late
            // One at a time, or the first answer is paid for and thrown away.
            || ((self.ai_items.asked_ahead || self.ai_items.asked_later)
                && !self.ai_items.answered
                && self.ai_items.failed.is_none())
            || self.requested.iter().any(|q| !self.facts.has(q))
        {
            return None;
        }
        let told = self.enemies_ahead(self.game.as_ref()?);
        let ahead = !told.is_empty() && !self.ai_items.asked_ahead;
        let later = self.phase() != Phase::Early && !self.ai_items.asked_later;
        if !ahead && !later {
            return None;
        }
        let request = self.items_request()?;
        self.ai_items.asked_ahead |= !told.is_empty();
        self.ai_items.asked_later |= self.phase() != Phase::Early;
        self.ai_items.version += 1;
        self.ai_items.failed = None;
        self.ai_items.asking = told;
        self.ai_items.offered.clone_from(&request.items);
        Some(Effect::AskItems {
            version: self.ai_items.version,
            request,
        })
    }

    fn mode(&self) -> Mode {
        self.game
            .as_ref()
            .map_or(self.drafted_mode, |g| Mode::of(Some(g.map), &g.mode))
    }

    /// The player's switches, less the help that only means something with lanes.
    fn switches(&self) -> Switches {
        if !self.mode().abyss() {
            return self.switches;
        }
        Switches {
            plan: false,
            recall: false,
            timers: false,
            jungle: false,
            review: false,
            ..self.switches
        }
    }

    /// Why this game gets no advice.
    fn quiet(&self) -> Option<&'static str> {
        self.game.as_ref()?;
        match self.mode() {
            Mode::Other => {
                return Some("Peel only helps on Summoner's Rift and the Howling Abyss.")
            }
            Mode::Aram | Mode::Mayhem => return None,
            Mode::Rift => {}
        }
        None
    }

    fn matchup(&self) -> Option<Matchup> {
        let Some(game) = &self.game else {
            return self.drafted;
        };
        let id = |key: &str| self.catalog.by_key(key).map(|c| c.id);
        if self.mode().abyss() {
            return Some(Matchup {
                me: id(&game.mine().key)?,
                ..Matchup::default()
            });
        }
        let theirs: Vec<Player> = game
            .enemies()
            .enumerate()
            .map(|(i, p)| Player {
                cell_id: i as i64,
                champion_id: id(&p.key),
                position: p.position.clone(),
                locked: true,
                hover: None,
                puuid: None,
            })
            .collect();
        let role = self.role();
        // Where the game says who is where, the champion select guess is over.
        let labelled = theirs.iter().any(|p| p.position.is_some());
        let fix = if labelled {
            Correction::default()
        } else {
            self.fix
        };
        let lane = self.lane(&theirs, role, &fix);
        Some(Matchup {
            me: id(&game.mine().key)?,
            support: game
                .allies()
                .filter(|_| role.partner_position.is_some())
                .find(|p| p.position.as_deref() == role.partner_position)
                .and_then(|p| id(&p.key)),
            enemy_adc: lane.adc,
            enemy_support: lane.support,
            enemy_jungler: game
                .enemies()
                .find(|p| p.position.as_deref() == Some("jungle") || p.smite)
                .and_then(|p| id(&p.key)),
            solo: lane.solo,
        })
    }

    fn opponent(&self, matchup: &Matchup) -> Option<u32> {
        match self.role().name {
            "adc" => matchup.enemy_adc,
            "support" => matchup.enemy_support,
            _ => matchup.solo,
        }
    }

    fn name(&self, id: Option<u32>) -> Option<&str> {
        Some(self.catalog.champion(id?)?.name.as_str())
    }

    fn items_query(&self, matchup: &Matchup) -> Option<Query> {
        let position = if self.mode().abyss() {
            ARAM_POSITION
        } else if self.alt == Some(matchup.me) {
            ALT_POSITION
        } else {
            self.role().stats_position
        };
        Some(Query::Items {
            champion: self.name(Some(matchup.me))?.to_owned(),
            position: position.into(),
        })
    }

    fn first_items_query(&self, matchup: &Matchup) -> Option<Query> {
        let me = self.name(Some(matchup.me))?;
        let opponent = self.name(self.opponent(matchup))?;
        // The lane's first items are not the ability power build's.
        let lane = !self.mode().abyss() && self.alt != Some(matchup.me);
        (lane && me != opponent).then(|| Query::MatchupItems {
            champion: me.to_owned(),
            opponent: opponent.to_owned(),
            position: self.role().stats_position.into(),
        })
    }

    fn matchups_query(&self, matchup: &Matchup) -> Option<Query> {
        let champion = self.name(Some(matchup.me))?;
        Some(matchups_query(champion, self.role().stats_position))
    }

    pub fn advance(&mut self) -> Vec<Effect> {
        let switches = self.switches();
        if !switches.any() || self.quiet().is_some() {
            return Vec::new();
        }
        let Some(matchup) = self.matchup() else {
            return Vec::new();
        };
        let mut effects = Vec::new();
        // Recall advice also needs to know what the player is saving for.
        let items = (switches.items || switches.recall || switches.review)
            .then(|| self.items_query(&matchup))
            .flatten();
        let first = switches
            .items
            .then(|| self.first_items_query(&matchup))
            .flatten();
        let lane = switches
            .plan
            .then(|| self.matchups_query(&matchup))
            .flatten();
        let augments =
            (self.mode() == Mode::Mayhem && switches.advises()).then_some(Query::Augments {
                champion_id: matchup.me,
            });
        // In a lane of one, who the opponent is comes from where champions are played.
        let role = self.role();
        let shares = (!role.duo() && !self.mode().abyss() && switches.advises()).then(|| {
            Query::LaneShares {
                position: role.stats_position.into(),
            }
        });
        let sites = if switches.items && !self.mode().abyss() {
            sites::queries(&self.catalog, matchup.me, role.stats_position)
        } else {
            Vec::new()
        };
        for query in [shares, items, first, lane.clone(), augments]
            .into_iter()
            .flatten()
            .chain(sites)
        {
            if self.requested.insert(query.clone()) {
                effects.push(Effect::Fetch(query));
            }
        }
        if switches.watch_out {
            for id in self.watched(&matchup) {
                let Some(champion) = self.catalog.champion(id) else {
                    continue;
                };
                if self.asked_abilities.insert(id) {
                    effects.push(Effect::Abilities {
                        champion: id,
                        key: champion.key.clone(),
                    });
                }
            }
        }
        // Wait for the numbers, so that the first request has them.
        let numbers = lane.as_ref().is_some_and(|q| self.facts.has(q));
        effects.extend(self.ask_plan(&matchup, numbers));
        effects.extend(self.ask_items());
        effects
    }

    /// A paid question for each stretch of the game: at the start, then every few
    /// minutes and when the phase changes.
    fn ask_plan(&mut self, matchup: &Matchup, numbers: bool) -> Option<Effect> {
        if !self.has_ai || !self.switches().plan {
            return None;
        }
        let time = self.game.as_ref()?.time;
        let phase = self.phase();
        let context = match self.ai_plan.asked {
            None if time >= PLAN_UNTIL => {
                self.ai_plan.asked = Some((time, phase));
                return None;
            }
            None => {
                if !numbers {
                    return None;
                }
                self.opponent(matchup)?;
                self.describe(matchup)
            }
            Some((at, was)) if lane_ended(was, phase) || time >= at + PLAN_EVERY => {
                if lane_ended(was, phase) {
                    self.ai_plan.answer = None;
                }
                self.describe_now(matchup)?
            }
            Some(_) => return None,
        };
        self.ai_plan.asked = Some((time, phase));
        self.ai_plan.failed = None;
        self.ai_plan.version += 1;
        Some(Effect::AskPlan {
            version: self.ai_plan.version,
            context,
        })
    }

    fn phase(&self) -> Phase {
        self.game
            .as_ref()
            .map_or(Phase::Early, |g| phase::of(g, self.role()))
    }

    fn english(&self, p: &feed::Player) -> String {
        let known = self.catalog.by_key(&p.key);
        known.map_or_else(|| p.champion.clone(), |c| c.name.clone())
    }

    /// Both teams by champion: a player's name is nobody else's business.
    fn scoreboard(&self, game: &Game) -> String {
        let line = |p: &feed::Player| {
            let items: Vec<&str> = p
                .items
                .iter()
                .filter_map(|i| Some(self.book.get(i.id)?.name.as_str()))
                .collect();
            format!(
                "- {} {}/{}/{}, level {}: {}\n",
                self.english(p),
                p.kills,
                p.deaths,
                p.assists,
                p.level,
                items.join(", ")
            )
        };
        format!(
            "My team, with kills, deaths and assists:\n{}Their team:\n{}",
            game.allies().map(line).collect::<String>(),
            game.enemies().map(line).collect::<String>(),
        )
    }

    fn describe_now(&self, matchup: &Matchup) -> Option<String> {
        let game = self.game.as_ref()?;
        let minutes = (game.time / 60.0) as u32;
        let phase = self.phase();
        // Still the lane: the opening question again, with how the game stands.
        if phase == Phase::Early {
            let now = format!("The game is {minutes} minutes old (early game).");
            return Some(format!(
                "{}\n{}",
                self.describe(matchup)
                    .replace("The game is starting.", &now),
                self.scoreboard(game),
            ));
        }
        Some(format!(
            "Patch {}. The game is {minutes} minutes old ({} game) and I play {} ({}).\n{}\
             The fixed rules say:\n{}\n\
             Give up to five short lines, each under 90 characters: what to do in the next few \
             minutes, given who is ahead, what to group for, where to be and what to avoid.",
            self.catalog.patch,
            phase.name(),
            self.name(Some(matchup.me))?,
            self.role().label,
            self.scoreboard(game),
            self.later_lines(game).join("\n"),
        ))
    }

    fn later_lines(&self, game: &Game) -> Vec<String> {
        let fed = self.watcher.fed(game, &self.book, &self.traits);
        phase::lines(game, self.phase(), self.role(), &self.book, &fed, |p| {
            self.english(p)
        })
    }

    /// The matchup against their ADC, if it has enough games to be used.
    fn lane_record(&self, matchup: &Matchup) -> Option<&stats::Row> {
        let rows = self
            .facts
            .matchups(self.name(Some(matchup.me))?, self.role().stats_position)?;
        let row = stats::find(rows, self.name(self.opponent(matchup))?)?;
        (row.games >= stats::ENOUGH_GAMES).then_some(row)
    }

    fn win_rate(&self, matchup: &Matchup) -> Option<f32> {
        self.lane_record(matchup).map(stats::Row::win_rate)
    }

    fn describe(&self, matchup: &Matchup) -> String {
        let name = |id| self.name(id).unwrap_or("unknown");
        let role = self.role();
        let against = if role.duo() {
            "their ADC".to_owned()
        } else {
            format!("their {}", role.label)
        };
        let against = if role == &ADC || !role.duo() {
            against
        } else {
            "their support".to_owned()
        };
        let rate = self.win_rate(matchup).map_or_else(
            || "No reliable matchup numbers.".to_owned(),
            |r| format!("My champion wins {r:.0}% against {against}."),
        );
        let ask = "Give up to five short lines, each under 90 characters:";
        let me = name(Some(matchup.me));
        let jungler = name(matchup.enemy_jungler);
        let lane = match role.name {
            "adc" => format!(
                "I play {me} (ADC) with {} as support. Enemy bot lane: {} and {}. Enemy jungler: {jungler}. {rate}\n\
                 {ask} safe or aggressive, when to trade, wave goals (push, slow push, freeze), \
                 level spikes, and how their jungler threatens bot lane.",
                name(matchup.support),
                name(matchup.enemy_adc),
                name(matchup.enemy_support),
            ),
            "support" => format!(
                "I play {me} (support) with {} as ADC. Enemy bot lane: {} and {}. Enemy jungler: {jungler}. {rate}\n\
                 {ask} safe or aggressive, when to trade or engage, warding, when to roam, and level spikes.",
                name(matchup.support),
                name(matchup.enemy_adc),
                name(matchup.enemy_support),
            ),
            "jungle" => format!(
                "I play {me} (jungle). Enemy jungler: {jungler}. {rate}\n\
                 {ask} first clear, which lanes to gank, objectives, invading and countering their jungler."
            ),
            _ => format!(
                "I play {me} ({}). Enemy {}: {}. Enemy jungler: {jungler}. {rate}\n\
                 {ask} safe or aggressive, when to trade, wave goals, level spikes, roaming and their jungler.",
                role.label,
                role.label,
                name(matchup.solo),
            ),
        };
        format!("Patch {}. The game is starting. {lane}", self.catalog.patch)
    }

    /// Whose abilities to warn of: the lane and its jungler, or with one lane, everyone.
    fn watched(&self, matchup: &Matchup) -> Vec<u32> {
        match &self.game {
            Some(game) if self.mode().abyss() => game
                .enemies()
                .filter_map(|p| Some(self.catalog.by_key(&p.key)?.id))
                .collect(),
            _ => {
                let jungler = matchup.enemy_jungler.filter(|&id| Some(id) != matchup.solo);
                [
                    matchup.enemy_support,
                    matchup.enemy_adc,
                    matchup.solo,
                    jungler,
                ]
                .into_iter()
                .flatten()
                .collect()
            }
        }
    }

    /// Enemies that call for a different item.
    fn threats(&self, game: &Game, chosen: bool) -> Threats {
        // The counter items are Summoner's Rift's: on the Howling Abyss anyone may be playing.
        if self.mode().abyss() {
            return Threats::default();
        }
        let fed = self.watcher.fed(game, &self.book, &self.traits);
        // By the English name: the traits and the reasons both use it.
        let english = |p: &feed::Player| {
            self.catalog
                .by_key(&p.key)
                .map_or_else(|| p.champion.clone(), |c| c.name.clone())
        };
        // Claude's order already answers the draft; only the game changes it then.
        let mut threats = if chosen {
            Threats::default()
        } else {
            Threats {
                // Who can hurt you is judged from the game, not from the draft.
                magic: None,
                diver: None,
                ..self.draft_threats(game.enemies().map(english))
            }
        };
        for enemy in game.enemies() {
            let name = english(enemy);
            let Some(t) = self.traits.get(&name) else {
                continue;
            };
            let armour = enemy
                .items
                .iter()
                .filter_map(|i| self.book.get(i.id))
                .filter(|i| i.has_tag("Armor") && !i.has_tag("Boots"))
                .count();
            if t.front >= 2 && armour >= 2 {
                threats.armoured.get_or_insert_with(|| name.clone());
            }
            if !fed.iter().any(|f| f.enemy && enemy.names.contains(&f.name)) {
                continue;
            }
            // Claude's order in the game answers them already.
            let told = &self.ai_items.told;
            if self.ai_items.answered && enemy.names.iter().any(|n| told.contains(n)) {
                continue;
            }
            let bought: Vec<u32> = enemy.items.iter().map(|i| i.id).collect();
            let (physical, magic) = self.book.damage(&bought);
            let support = enemy
                .position
                .as_deref()
                .map_or(t.support && !t.adc, |p| p == "utility");
            // Kills alone do not make a support or a tank hit hard: they have to buy for it.
            let harmless = (support || t.front >= 2) && physical.max(magic) < order::FINISHED;
            if t.cc == 3 && !(support && harmless) {
                threats.control.get_or_insert_with(|| name.clone());
            }
            if harmless {
                continue;
            }
            // What they bought first, then what the champion usually deals.
            match physical.cmp(&magic).then(1.cmp(&t.magic)) {
                Ordering::Less => threats.magic.get_or_insert(name),
                Ordering::Greater if t.dive >= 2 => threats.diver.get_or_insert(name),
                Ordering::Greater => threats.physical.get_or_insert(name),
                // Mixed, and nothing bought says which.
                Ordering::Equal => continue,
            };
        }
        let me = self.traits.get(&english(game.mine()));
        threats.kit = if self.alt.is_some() {
            order::Kit::Mage
        } else {
            order::Kit::of(self.role(), me)
        };
        threats
    }

    fn draft_threats(&self, enemies: impl Iterator<Item = String>) -> Threats {
        order::team_threats(&self.traits, &enemies.collect::<Vec<_>>())
    }

    fn build(&self) -> Option<Build> {
        let matchup = self.matchup()?;
        let query = self.items_query(&matchup)?;
        let data = self.facts.items(&query)?;
        let chosen = self
            .chosen
            .as_ref()
            .filter(|(champion, _)| *champion == matchup.me)
            .map_or(&[][..], |(_, order)| order.as_slice());
        let (owned, gold, threats) = match &self.game {
            Some(game) => (
                game.mine().items.as_slice(),
                game.me.gold,
                self.threats(game, !chosen.is_empty()),
            ),
            None => (&[][..], 0.0, Threats::default()),
        };
        let boots_unseen = self
            .game
            .as_ref()
            // The quest slot is Summoner's Rift's.
            .filter(|_| !self.mode().abyss() && self.role() == &ADC)
            .is_some_and(|g| !self.wears_boots(g) && (self.seen_boots || g.time >= QUEST_DONE));
        Some(order::plan(
            &self.book,
            data,
            owned,
            gold,
            &threats,
            boots_unseen,
            chosen,
        ))
    }

    /// Alerts are worked out once per look at the game, as some are only news once.
    fn refresh(&mut self) {
        if self.quiet().is_some() {
            self.alerts.clear();
            return;
        }
        let switches = self.switches();
        let next = (switches.items || switches.recall)
            .then(|| self.build())
            .flatten()
            .and_then(|b| b.next);
        if let Some(game) = &self.game {
            self.alerts =
                self.watcher
                    .alerts(game, &switches, next.as_ref(), &self.book, &self.traits);
        }
    }

    fn item(&self, id: u32) -> ItemIcon {
        ItemIcon {
            id,
            name: self
                .book
                .get(id)
                .map_or_else(|| format!("Item {id}"), |i| i.name.clone()),
            image: format!("item/{id}"),
        }
    }

    fn champ(&self, id: Option<u32>, fallback: &str) -> Champ {
        match id.and_then(|id| self.catalog.champion(id)) {
            Some(c) => Champ {
                id: c.id,
                name: c.name.clone(),
                image: format!("champion/{}", c.key),
            },
            None => Champ {
                id: 0,
                name: fallback.to_owned(),
                image: String::new(),
            },
        }
    }

    fn items_view(&self) -> Option<ItemsView> {
        let build = self.build()?;
        let matchup = self.matchup()?;
        let data = self.facts.items(&self.items_query(&matchup)?)?;
        let slots = self.slots(&matchup, data, &build.steps);
        let starting = self
            .game
            .as_ref()
            .is_none_or(|g| g.time < START && g.mine().items.iter().all(|i| i.slot >= 6));
        let next = if starting && !build.starter.is_empty() {
            let mut names: Vec<String> = Vec::new();
            for &id in &build.starter {
                let name = self.item(id).name;
                if !names.contains(&name) {
                    names.push(name);
                }
            }
            Some(format!("Start: {}", names.join(" + ")))
        } else {
            build.next.as_ref().map(|n| {
                let name = self.item(n.id).name;
                match n.sell {
                    Some(sell) => format!("Sell {}, buy {name}", self.item(sell).name),
                    None if n.affordable => format!("Buy now: {name}"),
                    None => {
                        let gold = self.game.as_ref().map_or(0.0, |g| g.me.gold);
                        // To the nearest 50, so the line does not tick.
                        let left = (n.cost_left as f32 - gold).max(0.0) / 50.0;
                        format!("Next: {name} ({})", left.ceil() as u32 * 50)
                    }
                }
            })
        };
        let next_id = build.next.as_ref().map(|n| n.id);
        let theirs = self.chosen.as_ref().is_some_and(|c| c.0 == matchup.me);
        Some(ItemsView {
            notes: build.notes.clone(),
            source: if theirs { "ai" } else { "data" }.into(),
            starter: build.starter.iter().map(|&id| self.item(id)).collect(),
            steps: build
                .steps
                .iter()
                .map(|s| StepView {
                    item: self.item(s.id),
                    owned: s.owned,
                    next: Some(s.id) == next_id,
                    reason: s.reason.clone(),
                    alternative: s.alternative.map(|id| self.item(id).name),
                })
                .collect(),
            slots,
            next,
            games: data.games,
        })
    }

    fn plan_view(&self, matchup: &Matchup) -> Option<PlanView> {
        let phase = self.phase();
        // The lane's numbers say nothing once it is over.
        let games = self
            .lane_record(matchup)
            .filter(|_| phase == Phase::Early)
            .map(|row| row.games);
        let answer = self
            .ai_plan
            .answer
            .as_ref()
            .filter(|_| self.ai_plan.asked.is_some_and(|a| !lane_ended(a.1, phase)));
        if let Some(lines) = answer {
            return Some(PlanView {
                phase: phase.name(),
                games,
                lines: lines.clone(),
                source: "ai".into(),
            });
        }
        if let Some(game) = self.game.as_ref().filter(|_| phase != Phase::Early) {
            return Some(PlanView {
                phase: phase.name(),
                lines: self.later_lines(game),
                source: "rules".into(),
                games,
            });
        }
        let role = self.role();
        let duo = role.duo();
        let lane = plan::Lane {
            adc: self.name(Some(matchup.me))?,
            support: self.name(matchup.support),
            enemy_adc: self.name(if duo { matchup.enemy_adc } else { matchup.solo }),
            enemy_support: self.name(matchup.enemy_support),
            enemy_jungler: self.name(matchup.enemy_jungler),
            win_rate: self.win_rate(matchup),
        };
        let lines = if role == &ADC {
            plan::lines(&lane, &self.traits)
        } else {
            plan::lines_for(role, &lane, &self.traits)
                .into_iter()
                .map(|l| l.1)
                .collect()
        };
        Some(PlanView {
            phase: phase.name(),
            lines,
            source: "rules".into(),
            games,
        })
    }

    fn watch_view(&self, matchup: &Matchup) -> Vec<WatchView> {
        let enemies: Vec<(&str, &[Ability])> = self
            .watched(matchup)
            .into_iter()
            .filter_map(|id| Some((self.name(Some(id))?, self.abilities.get(&id)?.as_slice())))
            .collect();
        abilities::watch_out(&enemies)
            .into_iter()
            .map(|w| {
                let id = self.catalog.by_name(&w.champion).map(|c| c.id);
                WatchView {
                    champion: self.champ(id, &w.champion),
                    key: w.key,
                    ability: w.ability,
                    text: w.text,
                    image: w.image,
                }
            })
            .collect()
    }

    /// The game as last seen, if it is one the review covers.
    pub fn reviewable(&self) -> Option<&Game> {
        (self.switches().review && self.quiet().is_none())
            .then_some(self.game.as_ref())
            .flatten()
    }

    /// How many of the first four items on the list were bought, for the review.
    pub fn items_followed(&self) -> Option<(u32, u32)> {
        self.reviewable()?;
        let steps = self.build()?.steps;
        let first = steps.iter().take(FOLLOWED);
        let listed = first.clone().count() as u32;
        // Boots that are only assumed do not count as followed.
        let bought = |s: &&order::Step| s.owned && (self.seen_boots || !self.book.is_boots(s.id));
        (listed > 0).then(|| (first.filter(bought).count() as u32, listed))
    }

    /// `None` when nothing is to be shown during the game.
    pub fn view(&self) -> Option<LiveView> {
        if !self.switches.advises() {
            return None;
        }
        let switches = self.switches();
        let mut view = LiveView {
            patch: self.catalog.patch.clone(),
            ..LiveView::default()
        };
        view.art = self
            .game
            .as_ref()
            .map(Game::mine)
            .filter(|me| me.skin > 0)
            .map(|me| format!("splash/{}_{}", me.key, me.skin));
        if let Some(why) = self.quiet() {
            view.message = Some(why.into());
            return Some(view);
        }
        let Some(matchup) = self.matchup() else {
            view.message = Some("Waiting for the game to report.".into());
            return Some(view);
        };
        view.loading = self.game.is_none();
        view.abyss = self.mode().abyss();
        if self.stale {
            view.notices.push(crate::STALE.into());
        }
        view.champion = Some(self.champ(Some(matchup.me), "")).filter(|c| c.id != 0);
        if switches.items {
            view.items = self.items_view();
            let failed = self
                .items_query(&matchup)
                .is_some_and(|q| self.facts.missing(&q).is_some());
            if failed {
                view.notices
                    .push("Items could not be loaded from OP.GG.".into());
            }
        }
        if let (true, Some(why)) = (switches.items, &self.ai_items.failed) {
            view.notices.push(format!(
                "Claude's items for this game failed ({why}). These are the usual rules."
            ));
        }
        if switches.plan {
            view.plan = self.plan_view(&matchup);
            if let Some(why) = &self.ai_plan.failed {
                let shown = if view.plan.as_ref().is_some_and(|p| p.source == "ai") {
                    "This is its last plan."
                } else {
                    "These are the usual rules."
                };
                view.notices
                    .push(format!("Claude's game plan failed ({why}). {shown}"));
            }
        }
        if switches.watch_out {
            view.watch_out = self.watch_view(&matchup);
        }
        if let (true, Some(game)) = (switches.fed, &self.game) {
            view.players = self
                .watcher
                .fed(game, &self.book, &self.traits)
                .into_iter()
                .map(|f| {
                    let id = game
                        .by_name(&f.name)
                        .and_then(|p| self.catalog.by_key(&p.key))
                        .map(|c| c.id);
                    PlayerView {
                        champion: self.champ(id, &f.champion),
                        enemy: f.enemy,
                        score: format!("{}/{}/{}", f.kills, f.deaths, f.assists),
                        note: f.note,
                    }
                })
                .collect();
        }
        if self.mode() == Mode::Mayhem {
            view.augments = self.facts.augments(matchup.me).to_vec();
        }
        view.alerts = self.alerts.clone();
        if switches.jungle {
            if let Some(game) = self.game.as_ref().filter(|_| self.quiet().is_none()) {
                view.whereabouts = whereabouts::estimate(game);
            }
        }
        if switches.strip && self.game.is_some() {
            view.strip = StripView {
                next: view
                    .items
                    .as_ref()
                    .and_then(|i| i.next.as_deref())
                    .map(short),
                lines: self
                    .alerts
                    .iter()
                    .take(STRIP_ALERTS)
                    .map(|a| a.text.clone())
                    .collect(),
            };
        }
        Some(view)
    }
}

fn short(text: &str) -> String {
    if text.chars().count() <= NEXT_LINE {
        return text.to_owned();
    }
    text.chars().take(NEXT_LINE - 1).chain(['…']).collect()
}
