//! A game plan from what the champions do, for before and early in the game.

use crate::traits::{Style, Traits};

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

pub fn lines(lane: &Lane, traits: &Traits) -> Vec<String> {
    let styles = |names: [Option<&str>; 2]| -> Vec<Style> {
        names
            .into_iter()
            .flatten()
            .filter_map(|n| Some(traits.get(n)?.style))
            .collect()
    };
    let ours = styles([Some(lane.adc), lane.support]);
    let theirs = styles([lane.enemy_adc, lane.enemy_support]);
    let they = |s| theirs.contains(&s);
    let we = |s| ours.contains(&s);

    let posture = match lane.win_rate {
        Some(rate) if rate >= 52.0 => Posture::Press,
        Some(rate) if rate <= 48.0 => Posture::Safe,
        _ if they(Style::AllIn) && !we(Style::AllIn) => Posture::Safe,
        _ if we(Style::AllIn) && !they(Style::AllIn) => Posture::Press,
        _ => Posture::Even,
    };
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
