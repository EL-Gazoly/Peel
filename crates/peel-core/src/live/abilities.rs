//! What the enemy's abilities do, from Data Dragon, and which to watch for.

use serde::Serialize;
use serde_json::Value;

const SHOWN: usize = 3;
/// Words that mean the ability takes control away.
const HARD: [&str; 16] = [
    "stun", "root", "knock", "airborne", "charm", "fear", "suppress", "pull", "taunt", "asleep",
    "silenc", "grounded", "bind", "immobil", "entangl", "snare",
];
const REACH: [&str; 3] = ["dash", "leap", "blink"];
/// Sentences about the caster's own side, or their own recoil, are no threat.
const HARMLESS: [&str; 3] = ["allies", "allied", "recoil"];

#[derive(Debug, Clone, PartialEq)]
pub struct Ability {
    /// Q, W, E or R.
    pub key: char,
    pub name: String,
    /// The sentence of the game's description that says why to watch for it.
    pub text: String,
    /// "ability/KaisaQ", served from the image cache.
    pub image: String,
    danger: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WatchOut {
    pub champion: String,
    pub key: char,
    pub ability: String,
    pub text: String,
    pub image: String,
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

fn danger(sentence: &str) -> u8 {
    let d = sentence.to_lowercase();
    if HARMLESS.iter().any(|w| d.contains(w)) {
        return 0;
    }
    let has = |words: &[&str]| words.iter().any(|w| d.contains(w));
    4 * u8::from(has(&HARD)) + 2 * u8::from(has(&REACH)) + u8::from(d.contains("slow"))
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
            let sentences: Vec<&str> = full
                .split_inclusive(". ")
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            // The first of the most dangerous sentences.
            let (score, text) = sentences
                .iter()
                .enumerate()
                .map(|(i, s)| (danger(s), std::cmp::Reverse(i), *s))
                .max_by_key(|&(score, i, _)| (score, i))
                .map_or((0, ""), |(score, _, s)| (score, s));
            Some(Ability {
                key,
                name: spell["name"].as_str()?.to_owned(),
                danger: score + u8::from(score >= 2 && key == 'R'),
                text: text.to_owned(),
                image: spell["image"]["full"]
                    .as_str()
                    .and_then(|f| f.strip_suffix(".png"))
                    .map_or_else(String::new, |f| format!("ability/{f}")),
            })
        })
        .collect()
}

/// The two or three that matter most: one from each champion first, in the
/// order given, then the next most dangerous.
pub fn watch_out(champions: &[(&str, &[Ability])]) -> Vec<WatchOut> {
    let mut firsts = Vec::new();
    let mut rest = Vec::new();
    let mut named = std::collections::HashSet::new();
    // One for All puts the same champion in two places: warn about it once.
    for (champion, abilities) in champions.iter().filter(|(c, _)| named.insert(*c)) {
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
            image: a.image.clone(),
        })
        .collect()
}
