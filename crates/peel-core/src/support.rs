//! "Tell your support": champions they already play that suit this game.

use serde::Serialize;

use crate::{
    catalog::{Catalog, Champion},
    draft::Draft,
    lane::Lane,
    picks::{thousands, unavailable},
    role::ADC,
    stats::{find, Facts, Row, ENOUGH_GAMES},
    traits::{Style, Trait, Traits},
};

pub struct Context<'a> {
    pub catalog: &'a Catalog,
    pub traits: &'a Traits,
    pub draft: &'a Draft,
    pub lane: Lane,
    pub facts: &'a Facts,
    /// The support's own ranked champions, if their profile could be read.
    pub pool: Option<&'a [Row]>,
    /// The champions saved in settings.
    pub saved: &'a [u32],
    /// The player's main group.
    pub mains: &'a [u32],
}

#[derive(Debug, Clone, Serialize)]
pub struct Suggestion {
    pub champion: u32,
    pub score: f32,
    pub reasons: Vec<String>,
    pub thin: bool,
    pub games: u32,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Advice {
    pub suggestions: Vec<Suggestion>,
    pub message: Option<String>,
    pub from_profile: bool,
}

const SHOWN: usize = 3;

pub fn suggest(cx: &Context) -> Advice {
    let none = |message: &str| Advice {
        message: Some(message.to_owned()),
        ..Advice::default()
    };
    let locked = cx
        .draft
        .mine
        .iter()
        .any(|p| p.position.as_deref() == Some(ADC.partner_position) && p.locked);
    if locked {
        return none("Your support has locked in.");
    }
    let plays_support = |c: &&Champion| cx.traits.get(&c.name).is_some_and(|t| t.support);
    let profile: Vec<(&Champion, Option<&Row>)> = cx
        .pool
        .unwrap_or_default()
        .iter()
        .filter_map(|r| Some((cx.catalog.by_name(&r.champion)?, Some(r))))
        .filter(|(c, _)| plays_support(c))
        .collect();
    let from_profile = !profile.is_empty();
    let pool = if from_profile {
        profile
    } else {
        cx.saved
            .iter()
            .filter_map(|&id| Some((cx.catalog.champion(id)?, None)))
            .collect()
    };
    if pool.is_empty() {
        return none(
            "No support champions known. Add your support's Riot ID or champions in Settings.",
        );
    }
    let gone = unavailable(cx.draft);
    let mut suggestions: Vec<Suggestion> = pool
        .into_iter()
        .filter(|(c, _)| !gone.contains(&c.id))
        .map(|(c, record)| judge(cx, c, record))
        .collect();
    suggestions.sort_by(|a, b| b.score.total_cmp(&a.score));
    suggestions.truncate(SHOWN);
    Advice {
        message: suggestions
            .is_empty()
            .then(|| "All of your support's champions are banned or taken.".to_owned()),
        suggestions,
        from_profile,
    }
}

fn judge(cx: &Context, me: &Champion, record: Option<&Row>) -> Suggestion {
    let mut s = Suggestion {
        champion: me.id,
        score: 0.0,
        reasons: Vec::new(),
        thin: false,
        games: 0,
    };
    if let Some(r) = record.filter(|r| r.games >= 5) {
        s.score += (r.win_rate() - 50.0) * 0.2 + r.games.min(100) as f32 / 40.0;
        s.reasons.push(format!(
            "Comfort, all roles: {} games, {:.0}% won.",
            r.games,
            r.win_rate()
        ));
    }
    if let Some(enemy) = cx.lane.support.and_then(|id| cx.catalog.champion(id)) {
        let row = cx
            .facts
            .matchups(&me.name, ADC.partner_stats_position)
            .and_then(|rows| find(rows, &enemy.name))
            .filter(|r| r.games >= ENOUGH_GAMES);
        match row {
            Some(row) => {
                s.score += row.win_rate() - 50.0;
                s.games = row.games;
                s.reasons.push(format!(
                    "Wins {:.0}% of {} games against {}.",
                    row.win_rate(),
                    thousands(row.games),
                    enemy.name
                ));
            }
            None => {
                s.thin = true;
                if let (Some(mine), Some(theirs)) =
                    (cx.traits.get(&me.name), cx.traits.get(&enemy.name))
                {
                    if let Some(why) = answers(mine, theirs) {
                        s.score += 1.0;
                        s.reasons.push(format!("{why} {}.", enemy.name));
                    }
                }
            }
        }
    }
    let pairs: Vec<(&Champion, f32)> = cx
        .mains
        .iter()
        .filter_map(|&id| cx.catalog.champion(id))
        .filter_map(|adc| {
            let row = find(cx.facts.synergies(&me.name, ADC.stats_position)?, &adc.name)?;
            (row.games >= ENOUGH_GAMES).then_some((adc, row.win_rate()))
        })
        .collect();
    if let Some((adc, rate)) = pairs.iter().max_by(|a, b| a.1.total_cmp(&b.1)) {
        s.score += (rate - 50.0) * 0.5;
        s.reasons
            .push(format!("Wins {rate:.0}% with your {}.", adc.name));
    }
    s
}

/// How one support style answers another.
fn answers(mine: &Trait, theirs: &Trait) -> Option<&'static str> {
    match (theirs.style, mine.style) {
        (Style::Poke, Style::AllIn) => Some("Can jump on"),
        (Style::Poke, Style::Sustain) => Some("Can heal through"),
        (Style::AllIn, _) if mine.cc >= 2 && mine.style != Style::AllIn => Some("Can peel against"),
        (Style::Sustain | Style::Utility, Style::Poke) => Some("Can wear down"),
        _ => None,
    }
}
