//! What matters right now: objectives, recall, fed players, the jungler and
//! levels. Lines name fixed times, not countdowns, so they change only when the
//! game does.

use std::collections::HashMap;

use serde::Serialize;

use crate::{
    live::{
        feed::{Event, Game, Player},
        items::ItemBook,
        order::Next,
    },
    role::ADC,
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
/// A component worth going home for.
const WORTH_A_TRIP: u32 = 800;
/// A routine reminder shows for this long, this often.
const TIP_SHOWN: f64 = 20.0;
const TIP_EVERY: f64 = 120.0;
const MID_GAME: f64 = 840.0;
const LATE_GAME: f64 = 1200.0;

const LANE_TIPS: [&str; 4] = [
    "Before you push, ask where their jungler is",
    "Crash a cannon wave, then recall or ward",
    "Ahead and safe? Hold the wave near your tower",
    "Trade once their key ability is down",
];
const MID_TIPS: [&str; 3] = [
    "Move mid: a short lane is safer for you",
    "Side wave near your team? Push it, then leave",
    "Don't farm the jungle while your team fights",
];
const LATE_TIPS: [&str; 4] = [
    "Stay with your support or front line",
    "Push mid first, then walk to the pit together",
    "Hit the closest safe target, keep your escape",
    "Don't face-check: let your front line go first",
];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Alert {
    /// "objective", "recall", "threat", "jungle", "level" or "macro".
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
    time: f64,
    seen: bool,
    last_dead: Option<f64>,
    last_buy: Option<f64>,
    spent: u32,
    low_health: bool,
    low_mana: bool,
    /// When each enemy bot laner reached level 6, by name.
    six: HashMap<String, f64>,
    /// When each player became fed.
    fed: HashMap<String, f64>,
}

fn line(text: String) -> String {
    if text.chars().count() <= LINE {
        return text;
    }
    text.chars().take(LINE - 1).chain(['…']).collect()
}

fn clock(seconds: f64) -> String {
    let s = seconds as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

fn name_of(p: &Player) -> String {
    p.names.first().cloned().unwrap_or_default()
}

struct Objective {
    name: &'static str,
    at: f64,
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

/// The soonest objective that has not been taken.
fn next_objective(game: &Game) -> Option<Objective> {
    // Other modes on the same map, Swiftplay for one, run on other times.
    if !matches!(game.mode.as_str(), "" | "CLASSIC" | "PRACTICETOOL") {
        return None;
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
    all.into_iter()
        .filter(|o| game.time < o.at + LATE)
        .min_by(|a, b| a.at.total_cmp(&b.at))
}

impl Watcher {
    /// Takes in one look at the game. Call before asking for alerts.
    pub fn observe(&mut self, game: &Game, book: &ItemBook) {
        // A clock that went back is another game.
        if game.time + 5.0 < self.time {
            *self = Watcher::default();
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
        for enemy in game.enemies().filter(|p| is_bot_lane(p) && p.level >= 6) {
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
        if self.low_health {
            return Some("low health".into());
        }
        if self.low_mana {
            return Some("low mana".into());
        }
        let next = next?;
        let item = book.get(next.id)?;
        if next.affordable && next.cost_left >= WORTH_A_TRIP {
            return Some(format!("gold for {}", item.name));
        }
        let held: Vec<u32> = game.mine().items.iter().map(|i| i.id).collect();
        item.from
            .iter()
            .filter(|&&part| !held.contains(&part))
            .filter_map(|&part| book.get(part))
            .find(|part| {
                part.total >= WORTH_A_TRIP && game.me.gold >= book.cost_left(part.id, &held) as f32
            })
            .map(|part| format!("gold for {}", part.name))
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
        let blocks = want.is_some() && until.is_some_and(|s| s < recall_time + WALK + 5.0);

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
                    (false, true) => "push your wave, then move",
                    (false, false) => "keep farming, push first",
                };
                say("objective", format!("{when}: {what}"));
            }
        }
        if let (Some(why), false) = (want, blocks) {
            let enemies_down = game.enemies().any(|p| {
                p.position.as_deref() != Some(ADC.partner_position)
                    && is_bot_lane(p)
                    && p.dead
                    && f64::from(p.respawn) >= recall_time + 5.0
            });
            let start = if enemies_down {
                "Good time to recall"
            } else {
                "Recall when the wave allows"
            };
            say("recall", format!("{start}: {why}"));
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
            if let Some(text) = jungle(game) {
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

    /// What to do with the map: after what just happened, else one of the habits in turn.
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
        if game.time < MID_GAME
            && down
                .iter()
                .any(|p| p.position.as_deref() == Some(ADC.position))
        {
            return Some("Their ADC is down: push, take plates, recall".into());
        }
        if game.time < TIP_EVERY || (game.time + TIP_EVERY / 2.0) % TIP_EVERY >= TIP_SHOWN {
            return None;
        }
        let tips: &[&str] = match game.time {
            t if t < MID_GAME => &LANE_TIPS,
            t if t < LATE_GAME => &MID_TIPS,
            _ => &LATE_TIPS,
        };
        let turn = (game.time / TIP_EVERY) as usize;
        Some(tips[turn % tips.len()].to_owned())
    }
}

fn is_bot_lane(p: &Player) -> bool {
    // Practice games leave positions empty.
    p.position
        .as_deref()
        .is_some_and(|at| at == ADC.position || at == ADC.partner_position)
}

fn jungle(game: &Game) -> Option<String> {
    let jungler = game
        .enemies()
        .find(|p| p.position.as_deref() == Some("jungle") || p.smite)?;
    if jungler.dead && jungler.respawn >= 10.0 {
        return Some("Their jungler is dead: safe to push".into());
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
            "DragonKill" => "Their jungler was just at dragon: watch the river".into(),
            _ => "Their jungler is top side: safer to push".into(),
        });
    }
    (165.0..210.0)
        .contains(&game.time)
        .then(|| "First ganks from about 3:00: ward the river".into())
}
