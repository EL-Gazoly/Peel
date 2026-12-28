//! The group helper: suggests moving an ADC up or down on the player's own record.
//! It changes nothing until the player says so.

use crate::{
    catalog::Catalog,
    picks::{PERSONAL_GAMES, PERSONAL_GAP},
    settings::{Groups, Settings},
    stats::{find, Row},
};

/// `up` does clearly better than `down`, which sits one group higher.
#[derive(Debug, Clone, PartialEq)]
pub struct Suggestion {
    pub up: u32,
    /// 0 main, 1 secondary, 2 third.
    pub up_group: usize,
    pub up_rate: f32,
    pub up_games: u32,
    pub down: u32,
    pub down_rate: f32,
    pub down_games: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Choice {
    /// Move the better one up.
    Up,
    /// Move the weaker one down.
    Down,
    /// Leave both, and do not ask about this pair again.
    Keep,
}

/// The widest gap between neighbouring groups that the rule allows.
pub fn suggest(
    groups: &Groups,
    catalog: &Catalog,
    pool: &[Row],
    declined: &[(u32, u32)],
) -> Option<Suggestion> {
    let record = |id: u32| {
        let champion = catalog.champion(id)?;
        find(pool, &champion.name).filter(|r| r.games >= PERSONAL_GAMES)
    };
    let mut best: Option<Suggestion> = None;
    for up_group in 1..groups.len() {
        for &up in &groups[up_group] {
            for &down in &groups[up_group - 1] {
                let (Some(a), Some(b)) = (record(up), record(down)) else {
                    continue;
                };
                let gap = a.win_rate() - b.win_rate();
                let wider = best.as_ref().is_none_or(|s| gap > s.up_rate - s.down_rate);
                if gap >= PERSONAL_GAP && wider && !declined.contains(&(up, down)) {
                    best = Some(Suggestion {
                        up,
                        up_group,
                        up_rate: a.win_rate(),
                        up_games: a.games,
                        down,
                        down_rate: b.win_rate(),
                        down_games: b.games,
                    });
                }
            }
        }
    }
    best
}

pub fn apply(settings: &mut Settings, suggestion: &Suggestion, choice: Choice) {
    let (who, to) = match choice {
        Choice::Up => (suggestion.up, suggestion.up_group - 1),
        Choice::Down => (suggestion.down, suggestion.up_group),
        Choice::Keep => {
            settings.declined.push((suggestion.up, suggestion.down));
            return;
        }
    };
    let mut groups = settings.groups();
    for group in &mut groups {
        group.retain(|&id| id != who);
    }
    groups[to].push(who);
    settings.set_groups(groups);
}
