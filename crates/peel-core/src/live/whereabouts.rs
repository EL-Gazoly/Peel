//! Where their jungler, mid and support probably are. The feed has no
//! positions, so this reads only public events, and says "unknown" otherwise.

use serde::Serialize;

use crate::live::feed::{Event, Game, Player};

/// A clue older than this says nothing.
const FRESH: f64 = 60.0;
/// After laning, who fought no longer says where.
const LANING: f64 = 840.0;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Where {
    /// "Jungle", "Mid" or "Support".
    pub role: &'static str,
    pub champion: String,
    pub text: String,
    /// "top", "mid" or "bot", when there is a claim.
    pub side: Option<&'static str>,
    /// When the clue happened, on the game clock.
    #[serde(skip)]
    pub seen: f64,
    /// The clue names the place, as an objective does.
    #[serde(skip)]
    pub sure: bool,
}

fn lane(position: Option<&str>) -> Option<&'static str> {
    match position? {
        "top" => Some("top"),
        "middle" => Some("mid"),
        "bottom" | "utility" => Some("bot"),
        _ => None,
    }
}

/// Where one event puts `who`: the side, and whether that is certain.
fn place(game: &Game, who: &Player, e: &Event) -> Option<(&'static str, bool)> {
    let involved: Vec<&Player> = [&e.killer, &e.victim]
        .into_iter()
        .chain(&e.assisters)
        .filter_map(|n| game.by_name(n))
        .collect();
    if !involved.iter().any(|p| p.names == who.names) {
        return None;
    }
    match e.name.as_str() {
        "DragonKill" => Some(("bot", true)),
        "HordeKill" | "HeraldKill" | "BaronKill" => Some(("top", true)),
        "ChampionKill" if e.time < LANING => {
            let mut lanes: Vec<_> = involved
                .iter()
                .filter(|p| p.names != who.names)
                .filter_map(|p| lane(p.position.as_deref()))
                .collect();
            lanes.dedup();
            let first = *lanes.first()?;
            lanes.iter().all(|l| *l == first).then_some((first, false))
        }
        _ => None,
    }
}

/// Their jungler, mid and support, as far as the game reports them.
pub fn estimate(game: &Game) -> Vec<Where> {
    [
        ("Jungle", "jungle"),
        ("Mid", "middle"),
        ("Support", "utility"),
    ]
    .into_iter()
    .filter_map(|(role, position)| {
        let who = game
            .enemies()
            .find(|p| p.position.as_deref() == Some(position) || (role == "Jungle" && p.smite))?;
        let mut at = Where {
            role,
            champion: who.champion.clone(),
            text: "unknown".into(),
            side: None,
            seen: 0.0,
            sure: false,
        };
        if who.dead {
            let back = (game.time + f64::from(who.respawn)).round() as u32;
            at.text = format!("dead, back {}", clock(back));
            return Some(at);
        }
        let clue = game
            .events
            .iter()
            .rev()
            .filter(|e| game.time - e.time < FRESH)
            // They went back to base when they died: nothing before it counts.
            .take_while(|e| e.name != "ChampionKill" || !who.names.contains(&e.victim))
            .find_map(|e| place(game, who, e).map(|p| (e.time, p)));
        // A laner seen in their own lane is no news.
        if let Some((time, (side, sure))) = clue {
            if role == "Jungle" || Some(side) != lane(Some(position)) {
                let place = match (side, sure) {
                    ("mid", _) => "mid".to_owned(),
                    (side, _) => format!("{side} side"),
                };
                let hedge = if sure { "" } else { "probably " };
                at.text = format!("{hedge}{place}, seen {}", clock(time as u32));
                at.side = Some(side);
                at.seen = time;
                at.sure = sure;
            }
        }
        Some(at)
    })
    .collect()
}

fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
