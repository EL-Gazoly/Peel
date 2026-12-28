//! Champion, rune and spell names from Data Dragon.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::name_key;

#[derive(Debug, Clone, Serialize)]
pub struct Champion {
    pub id: u32,
    /// Data Dragon's own id, also the image file name.
    pub key: String,
    pub name: String,
    pub tags: Vec<String>,
    pub range: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Rune {
    pub id: u32,
    pub name: String,
    pub icon: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RuneSlot {
    pub runes: Vec<Rune>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RuneTree {
    pub id: u32,
    pub name: String,
    pub icon: String,
    pub slots: Vec<RuneSlot>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Spell {
    pub id: u32,
    pub key: String,
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct Catalog {
    pub patch: String,
    pub runes: Vec<RuneTree>,
    pub spells: Vec<Spell>,
    champions: HashMap<u32, Champion>,
}

#[derive(Deserialize)]
struct File<T> {
    data: HashMap<String, T>,
}

#[derive(Deserialize)]
struct RawChampion {
    id: String,
    key: String,
    name: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    stats: RawStats,
}

#[derive(Deserialize, Default)]
struct RawStats {
    #[serde(default)]
    attackrange: f32,
}

#[derive(Deserialize)]
struct RawSpell {
    id: String,
    key: String,
    name: String,
    #[serde(default)]
    modes: Vec<String>,
}

impl Catalog {
    pub fn parse(
        patch: &str,
        champions: &str,
        runes: &str,
        spells: &str,
    ) -> Result<Self, serde_json::Error> {
        let champions: File<RawChampion> = serde_json::from_str(champions)?;
        let spells: File<RawSpell> = serde_json::from_str(spells)?;
        let champions = champions
            .data
            .into_values()
            .filter_map(|c| {
                let id = c.key.parse().ok()?;
                Some((
                    id,
                    Champion {
                        id,
                        key: c.id,
                        name: c.name,
                        tags: c.tags,
                        range: c.stats.attackrange as u32,
                    },
                ))
            })
            .collect();
        let mut spells: Vec<Spell> = spells
            .data
            .into_values()
            .filter(|s| {
                s.modes
                    .iter()
                    .any(|m| ["CLASSIC", "ARAM", "KIWI"].contains(&m.as_str()))
            })
            .filter_map(|s| {
                Some(Spell {
                    id: s.key.parse().ok()?,
                    key: s.id,
                    name: s.name,
                })
            })
            .collect();
        spells.sort_by_key(|s| s.id);
        Ok(Catalog {
            patch: patch.to_owned(),
            runes: serde_json::from_str(runes)?,
            spells,
            champions,
        })
    }

    pub fn champion(&self, id: u32) -> Option<&Champion> {
        self.champions.get(&id)
    }

    /// Matches names from other sources ("Kai'Sa", "KAISA").
    pub fn by_name(&self, name: &str) -> Option<&Champion> {
        let key = name_key(name);
        self.champions.values().find(|c| name_key(&c.name) == key)
    }

    /// Data Dragon's own id ("MissFortune"), whatever language the game is in.
    pub fn by_key(&self, key: &str) -> Option<&Champion> {
        let key = name_key(key);
        self.champions.values().find(|c| name_key(&c.key) == key)
    }

    pub fn spell(&self, id: u32) -> Option<&Spell> {
        self.spells.iter().find(|s| s.id == id)
    }

    /// Alphabetical, for lists.
    pub fn champions(&self) -> Vec<&Champion> {
        let mut all: Vec<_> = self.champions.values().collect();
        all.sort_by(|a, b| a.name.cmp(&b.name));
        all
    }
}
