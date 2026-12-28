//! What champions do, for judging games that statistics do not cover.

use std::collections::HashMap;

use crate::name_key;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Poke,
    AllIn,
    Sustain,
    Scaling,
    Utility,
}

#[derive(Debug, Clone)]
pub struct Trait {
    pub adc: bool,
    pub support: bool,
    pub style: Style,
    pub cc: u8,
    pub mobility: u8,
    pub dive: u8,
    pub front: u8,
    pub engage: u8,
    /// 0 physical, 1 mixed, 2 magic.
    pub magic: u8,
    pub antitank: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Traits(HashMap<String, Trait>);

impl Traits {
    pub fn builtin() -> Self {
        let mut traits = Traits::default();
        traits.add(include_str!("../data/traits.csv"));
        traits
    }

    /// Adds or replaces rows, e.g. from the player's own file. Bad rows are skipped.
    pub fn add(&mut self, csv: &str) {
        for line in csv.lines().filter(|l| !l.starts_with('#')) {
            if let Some((name, row)) = parse(line) {
                self.0.insert(name_key(name), row);
            }
        }
    }

    pub fn get(&self, name: &str) -> Option<&Trait> {
        self.0.get(&name_key(name))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

fn parse(line: &str) -> Option<(&str, Trait)> {
    let cells: Vec<&str> = line.split(',').map(str::trim).collect();
    let [name, roles, style, cc, mobility, dive, front, engage, magic, antitank] = cells[..] else {
        return None;
    };
    let level = |s: &str| s.parse::<u8>().ok().filter(|&v| v <= 3);
    let style = match style {
        "poke" => Style::Poke,
        "all_in" => Style::AllIn,
        "sustain" => Style::Sustain,
        "scaling" => Style::Scaling,
        "utility" => Style::Utility,
        _ => return None,
    };
    Some((
        name,
        Trait {
            adc: roles.contains('a'),
            support: roles.contains('s'),
            style,
            cc: level(cc)?,
            mobility: level(mobility)?,
            dive: level(dive)?,
            front: level(front)?,
            engage: level(engage)?,
            magic: level(magic)?,
            antitank: antitank == "1",
        },
    ))
}
