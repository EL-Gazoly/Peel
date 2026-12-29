//! "Tell your support" (or your ADC): champions the other half of the bot lane
//! already plays that suit this game.

use serde::Serialize;

use crate::{
    catalog::{Catalog, Champion},
    draft::Draft,
    lane::Lane,
    picks::{thousands, unavailable},
    role::Role,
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
    // Only the bot lane has a partner to tell.
    let role = cx.lane.role;
    let Some(partner) = role.partner() else {
        return Advice::default();
    };
    let locked = cx
        .draft
        .mine
        .iter()
        .any(|p| p.position.as_deref() == Some(partner.position) && p.locked);
    if locked {
        return none(&format!("Your {} has locked in.", partner.label));
    }
    let plays_partner = |c: &&Champion| plays(cx.traits, partner, c);
    let profile: Vec<(&Champion, Option<&Row>)> = cx
        .pool
        .unwrap_or_default()
        .iter()
        .filter_map(|r| Some((cx.catalog.by_name(&r.champion)?, Some(r))))
        .filter(|(c, _)| plays_partner(c))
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
        return none(&format!(
            "No {0} champions known. Add your {0}'s Riot ID or champions in Settings.",
            partner.label
        ));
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
        message: suggestions.is_empty().then(|| {
            format!(
                "All of your {}'s champions are banned or taken.",
                partner.label
            )
        }),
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
    let role = cx.lane.role;
    let partner = role.partner().unwrap_or(role);
    // The enemy in the partner's own place.
    let enemy = if partner.name == "adc" {
        cx.lane.adc
    } else {
        cx.lane.support
    };
    if let Some(enemy) = enemy.and_then(|id| cx.catalog.champion(id)) {
        let row = cx
            .facts
            .matchups(&me.name, partner.stats_position)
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
                    if let Some(why) = answers(mine, theirs).filter(|_| partner.name == "support") {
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
        .filter_map(|mine| {
            let row = find(
                cx.facts.synergies(&me.name, role.stats_position)?,
                &mine.name,
            )?;
            (row.games >= ENOUGH_GAMES).then_some((mine, row.win_rate()))
        })
        .collect();
    if let Some((mine, rate)) = pairs.iter().max_by(|a, b| a.1.total_cmp(&b.1)) {
        s.score += (rate - 50.0) * 0.5;
        s.reasons
            .push(format!("Wins {rate:.0}% with your {}.", mine.name));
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

/// Whether a champion is one the other half of the bot lane would play.
pub fn plays(traits: &Traits, role: &Role, champion: &Champion) -> bool {
    traits
        .get(&champion.name)
        .is_some_and(|t| if role.name == "adc" { t.adc } else { t.support })
}

/// What a team still lacks, for the roles that have nobody to name champions to.
pub fn team_need(draft: &Draft, catalog: &Catalog, traits: &Traits) -> Option<String> {
    let team: Vec<&Trait> = draft
        .mine
        .iter()
        .filter_map(|p| {
            let champion = catalog.champion(p.champion_id.or(p.hover)?)?;
            traits.get(&champion.name)
        })
        .collect();
    // One champion says little about a team.
    if team.len() < 2 {
        return None;
    }
    let mut needs = Vec::new();
    if team.iter().all(|t| t.magic == 0) {
        needs.push("magic damage");
    }
    if team.iter().all(|t| t.magic == 2) {
        needs.push("physical damage");
    }
    if team.iter().all(|t| t.front < 2) {
        needs.push("a frontline");
    }
    if team.iter().all(|t| t.engage < 2) {
        needs.push("a way to start fights");
    }
    (!needs.is_empty()).then(|| format!("Ask your team for {}.", needs.join(" and ")))
}
