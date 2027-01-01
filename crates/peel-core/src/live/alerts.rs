//! What matters right now: objectives, recall, fed players, the jungler and
//! levels. Lines name fixed times, not countdowns, so they change only when the
//! game does.

use super::phase::{self, Phase};
use std::collections::HashMap;

use serde::Serialize;

use crate::{
    live::{
        feed::{Event, Game, Player},
        items::ItemBook,
        order::{Next, FINISHED, WORTH_A_TRIP},
        whereabouts,
    },
    role::{Role, ADC, JUNGLE, SUPPORT, TOP},
    settings::Switches,
    traits::Traits,
};

/// The longest line the narrowest strip shows in full.
pub const LINE: usize = 56;

// Spawn times in seconds, for Summoner's Rift's normal rules. Checked on 2026-12-28
// against third-party guides (results/stage-4.md), not against Riot: the League
// wiki and Riot's own pages could not be opened.
const DRAGON: f64 = 300.0;
const DRAGON_RETURNS: f64 = 300.0;
const ELDER_RETURNS: f64 = 360.0;
const GRUBS: (f64, f64) = (480.0, 885.0);
const HERALD: (f64, f64) = (900.0, 1185.0);
const BARON: f64 = 1200.0;
const BARON_RETURNS: f64 = 360.0;
const BARON_BUFF: f64 = 180.0;
const SOUL: usize = 4;

const RECALL: f64 = 8.0;
const RECALL_WITH_BARON: f64 = 4.0;
/// Fountain to the bot lane, roughly.
const WALK: f64 = 30.0;
/// An objective is announced this long before, and this long after it appears.
const EARLY: f64 = 60.0;
const LATE: f64 = 30.0;
/// How long news stays on the strip.
const NEWS: f64 = 30.0;
pub(super) const MID_GAME: f64 = 840.0;
pub(super) const LATE_GAME: f64 = 1200.0;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Alert {
    /// "death", "back", "spike", "objective", "recall", "threat", "jungle", "level", "phase" or "macro".
    pub kind: &'static str,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Fed {
    pub champion: String,
    pub enemy: bool,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub note: String,
    /// Names the player, to tell two bots on one champion apart.
    #[serde(skip)]
    pub name: String,
}

/// Remembers what one look at the feed cannot show.
#[derive(Debug, Default)]
pub struct Watcher {
    /// The player's position.
    pub role: &'static Role,
    /// The habit the coach asks for, from earlier games.
    pub goal: Option<String>,
    time: f64,
    seen: bool,
    last_dead: Option<f64>,
    last_buy: Option<f64>,
    spent: u32,
    low_health: bool,
    low_mana: bool,
    /// When each enemy bot laner reached level 6, by name.
    six: HashMap<String, f64>,
    /// Finished items, mine less my opponent's, and when that last changed.
    lead: i64,
    lead_since: Option<f64>,
    /// When each player became fed.
    fed: HashMap<String, f64>,
    phase: Option<Phase>,
    /// When the phase was last seen to change.
    turned: Option<f64>,
}

fn line(text: String) -> String {
    if text.chars().count() <= LINE {
        return text;
    }
    text.chars().take(LINE - 1).chain(['…']).collect()
}

pub(super) fn clock(seconds: f64) -> String {
    let s = seconds as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

fn name_of(p: &Player) -> String {
    p.names.first().cloned().unwrap_or_default()
}

pub(super) struct Objective {
    pub name: &'static str,
    pub at: f64,
}

/// The next dragon or elder, going by who has taken what.
fn dragon(game: &Game) -> Objective {
    let kills: Vec<&Event> = game
        .events
        .iter()
        .filter(|e| e.name == "DragonKill")
        .collect();
    let taken_by = |team: &str| {
        kills
            .iter()
            .filter(|e| e.dragon != "Elder")
            .filter(|e| game.by_name(&e.killer).is_some_and(|p| p.team == team))
            .count()
    };
    let soul = taken_by("ORDER") >= SOUL || taken_by("CHAOS") >= SOUL;
    let Some(last) = kills.last() else {
        return Objective {
            name: "Dragon",
            at: DRAGON,
        };
    };
    let (name, wait) = if soul {
        ("Elder", ELDER_RETURNS)
    } else {
        ("Dragon", DRAGON_RETURNS)
    };
    Objective {
        name,
        at: last.time + wait,
    }
}

/// The next of each objective still to be had, whether or not it has appeared.
pub(super) fn objectives(game: &Game) -> Vec<Objective> {
    // Other modes on the same map, Swiftplay for one, run on other times.
    if !matches!(game.mode.as_str(), "" | "CLASSIC" | "PRACTICETOOL") {
        return Vec::new();
    }
    let last = |name: &str| {
        game.events
            .iter()
            .rev()
            .find(|e| e.name == name)
            .map(|e| e.time)
    };
    let mut all = vec![dragon(game)];
    for (name, event, (at, gone)) in [
        ("Grubs", "HordeKill", GRUBS),
        ("Herald", "HeraldKill", HERALD),
    ] {
        if last(event).is_none() && game.time < gone {
            all.push(Objective { name, at });
        }
    }
    all.push(Objective {
        name: "Baron",
        at: last("BaronKill").map_or(BARON, |t| t + BARON_RETURNS),
    });
    all
}

/// The soonest one that is still news: long since appeared is not.
fn next_objective(game: &Game) -> Option<Objective> {
    objectives(game)
        .into_iter()
        .filter(|o| game.time < o.at + LATE)
        .min_by(|a, b| a.at.total_cmp(&b.at))
}

impl Watcher {
    /// Takes in one look at the game. Call before asking for alerts.
    pub fn observe(&mut self, game: &Game, book: &ItemBook) {
        // A clock that went back is another game.
        if game.time + 5.0 < self.time {
            *self = Watcher {
                role: self.role,
                goal: self.goal.take(),
                ..Watcher::default()
            };
        }
        self.time = game.time;
        let me = game.mine();
        if me.dead {
            self.last_dead = Some(game.time);
        }
        let items: Vec<u32> = me.items.iter().map(|i| i.id).collect();
        let spent = book.value(&items);
        if self.seen && spent > self.spent {
            self.last_buy = Some(game.time);
        }
        self.spent = spent;
        let role = self.role;
        for enemy in game.enemies().filter(|p| in_lane(p, role) && p.level >= 6) {
            // Levels already reached when Peel first looks are old news.
            let since = if self.seen { game.time } else { -NEWS };
            self.six.entry(name_of(enemy)).or_insert(since);
        }
        let share = |now: f32, max: f32| if max > 0.0 { now / max } else { 1.0 };
        let health = share(game.me.health, game.me.max_health);
        let mana = share(game.me.mana, game.me.max_mana);
        // Two thresholds each, so a value hovering at one does not flicker.
        self.low_health = health < if self.low_health { 0.45 } else { 0.35 };
        self.low_mana = mana < if self.low_mana { 0.30 } else { 0.20 };
        let finished = |p: &Player| {
            p.items
                .iter()
                .map(|i| i.id)
                .filter(|&id| book.get(id).is_some_and(|known| known.total >= FINISHED))
                .count() as i64
        };
        if let Some(them) = opponent(game, role) {
            let lead = finished(me) - finished(them);
            // What was there at the first look is old news.
            if self.seen && lead != self.lead {
                self.lead_since = Some(game.time);
            }
            self.lead = lead;
        }
        let phase = phase::of(game, role);
        if self.phase.is_some_and(|was| was != phase) {
            self.turned = Some(game.time);
        }
        self.phase = Some(phase);
        self.seen = true;
    }

    /// Players clearly ahead, enemies first.
    pub fn fed(&self, game: &Game, book: &ItemBook, traits: &Traits) -> Vec<Fed> {
        let worth = |p: &Player| book.value(&p.items.iter().map(|i| i.id).collect::<Vec<_>>());
        let mut all: Vec<u32> = game.players.iter().map(worth).collect();
        all.sort_unstable();
        let median = all.get(all.len() / 2).copied().unwrap_or(0);
        let ahead = |p: &&Player| {
            (p.kills >= 3 && p.kills >= p.deaths + 2) || (p.kills >= 2 && worth(p) >= median + 1500)
        };
        game.enemies()
            .filter(ahead)
            .chain(game.allies().filter(ahead))
            .map(|p| {
                let enemy = p.team != game.mine().team;
                let dives = traits.get(&p.key).is_some_and(|t| t.dive >= 2);
                let note = match (enemy, dives, p.names == game.mine().names) {
                    (true, true, _) => "Stay behind your team: they can reach you.",
                    (true, false, _) => "Do not trade with them alone.",
                    (false, _, true) => "You are ahead: press it, but do not die.",
                    (false, _, false) => "Play around them.",
                };
                Fed {
                    champion: p.champion.clone(),
                    enemy,
                    kills: p.kills,
                    deaths: p.deaths,
                    assists: p.assists,
                    note: note.into(),
                    name: name_of(p),
                }
            })
            .collect()
    }

    fn has_baron(&self, game: &Game) -> bool {
        let team = &game.mine().team;
        game.events
            .iter()
            .filter(|e| e.name == "BaronKill")
            .filter(|e| game.by_name(&e.killer).is_some_and(|p| &p.team == team))
            .any(|e| {
                game.time - e.time < BARON_BUFF && self.last_dead.is_none_or(|died| died < e.time)
            })
    }

    fn in_base(&self, game: &Game) -> bool {
        let within = |at: Option<f64>, s: f64| at.is_some_and(|t| game.time - t < s);
        // The feed has no positions: a fresh respawn or purchase means the fountain.
        within(self.last_dead, 15.0) || within(self.last_buy, 15.0)
    }

    /// Why going home would help now, if it would.
    fn want_to_recall(&self, game: &Game, next: Option<&Next>, book: &ItemBook) -> Option<String> {
        if game.mine().dead || self.in_base(game) || game.time < 120.0 {
            return None;
        }
        let low = match (self.low_health, self.low_mana) {
            (true, _) => Some("low health"),
            (_, true) => Some("low mana"),
            _ => None,
        };
        if let Some(low) = low {
            // Going anyway: say what the gold becomes on the first trip.
            let buy = next
                .filter(|n| !n.first_buy.is_empty())
                .map(|n| listing(&n.first_buy, book));
            return Some(match buy {
                Some(buy) => format!("{low}, buy {buy}"),
                None => low.into(),
            });
        }
        let next = next?;
        let item = book.get(next.id)?;
        if next.affordable && next.cost_left >= WORTH_A_TRIP {
            return Some(format!("gold for {}", item.name));
        }
        if !next.first_buy.is_empty() {
            return (book.value(&next.first_buy) >= WORTH_A_TRIP)
                .then(|| format!("gold for {}", listing(&next.first_buy, book)));
        }
        match worth_a_part(game, next, book)? {
            Part::Buy(part) => Some(format!("gold for {part}")),
            Part::Wait(..) => None,
        }
    }

    /// The best part is nearly paid for, so a trip home now would buy a worse one.
    fn stay_for(&self, game: &Game, next: Option<&Next>, book: &ItemBook) -> Option<String> {
        if game.mine().dead || self.in_base(game) || game.time < 120.0 {
            return None;
        }
        let next = next.filter(|n| !n.affordable && n.first_buy.is_empty())?;
        let Part::Wait(best, cost, now) = worth_a_part(game, next, book)? else {
            return None;
        };
        let gold = crate::picks::thousands(cost);
        let text = format!("Stay for {gold} gold: {best} before {now}");
        // The shorter line on a narrow strip.
        Some(if text.chars().count() > LINE {
            format!("Stay for {gold} gold: {best}")
        } else {
            text
        })
    }

    /// One plan to read while waiting: when you are back, what to buy, where to go.
    fn death_plan(&self, game: &Game, next: Option<&Next>, book: &ItemBook) -> String {
        let back = game.time + f64::from(game.mine().respawn);
        let buy = next.and_then(|next| {
            let item = book.get(next.id)?;
            if next.affordable {
                Some(item.name.clone())
            } else if !next.first_buy.is_empty() {
                Some(listing(&next.first_buy, book))
            } else {
                // Dead already: buy what there is gold for.
                worth_a_part(game, next, book).map(|part| match part {
                    Part::Buy(part) | Part::Wait(_, _, part) => part,
                })
            }
        });
        let go = match next_objective(game).filter(|o| o.at - back <= EARLY) {
            Some(o) => o.name,
            None if game.time < MID_GAME && self.role != &JUNGLE => "your lane",
            None if self.role == &JUNGLE => "your camps",
            None => "your team",
        };
        let start = format!("Back {}", clock(back.round()));
        match buy {
            Some(item) => {
                let full = format!("{start}: buy {item}, then {go}");
                // The buy matters more than the walk on a narrow strip.
                if full.chars().count() > LINE {
                    format!("{start}: buy {item}")
                } else {
                    full
                }
            }
            None => format!("{start}: then {go}"),
        }
    }

    /// Most urgent first.
    pub fn alerts(
        &mut self,
        game: &Game,
        switches: &Switches,
        next: Option<&Next>,
        book: &ItemBook,
        traits: &Traits,
    ) -> Vec<Alert> {
        let mut alerts = Vec::new();
        let mut say = |kind, text: String| {
            alerts.push(Alert {
                kind,
                text: line(text),
            });
        };
        if switches.recall {
            let bought = self.last_buy.is_some_and(|t| game.time - t < 15.0);
            if game.mine().dead {
                say("death", self.death_plan(game, next, book));
            } else if bought && game.time >= 120.0 {
                let go = match self.role.name {
                    "jungle" => "clear toward the next objective",
                    _ if game.time < MID_GAME => "ward, then catch your wave",
                    _ => "rejoin your team",
                };
                say("back", format!("Shopped: {go}"));
            }
        }
        if switches.items && !game.mine().dead {
            let fresh = self.lead_since.is_some_and(|t| game.time - t < NEWS);
            if let Some(them) = opponent(game, self.role).filter(|p| fresh && !p.dead) {
                if self.lead > 0 {
                    say(
                        "spike",
                        format!("Item up on {} (last seen): look to trade", them.champion),
                    );
                } else if self.lead < 0 {
                    say(
                        "spike",
                        format!(
                            "{}, last seen, has an item on you: play safe",
                            them.champion
                        ),
                    );
                }
            }
        }
        let recall_time = if self.has_baron(game) {
            RECALL_WITH_BARON
        } else {
            RECALL
        };
        let want = switches
            .recall
            .then(|| self.want_to_recall(game, next, book))
            .flatten();
        let objective = next_objective(game);
        let until = objective.as_ref().map(|o| o.at - game.time);
        // Too close to go home and be back for it.
        let walk = match self.role.name {
            "mid" => 20.0,
            "jungle" => 25.0,
            _ => WALK,
        };
        let blocks = want.is_some() && until.is_some_and(|s| s < recall_time + walk + 5.0);

        if let Some(o) = &objective {
            let soon = (-LATE..=EARLY).contains(&(o.at - game.time));
            if blocks || (switches.timers && soon) {
                let when = if game.time < o.at {
                    format!("{} at {}", o.name, clock(o.at))
                } else {
                    format!("{} is up", o.name)
                };
                let bot_side = matches!(o.name, "Dragon" | "Elder");
                let what = match (blocks, bot_side) {
                    (true, _) => "stay, recall after",
                    _ if self.role == &JUNGLE => "set up early, keep Smite",
                    _ if self.role == &SUPPORT => "ward it, then group",
                    (false, true) if self.role == &TOP => "push, then teleport down",
                    (false, true) => "push your wave, then move",
                    (false, false) => "keep farming, push first",
                };
                say("objective", format!("{when}: {what}"));
            }
        }
        if let (Some(why), false) = (want, blocks) {
            let role = self.role;
            let enemies_down = game.enemies().any(|p| {
                // In the bot lane it is their carry that matters.
                (!role.duo() || p.position.as_deref() != Some(SUPPORT.position))
                    && in_lane(p, role)
                    && p.dead
                    && f64::from(p.respawn) >= recall_time + 5.0
            });
            let start = if enemies_down {
                "Good time to recall"
            } else {
                "Recall when the wave allows"
            };
            let full = format!("{start}: {why}");
            // What to buy matters more than the wave on a narrow strip.
            let short = format!("Recall: {why}");
            say(
                "recall",
                if full.chars().count() <= LINE {
                    full
                } else if short.chars().count() <= LINE {
                    short
                } else {
                    // "Low health: buy ..."
                    let why = why.replace(", buy", ": buy");
                    why[..1].to_uppercase() + &why[1..]
                },
            );
        } else if let Some(stay) = switches
            .recall
            .then(|| self.stay_for(game, next, book))
            .flatten()
        {
            say("recall", stay);
        }
        if let Some(text) = self.goal_reminder(game).filter(|_| switches.review) {
            say("goal", text);
        }
        if switches.fed {
            let mut news = None;
            for player in self.fed(game, book, traits) {
                let since = *self.fed.entry(player.name.clone()).or_insert(game.time);
                if player.enemy && game.time - since < NEWS {
                    news.get_or_insert(player);
                }
            }
            if let Some(player) = news {
                let text = format!(
                    "{} is fed ({}/{}): keep your distance",
                    player.champion, player.kills, player.deaths
                );
                say("threat", text);
            }
        }
        if switches.jungle {
            if let Some(text) = jungle(game, self.role) {
                say("jungle", text);
            }
        }
        if switches.plan {
            let six = game.enemies().find(|p| {
                self.six
                    .get(&name_of(p))
                    .is_some_and(|&t| game.time - t < NEWS)
            });
            if let Some(p) = six {
                say(
                    "level",
                    format!("{} has level 6: respect the ultimate", p.champion),
                );
            }
        }
        if switches.plan && self.turned.is_some_and(|t| game.time - t < NEWS) {
            let turned = match self.phase {
                Some(Phase::Late) => "Late game: Peel has a new plan",
                _ => "Laning is over: Peel has a new plan",
            };
            say("phase", turned.into());
        }
        // Last: it gives way on the strip to anything more pressing.
        if switches.plan {
            if let Some(text) = self.macro_reminder(game) {
                alerts.push(Alert {
                    kind: "macro",
                    text: line(text),
                });
            }
        }
        alerts
    }

    /// The coach's goal, at the moment it can still be met.
    fn goal_reminder(&self, game: &Game) -> Option<String> {
        let me = game.mine();
        let text = match self.goal.as_deref()? {
            "objective" => {
                let o = next_objective(game)?;
                let soon = !me.dead && (0.0..=EARLY).contains(&(o.at - game.time));
                return soon
                    .then(|| format!("Your goal: stay alive for {} at {}", o.name, clock(o.at)));
            }
            "ganked" if (150.0..210.0).contains(&game.time) => {
                "Your goal: ward for their jungler now".into()
            }
            "farm" if (MID_GAME..MID_GAME + NEWS).contains(&game.time) => {
                "Your goal: keep farming, take the side waves".into()
            }
            "deaths" if me.dead && me.deaths >= 3 => {
                format!("Your goal: die less. That is {} deaths", me.deaths)
            }
            _ => return None,
        };
        Some(text)
    }

    /// What to do with the map, after what just happened.
    fn macro_reminder(&self, game: &Game) -> Option<String> {
        if self.has_baron(game) {
            return Some("Baron buff: push as five, don't chase kills".into());
        }
        let down: Vec<&Player> = game
            .enemies()
            .filter(|p| p.dead && p.respawn >= 10.0)
            .collect();
        let count = down.len();
        if count >= 3 {
            let take = if game.time < LATE_GAME {
                "dragon or a tower"
            } else {
                "Baron or a tower"
            };
            return Some(format!("{count} of them are down: take {take}"));
        }
        let role = self.role;
        let opposite = if role.duo() { &ADC } else { role };
        if role != &JUNGLE
            && game.time < MID_GAME
            && down
                .iter()
                .any(|p| p.position.as_deref() == Some(opposite.position))
        {
            return Some(format!(
                "Their {} is down: push, take plates, recall",
                opposite.label
            ));
        }
        None
    }
}

/// Gold this close to the best part is worth staying for: about a wave and a half.
const NEARLY: u32 = 300;

enum Part {
    Buy(String),
    /// Its name, its price now, and what the gold in hand would buy instead.
    Wait(String, u32, String),
}

/// The best part of the next item worth a trip home, or the next best the gold buys.
fn worth_a_part(game: &Game, next: &Next, book: &ItemBook) -> Option<Part> {
    let held: Vec<u32> = game.mine().items.iter().map(|i| i.id).collect();
    let worth: Vec<(&str, u32)> = next
        .parts
        .iter()
        .filter_map(|&id| book.get(id))
        .filter(|part| part.total >= WORTH_A_TRIP)
        .map(|part| (part.name.as_str(), book.cost_left(part.id, &held)))
        .collect();
    let gold = game.me.gold;
    let (now, _) = worth.iter().find(|(_, cost)| gold >= *cost as f32)?;
    let (best, cost) = worth.first()?;
    Some(if best != now && gold + NEARLY as f32 >= *cost as f32 {
        Part::Wait((*best).to_owned(), *cost, (*now).to_owned())
    } else {
        Part::Buy((*now).to_owned())
    })
}

/// "2 Long Swords + Refillable Potion".
fn listing(ids: &[u32], book: &ItemBook) -> String {
    let mut named: Vec<(&str, usize)> = Vec::new();
    for item in ids.iter().filter_map(|&id| book.get(id)) {
        match named.iter_mut().find(|n| n.0 == item.name) {
            Some(n) => n.1 += 1,
            None => named.push((&item.name, 1)),
        }
    }
    let each: Vec<String> = named
        .iter()
        .map(|&(name, count)| match count {
            1 => name.to_owned(),
            _ => format!("{count} {name}s"),
        })
        .collect();
    each.join(" + ")
}

/// The enemy in the player's own position.
fn opponent<'a>(game: &'a Game, role: &Role) -> Option<&'a Player> {
    game.enemies()
        .find(|p| p.position.as_deref() == Some(role.position))
}

fn in_lane(p: &Player, role: &Role) -> bool {
    // Practice games leave positions empty.
    p.position.as_deref().is_some_and(|at| {
        if role.duo() {
            at == ADC.position || at == SUPPORT.position
        } else {
            at == role.position
        }
    })
}

/// A lane whose champion is two levels up on the enemy opposite, for a gank.
fn gank(game: &Game) -> Option<String> {
    let lanes = [("top", "top"), ("middle", "mid"), ("bottom", "bot")];
    let at = |mine: bool, position: &str| {
        game.players
            .iter()
            .filter(|p| (p.team == game.mine().team) == mine)
            .find(|p| p.position.as_deref() == Some(position))
    };
    lanes.iter().find_map(|(position, lane)| {
        let (ally, enemy) = (at(true, position)?, at(false, position)?);
        (!ally.dead && !enemy.dead && ally.level >= enemy.level + 2).then(|| {
            format!(
                "Gank {lane}: {} is {} levels up",
                ally.champion,
                ally.level - enemy.level
            )
        })
    })
}

fn jungle(game: &Game, role: &Role) -> Option<String> {
    // The player's own jungle: what theirs leaves open, and where to go.
    let mine = role == &JUNGLE;
    let jungler = game
        .enemies()
        .find(|p| p.position.as_deref() == Some("jungle") || p.smite)?;
    if jungler.dead && jungler.respawn >= 10.0 {
        return Some(
            if mine {
                "Their jungler is dead: take an objective or invade"
            } else {
                "Their jungler is dead: safe to push"
            }
            .into(),
        );
    }
    let just_took = game.events.iter().rev().find(|e| {
        matches!(
            e.name.as_str(),
            "DragonKill" | "HordeKill" | "HeraldKill" | "BaronKill"
        ) && game.time - e.time < 20.0
            && jungler.names.contains(&e.killer)
    });
    if let Some(e) = just_took {
        return Some(match e.name.as_str() {
            "DragonKill" if mine => "Their jungler was at dragon: go top side".into(),
            _ if mine => "Their jungler is top side: play bot".into(),
            "DragonKill" => "Their jungler was just at dragon: watch the river".into(),
            _ => "Their jungler is top side: safer to push".into(),
        });
    }
    let at = whereabouts::estimate(game)
        .into_iter()
        .find(|w| w.role == "Jungle")
        .filter(|w| !w.sure && game.time - w.seen < 30.0);
    if let Some(side) = at.and_then(|w| w.side) {
        let read = if mine {
            match side {
                "top" => "look bot",
                "bot" => "look top",
                _ => "look top or bot",
            }
        } else if role.position
            == match side {
                "mid" => "middle",
                "bot" if role.duo() => role.position,
                "bot" => "bottom",
                other => other,
            }
        {
            "play safe"
        } else {
            "safer to push"
        };
        return Some(format!("Their jungler is probably {side}: {read}"));
    }
    if (165.0..210.0).contains(&game.time) {
        return Some(
            if mine {
                "First clear done? Look for a gank"
            } else {
                "First ganks from about 3:00: ward the river"
            }
            .into(),
        );
    }
    gank(game).filter(|_| mine && (210.0..MID_GAME).contains(&game.time))
}
