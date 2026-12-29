//! What happened in a game, kept for afterwards. No player names are stored.

use std::{io, path::Path};

use serde::{Deserialize, Serialize};

use crate::live::feed::Game;

/// Reviews kept on disk.
pub const KEPT: usize = 50;
/// A remake ends before this.
const SHORTEST: f64 = 300.0;
/// Two sightings of one game agree on when it started to within this.
const SAME_GAME: u64 = 180;

/// What Peel suggested and whether it was taken up, as far as it is known.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Followed {
    /// The champion played was Peel's first suggestion.
    pub pick: Option<bool>,
    /// Peel's rune page was applied.
    pub runes: Option<bool>,
    /// Items bought out of the first few on the list.
    pub items: Option<(u32, u32)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Review {
    pub role: String,
    pub champion_id: u32,
    pub champion: String,
    /// Unix time the game started.
    pub started: u64,
    pub minutes: u32,
    /// `None` if the end of the game was not seen.
    pub won: Option<bool>,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub creeps: u32,
    pub followed: Vec<String>,
    pub improve: String,
    /// What cost this game, in words.
    #[serde(default)]
    pub costs: Vec<String>,
    /// The same as codes, to find what repeats. `None` in older reviews.
    #[serde(default)]
    pub habits: Option<Vec<String>>,
}

/// One thing to work on, from what repeats across games.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Goal {
    pub habit: String,
    pub text: String,
    pub why: String,
}

/// Games the goal looks back over, and how many it needs.
const LOOKED_AT: usize = 10;
const ENOUGH: usize = 3;

impl Review {
    /// `now` is the Unix time of this look at the game.
    pub fn of(
        game: &Game,
        role: &str,
        champion_id: u32,
        followed: Followed,
        now: u64,
    ) -> Option<Review> {
        if game.time < SHORTEST {
            return None;
        }
        let me = game.mine();
        let won = game
            .events
            .iter()
            .find(|e| e.name == "GameEnd")
            .and_then(|e| match e.result.as_str() {
                "Win" => Some(true),
                "Lose" => Some(false),
                _ => None,
            });
        let team_kills: u32 = game.allies().map(|p| p.kills).sum();
        let mut lines = Vec::new();
        if let Some(taken) = followed.pick {
            lines.push(
                if taken {
                    "Pick: Peel's suggestion."
                } else {
                    "Pick: your own choice, not Peel's first suggestion."
                }
                .to_owned(),
            );
        }
        if let Some(applied) = followed.runes {
            lines.push(
                if applied {
                    "Runes: Peel's page was applied."
                } else {
                    "Runes: Peel did not apply a page."
                }
                .to_owned(),
            );
        }
        if let Some((bought, listed)) = followed.items {
            lines.push(format!(
                "Items: {bought} of the first {listed} on the list bought."
            ));
        }
        let (habits, costs) = cost(game);
        Some(Review {
            role: role.to_owned(),
            champion_id,
            champion: me.champion.clone(),
            started: now.saturating_sub(game.time as u64),
            minutes: (game.time / 60.0) as u32,
            won,
            kills: me.kills,
            deaths: me.deaths,
            assists: me.assists,
            creeps: me.creeps,
            followed: lines,
            improve: improve(game, team_kills, followed.items),
            costs,
            habits: Some(habits),
        })
    }
}

fn many_deaths(game: &Game) -> bool {
    let deaths = game.mine().deaths;
    deaths >= 5 && f64::from(deaths) * 600.0 / game.time >= 2.5
}

fn little_farm(game: &Game) -> Option<f64> {
    let me = game.mine();
    let minutes = game.time / 60.0;
    // A support does not farm, and a jungler's camps count for less than waves.
    let enough = match me.position.as_deref() {
        Some("utility") => 0.0,
        Some("jungle") => 5.0,
        _ => 6.0,
    };
    (minutes >= 10.0 && f64::from(me.creeps) / minutes < enough).then_some(enough)
}

/// What cost this game, from the events alone.
fn cost(game: &Game) -> (Vec<String>, Vec<String>) {
    let me = game.mine();
    let mine = |name: &str| game.by_name(name).is_some_and(|p| p.names == me.names);
    let jungler = |name: &str| {
        game.by_name(name).is_some_and(|p| {
            p.team != me.team && (p.smite || p.position.as_deref() == Some("jungle"))
        })
    };
    let deaths: Vec<_> = game
        .events
        .iter()
        .filter(|e| e.name == "ChampionKill" && mine(&e.victim))
        .collect();
    let ganked = deaths
        .iter()
        .filter(|d| {
            d.time < 840.0
                && std::iter::once(&d.killer)
                    .chain(&d.assisters)
                    .any(|n| jungler(n))
        })
        .count();
    let theirs = |at: f64| {
        game.events.iter().any(|e| {
            matches!(
                e.name.as_str(),
                "DragonKill" | "HordeKill" | "HeraldKill" | "BaronKill"
            ) && (0.0..=60.0).contains(&(e.time - at))
                && game.by_name(&e.killer).is_some_and(|p| p.team != me.team)
        })
    };
    let before = deaths.iter().filter(|d| theirs(d.time)).count();
    let plural = |n: usize| if n == 1 { "death" } else { "deaths" };
    let (mut habits, mut costs) = (Vec::new(), Vec::new());
    if ganked >= 2 {
        habits.push("ganked".to_owned());
        costs.push(format!("{ganked} deaths to their jungler before 14:00."));
    }
    if before >= 1 {
        habits.push("objective".to_owned());
        costs.push(format!(
            "{before} {} in the minute before they took an objective.",
            plural(before)
        ));
    }
    if many_deaths(game) {
        habits.push("deaths".to_owned());
    }
    if little_farm(game).is_some() {
        habits.push("farm".to_owned());
    }
    (habits, costs)
}

/// The one thing, most important first.
fn improve(game: &Game, team_kills: u32, items: Option<(u32, u32)>) -> String {
    let me = game.mine();
    let minutes = game.time / 60.0;
    if many_deaths(game) {
        return format!(
            "Die less: {} deaths in {} minutes. Stay further back until their engage is used.",
            me.deaths, minutes as u32
        );
    }
    if let Some(enough) = little_farm(game) {
        let farm = f64::from(me.creeps) / minutes;
        return format!(
            "Farm more: {farm:.1} minions a minute. Aim for {:.0}.",
            enough + 1.0
        );
    }
    let share = f64::from(me.kills + me.assists) / f64::from(team_kills.max(1));
    if team_kills >= 10 && share < 0.4 {
        return format!(
            "Join more fights: you took part in {:.0}% of your team's kills.",
            share * 100.0
        );
    }
    if items.is_some_and(|(bought, listed)| bought * 2 < listed) {
        return "Finish the core items before buying anything else.".into();
    }
    "Nothing stands out. Keep doing this.".into()
}

/// The saved reviews, newest first.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Book {
    pub reviews: Vec<Review>,
}

impl Book {
    /// What repeats most in the recent games of one role: in at least half of them.
    pub fn goal(&self, role: &str) -> Option<Goal> {
        let recent: Vec<&Vec<String>> = self
            .reviews
            .iter()
            .filter(|r| r.role == role)
            .filter_map(|r| r.habits.as_ref())
            .take(LOOKED_AT)
            .collect();
        let of = recent.len();
        if of < ENOUGH {
            return None;
        }
        // Ties go to the first: the order is how much a mistake costs.
        let (habit, text, what, n) = [
            (
                "objective",
                "Stay alive when an objective is coming.",
                "You died just before they took an objective",
            ),
            (
                "ganked",
                "Ward against their jungler before you push.",
                "Their jungler caught you early",
            ),
            (
                "deaths",
                "Stay further back until their engage is used.",
                "You died too often",
            ),
            (
                "farm",
                "Keep farming after lane: catch the side waves.",
                "Your farm fell behind",
            ),
        ]
        .into_iter()
        .map(|(habit, text, what)| {
            let n = recent
                .iter()
                .filter(|h| h.iter().any(|x| x == habit))
                .count();
            (habit, text, what, n)
        })
        .rev()
        .max_by_key(|g| g.3)?;
        (n >= 2 && n * 2 >= of).then(|| Goal {
            habit: habit.to_owned(),
            text: text.to_owned(),
            why: format!("{what} in {n} of your last {of} games."),
        })
    }

    /// A game seen twice (a reconnect, a restart) replaces itself.
    pub fn add(&mut self, review: Review) {
        self.reviews.retain(|r| {
            r.champion_id != review.champion_id || r.started.abs_diff(review.started) >= SAME_GAME
        });
        self.reviews.insert(0, review);
        self.reviews.truncate(KEPT);
    }

    /// A damaged file is set aside and reported.
    pub fn load(path: &Path) -> (Book, Option<String>) {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return (Book::default(), None),
            Err(e) => {
                let notice = format!("Saved reviews could not be read ({e}).");
                return (Book::default(), Some(notice));
            }
        };
        match serde_json::from_str(&text) {
            Ok(book) => (book, None),
            Err(_) => {
                let _ = std::fs::rename(path, path.with_extension("json.broken"));
                let notice = "Saved reviews were damaged. The old file is reviews.json.broken.";
                (Book::default(), Some(notice.to_owned()))
            }
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        crate::write_atomic(path, serde_json::to_string_pretty(self)?.as_bytes())
    }
}
