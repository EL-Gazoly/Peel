//! The fixed rules: which of the player's ADCs suit this game.

use std::collections::HashSet;

use serde::Serialize;

use crate::{
    catalog::{Catalog, Champion},
    draft::Draft,
    lane::Lane,
    role::ADC,
    settings::Groups,
    stats::{find, Facts, Row, ENOUGH_GAMES},
    traits::{Style, Trait, Traits},
};

/// A lane win rate at or below this, on enough games, is "really bad".
const BAD_MATCHUP: f32 = 47.0;
/// Personal games needed on both champions, and the gap that moves a lower group up.
pub(crate) const PERSONAL_GAMES: u32 = 20;
pub(crate) const PERSONAL_GAP: f32 = 10.0;

pub struct Context<'a> {
    pub catalog: &'a Catalog,
    pub traits: &'a Traits,
    pub groups: &'a Groups,
    pub draft: &'a Draft,
    pub lane: Lane,
    pub facts: &'a Facts,
    /// The player's own ranked champions this season.
    pub personal: Option<&'a [Row]>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Ranked {
    pub champion: u32,
    /// 0 main, 1 secondary, 2 third.
    pub group: usize,
    pub score: f32,
    pub reasons: Vec<String>,
    /// Some of the judgement rests on what champions do, not on numbers.
    pub thin: bool,
    /// Games behind the matchup number; 0 if none.
    pub games: u32,
    #[serde(skip)]
    bad_lane: bool,
}

/// Champions nobody can take any more: bans, enemy picks and allies' locks.
pub fn unavailable(draft: &Draft) -> HashSet<u32> {
    let mine = draft
        .mine
        .iter()
        .filter(|p| p.locked && p.cell_id != draft.my_cell);
    draft
        .banned
        .iter()
        .copied()
        .chain(mine.chain(&draft.theirs).filter_map(|p| p.champion_id))
        .collect()
}

/// Best first.
pub fn rank(cx: &Context) -> Vec<Ranked> {
    let gone = unavailable(cx.draft);
    let mut ranked: Vec<Ranked> = cx
        .groups
        .iter()
        .enumerate()
        .flat_map(|(group, ids)| ids.iter().map(move |&id| (group, id)))
        .filter(|(_, id)| !gone.contains(id))
        .filter_map(|(group, id)| Some(judge(cx, group, cx.catalog.champion(id)?)))
        .collect();
    ranked.sort_by(|a, b| a.group.cmp(&b.group).then(b.score.total_cmp(&a.score)));
    promote(cx, &mut ranked);
    ranked
}

/// Moves a lower-group champion to the front when the rules allow it.
fn promote(cx: &Context, ranked: &mut [Ranked]) {
    let Some(top) = ranked.first() else { return };
    let top_group = top.group;
    let personal = |id: u32| {
        let champion = cx.catalog.champion(id)?;
        find(cx.personal?, &champion.name).filter(|r| r.games >= PERSONAL_GAMES)
    };
    let top_record = personal(top.champion).map(Row::win_rate);
    let higher_all_bad = |group: usize| {
        ranked
            .iter()
            .filter(|r| r.group < group)
            .all(|r| r.bad_lane)
    };

    let mut choice: Option<(usize, String)> = None;
    for (i, candidate) in ranked.iter().enumerate() {
        if candidate.group <= top_group {
            continue;
        }
        if let (Some(mine), Some(theirs)) = (personal(candidate.champion), top_record) {
            if mine.win_rate() - theirs >= PERSONAL_GAP {
                let why = format!(
                    "You win {:.0}% on this against {:.0}% on your {} choice.",
                    mine.win_rate(),
                    theirs,
                    group_name(top_group)
                );
                choice = Some((i, why));
                break;
            }
        }
        if !candidate.bad_lane && higher_all_bad(candidate.group) {
            let why = format!(
                "Every {} choice has a bad lane here.",
                group_name(top_group)
            );
            choice = Some((i, why));
            break;
        }
    }
    if let Some((i, why)) = choice {
        ranked[..=i].rotate_right(1);
        ranked[0].reasons.insert(0, why);
    }
}

fn group_name(group: usize) -> &'static str {
    ["main", "secondary", "third"][group.min(2)]
}

fn judge(cx: &Context, group: usize, me: &Champion) -> Ranked {
    let mut r = Ranked {
        champion: me.id,
        group,
        score: 0.0,
        reasons: Vec::new(),
        thin: false,
        games: 0,
        bad_lane: false,
    };
    numbers(cx, me, &mut r);
    match cx.traits.get(&me.name) {
        Some(mine) => shape(cx, me, mine, &mut r),
        None => r.reasons.push(format!(
            "{} is too new to judge beyond the numbers.",
            me.name
        )),
    }
    r
}

/// Lane and partner win rates.
fn numbers(cx: &Context, me: &Champion, r: &mut Ranked) {
    if let Some(enemy) = cx.lane.adc.and_then(|id| cx.catalog.champion(id)) {
        let row = cx
            .facts
            .matchups(&me.name, ADC.stats_position)
            .and_then(|rows| find(rows, &enemy.name))
            .filter(|row| row.games >= ENOUGH_GAMES);
        match row {
            Some(row) => {
                let rate = row.win_rate();
                r.score += rate - 50.0;
                r.games = row.games;
                r.bad_lane = rate <= BAD_MATCHUP;
                r.reasons.push(format!(
                    "Wins {rate:.0}% of {} games against {}.",
                    thousands(row.games),
                    enemy.name
                ));
            }
            None => r.thin = true,
        }
    }
    // Statistics have no ADC-against-support numbers at all.
    r.thin |= cx.lane.support.is_some();

    let partner = cx
        .draft
        .mine
        .iter()
        .find(|p| p.position.as_deref() == Some(ADC.partner_position))
        .and_then(|p| cx.catalog.champion(p.champion_id?));
    if let Some(support) = partner {
        let row = cx
            .facts
            .synergies(&me.name, ADC.partner_stats_position)
            .and_then(|rows| find(rows, &support.name))
            .filter(|row| row.games >= ENOUGH_GAMES);
        if let Some(row) = row {
            r.score += (row.win_rate() - 50.0) * 0.5;
            r.reasons.push(format!(
                "Wins {:.0}% with {}.",
                row.win_rate(),
                support.name
            ));
        }
    }
}

/// Judgement from what champions do: the lane, staying alive and team needs.
fn shape(cx: &Context, me: &Champion, mine: &Trait, r: &mut Ranked) {
    let known = |id: u32| {
        let champion = cx.catalog.champion(id)?;
        Some((champion, cx.traits.get(&champion.name)?))
    };
    let enemies: Vec<_> = cx
        .draft
        .theirs
        .iter()
        .filter_map(|p| known(p.champion_id?))
        .collect();
    // The bot lane, plus any other support-capable enemy: the guess may be short a player.
    let lane: Vec<_> = enemies
        .iter()
        .copied()
        .filter(|(c, t)| t.support || [cx.lane.adc, cx.lane.support].contains(&Some(c.id)))
        .collect();
    let allies: Vec<_> = cx
        .draft
        .mine
        .iter()
        .filter(|p| p.cell_id != cx.draft.my_cell)
        .filter_map(|p| known(p.champion_id?))
        .collect();
    let mobility = f32::from(mine.mobility);
    let names = |list: &[&str]| list.join(" and ");

    let pokers: Vec<&str> = lane
        .iter()
        .filter(|(_, t)| t.style == Style::Poke)
        .map(|(c, _)| c.name.as_str())
        .collect();
    if !pokers.is_empty() {
        if me.range >= 600 {
            r.score += 1.5;
            r.reasons
                .push(format!("Range to trade back with {}.", names(&pokers)));
        } else if me.range < 560 {
            r.score -= 1.5;
            r.reasons
                .push(format!("{} can poke this range down.", names(&pokers)));
        }
    }
    let all_in: Vec<&str> = lane
        .iter()
        .filter(|(_, t)| t.style == Style::AllIn)
        .map(|(c, _)| c.name.as_str())
        .collect();
    if !all_in.is_empty() {
        if mine.mobility == 0 {
            r.score -= 1.5;
            r.reasons
                .push(format!("No escape from an all-in by {}.", names(&all_in)));
        } else if mine.mobility >= 2 {
            r.score += 1.0;
            r.reasons
                .push(format!("Can get away when {} goes in.", names(&all_in)));
        }
    }
    let lane_cc: u8 = lane.iter().map(|(_, t)| t.cc).sum();
    if lane_cc >= 4 && mine.mobility < 2 {
        r.score -= 1.0 * (2.0 - mobility) * 0.5;
        r.reasons
            .push("Heavy crowd control in lane and little way to dodge it.".into());
    }
    let divers: Vec<&str> = enemies
        .iter()
        .filter(|(_, t)| t.dive >= 2)
        .map(|(c, _)| c.name.as_str())
        .collect();
    if !divers.is_empty() {
        if mine.mobility >= 2 {
            r.score += 1.0;
            r.reasons.push(format!("Can dodge {}.", names(&divers)));
        } else {
            r.score -= 0.75 * divers.len() as f32 * (2.0 - mobility);
            r.reasons
                .push(format!("{} will reach this easily.", names(&divers)));
        }
    }
    if mine.antitank && enemies.iter().filter(|(_, t)| t.front >= 2).count() >= 2 {
        r.score += 2.0;
        r.reasons.push("Good at killing their tanks.".into());
    }
    if mine.engage >= 2 && allies.len() >= 3 && allies.iter().all(|(_, t)| t.engage < 2) {
        r.score += 1.0;
        r.reasons
            .push("Your team needs a way to start fights.".into());
    }
    if mine.magic >= 1 && allies.len() >= 3 && allies.iter().all(|(_, t)| t.magic == 0) {
        r.score += 1.0;
        r.reasons.push("Adds magic damage your team lacks.".into());
    }
}

/// 12345 -> "12,345".
pub fn thousands(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
