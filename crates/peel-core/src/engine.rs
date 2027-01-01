//! The champion select state machine. It does no I/O: it takes what arrives and
//! says what to do next.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::Duration,
};

use crate::{
    ai::{BuildAdvice, BuildRequest, PickAdvice, PickRequest, RuneAdvice, RuneRequest},
    catalog::{Catalog, Champion},
    draft::{Draft, Player},
    lane::{self, Correction, Lane},
    live::{
        abilities::{self, Ability},
        items::ItemBook,
        order, plan, WatchView,
    },
    mode::{Mode, ARAM_POSITION},
    picks::{self, Ranked},
    role::{Role, ADC, JUNGLE},
    runes::{self, RunePage, SHARDS},
    settings::Settings,
    sites,
    stats::{self, BuildPage, Data, Facts, ItemBuild, Query},
    support,
    traits::{Style, Traits},
    view::{
        BuildView, Card, Champ, DamageSplit, Icon, Item, LaneView, PickView, PlanLine, Record,
        RuneCandidate, RunesView, Seat, Share, Skill, Slot, SupportView, TeamView, TopView,
        Verdict, View,
    },
};

/// After the last lock, Claude has this long before the data page is final.
const RUNE_DEADLINE: Duration = Duration::from_secs(8);
/// How long the rune question waits for other sites, of that time.
const SITES_WAIT: Duration = Duration::from_secs(2);
/// Smite: a jungle page without it is no page.
const SMITE: u32 = 11;
/// Support champions looked up in detail.
const POOL_LOOKUPS: usize = 10;
/// On the Howling Abyss champions are swapped from the bench: wait this long
/// before writing runes, so that a swap is not followed by two writes.
const SETTLE: Duration = Duration::from_secs(3);
/// Never offered in Mayhem, nor suggested on the Howling Abyss.
const EXHAUST: u32 = 3;
/// Fewer games than this of the best players say nothing.
const TOP_GAMES: u32 = 30;
/// Items shown in the build order.
const SHOWN_ITEMS: usize = 6;

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Fetch(Query),
    AskPick {
        version: u64,
        request: PickRequest,
    },
    AskRunes {
        version: u64,
        request: RuneRequest,
    },
    AskBuild {
        version: u64,
        request: BuildRequest,
    },
    Apply {
        champion: u32,
        page: RunePage,
        spells: [u32; 2],
    },
    /// Ability texts and icons; `key` is Data Dragon's own id.
    Abilities {
        champion: u32,
        key: String,
    },
}

/// Where OP.GG keeps the ability power build of a champion who also has another.
pub(crate) const ALT_POSITION: &str = "mid";
const AS_AP: &str = "Ability power build (mid lane games)";

/// What an AI question was about. A change means a new question.
#[derive(Debug, Clone, Default, PartialEq)]
struct Subject {
    champions: Vec<u32>,
    allies: Vec<u32>,
    enemies: Vec<u32>,
    lane: (Option<u32>, Option<u32>),
    alt: bool,
}

#[derive(Debug)]
struct Asked<T> {
    version: u64,
    subject: Option<Subject>,
    waiting: bool,
    answer: Option<T>,
}

impl<T> Default for Asked<T> {
    fn default() -> Self {
        Asked {
            version: 0,
            subject: None,
            waiting: false,
            answer: None,
        }
    }
}

impl<T> Asked<T> {
    /// Forgets the old answer if the subject changed. True if the question is new.
    fn turn_to(&mut self, subject: Subject) -> bool {
        if self.subject.as_ref() == Some(&subject) {
            return false;
        }
        self.version += 1;
        self.subject = Some(subject);
        self.waiting = false;
        self.answer = None;
        true
    }

    fn drop_answer(&mut self) {
        self.version += 1;
        self.subject = None;
        self.waiting = false;
        self.answer = None;
    }
}

/// Where the runes stand for the champion the player has.
#[derive(Debug, Default)]
struct Runes {
    champion: Option<u32>,
    last_lock: Option<Duration>,
    frozen: bool,
    /// The candidate the player picked, by its label.
    picked: Option<String>,
    /// An apply was sent for this champion; never send a second one unasked.
    sent: bool,
    /// What that apply carried, so that "applied" is only said of the page shown.
    sent_page: Option<(RunePage, [u32; 2])>,
    outcome: Option<Result<(), String>>,
}

pub struct Engine {
    settings: Settings,
    catalog: Arc<Catalog>,
    traits: Traits,
    has_ai: bool,
    region: String,
    /// The player's own `name#tag`.
    me: Option<String>,
    /// The support's `name#tag`, when champion select shows it.
    partner: Option<String>,
    facts: Facts,
    requested: HashSet<Query>,
    items: Arc<ItemBook>,
    abilities: HashMap<u32, Vec<Ability>>,
    asked_abilities: HashSet<u32>,
    stale: bool,
    draft: Option<Draft>,
    phase: String,
    mode: Mode,
    fix: Correction,
    pick: Asked<PickAdvice>,
    rune: Asked<RuneAdvice>,
    runes: Runes,
    build: Asked<BuildAdvice>,
    asked_build: u64,
    /// Kept apart: a rune answer that works says nothing about the items.
    build_error: Option<String>,
    ai_error: Option<String>,
    /// The question versions already sent, so none is asked twice.
    asked_pick: u64,
    asked_runes: u64,
}

impl Engine {
    pub fn new(
        settings: Settings,
        catalog: Arc<Catalog>,
        traits: Traits,
        has_ai: bool,
        region: String,
    ) -> Self {
        Engine {
            settings,
            catalog,
            traits,
            has_ai,
            region,
            me: None,
            partner: None,
            facts: Facts::default(),
            requested: HashSet::new(),
            items: Arc::default(),
            abilities: HashMap::new(),
            asked_abilities: HashSet::new(),
            stale: false,
            draft: None,
            phase: String::new(),
            mode: Mode::Rift,
            fix: Correction::default(),
            pick: Asked::default(),
            rune: Asked::default(),
            runes: Runes::default(),
            build: Asked::default(),
            asked_build: 0,
            build_error: None,
            ai_error: None,
            asked_pick: 0,
            asked_runes: 0,
        }
    }

    /// Item names and prices, for the build order.
    pub fn set_items(&mut self, items: Arc<ItemBook>) {
        self.items = items;
    }

    pub fn on_abilities(&mut self, champion: u32, found: Vec<Ability>) {
        // An empty answer is a failed fetch, or a champion select that is over.
        if self.asked_abilities.contains(&champion) {
            self.abilities.insert(champion, found);
        }
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn set_settings(&mut self, settings: Settings, has_ai: bool, now: Duration) -> Vec<Effect> {
        // Claude is asked again only if the save changes the question, or if the
        // last one failed (a wrong key, say): every request is paid for.
        let old = &self.settings;
        let new_question = has_ai != self.has_ai
            || self.ai_error.is_some()
            || self.build_error.is_some()
            || settings.ai_model != old.ai_model
            || settings.role != old.role
            || settings.groups() != old.groups()
            || settings.support_riot_id != old.support_riot_id
            || settings.support_pool != old.support_pool
            || settings.role_groups != old.role_groups
            || settings.adc_riot_id != old.adc_riot_id
            || settings.adc_pool != old.adc_pool;
        self.settings = settings;
        self.has_ai = has_ai;
        if new_question {
            self.pick.drop_answer();
            self.build.drop_answer();
            // A final rune page stays: it may already be in League.
            if !self.runes.frozen {
                self.rune.drop_answer();
            }
            self.ai_error = None;
            self.build_error = None;
        }
        self.forget_failed_lookups();
        self.advance(now)
    }

    /// Who the player and their support are, as far as the client says.
    pub fn set_players(
        &mut self,
        me: Option<String>,
        partner: Option<String>,
        region: Option<String>,
        now: Duration,
    ) -> Vec<Effect> {
        self.me = me;
        self.partner = partner;
        if let Some(region) = region {
            self.region = region;
        }
        self.advance(now)
    }

    /// The client's game phase ("ChampSelect", "InProgress", ...) and kind of game.
    pub fn set_game(&mut self, phase: &str, mode: Mode, now: Duration) -> Vec<Effect> {
        self.phase = phase.to_owned();
        self.mode = mode;
        self.advance(now)
    }

    pub fn set_lane(&mut self, fix: Correction, now: Duration) -> Vec<Effect> {
        self.fix = fix;
        self.advance(now)
    }

    pub fn on_draft(&mut self, draft: Option<Draft>, now: Duration) -> Vec<Effect> {
        let Some(draft) = draft else {
            self.reset();
            return Vec::new();
        };
        self.draft = Some(draft);
        self.advance(now)
    }

    pub fn on_data(&mut self, query: Query, data: Data, stale: bool, now: Duration) -> Vec<Effect> {
        self.stale |= stale;
        self.facts.insert(query, data);
        self.advance(now)
    }

    pub fn on_pick_advice(&mut self, version: u64, advice: Result<PickAdvice, String>) {
        if version != self.pick.version {
            return;
        }
        self.pick.waiting = false;
        match advice {
            Ok(advice) => {
                let allowed = self
                    .ranked()
                    .iter()
                    .any(|r| self.name(r.champion).is_some_and(|n| n == advice.champion));
                if allowed {
                    self.pick.answer = Some(advice);
                    self.ai_error = None;
                }
            }
            Err(why) => self.ai_error = Some(why),
        }
    }

    pub fn on_rune_advice(
        &mut self,
        version: u64,
        advice: Result<RuneAdvice, String>,
        now: Duration,
    ) -> Vec<Effect> {
        let late = self.runes.frozen
            || self
                .runes
                .last_lock
                .is_some_and(|t| now.saturating_sub(t) >= RUNE_DEADLINE);
        if version != self.rune.version || late {
            return self.advance(now);
        }
        self.rune.waiting = false;
        match advice {
            Ok(advice) => {
                let allowed = self.known_pages();
                let smite = self.role() != &JUNGLE || advice.spells.contains(&SMITE);
                let valid = smite
                    && runes::validate(&advice.page, advice.spells, &self.catalog, &allowed)
                        .is_ok();
                if valid {
                    self.rune.answer = Some(advice);
                    self.ai_error = None;
                }
            }
            Err(why) => self.ai_error = Some(why),
        }
        self.advance(now)
    }

    pub fn on_build_advice(&mut self, version: u64, advice: Result<BuildAdvice, String>) {
        if version != self.build.version {
            return;
        }
        self.build.waiting = false;
        match advice {
            Ok(advice) if self.usable(&advice) => {
                self.build.answer = Some(advice);
                self.build_error = None;
            }
            Ok(_) => self.build_error = Some("Claude's answer did not hold up".into()),
            Err(why) => self.build_error = Some(why),
        }
    }

    /// Claude's item order, to carry into the game.
    pub fn chosen_build(&self) -> Option<(u32, Vec<(u32, String)>)> {
        let answer = self.build.answer.as_ref()?;
        Some((self.runes.champion?, answer.items.clone()))
    }

    /// Listed items, three to six of them with one pair of boots, none clashing.
    fn usable(&self, advice: &BuildAdvice) -> bool {
        let allowed = self.allowed_items();
        let ids: Vec<u32> = advice.items.iter().map(|i| i.0).collect();
        let clash = |(i, &id): (usize, &u32)| {
            !allowed.contains(&id) || ids[..i].contains(&id) || self.items.conflicts(id, &ids[..i])
        };
        (3..=6).contains(&ids.len())
            && ids.iter().filter(|&&id| self.items.is_boots(id)).count() == 1
            && !ids.iter().enumerate().any(clash)
    }

    fn item_stats(&self, champion: u32) -> Option<&ItemBuild> {
        self.facts.items(&Query::Items {
            champion: self.name(champion)?,
            position: self.build_position(champion).into(),
        })
    }

    /// The candidates for each place, what the best players hold, and the counters the rules know.
    fn allowed_items(&self) -> Vec<u32> {
        let Some((champion, data)) = self
            .runes
            .champion
            .and_then(|c| Some((c, self.item_stats(c)?)))
        else {
            return Vec::new();
        };
        let steps = self.rules_order(data);
        let slots = self.slots(champion, data, &steps);
        let options = slots.iter().flat_map(|s| &s.options).map(|o| o.item.id);
        let top = self.top_view(champion).map_or_else(Vec::new, |t| t.items);
        let mut ids: Vec<u32> = steps
            .iter()
            .map(|s| s.id)
            .chain(options)
            .chain(top.iter().map(|s| s.icon.id))
            .chain(data.core.iter().chain(&data.boots).copied())
            .chain(self.kit().counters())
            .filter(|&id| self.items.get(id).is_some())
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    /// The usual order with the rules' answers to the enemy team.
    fn rules_order(&self, data: &ItemBuild) -> Vec<order::Step> {
        order::draft_order(&self.items, data, &self.draft_threats(), &[])
    }

    /// The candidates for the first item and the later places.
    fn slots(&self, champion: u32, data: &ItemBuild, steps: &[order::Step]) -> Vec<Slot> {
        // ARAM's lists are single items, not a core and what follows it.
        let Some(name) = self.name(champion).filter(|_| !self.mode.abyss()) else {
            return Vec::new();
        };
        // The lane's lists are not this build's.
        if self.is_alt(champion) {
            return order::options(&self.items, data, &[], steps, &[]);
        }
        let opponent = self.lane().opponent().and_then(|id| self.name(id));
        let first = opponent.and_then(|opponent| {
            let listed = self.facts.choices(&Query::MatchupItems {
                champion: name.clone(),
                opponent: opponent.clone(),
                position: self.position().into(),
            });
            order::first_item(&self.items, listed, data, steps, &opponent)
        });
        let sites = self.facts.sites(&name, self.position());
        let later = order::options(&self.items, data, &sites, steps, &[]);
        first.into_iter().chain(later).collect()
    }

    fn draft_threats(&self) -> order::Threats {
        let names: Vec<String> = self
            .enemies()
            .into_iter()
            .filter_map(|id| self.name(id))
            .collect();
        order::Threats {
            kit: self.kit(),
            ..order::team_threats(&self.traits, &names)
        }
    }

    fn kit(&self) -> order::Kit {
        let champion = self.runes.champion.or_else(|| self.focus());
        if champion.is_some_and(|c| self.is_alt(c)) {
            return order::Kit::Mage;
        }
        let known = champion.and_then(|id| self.traits.get(&self.champion(id)?.name));
        order::Kit::of(self.role(), known)
    }

    /// One paid question, once everyone is in and the pick is locked.
    fn ask_build(&mut self, waiting_for_numbers: bool) -> Option<Effect> {
        let champion = self.runes.champion?;
        if !self.has_ai || self.runes.last_lock.is_none() {
            return None;
        }
        // With two builds on offer, the runes say which one the items are for.
        let decided = self.rune.answer.is_some() || self.runes.frozen;
        if self.alt_page(champion).is_some() && !decided {
            return None;
        }
        // Neither the order they are listed in nor the lane guess is worth paying again.
        let mut enemies = self.enemies();
        enemies.sort_unstable();
        let alt = self.is_alt(champion);
        self.build.turn_to(Subject {
            champions: vec![champion],
            enemies,
            alt,
            ..Subject::default()
        });
        let items = self.allowed_items();
        if waiting_for_numbers || items.is_empty() || self.asked_build == self.build.version {
            return None;
        }
        self.build.waiting = true;
        self.asked_build = self.build.version;
        let named = |list: &[u32]| {
            list.iter()
                .filter_map(|&id| Some(format!("{id} {}", self.items.get(id)?.name)))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let data = self.item_stats(champion)?;
        let steps = self.rules_order(data);
        let usual: Vec<u32> = steps.iter().map(|s| s.id).collect();
        let answers: String = steps
            .iter()
            .filter_map(|s| Some(format!("- {}: {}\n", named(&[s.id]), s.reason.as_ref()?)))
            .collect();
        let top = self.top_view(champion).map_or_else(String::new, |top| {
            let held: Vec<String> = top
                .items
                .iter()
                .map(|s| format!("{} in {}%", named(&[s.icon.id]), s.share))
                .collect();
            format!(
                "Korea's best players held these at the end of {} recent games against anyone: {}.\n",
                top.games,
                held.join(", ")
            )
        });
        let mut context = self.describe_draft();
        if alt {
            context.push_str("\nThis game I am building ability power, with mid lane numbers.");
        }
        context.push_str(&format!(
            "\nI am playing {}. The usual order with the fixed rules' changes: {}.\n{answers}\
             Candidates, with the games behind each. A win rate only compares within its place.\n{}{top}\
             Items you may use: {}.\n\
             Give the order to buy in for this game, three to six items by id, with exactly one \
             pair of boots and at most one armour penetration item. Decide between the candidates \
             for this enemy team; keep the usual order where nothing calls for a change. Where they \
             stack armour and the champion can use magic damage items that are listed, take them. \
             For each changed item give one short reason in plain English; leave the reason empty \
             for the others.",
            self.name(champion).unwrap_or_default(),
            named(&usual),
            order::describe(&self.slots(champion, data, &steps)),
            named(&items),
        ));
        Some(Effect::AskBuild {
            version: self.build.version,
            request: BuildRequest { context, items },
        })
    }

    pub fn on_applied(&mut self, champion: u32, result: Result<(), String>) {
        if self.runes.champion == Some(champion) {
            self.runes.outcome = Some(result);
        }
    }

    /// The "Apply all" button.
    pub fn apply_now(&mut self) -> Vec<Effect> {
        self.apply_effect().into_iter().collect()
    }

    /// Shows the candidate with this label; the same one again goes back.
    pub fn choose_runes(&mut self, label: &str, now: Duration) -> Vec<Effect> {
        let again = self.runes.picked.as_deref() == Some(label);
        self.runes.picked = (!again).then(|| label.to_owned());
        // Auto-apply already wrote the other page, so it writes this one too.
        if self.settings.auto_apply {
            self.runes.sent = false;
        }
        self.advance(now)
    }

    fn picked_page(&self, champion: u32) -> Option<BuildPage> {
        let picked = self.runes.picked.as_ref()?;
        self.rune_candidates(champion)
            .into_iter()
            .find(|c| &c.0 == picked)
            .map(|c| c.1)
    }

    pub fn tick(&mut self, now: Duration) -> Vec<Effect> {
        self.advance(now)
    }

    fn reset(&mut self) {
        self.draft = None;
        self.partner = None;
        self.fix = Correction::default();
        self.pick.drop_answer();
        self.rune.drop_answer();
        self.runes = Runes::default();
        self.build.drop_answer();
        self.ai_error = None;
        self.build_error = None;
        // Game data leaves memory after the game; the disk cache has it next time.
        self.facts = Facts::default();
        self.requested.clear();
        self.abilities.clear();
        self.asked_abilities.clear();
        self.stale = false;
    }

    /// A lookup that failed is worth another try in the next game.
    fn forget_failed_lookups(&mut self) {
        let facts = &self.facts;
        self.requested.retain(|q| facts.missing(q).is_none());
    }

    /// Why nothing is suggested, if the game is not one Peel helps with.
    fn quiet(&self) -> Option<String> {
        if self.mode == Mode::Other {
            return Some("Peel only helps on Summoner's Rift and the Howling Abyss.".into());
        }
        None
    }

    /// The position the game gives the player; without one, their usual role.
    fn role(&self) -> &'static Role {
        if self.mode.abyss() {
            return &ADC;
        }
        let position = self.my_player().and_then(|p| p.position.as_deref());
        Role::of(position, &self.settings.role)
    }

    fn my_player(&self) -> Option<&Player> {
        let draft = self.draft.as_ref()?;
        draft.mine.iter().find(|p| p.cell_id == draft.my_cell)
    }

    fn partner_player(&self) -> Option<&Player> {
        let position = self.role().partner_position?;
        self.draft
            .as_ref()?
            .mine
            .iter()
            .find(|p| p.position.as_deref() == Some(position))
    }

    fn champion(&self, id: u32) -> Option<&Champion> {
        self.catalog.champion(id)
    }

    fn name(&self, id: u32) -> Option<String> {
        self.champion(id).map(|c| c.name.clone())
    }

    /// Which statistics this game's champion is looked up in.
    fn position(&self) -> &'static str {
        if self.mode.abyss() {
            ARAM_POSITION
        } else {
            self.role().stats_position
        }
    }

    /// The player's champion, if it deals both kinds of damage and Claude can be
    /// asked whether to build it as ability power this game.
    fn flex(&self) -> Option<String> {
        if !self.has_ai || self.mode.abyss() || self.position() == ALT_POSITION {
            return None;
        }
        let name = self.name(self.my_champion()?)?;
        (self.facts.damage(&name)? == "BOTH").then_some(name)
    }

    /// The first rune page of the champion's ability power build, if there is one.
    fn alt_page(&self, champion: u32) -> Option<BuildPage> {
        let name = self
            .flex()
            .filter(|n| self.name(champion).as_ref() == Some(n))?;
        let items = self.facts.items(&Query::Items {
            champion: name.clone(),
            position: ALT_POSITION.into(),
        })?;
        let core: Vec<_> = items
            .core
            .iter()
            .filter(|&&id| !self.items.is_boots(id))
            .filter_map(|&id| self.items.get(id))
            .collect();
        let ap = core.iter().filter(|i| i.has_tag("SpellDamage")).count();
        if ap * 2 <= core.len() {
            return None;
        }
        let page = self
            .facts
            .pages(&Query::Build {
                champion: name,
                position: ALT_POSITION.into(),
            })?
            .first()
            .filter(|p| p.games >= stats::ENOUGH_GAMES)?;
        // The spells are the lane's: mid's are for mid.
        let lane = self.base_page(champion)?.0;
        Some(BuildPage {
            spells: lane.spells,
            ..page.clone()
        })
    }

    /// Whether the page on screen is the one offered as the ability power build.
    fn is_alt(&self, champion: u32) -> bool {
        if self.runes.champion != Some(champion) {
            return false;
        }
        let Some((shown, ..)) = self.shown_page() else {
            return false;
        };
        // The lane's list may hold the same runes further down: what counts is what was offered.
        self.rune_candidates(champion)
            .iter()
            .any(|(label, p, _)| label == AS_AP && p.page.same(&shown))
    }

    /// The champion, and whether they are being built as ability power.
    pub fn alt_build(&self) -> Option<(u32, bool)> {
        self.runes.champion.map(|c| (c, self.is_alt(c)))
    }

    /// Which statistics the champion's items and skills come from.
    fn build_position(&self, champion: u32) -> &'static str {
        if self.is_alt(champion) {
            ALT_POSITION
        } else {
            self.position()
        }
    }

    fn my_champion(&self) -> Option<u32> {
        self.my_player()?.champion_id
    }

    /// The champion picked or merely shown: for looking up numbers, never for acting.
    fn my_shown(&self) -> Option<u32> {
        let me = self.my_player()?;
        me.champion_id.or(me.hover)
    }

    fn lane(&self) -> Lane {
        self.draft
            .as_ref()
            .filter(|_| !self.mode.abyss())
            .map_or_else(Lane::default, |d| {
                let role = self.role();
                if role.duo() {
                    let mut lane = lane::guess(&d.theirs, &self.catalog, &self.traits, &self.fix);
                    lane.role = role;
                    lane
                } else {
                    let shares = self.facts.shares(role.stats_position);
                    lane::solo(&d.theirs, &self.catalog, role, shares, &self.fix)
                }
            })
    }

    /// The other half of the bot lane, when the player is in it.
    fn support_id(&self) -> Option<String> {
        let role = self.role();
        if !role.duo() {
            return None;
        }
        self.partner.clone().or_else(|| {
            let saved = self.settings.partner(role.name).0.trim();
            (!saved.is_empty()).then(|| saved.to_owned())
        })
    }

    fn ranked(&self) -> Vec<Ranked> {
        let Some(draft) = &self.draft else {
            return Vec::new();
        };
        let groups = self.settings.groups_for(self.role().name);
        picks::rank(&picks::Context {
            catalog: &self.catalog,
            traits: &self.traits,
            groups: &groups,
            draft,
            lane: self.lane(),
            facts: &self.facts,
            personal: self.me.as_deref().and_then(|id| self.facts.pool(id)),
        })
    }

    fn support_advice(&self) -> support::Advice {
        let Some(draft) = &self.draft else {
            return support::Advice::default();
        };
        let gone = picks::unavailable(draft);
        let role = self.role();
        let mains: Vec<u32> = self.settings.groups_for(role.name)[0]
            .iter()
            .copied()
            .filter(|id| !gone.contains(id))
            .collect();
        support::suggest(&support::Context {
            catalog: &self.catalog,
            traits: &self.traits,
            draft,
            lane: self.lane(),
            facts: &self.facts,
            pool: self.support_id().and_then(|id| self.facts.pool(&id)),
            saved: self.settings.partner(role.name).1,
            mains: &mains,
        })
    }

    /// Everything the current draft needs that has not been asked for yet.
    fn wanted(&self) -> Vec<Query> {
        if self.mode.abyss() {
            return self.wanted_abyss();
        }
        let mut wanted = Vec::new();
        for id in [self.me.clone(), self.support_id()].into_iter().flatten() {
            wanted.push(Query::Pool {
                riot_id: id,
                region: self.region.clone(),
            });
        }
        let role = self.role();
        let position = role.stats_position;
        let groups = self.settings.groups_for(role.name);
        // The champion in hand is asked about too, whether or not it is in a group.
        let listed: Vec<u32> = groups.iter().flatten().copied().collect();
        let other = self.my_shown().filter(|id| !listed.contains(id));
        for name in listed
            .into_iter()
            .chain(other)
            .filter_map(|id| self.name(id))
        {
            wanted.push(matchups_query(&name, position));
            for ally in role.allies.iter().filter_map(|at| Role::at(at)) {
                wanted.push(Query::Synergies {
                    champion: name.clone(),
                    position: position.into(),
                    partner: ally.stats_position.into(),
                });
            }
        }
        if let Some(partner) = role.partner() {
            let mut pool: Vec<u32> = self
                .support_id()
                .and_then(|id| self.facts.pool(&id))
                .unwrap_or_default()
                .iter()
                .filter_map(|r| self.catalog.by_name(&r.champion))
                .filter(|c| support::plays(&self.traits, partner, c))
                .map(|c| c.id)
                .collect();
            if pool.is_empty() {
                pool.extend_from_slice(self.settings.partner(role.name).1);
            }
            for name in pool
                .iter()
                .take(POOL_LOOKUPS)
                .filter_map(|&id| self.name(id))
            {
                wanted.push(matchups_query(&name, partner.stats_position));
                wanted.push(Query::Synergies {
                    champion: name,
                    position: partner.stats_position.into(),
                    partner: position.into(),
                });
            }
        } else {
            wanted.push(Query::LaneShares {
                position: position.into(),
            });
        }
        let enemy = self.lane().opponent().and_then(|id| self.name(id));
        let mine = self.my_player().and_then(|p| p.champion_id);
        let likely = self.ranked().first().map(|r| r.champion);
        for name in [mine, likely]
            .into_iter()
            .flatten()
            .filter_map(|id| self.name(id))
        {
            wanted.push(Query::Build {
                champion: name.clone(),
                position: position.into(),
            });
            if let Some(enemy) = enemy.clone().filter(|e| *e != name) {
                wanted.push(Query::MatchupItems {
                    champion: name.clone(),
                    opponent: enemy.clone(),
                    position: position.into(),
                });
                wanted.push(Query::MatchupBuild {
                    champion: name,
                    opponent: enemy,
                    position: position.into(),
                });
            }
        }
        if let Some(name) = self.focus().and_then(|id| self.name(id)) {
            wanted.push(Query::Items {
                champion: name.clone(),
                position: position.into(),
            });
            wanted.push(Query::Skills {
                champion: name,
                position: position.into(),
            });
        }
        // A dozen requests and two large pages, so not for a champion who may still change.
        if self.my_player().is_some_and(|p| p.locked) {
            wanted.extend(mine.and_then(|id| self.top_query(id)));
            wanted.extend(
                mine.into_iter()
                    .flat_map(|id| sites::queries(&self.catalog, id, position)),
            );
        }
        for champion in self.enemies().into_iter().filter_map(|id| self.name(id)) {
            wanted.push(Query::Damage { champion });
        }
        if self.has_ai {
            let mine = self.draft.iter().flat_map(|d| &d.mine);
            for champion in mine.filter_map(|p| self.name(p.champion_id?)) {
                wanted.push(Query::Damage { champion });
            }
        }
        if let Some(champion) = self.flex() {
            let position = ALT_POSITION.to_owned();
            wanted.push(Query::Build {
                champion: champion.clone(),
                position: position.clone(),
            });
            wanted.push(Query::Items {
                champion: champion.clone(),
                position: position.clone(),
            });
            wanted.push(Query::Skills { champion, position });
        }
        wanted
    }

    fn wanted_abyss(&self) -> Vec<Query> {
        let mine = self.my_champion();
        let bench = self.draft.iter().flat_map(|d| &d.bench).copied();
        let mut wanted: Vec<Query> = mine
            .into_iter()
            .chain(bench)
            .filter_map(|id| self.name(id))
            .map(|champion| Query::AramRecord { champion })
            .collect();
        let Some(id) = mine else {
            return wanted;
        };
        if let Some(champion) = self.name(id) {
            let position = ARAM_POSITION.to_owned();
            wanted.push(Query::Build {
                champion: champion.clone(),
                position: position.clone(),
            });
            wanted.push(Query::Items {
                champion: champion.clone(),
                position: position.clone(),
            });
            wanted.push(Query::Skills { champion, position });
        }
        if self.mode == Mode::Mayhem {
            wanted.push(Query::Augments { champion_id: id });
        }
        wanted
    }

    /// The champion the screen is about: the player's, or else the best suggestion.
    fn focus(&self) -> Option<u32> {
        self.my_champion().or_else(|| {
            let suggested = || self.pick_view().best.map(|c| c.champion.id);
            (!self.mode.abyss()).then(suggested).flatten()
        })
    }

    fn enemies(&self) -> Vec<u32> {
        self.draft
            .iter()
            .flat_map(|d| &d.theirs)
            .filter_map(|p| p.champion_id)
            .collect()
    }

    fn enemy_jungler(&self) -> Option<u32> {
        self.draft
            .as_ref()?
            .theirs
            .iter()
            .find(|p| p.position.as_deref() == Some("jungle"))?
            .champion_id
    }

    /// The bot lane's abilities to read, and the icons of the champion shown.
    fn wanted_abilities(&mut self) -> Vec<Effect> {
        let lane = self.lane();
        let ids: Vec<u32> = [
            lane.support,
            lane.adc,
            lane.solo,
            self.enemy_jungler(),
            self.focus(),
        ]
        .into_iter()
        .flatten()
        .collect();
        let mut effects = Vec::new();
        for id in ids {
            let Some(key) = self.champion(id).map(|c| c.key.clone()) else {
                continue;
            };
            if self.asked_abilities.insert(id) {
                effects.push(Effect::Abilities { champion: id, key });
            }
        }
        effects
    }

    fn advance(&mut self, now: Duration) -> Vec<Effect> {
        if self.draft.is_none() || self.quiet().is_some() {
            return Vec::new();
        }
        let mut effects = Vec::new();
        for query in self.wanted() {
            if self.requested.insert(query.clone()) {
                effects.push(Effect::Fetch(query));
            }
        }
        effects.extend(self.wanted_abilities());
        // No paid questions on the Howling Abyss, and Mayhem has no rune page.
        if self.mode.abyss() {
            if self.mode == Mode::Aram {
                effects.extend(self.advance_runes(now, false));
            }
            return effects;
        }
        // What only the screen shows does not hold up a question.
        let waiting_for_numbers = self.requested.iter().any(|q| {
            !matches!(
                q,
                Query::Items { .. }
                    | Query::Skills { .. }
                    | Query::Damage { .. }
                    | Query::MatchupItems { .. }
                    | Query::TopBuilds { .. }
                    | Query::SiteBuild { .. }
            ) && !self.facts.has(q)
        });
        effects.extend(self.ask_pick(waiting_for_numbers));
        // Claude is asked once, so with every candidate there will be.
        let waiting = |wanted: fn(&Query) -> bool| {
            waiting_for_numbers
                || self
                    .requested
                    .iter()
                    .any(|q| wanted(q) && !self.facts.has(q))
        };
        let sites_in_time = self
            .runes
            .last_lock
            .is_none_or(|since| now.saturating_sub(since) < SITES_WAIT);
        let runes_wait = if sites_in_time {
            waiting(|q| {
                let with_runes =
                    |site: &str| sites::READERS.iter().any(|r| r.runes && r.name == site);
                matches!(q, Query::SiteBuild { site, .. } if with_runes(site))
            })
        } else {
            waiting_for_numbers
        };
        let items_wait = waiting(|q| {
            matches!(
                q,
                Query::SiteBuild { .. } | Query::MatchupItems { .. } | Query::TopBuilds { .. }
            )
        });
        // Whether there is a second build, and so which one the items are for. Only
        // my own side decides that, and it is not worth missing the deadline for.
        let flex = self.flex().is_some();
        let alt_wait = self.has_ai
            && sites_in_time
            && self.requested.iter().any(|q| {
                let decides = match q {
                    Query::Damage { champion } => {
                        flex || self.my_champion().and_then(|id| self.name(id)).as_ref()
                            == Some(champion)
                    }
                    Query::Items { position, .. } => position == ALT_POSITION,
                    _ => false,
                };
                let mine = self.draft.iter().flat_map(|d| &d.mine);
                let ours = match q {
                    Query::Damage { champion } => mine
                        .filter_map(|p| self.name(p.champion_id?))
                        .any(|n| &n == champion),
                    _ => true,
                };
                decides && ours && !self.facts.has(q)
            });
        let runes_wait = runes_wait || alt_wait;
        let items_wait = items_wait || alt_wait;
        effects.extend(self.advance_runes(now, runes_wait));
        // It needs the item numbers too, which `ask_build` checks for itself.
        effects.extend(self.ask_build(items_wait));
        effects
    }

    fn ask_pick(&mut self, waiting_for_numbers: bool) -> Option<Effect> {
        let locked = self.my_player().is_some_and(|p| p.locked);
        let draft = self.draft.as_ref()?;
        let ranked = self.ranked();
        let champions_of = |list: &[Player], only_locked: bool| -> Vec<u32> {
            list.iter()
                .filter(|p| p.cell_id != draft.my_cell && (p.locked || !only_locked))
                .filter_map(|p| p.champion_id)
                .collect()
        };
        let allies = champions_of(&draft.mine, true);
        let enemies = champions_of(&draft.theirs, false);
        if !self.has_ai || locked || ranked.len() < 2 || (allies.is_empty() && enemies.is_empty()) {
            if locked {
                self.pick.drop_answer();
            }
            return None;
        }
        let lane = self.lane();
        let mut champions: Vec<u32> = ranked.iter().map(|r| r.champion).collect();
        champions.sort_unstable();
        self.pick.turn_to(Subject {
            champions,
            allies,
            enemies,
            lane: (lane.adc.or(lane.solo), lane.support),
            ..Subject::default()
        });
        if waiting_for_numbers || self.pick.waiting || self.pick.answer.is_some() {
            return None;
        }
        // One question for each subject, whether or not it was answered.
        if self.asked_pick == self.pick.version {
            return None;
        }
        self.pick.waiting = true;
        self.asked_pick = self.pick.version;
        let mut context = self.describe_draft();
        context.push_str(&format!(
            "\nMy {} choices, best first by fixed rules:\n",
            self.role().label
        ));
        for r in &ranked {
            let name = self.name(r.champion).unwrap_or_default();
            let group = ["main", "secondary", "third"][r.group.min(2)];
            context.push_str(&format!(
                "- {name} ({group} group): {}\n",
                r.reasons.join(" ")
            ));
        }
        context.push_str(
            "\nRules: main beats secondary beats third when close. A lower group may win only if \
             clearly better or if the higher choices have a really bad matchup.\nWhich should I pick?",
        );
        Some(Effect::AskPick {
            version: self.pick.version,
            request: PickRequest {
                champions: ranked
                    .iter()
                    .filter_map(|r| self.name(r.champion))
                    .collect(),
                context,
            },
        })
    }

    fn advance_runes(&mut self, now: Duration, waiting_for_numbers: bool) -> Vec<Effect> {
        let abyss = self.mode.abyss();
        let has_ai = self.has_ai && !abyss;
        let Some((champion, locked)) = self
            .my_player()
            .and_then(|p| Some((p.champion_id?, p.locked)))
        else {
            return Vec::new();
        };
        // Nobody locks in on the Howling Abyss.
        let locked = locked || abyss;
        if self.runes.champion != Some(champion) {
            // A new champion, by pick or trade: start again.
            self.runes = Runes {
                champion: Some(champion),
                ..Runes::default()
            };
            self.rune.drop_answer();
            self.build.drop_answer();
        }
        let Some(draft) = self.draft.as_ref() else {
            return Vec::new();
        };
        let everyone_in = abyss
            || draft.phase == "FINALIZATION"
            || (draft.mine.iter().all(|p| p.locked)
                && draft.theirs.len() == draft.mine.len()
                && draft.theirs.iter().all(|p| p.champion_id.is_some()));
        if everyone_in && locked {
            self.runes.last_lock.get_or_insert(now);
        }
        let enemies: Vec<u32> = draft.theirs.iter().filter_map(|p| p.champion_id).collect();
        let allies: Vec<u32> = self
            .partner_player()
            .and_then(|p| p.champion_id)
            .into_iter()
            .collect();

        let mut effects = Vec::new();
        let candidates = self.page_choices(champion);
        let mut spells: Vec<u32> = self.known_pages().iter().flat_map(|p| p.spells).collect();
        spells.sort_unstable();
        spells.dedup();
        if has_ai && locked && !self.runes.frozen {
            let lane = self.lane();
            self.rune.turn_to(Subject {
                champions: vec![champion],
                allies,
                enemies,
                lane: (lane.adc.or(lane.solo), lane.support),
                ..Subject::default()
            });
            let ready = !waiting_for_numbers && !candidates.is_empty();
            // Nothing to decide is nothing to pay for.
            if ready && candidates.len() == 1 && spells.len() <= 2 {
                self.asked_runes = self.rune.version;
            }
            if ready
                && !self.rune.waiting
                && self.rune.answer.is_none()
                && self.asked_runes != self.rune.version
            {
                self.rune.waiting = true;
                self.asked_runes = self.rune.version;
                effects.push(Effect::AskRunes {
                    version: self.rune.version,
                    request: RuneRequest {
                        context: self.describe_runes(champion, &candidates, &spells),
                        pages: candidates.into_iter().map(|c| c.1).collect(),
                        spells,
                    },
                });
            }
        }
        if let Some(since) = self.runes.last_lock {
            let answered = self.rune.answer.is_some()
                || (self.asked_runes == self.rune.version && !self.rune.waiting);
            let waited = now.saturating_sub(since);
            let settled = if abyss {
                waited >= SETTLE
            } else {
                !has_ai || answered || waited >= RUNE_DEADLINE
            };
            if settled {
                self.runes.frozen = true;
            }
        }
        if self.runes.frozen && self.settings.auto_apply && !self.runes.sent {
            effects.extend(self.apply_effect());
        }
        effects
    }

    fn apply_effect(&mut self) -> Option<Effect> {
        let champion = self.runes.champion?;
        let (page, spells, _) = self.shown_page()?;
        self.runes.sent = true;
        self.runes.sent_page = Some((page, spells));
        self.runes.outcome = None;
        Some(Effect::Apply {
            champion,
            page,
            spells,
        })
    }

    fn pages_for(&self, champion: u32) -> (Vec<BuildPage>, Vec<BuildPage>) {
        let Some(name) = self.name(champion) else {
            return (Vec::new(), Vec::new());
        };
        let wide = self
            .facts
            .pages(&Query::Build {
                champion: name.clone(),
                position: self.position().into(),
            })
            .unwrap_or_default()
            .to_vec();
        let matchup = self
            .lane()
            .opponent()
            .and_then(|id| self.name(id))
            .and_then(|opponent| {
                self.facts.pages(&Query::MatchupBuild {
                    champion: name,
                    opponent,
                    position: self.position().into(),
                })
            })
            .unwrap_or_default()
            .to_vec();
        (wide, matchup)
    }

    /// Every page listed for the player's champion.
    fn allowed_pages(&self) -> Vec<BuildPage> {
        let Some(champion) = self.runes.champion else {
            return Vec::new();
        };
        let (mut wide, matchup) = self.pages_for(champion);
        // Without the champion-wide page there is no default to fall back on.
        if !wide.is_empty() {
            wide.extend(matchup);
            wide.extend(self.alt_page(champion));
        }
        wide
    }

    /// Every page any source lists for the player's champion.
    fn known_pages(&self) -> Vec<BuildPage> {
        let mut pages = self.allowed_pages();
        if !pages.is_empty() {
            pages.extend(self.runes.champion.and_then(|c| self.site_page(c)));
        }
        pages
    }

    /// What Claude decides between: the candidates, or the one page there is.
    fn page_choices(&self, champion: u32) -> Vec<(String, BuildPage, bool)> {
        let found = self.rune_candidates(champion);
        if !found.is_empty() {
            return found;
        }
        let base = self.base_page(champion).into_iter();
        base.map(|(page, matchup)| (order::OVERALL.to_owned(), page, !matchup))
            .collect()
    }

    /// The page to fall back on: the matchup's, if enough games stand behind it,
    /// else the champion's most played. The flag says which.
    fn base_page(&self, champion: u32) -> Option<(BuildPage, bool)> {
        let (wide, matchup) = self.pages_for(champion);
        let wide = wide.into_iter().next()?;
        Some(match matchup.into_iter().next() {
            Some(page) if page.games >= stats::ENOUGH_GAMES => (page, true),
            _ => (wide, false),
        })
    }

    /// What is played most, here and in this matchup, and what wins the matchup most.
    /// The flag says the numbers are from every matchup. One page alone is no choice.
    fn rune_candidates(&self, champion: u32) -> Vec<(String, BuildPage, bool)> {
        let (wide, matchup) = self.pages_for(champion);
        let trusted: Vec<BuildPage> = matchup
            .into_iter()
            .filter(|p| p.games >= stats::ENOUGH_GAMES)
            .collect();
        let score = |p: &BuildPage| stats::cautious(p.wins, p.games);
        let best_at = [
            (wide.into_iter().next(), order::OVERALL),
            (self.site_page(champion), order::RECOMMENDED),
            (
                trusted.iter().max_by_key(|p| p.games).cloned(),
                order::PLAYED,
            ),
            (
                trusted
                    .iter()
                    .max_by(|a, b| score(a).total_cmp(&score(b)))
                    .cloned(),
                order::WINS,
            ),
        ];
        let mut found: Vec<(Vec<&str>, BuildPage, bool)> = Vec::new();
        for (page, label) in best_at {
            let Some(page) = page else { continue };
            let wide = [order::OVERALL, order::RECOMMENDED].contains(&label);
            match found.iter_mut().find(|(_, p, _)| p.page.same(&page.page)) {
                Some((labels, known, was_wide)) => {
                    labels.push(label);
                    // The matchup's own numbers say more here, then the larger sample.
                    if !wide || page.games > known.games {
                        (*known, *was_wide) = (page, wide);
                    }
                }
                None => found.push((vec![label], page, wide)),
            }
        }
        if let Some(page) = self.alt_page(champion) {
            if !found.iter().any(|(_, p, _)| p.page.same(&page.page)) {
                found.push((vec![AS_AP], page, true));
            }
        }
        if found.len() < 2 {
            return Vec::new();
        }
        found
            .into_iter()
            .map(|(labels, page, wide)| (order::labels(&labels), page, wide))
            .collect()
    }

    /// The page another site recommends for the champion, against everyone.
    fn site_page(&self, champion: u32) -> Option<BuildPage> {
        let sites = self.facts.sites(&self.name(champion)?, self.position());
        let listed = sites.iter().find_map(|(_, s)| s.page.as_ref())?;
        let page = runes::arrange(listed.trees, &listed.runes, listed.shards, &self.catalog)?;
        Some(BuildPage {
            page,
            spells: listed.spells,
            games: listed.games,
            wins: listed.wins,
        })
        .filter(|p| p.games >= stats::ENOUGH_GAMES)
    }

    /// The page on screen: the player's pick, else Claude's if it holds, else the base one.
    fn shown_page(&self) -> Option<(RunePage, [u32; 2], bool)> {
        let champion = self.runes.champion?;
        let data = self.base_page(champion)?.0;
        let flash = self.settings.flash_on_f;
        if let Some(c) = self.picked_page(champion) {
            return Some((c.page, runes::order_spells(c.spells, flash), false));
        }
        Some(match &self.rune.answer {
            Some(ai) => (ai.page, runes::order_spells(ai.spells, flash), true),
            None => (data.page, runes::order_spells(data.spells, flash), false),
        })
    }

    /// Exhaust against someone who can reach you, if the champion's statistics list it.
    fn spell_note(&self, shown: [u32; 2]) -> Option<String> {
        if self.mode.abyss() || self.role() == &JUNGLE || shown.contains(&EXHAUST) {
            return None;
        }
        let threats = self.draft_threats();
        let who = threats.diver.or(threats.magic)?;
        let listed = |p: &BuildPage| p.spells.contains(&EXHAUST);
        self.allowed_pages().iter().any(listed).then(|| {
            format!("Consider Exhaust: {who} can reach you, and it cuts the damage they deal.")
        })
    }

    fn describe_draft(&self) -> String {
        let Some(draft) = &self.draft else {
            return String::new();
        };
        let list = |players: &[Player]| {
            let names: Vec<String> = players
                .iter()
                .filter_map(|p| {
                    let name = self.name(p.champion_id?)?;
                    Some(match &p.position {
                        Some(position) => format!("{name} ({position})"),
                        None => name,
                    })
                })
                .collect();
            if names.is_empty() {
                "nobody yet".to_owned()
            } else {
                names.join(", ")
            }
        };
        let lane = self.lane();
        let named = |id: Option<u32>| id.and_then(|id| self.name(id)).unwrap_or("unknown".into());
        let role = self.role();
        let guessed = if lane.guessed { " (guessed)" } else { "" };
        let against = if role.duo() {
            format!(
                "Enemy bot lane{guessed}: {} and {}",
                named(lane.adc),
                named(lane.support)
            )
        } else {
            format!("Enemy {}{guessed}: {}", role.label, named(lane.solo))
        };
        let as_role = if role == &ADC {
            String::new()
        } else {
            format!("I play {}.\n", role.label)
        };
        format!(
            "Patch {}.\nMy team: {}.\nEnemy team: {}.\n{against}.\nBanned: {}.\n{as_role}",
            self.catalog.patch,
            list(&draft.mine),
            list(&draft.theirs),
            draft
                .banned
                .iter()
                .filter_map(|&id| self.name(id))
                .collect::<Vec<_>>()
                .join(", "),
        )
    }

    fn describe_runes(
        &self,
        champion: u32,
        pages: &[(String, BuildPage, bool)],
        spells: &[u32],
    ) -> String {
        let rune = |id: u32| {
            let found = self.catalog.runes.iter().find_map(|tree| {
                if tree.id == id {
                    return Some(tree.name.clone());
                }
                tree.slots
                    .iter()
                    .flat_map(|s| &s.runes)
                    .find(|r| r.id == id)
                    .map(|r| r.name.clone())
            });
            let shard = SHARDS
                .iter()
                .find(|s| s.id == id)
                .map(|s| s.name.to_owned());
            let spell = self.catalog.spell(id).map(|s| s.name.clone());
            format!("{id} {}", found.or(shard).or(spell).unwrap_or_default())
        };
        let ids = |list: &[u32]| {
            list.iter()
                .map(|&id| rune(id))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let mut context = self.describe_draft();
        context.push_str(&format!(
            "\nI am playing {}. The rune pages to choose from:\n",
            self.name(champion).unwrap_or_default()
        ));
        let opponent = self.lane().opponent().and_then(|id| self.name(id));
        for (i, (label, p, wide)) in pages.iter().enumerate() {
            context.push_str(&format!(
                "- Page {}, {label}: {}. {}: {}; {}: {}; shards {}; spells {}\n",
                i + 1,
                numbers(p, opponent.as_deref().filter(|_| !wide)),
                rune(p.page.primary_tree),
                ids(&p.page.primary),
                rune(p.page.secondary_tree),
                ids(&p.page.secondary),
                ids(&p.page.shards),
                ids(&p.spells),
            ));
        }
        let base = self.base_page(champion);
        let usual = base.and_then(|(b, _)| pages.iter().position(|p| p.1.page.same(&b.page)));
        if let Some(i) = usual {
            context.push_str(&format!("Page {} is the usual one for this game.\n", i + 1));
        }
        if self.alt_page(champion).is_some() {
            let dealt: Vec<String> = self
                .draft
                .iter()
                .flat_map(|d| d.mine.iter().filter(|p| p.cell_id != d.my_cell))
                .filter_map(|p| {
                    let name = self.name(p.champion_id?)?;
                    let kind = match self.facts.damage(&name)? {
                        "AD" => "physical",
                        "AP" => "magic",
                        _ => "both kinds of",
                    };
                    Some(format!("{name} deals {kind} damage"))
                })
                .collect();
            context.push_str(&format!(
                "The page marked \"{AS_AP}\" builds my champion for ability power instead; my \
                 items follow the page you choose. My teammates: {}. Choose it only if this game \
                 needs my magic damage.\n",
                dealt.join(", ")
            ));
        }
        context.push_str(&format!(
            "Choose one page by its number and two summoner spells by id from {}. Leave the usual \
             page only where this game calls for it, and trust a win rate over few games less. \
             Give one short reason.",
            ids(spells),
        ));
        context
    }
}

/// "56% won, 301 games against Caitlyn".
fn numbers(page: &BuildPage, opponent: Option<&str>) -> String {
    format!(
        "{}% won, {} games against {}",
        stats::percent(page.wins, page.games),
        picks::thousands(page.games),
        opponent.unwrap_or("everyone")
    )
}

/// Whether to take something off the bench; nothing without both numbers.
fn record(rows: Option<&[stats::Row]>, other: String) -> Record {
    let row = rows.and_then(|rows| stats::find(rows, &other));
    Record {
        win_rate: row.filter(|r| r.games > 0).map(stats::Row::win_rate),
        games: row.map_or(0, |r| r.games),
        name: other,
    }
}

fn bench_verdict(pick: &PickView) -> Option<Verdict> {
    let (mine, top) = (pick.best.as_ref()?, pick.others.first()?);
    let (have, offered) = (mine.abyss_rate?, top.abyss_rate?);
    // The source rounds to whole percents.
    Some(if offered >= have + 0.5 {
        Verdict {
            title: format!("Swap for {}", top.champion.name),
            why: Some(format!(
                "It wins {offered:.0}% of ARAM games, yours {have:.0}%."
            )),
        }
    } else {
        Verdict {
            title: format!("Keep {}", mine.champion.name),
            why: Some("Nothing on the bench wins more often.".into()),
        }
    })
}

pub(crate) fn matchups_query(champion: &str, position: &str) -> Query {
    // The opponent only picks which guide page comes back; the list of all
    // opponents is the same, so one fixed name keeps the cache small.
    let opponent = match (position, champion) {
        ("support", "Leona") => "Nautilus",
        ("support", _) => "Leona",
        (_, "Caitlyn") => "Ezreal",
        _ => "Caitlyn",
    };
    Query::Matchups {
        champion: champion.into(),
        position: position.into(),
        opponent: opponent.into(),
    }
}

impl Engine {
    fn champ(&self, id: u32) -> Champ {
        match self.champion(id) {
            Some(c) => Champ {
                id,
                name: c.name.clone(),
                image: format!("champion/{}", c.key),
            },
            None => Champ {
                id,
                name: format!("Unknown champion {id}"),
                image: String::new(),
            },
        }
    }

    pub fn view(&self) -> View {
        let mut view = View {
            status: "waiting".into(),
            patch: self.catalog.patch.clone(),
            ..View::default()
        };
        if self.phase == "InProgress" {
            view.status = "in_game".into();
            return view;
        }
        if self.draft.is_none() {
            view.message = Some("Waiting for champion select.".into());
            return view;
        }
        if let Some(why) = self.quiet() {
            view.status = "quiet".into();
            view.message = Some(why);
            return view;
        }
        view.status = "select".into();
        view.mode = self.mode.name().into();
        view.role = self.role().name.into();
        view.art = self.skin_art();
        if self.mode.abyss() {
            // Claude is not asked here, so a missing key is nothing to report.
        } else if !self.has_ai {
            view.notices
                .push("No Anthropic key: advice comes from data and rules only.".into());
        } else if let Some(why) = &self.ai_error {
            view.notices
                .push(format!("{why}. Showing the data answer."));
        }
        if let Some(why) = &self.build_error {
            view.notices
                .push(format!("{why}. Showing the usual item order."));
        }
        if self.stale {
            view.notices.push(crate::STALE.into());
        }
        if self
            .requested
            .iter()
            .any(|q| matches!(q, Query::Build { .. }) && self.facts.missing(q).is_some())
        {
            view.notices
                .push("Runes could not be loaded from OP.GG.".into());
        }
        view.lane = self.lane_view();
        if self.mode.abyss() {
            view.pick = self.abyss_pick();
            view.verdict = bench_verdict(&view.pick);
        } else {
            view.pick = self.pick_view();
            view.support = self.support_view();
        }
        if self.mode == Mode::Mayhem {
            view.spells = self.mayhem_spells();
            view.augments = self
                .facts
                .augments(self.my_champion().unwrap_or_default())
                .to_vec();
        }
        view.runes = self.runes_view();
        view.team = self.team_view();
        if !self.mode.abyss() {
            (view.verdict, view.plan) = self.plan_view();
        }
        view.watch_out = self.watch_view();
        view.build = self.build_view();
        view.damage = self.damage_split();
        view.games = view.pick.best.as_ref().map_or(0, |c| c.games);
        view.low_data = view
            .pick
            .best
            .as_ref()
            .is_some_and(|c| c.thin || c.games == 0);
        view
    }

    fn skin_art(&self) -> Option<String> {
        let skin = self.draft.as_ref()?.skin;
        let champion = self.champion(self.my_player()?.champion_id?)?;
        (skin > 0).then(|| format!("splash/{}_{skin}", champion.key))
    }

    fn lane_view(&self) -> LaneView {
        let lane = self.lane();
        LaneView {
            my_support: self
                .partner_player()
                .and_then(|p| p.champion_id.or(p.hover))
                .map(|id| self.champ(id)),
            enemy_adc: lane.adc.map(|id| self.champ(id)),
            enemy_support: lane.support.map(|id| self.champ(id)),
            opponent: lane.solo.map(|id| self.champ(id)),
            guessed: lane.guessed,
            note: self.lane_note(lane),
            enemies: self
                .draft
                .iter()
                .flat_map(|d| &d.theirs)
                .filter_map(|p| p.champion_id)
                .map(|id| self.champ(id))
                .collect(),
        }
    }

    fn lane_note(&self, lane: Lane) -> Option<String> {
        let styles: Vec<Style> = [lane.support, lane.adc, lane.solo]
            .into_iter()
            .flatten()
            .filter_map(|id| Some(self.traits.get(&self.champion(id)?.name)?.style))
            .collect();
        let has = |style| styles.contains(&style);
        let note = if has(Style::Poke) && has(Style::AllIn) {
            "Expect poke first, then an all-in once you are low: keep your health up and your escape ready."
        } else if has(Style::AllIn) {
            "Expect them to look for an all-in: stay back until their engage is used, then hit back."
        } else if has(Style::Poke) {
            "Expect poke from range: take short trades when their spells are down and do not stand behind minions."
        } else if has(Style::Sustain) {
            "Expect a long lane with healing: trade in bursts and push for objectives rather than small trades."
        } else if has(Style::Scaling) {
            "Expect them to farm and scale: you can press early before their items arrive."
        } else {
            return None;
        };
        Some(note.to_owned())
    }

    fn card(&self, id: u32, group: &str, reasons: Vec<String>, thin: bool, games: u32) -> Card {
        let lane = self.lane();
        let role = self.role();
        // A card without a group for someone else's champion is the partner's suggestion.
        let partner = role.partner().filter(|partner| {
            group.is_empty()
                && self.my_champion() != Some(id)
                && self
                    .champion(id)
                    .is_some_and(|c| support::plays(&self.traits, partner, c))
        });
        let (position, opponent) = match partner {
            Some(p) if p.name == "adc" => (p.stats_position, lane.adc),
            Some(p) => (p.stats_position, lane.support),
            None => (role.stats_position, lane.opponent()),
        };
        let name = self.name(id).unwrap_or_default();
        let vs = opponent.and_then(|o| self.name(o)).map(|other| {
            let rows = self.facts.matchups(&name, position);
            record(rows, other)
        });
        // Beside a suggestion for the partner stands the player's own champion.
        let (beside, beside_position) = match partner {
            Some(_) => (self.my_shown(), role.stats_position),
            None => {
                let mine = role.allies.iter().filter_map(|at| Role::at(at));
                let shown = mine.into_iter().find_map(|ally| {
                    let players = &self.draft.as_ref()?.mine;
                    let there = players
                        .iter()
                        .find(|p| p.position.as_deref() == Some(ally.position))?;
                    Some((there.champion_id.or(there.hover)?, ally.stats_position))
                });
                (shown.map(|s| s.0), shown.map_or("", |s| s.1))
            }
        };
        let with = beside.and_then(|o| self.name(o)).map(|other| {
            let rows = self.facts.synergies(&name, beside_position);
            record(rows, other)
        });
        Card {
            champion: self.champ(id),
            group: group.into(),
            reasons,
            thin,
            games,
            vs,
            with,
            abyss_rate: None,
        }
    }

    /// The matchup number the plan may lean on: only with enough games.
    fn win_rate(&self, champion: u32, position: &str, opponent: &str) -> Option<f32> {
        let rows = self.facts.matchups(&self.name(champion)?, position)?;
        let row = stats::find(rows, opponent)?;
        (row.games >= stats::ENOUGH_GAMES).then(|| row.win_rate())
    }

    fn team_view(&self) -> TeamView {
        let Some(draft) = &self.draft else {
            return TeamView::default();
        };
        let lane = self.lane();
        let seat = |p: &Player, mine: bool| {
            let id = p.champion_id.or(p.hover);
            Seat {
                champion: id.map(|id| self.champ(id)),
                role: match p.position.as_deref() {
                    Some("top") => "Top",
                    Some("jungle") => "Jungle",
                    Some("middle") => "Mid",
                    Some("bottom") => "Bot",
                    Some("utility") => "Support",
                    _ => "",
                }
                .into(),
                you: mine && p.cell_id == draft.my_cell,
                support: mine
                    && p.position.is_some()
                    && p.position.as_deref() == self.role().partner_position,
                lane: !mine && id.is_some() && [lane.adc, lane.support, lane.solo].contains(&id),
            }
        };
        TeamView {
            mine: draft.mine.iter().map(|p| seat(p, true)).collect(),
            theirs: draft.theirs.iter().map(|p| seat(p, false)).collect(),
        }
    }

    /// The fixed rules' view of this lane; nothing until an enemy in it shows.
    fn plan_view(&self) -> (Option<Verdict>, Vec<PlanLine>) {
        let lane = self.lane();
        let role = self.role();
        let Some(me) = self
            .focus()
            .filter(|_| lane.adc.or(lane.support).or(lane.solo).is_some())
        else {
            return (None, Vec::new());
        };
        let name = |id: Option<u32>| id.and_then(|id| self.name(id));
        let (Some(adc), support) = (
            self.name(me),
            name(
                self.partner_player()
                    .and_then(|p| p.champion_id.or(p.hover)),
            ),
        ) else {
            return (None, Vec::new());
        };
        // In a lane of one, the opponent stands where the enemy ADC would.
        let (enemy_adc, enemy_support) = if role.duo() {
            (name(lane.adc), name(lane.support))
        } else {
            (name(lane.solo), None)
        };
        let jungler = name(self.enemy_jungler());
        let matchup = plan::Lane {
            adc: &adc,
            support: support.as_deref(),
            enemy_adc: enemy_adc.as_deref(),
            enemy_support: enemy_support.as_deref(),
            enemy_jungler: jungler.as_deref(),
            win_rate: lane
                .opponent()
                .and_then(|o| self.name(o))
                .and_then(|o| self.win_rate(me, role.stats_position, &o)),
        };
        let (title, why) = plan::verdict(&matchup, &self.traits);
        let lines = plan::lines_for(role, &matchup, &self.traits)
            .into_iter()
            .map(|(title, text)| PlanLine {
                title: title.into(),
                text,
            })
            .collect();
        (
            Some(Verdict {
                title: title.into(),
                why,
            }),
            lines,
        )
    }

    fn watch_view(&self) -> Vec<WatchView> {
        let lane = self.lane();
        // In the jungle the opponent is the enemy jungler: once is enough.
        let jungler = self.enemy_jungler().filter(|&id| Some(id) != lane.solo);
        let enemies: Vec<(u32, String, &[Ability])> = [lane.support, lane.adc, lane.solo, jungler]
            .into_iter()
            .flatten()
            .filter_map(|id| Some((id, self.name(id)?, self.abilities.get(&id)?.as_slice())))
            .collect();
        let named: Vec<(&str, &[Ability])> = enemies
            .iter()
            .map(|(_, name, found)| (name.as_str(), *found))
            .collect();
        abilities::watch_out(&named)
            .into_iter()
            .filter_map(|w| {
                let (id, ..) = enemies.iter().find(|e| e.1 == w.champion)?;
                Some(WatchView {
                    champion: self.champ(*id),
                    key: w.key,
                    ability: w.ability,
                    text: w.text,
                    image: w.image,
                })
            })
            .collect()
    }

    fn top_query(&self, champion: u32) -> Option<Query> {
        Some(Query::TopBuilds {
            champion: self.name(champion)?,
            position: self.position().into(),
        })
    }

    /// Finished items and keystones in at least a tenth of the best players' games.
    fn top_view(&self, champion: u32) -> Option<TopView> {
        // Those games are the lane's build.
        if self.is_alt(champion) {
            return None;
        }
        let top = self.facts.top(&self.top_query(champion)?)?;
        if top.games < TOP_GAMES {
            return None;
        }
        let share = |id: u32, name: String, image: String, count: u32| Share {
            icon: Icon {
                id,
                name,
                image,
                changed: false,
            },
            share: stats::percent(count, top.games),
        };
        let common = |&&(_, count): &&(u32, u32)| count * 10 >= top.games;
        Some(TopView {
            games: top.games,
            win_rate: stats::percent(top.wins, top.games),
            items: top
                .items
                .iter()
                .filter(common)
                .filter_map(|&(id, count)| {
                    let item = self.items.get(id).filter(|i| i.total >= order::FINISHED)?;
                    Some(share(id, item.name.clone(), format!("item/{id}"), count))
                })
                .take(SHOWN_ITEMS)
                .collect(),
            keystones: top
                .keystones
                .iter()
                .filter(common)
                .filter_map(|&(id, count)| {
                    let runes = self.catalog.runes.iter().flat_map(|t| &t.slots);
                    let rune = runes.flat_map(|s| &s.runes).find(|r| r.id == id)?;
                    Some(share(id, rune.name.clone(), format!("rune/{id}"), count))
                })
                .collect(),
        })
    }

    fn build_view(&self) -> Option<BuildView> {
        let id = self.focus()?;
        let champion = self.champion(id)?;
        let query = |name: &str| (name.to_owned(), self.build_position(id).to_owned());
        let (name, position) = query(&champion.name);
        let items = self.facts.items(&Query::Items {
            champion: name.clone(),
            position: position.clone(),
        });
        let item = |id: u32| {
            let known = self.items.get(id)?;
            Some(Item {
                id,
                name: known.name.clone(),
                image: format!("item/{id}"),
                cost: known.total,
            })
        };
        let chosen = self.build.answer.as_ref().map(|a| a.items.as_slice());
        let threats = match chosen {
            // Claude has seen the enemy team already.
            Some(_) => order::Threats::default(),
            // The counter items are Summoner's Rift's.
            None if self.mode.abyss() => order::Threats::default(),
            None => self.draft_threats(),
        };
        let steps = items.map_or_else(Vec::new, |data| {
            order::draft_order(&self.items, data, &threats, chosen.unwrap_or_default())
        });
        let slots = items.map_or_else(Vec::new, |data| self.slots(id, data, &steps));
        let starter: Vec<Item> = items.map_or_else(Vec::new, |data| {
            data.starter.iter().filter_map(|&id| item(id)).collect()
        });
        let order: Vec<Item> = steps
            .iter()
            .take(SHOWN_ITEMS)
            .filter_map(|s| item(s.id))
            .collect();
        let mut notes: Vec<String> = steps
            .iter()
            .filter_map(|s| Some(format!("{}: {}", item(s.id)?.name, s.reason.as_ref()?)))
            .collect();
        if self.is_alt(id) {
            notes.insert(0, "Built for ability power, from mid lane games.".into());
        }
        let games = items.map_or(0, |data| data.games);
        let source = if chosen.is_some() { "ai" } else { "data" };
        // Aphelios levels stats, not abilities, so no ability icon stands for them.
        let upgrade = champion.key == "Aphelios";
        let spells = self.abilities.get(&id).filter(|_| !upgrade);
        let max_order: Vec<Skill> = self
            .facts
            .skills(&Query::Skills {
                champion: name,
                position,
            })
            .unwrap_or_default()
            .iter()
            .map(|key| {
                let spell = spells
                    .into_iter()
                    .flatten()
                    .find(|a| key.starts_with(a.key));
                Skill {
                    key: key.clone(),
                    name: spell.map_or_else(String::new, |a| a.name.clone()),
                    image: spell.map_or_else(String::new, |a| a.image.clone()),
                }
            })
            .collect();
        (!order.is_empty() || !max_order.is_empty()).then(|| BuildView {
            champion: self.champ(id),
            starter,
            order,
            slots,
            top: self.top_view(id),
            games,
            notes,
            source: source.into(),
            max_order,
            upgrade,
        })
    }

    /// Only when every enemy shown has an answer, so that the count is whole.
    fn damage_split(&self) -> Option<DamageSplit> {
        let enemies = self.enemies();
        let mut split = DamageSplit::default();
        for &id in &enemies {
            match self.facts.damage(&self.name(id)?)? {
                "AD" => split.physical += 1,
                "AP" => split.magic += 1,
                _ => split.mixed += 1,
            }
        }
        (!enemies.is_empty()).then_some(split)
    }

    fn pick_view(&self) -> PickView {
        let ranked = self.ranked();
        let card = |r: &Ranked| {
            self.card(
                r.champion,
                ["main", "secondary", "third"][r.group.min(2)],
                r.reasons.clone(),
                r.thin,
                r.games,
            )
        };
        if let Some(p) = self.my_player().filter(|p| p.locked) {
            let id = p.champion_id.unwrap_or_default();
            let found = ranked.iter().find(|r| r.champion == id);
            return PickView {
                best: Some(found.map_or_else(|| self.card(id, "", Vec::new(), false, 0), card)),
                source: "locked".into(),
                ..PickView::default()
            };
        }
        let mut cards: Vec<Card> = ranked.iter().map(card).collect();
        let mut source = "data";
        if let Some(advice) = &self.pick.answer {
            if let Some(i) = cards
                .iter()
                .position(|c| c.champion.name == advice.champion)
            {
                let mut chosen = cards.remove(i);
                chosen.reasons.insert(0, advice.reason.clone());
                cards.insert(0, chosen);
                source = "ai";
            }
        }
        let message = cards.is_empty().then(|| {
            let label = self.role().label;
            let groups = self.settings.groups_for(self.role().name);
            if groups.iter().all(Vec::is_empty) {
                format!("Choose your {label} groups in Settings.")
            } else {
                "Every champion in your groups is banned or taken.".to_owned()
            }
        });
        let best = (!cards.is_empty()).then(|| cards.remove(0));
        PickView {
            best,
            others: cards,
            source: source.into(),
            message,
            thinking: self.pick.waiting,
        }
    }

    /// The player's champion, and what the bench offers, best first.
    fn abyss_pick(&self) -> PickView {
        let card = |id: u32| {
            let record = self.name(id).and_then(|n| {
                let row = self.facts.aram_record(&n)?;
                Some((row.win_rate(), row.games))
            });
            let games = record.map_or(0, |r| r.1);
            Card {
                champion: self.champ(id),
                group: String::new(),
                reasons: record
                    .map(|r| format!("{:.0}% of ARAM games won", r.0))
                    .into_iter()
                    .collect(),
                thin: games < stats::ENOUGH_GAMES,
                games,
                vs: None,
                with: None,
                abyss_rate: record.map(|r| r.0),
            }
        };
        let mut others: Vec<Card> = self
            .draft
            .iter()
            .flat_map(|d| &d.bench)
            .map(|&id| card(id))
            .collect();
        others.sort_by(|a, b| {
            let rate = |c: &Card| c.abyss_rate.unwrap_or(0.0);
            rate(b).total_cmp(&rate(a))
        });
        let best = self.my_champion().map(card);
        PickView {
            message: best
                .is_none()
                .then(|| "Peel shows your champion once you have one.".to_owned()),
            best,
            others,
            source: ARAM_POSITION.into(),
            thinking: false,
        }
    }

    /// The statistics' two spells, for Mayhem, which has no rune page to show them on.
    fn mayhem_spells(&self) -> Vec<Icon> {
        let Some((page, _)) = self.my_champion().and_then(|c| self.base_page(c)) else {
            return Vec::new();
        };
        runes::order_spells(page.spells, self.settings.flash_on_f)
            .into_iter()
            .filter(|&id| id != EXHAUST)
            .map(|id| Icon {
                id,
                name: self
                    .catalog
                    .spell(id)
                    .map_or_else(|| format!("Spell {id}"), |s| s.name.clone()),
                image: format!("spell/{id}"),
                changed: false,
            })
            .collect()
    }

    fn support_view(&self) -> SupportView {
        let role = self.role();
        let Some(partner) = role.partner() else {
            let need = self
                .draft
                .as_ref()
                .and_then(|d| support::team_need(d, &self.catalog, &self.traits));
            return SupportView {
                message: need,
                ..SupportView::default()
            };
        };
        let label = partner.label;
        let advice = self.support_advice();
        let note = if advice.suggestions.is_empty() {
            None
        } else if !advice.from_profile {
            Some("From the champions saved in Settings.".to_owned())
        } else if self.partner.is_some() {
            Some(format!("From your {label}'s profile."))
        } else {
            Some(format!(
                "From your saved {label}'s profile (their name is hidden here)."
            ))
        };
        SupportView {
            suggestions: advice
                .suggestions
                .iter()
                .map(|s| self.card(s.champion, "", s.reasons.clone(), s.thin, s.games))
                .collect(),
            message: advice.message,
            note,
        }
    }

    fn runes_view(&self) -> Option<RunesView> {
        let champion = self.runes.champion?;
        let (page, spells, from_ai) = self.shown_page()?;
        // Changes are marked against the most played page overall.
        let data = self.pages_for(champion).0.first().cloned()?;
        let (base, matchup) = self.base_page(champion)?;
        let picked = self.picked_page(champion);
        let against = self.lane().adc.and_then(|id| self.name(id));
        let opponent = self.lane().opponent().and_then(|id| self.name(id));
        let changed = runes::changes(&data.page, data.spells, &page, spells);
        let is_changed = |slot: &str| changed.iter().any(|c| c == slot);
        let tree = |id: u32| self.catalog.runes.iter().find(|t| t.id == id);
        let rune = |id: u32, changed: bool| Icon {
            id,
            name: self
                .catalog
                .runes
                .iter()
                .flat_map(|t| &t.slots)
                .flat_map(|s| &s.runes)
                .find(|r| r.id == id)
                .map_or_else(|| format!("Rune {id}"), |r| r.name.clone()),
            image: format!("rune/{id}"),
            changed,
        };
        let tree_icon = |id: u32| Icon {
            id,
            name: tree(id).map_or_else(|| format!("Tree {id}"), |t| t.name.clone()),
            image: format!("rune/{id}"),
            changed: false,
        };
        let applied = matches!(self.runes.outcome, Some(Ok(())))
            && self.runes.sent_page == Some((page, spells));
        let rows = |tree_id: u32, skip: usize, picked: &[u32], marked: &[u32]| -> Vec<Vec<Icon>> {
            tree(tree_id)
                .into_iter()
                .flat_map(|t| t.slots.iter().skip(skip))
                .map(|slot| {
                    slot.runes
                        .iter()
                        .map(|r| rune(r.id, picked.contains(&r.id) && marked.contains(&r.id)))
                        .collect()
                })
                .collect()
        };
        let changed_primary: Vec<u32> = ["keystone", "primary1", "primary2", "primary3"]
            .iter()
            .zip(page.primary)
            .filter(|(slot, _)| is_changed(slot))
            .map(|(_, id)| id)
            .collect();
        let changed_secondary: Vec<u32> = page
            .secondary
            .iter()
            .copied()
            .filter(|id| is_changed("secondary") && !data.page.secondary.contains(id))
            .collect();
        Some(RunesView {
            champion: self.champ(champion),
            primary_tree: tree_icon(page.primary_tree),
            primary: ["keystone", "primary1", "primary2", "primary3"]
                .iter()
                .zip(page.primary)
                .map(|(slot, id)| rune(id, is_changed(slot)))
                .collect(),
            secondary_tree: tree_icon(page.secondary_tree),
            secondary: page
                .secondary
                .iter()
                .map(|&id| {
                    rune(
                        id,
                        is_changed("secondary") && !data.page.secondary.contains(&id),
                    )
                })
                .collect(),
            shards: page
                .shards
                .iter()
                .enumerate()
                .map(|(i, &id)| Icon {
                    id,
                    name: SHARDS
                        .iter()
                        .find(|s| s.id == id)
                        .map_or_else(|| format!("Shard {id}"), |s| s.name.to_owned()),
                    image: format!("shard/{id}"),
                    changed: is_changed(&format!("shard{}", i + 1)),
                })
                .collect(),
            spells: spells
                .iter()
                .map(|&id| Icon {
                    id,
                    name: self
                        .catalog
                        .spell(id)
                        .map_or_else(|| format!("Spell {id}"), |s| s.name.clone()),
                    image: format!("spell/{id}"),
                    changed: is_changed("spells") && !data.spells.contains(&id),
                })
                .collect(),
            primary_rows: rows(page.primary_tree, 0, &page.primary, &changed_primary),
            secondary_rows: rows(page.secondary_tree, 1, &page.secondary, &changed_secondary),
            source: match (from_ai, matchup) {
                _ if picked.is_some() => "chosen",
                (true, _) => "ai",
                (false, true) => "matchup",
                (false, false) => "data",
            }
            .into(),
            reason: self
                .rune
                .answer
                .as_ref()
                .map(|a| a.reason.clone())
                .filter(|_| picked.is_none())
                .or_else(|| {
                    let against = against.filter(|_| matchup && picked.is_none())?;
                    Some(format!("The page most played against {against}."))
                }),
            spell_note: self.spell_note(spells),
            candidates: self
                .rune_candidates(champion)
                .into_iter()
                .map(|(label, c, wide)| RuneCandidate {
                    label,
                    keystone: rune(c.page.primary[0], false),
                    secondary_tree: tree_icon(c.page.secondary_tree),
                    other: c
                        .page
                        .primary
                        .iter()
                        .chain(&c.page.secondary)
                        .filter(|id| !page.primary.contains(id) && !page.secondary.contains(id))
                        .map(|&id| rune(id, false).name)
                        .collect(),
                    numbers: numbers(&c, opponent.as_deref().filter(|_| !wide)),
                    here: c.page.same(&page),
                })
                .collect(),
            games: match &picked {
                Some(c) => c.games,
                None if self.is_alt(champion) => self.alt_page(champion)?.games,
                None if from_ai => data.games,
                None => base.games,
            },
            frozen: self.runes.frozen,
            applied,
            applying: self.runes.sent && self.runes.outcome.is_none(),
            error: match &self.runes.outcome {
                Some(Err(why)) => Some(why.clone()),
                _ => None,
            },
        })
    }
}
