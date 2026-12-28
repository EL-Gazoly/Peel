//! What the enemy's abilities do, from Data Dragon, and which to watch for.

use serde::Serialize;
use serde_json::Value;

const SHOWN: usize = 3;
/// Words that mean the ability takes control away.
const HARD: [&str; 12] = [
    "stun", "root", "knock", "airborne", "charm", "fear", "suppress", "pull", "taunt", "asleep",
    "silenc", "ground",
];
const REACH: [&str; 3] = ["dash", "leap", "blink"];

#[derive(Debug, Clone, PartialEq)]
pub struct Ability {
    /// Q, W, E or R.
    pub key: char,
    pub name: String,
    /// The first sentence of the game's description.
    pub text: String,
    danger: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WatchOut {
    pub champion: String,
    pub key: char,
    pub ability: String,
    pub text: String,
}

fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut tag = false;
    for c in text.chars() {
        match c {
            '<' => tag = true,
            '>' => tag = false,
            c if !tag => out.push(c),
            _ => {}
        }
    }
    out
}

fn danger(key: char, description: &str) -> u8 {
    let d = description.to_lowercase();
    let mut score = 0;
    if HARD.iter().any(|w| d.contains(w)) {
        score += 4;
    }
    if REACH.iter().any(|w| d.contains(w)) {
        score += 2;
    }
    if d.contains("slow") {
        score += 1;
    }
    if score > 0 && key == 'R' {
        score += 1;
    }
    score
}

/// Reads a champion's `data/en_US/champion/{key}.json`.
pub fn parse(json: &str) -> Vec<Ability> {
    let Ok(file) = serde_json::from_str::<Value>(json) else {
        return Vec::new();
    };
    let Some(champion) = file["data"].as_object().and_then(|m| m.values().next()) else {
        return Vec::new();
    };
    champion["spells"]
        .as_array()
        .into_iter()
        .flatten()
        .zip(['Q', 'W', 'E', 'R'])
        .filter_map(|(spell, key)| {
            let full = plain(spell["description"].as_str()?);
            let text = full
                .split_once(". ")
                .map_or(full.clone(), |(first, _)| format!("{first}."));
            Some(Ability {
                key,
                name: spell["name"].as_str()?.to_owned(),
                danger: danger(key, &full),
                text,
            })
        })
        .collect()
}

/// The two or three that matter most: one from each champion first, in the
/// order given, then the next most dangerous.
pub fn watch_out(champions: &[(&str, &[Ability])]) -> Vec<WatchOut> {
    let mut firsts = Vec::new();
    let mut rest = Vec::new();
    for (champion, abilities) in champions {
        let mut ranked: Vec<&Ability> = abilities.iter().filter(|a| a.danger >= 2).collect();
        ranked.sort_by_key(|a| std::cmp::Reverse(a.danger));
        let mut ranked = ranked.into_iter().map(|a| (*champion, a));
        firsts.extend(ranked.next());
        rest.extend(ranked);
    }
    rest.sort_by_key(|(_, a)| std::cmp::Reverse(a.danger));
    firsts
        .into_iter()
        .chain(rest)
        .take(SHOWN)
        .map(|(champion, a)| WatchOut {
            champion: champion.to_owned(),
            key: a.key,
            ability: a.name.clone(),
            text: a.text.clone(),
        })
        .collect()
}
