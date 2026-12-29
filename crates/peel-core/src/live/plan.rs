//! A game plan from what the champions do, for before and early in the game.

use crate::{
    role::{Role, JUNGLE},
    traits::{Style, Traits},
};

/// Who is in the lane, by name, and how the statistics see the matchup.
#[derive(Debug, Clone)]
pub struct Lane<'a> {
    pub adc: &'a str,
    pub support: Option<&'a str>,
    pub enemy_adc: Option<&'a str>,
    pub enemy_support: Option<&'a str>,
    pub enemy_jungler: Option<&'a str>,
    /// The player's champion against the enemy ADC, percent.
    pub win_rate: Option<f32>,
}

#[derive(Clone, Copy, PartialEq)]
enum Posture {
    Safe,
    Even,
    Press,
}

/// The whole plan in two or three words, and the reason for it.
pub fn verdict(lane: &Lane, traits: &Traits) -> (&'static str, Option<String>) {
    let theirs = styles(traits, [lane.enemy_adc, lane.enemy_support]);
    let title = match posture(lane, traits) {
        Posture::Safe => "Play safe",
        Posture::Press => "Press early",
        Posture::Even => "Even lane",
    };
    let why = [
        (Style::Poke, "They poke"),
        (Style::AllIn, "They go all in"),
        (Style::Sustain, "They heal"),
        (Style::Scaling, "They scale"),
    ]
    .iter()
    .find(|(style, _)| theirs.contains(style))
    .map(|(_, why)| (*why).to_owned());
    (title, why)
}

fn styles(traits: &Traits, names: [Option<&str>; 2]) -> Vec<Style> {
    names
        .into_iter()
        .flatten()
        .filter_map(|n| Some(traits.get(n)?.style))
        .collect()
}

fn posture(lane: &Lane, traits: &Traits) -> Posture {
    let ours = styles(traits, [Some(lane.adc), lane.support]);
    let theirs = styles(traits, [lane.enemy_adc, lane.enemy_support]);
    let they = |s| theirs.contains(&s);
    let we = |s| ours.contains(&s);
    match lane.win_rate {
        Some(rate) if rate >= 52.0 => Posture::Press,
        Some(rate) if rate <= 48.0 => Posture::Safe,
        _ if they(Style::AllIn) && !we(Style::AllIn) => Posture::Safe,
        _ if we(Style::AllIn) && !they(Style::AllIn) => Posture::Press,
        _ => Posture::Even,
    }
}

pub fn lines(lane: &Lane, traits: &Traits) -> Vec<String> {
    let ours = styles(traits, [Some(lane.adc), lane.support]);
    let theirs = styles(traits, [lane.enemy_adc, lane.enemy_support]);
    let they = |s| theirs.contains(&s);
    let we = |s| ours.contains(&s);

    let posture = posture(lane, traits);
    let numbers = match (lane.win_rate, lane.enemy_adc) {
        (Some(rate), Some(enemy)) => format!(" ({rate:.0}% of games won against {enemy})"),
        _ => String::new(),
    };
    let mut lines = vec![match posture {
        Posture::Safe => format!("Play safe early{numbers}."),
        Posture::Press => format!("You can press early{numbers}."),
        Posture::Even => format!("An even lane{numbers}: punish mistakes."),
    }];
    lines.push(
        if they(Style::Poke) {
            "Trade just after their poke misses, and keep your health up."
        } else if they(Style::AllIn) {
            "Trade after their engage is used, not before."
        } else if they(Style::Sustain) {
            "Small trades get healed: trade in one burst or not at all."
        } else if they(Style::Scaling) {
            "Trade early and often, before their items arrive."
        } else {
            "Trade when you have more minions than they do."
        }
        .to_owned(),
    );
    lines.push(
        match posture {
            Posture::Safe => "Let the wave come to you and freeze it near your tower.",
            Posture::Press => {
                "Push for level 2, then slow push a big wave into their tower before recalling."
            }
            Posture::Even => "Slow push, then crash the wave before you recall or take dragon.",
        }
        .to_owned(),
    );
    lines.push(
        if they(Style::AllIn) || we(Style::AllIn) {
            "Level 2 and level 6 are the all-in moments."
        } else if we(Style::Scaling) {
            "Your items matter more than levels: farm safely to your second item."
        } else {
            "Watch for level 6 on both bot lanes."
        }
        .to_owned(),
    );
    lines.push(match lane.enemy_jungler {
        Some(name) => match traits.get(name) {
            Some(t) if t.dive >= 2 || t.engage >= 2 => {
                format!("{name} ganks hard: ward before you push past the river.")
            }
            Some(_) => format!("{name} is a weaker ganker: a river ward near 3:00 is enough."),
            None => format!("Little is known about their jungler {name}: ward the river by 3:00."),
        },
        None => "Their jungler is unknown: ward the river by 3:00.".to_owned(),
    });
    lines
}

/// The plan under its headings, for the player's position. In a lane of one, `adc` is
/// the player's champion and `enemy_adc` their opponent.
pub fn lines_for(role: &Role, lane: &Lane, traits: &Traits) -> Vec<(&'static str, String)> {
    let mut all = lines(lane, traits);
    let jungler = if lane.enemy_jungler.is_some() {
        all.pop()
    } else {
        all.pop();
        None
    };
    if role == &JUNGLE {
        let dives = |name: &str| {
            traits
                .get(name)
                .is_some_and(|t| t.dive >= 2 || t.engage >= 2)
        };
        let theirs = lane.enemy_jungler.map(|name| {
            if dives(name) {
                format!("{name} ganks hard: ward their way in and be ready to countergank.")
            } else {
                format!("{name} is a weaker ganker: contest their side of the river.")
            }
        });
        let ganks = if dives(lane.adc) {
            "Gank early and often: you reach your targets."
        } else {
            "Farm your camps and gank lanes that are pushed towards you."
        };
        return [
            (
                "Early",
                Some("Finish your first clear, then look for a gank.".to_owned()),
            ),
            ("Ganks", Some(ganks.to_owned())),
            (
                "Objectives",
                Some("Be on the objective's side of the map before it appears.".to_owned()),
            ),
            ("Their jungler", theirs),
        ]
        .into_iter()
        .filter_map(|(title, text)| Some((title, text?)))
        .collect();
    }
    if !role.duo() {
        if let Some(power) = all.get_mut(3) {
            *power = "Level 6 is the first big moment: know whose ultimate wins.".into();
        }
    }
    let titles = ["Early", "Trading", "The wave", "Power spikes"];
    let mut shown: Vec<_> = titles.into_iter().zip(all).collect();
    shown.extend(jungler.map(|text| ("Their jungler", text)));
    shown
}
