//! Where the game is, and the plan once the lane is over.

use super::{
    alerts::{clock, objectives, Fed, LATE_GAME, MID_GAME},
    feed::{Game, Player},
    items::ItemBook,
};
use crate::role::{Role, ADC, JUNGLE, SUPPORT};

/// From here on it is the late game, by the clock.
const LATE_PHASE: f64 = LATE_GAME + 300.0;
/// Item value or kills one team has over the other before it counts as ahead.
const GOLD_LEAD: i64 = 3000;
const KILL_LEAD: i64 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Early,
    Mid,
    Late,
}

impl Phase {
    pub fn name(self) -> &'static str {
        match self {
            Phase::Early => "early",
            Phase::Mid => "mid",
            Phase::Late => "late",
        }
    }
}

/// Read from the game each time, so a restart of Peel changes nothing.
pub fn of(game: &Game, role: &Role) -> Phase {
    if game.time >= LATE_PHASE {
        Phase::Late
    } else if game.time >= MID_GAME || lane_turret_fell(game, role) {
        Phase::Mid
    } else {
        Phase::Early
    }
}

// shortcut: a turret that minions take alone is not seen, as the feed's turret names are
// unverified; the clock catches up at 14:00.
fn lane_turret_fell(game: &Game, role: &Role) -> bool {
    let laner = |name: &String| {
        game.by_name(name)
            .and_then(|p| p.position.as_deref())
            .is_some_and(|at| {
                role != &JUNGLE && (at == role.position || Some(at) == role.partner_position)
            })
    };
    game.events
        .iter()
        .filter(|e| e.name == "TurretKilled")
        .any(|e| laner(&e.killer) || e.assisters.iter().any(laner))
}

/// The plan for mid and late game: who is ahead, who to watch, your job and what is next.
pub fn lines(
    game: &Game,
    phase: Phase,
    role: &Role,
    book: &ItemBook,
    fed: &[Fed],
    champion: impl Fn(&Player) -> String,
) -> Vec<String> {
    let lead = |mine: i64, theirs: i64, by: i64| {
        i64::from(mine - theirs >= by) - i64::from(theirs - mine >= by)
    };
    let worth =
        |p: &Player| i64::from(book.value(&p.items.iter().map(|i| i.id).collect::<Vec<_>>()));
    let (gold, their_gold): (i64, i64) = (
        game.allies().map(worth).sum(),
        game.enemies().map(worth).sum(),
    );
    let kills: i64 = game.allies().map(|p| i64::from(p.kills)).sum();
    let their_kills: i64 = game.enemies().map(|p| i64::from(p.kills)).sum();
    let standing = lead(gold, their_gold, GOLD_LEAD) + lead(kills, their_kills, KILL_LEAD);
    let score = format!("({kills} kills to {their_kills})");
    let mut lines = vec![match standing.signum() {
        1 => format!("You are ahead {score}: take towers and objectives together."),
        -1 => {
            format!("You are behind {score}: clear waves under your towers and wait for a mistake.")
        }
        _ => format!("The game is even {score}: fight only where you have vision."),
    }];

    let who = |f: &Fed| {
        game.by_name(&f.name)
            .map_or_else(|| f.champion.clone(), &champion)
    };
    let mine = &game.mine().names;
    let enemy = fed.iter().find(|f| f.enemy);
    let ally = fed.iter().find(|f| !f.enemy);
    if let Some(f) = enemy {
        lines.push(format!(
            "{} is fed ({}/{}): do not meet them alone.",
            who(f),
            f.kills,
            f.deaths
        ));
    }
    if let Some(f) = ally {
        lines.push(if game.by_name(&f.name).is_some_and(|p| &p.names == mine) {
            "You are the strong one: stay alive and take the side waves safely.".into()
        } else {
            format!("Play around {}: they are ahead.", who(f))
        });
    }

    let late = phase == Phase::Late;
    lines.push(
        if role == &ADC {
            if late {
                "Stay behind your front line and hit whatever is closest."
            } else {
                "Take mid lane with your support and farm it."
            }
        } else if role == &SUPPORT {
            if late {
                "Stay beside your carry and peel whoever jumps on them."
            } else {
                "Move with your carry and ward the next objective early."
            }
        } else if role == &JUNGLE {
            "Keep Smite for the objective and do not start it without your team."
        } else if late {
            "Group with your team: one death now can lose the game."
        } else {
            "Push your side wave, then move to your team before fights."
        }
        .to_owned(),
    );

    // One that has been up for a while still matters here; late on, only the big two.
    let next = objectives(game)
        .into_iter()
        .filter(|o| !late || matches!(o.name, "Baron" | "Elder"))
        .min_by(|a, b| a.at.total_cmp(&b.at));
    if let Some(o) = next {
        lines.push(if game.time < o.at {
            format!(
                "{} at {}: push the nearest wave, then get there first.",
                o.name,
                clock(o.at)
            )
        } else {
            format!(
                "{} is up: get vision, then take it together or trade a tower for it.",
                o.name
            )
        });
    }
    lines
}
