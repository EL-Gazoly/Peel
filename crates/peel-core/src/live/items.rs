//! Items from Data Dragon: prices, recipes and which ones cannot be owned together.

use std::collections::HashMap;

use serde_json::Value;

/// A champion may hold one item from each of these.
const UNIQUE_PASSIVES: [&str; 5] = ["Lifeline", "Spellblade", "Annul", "Cleave", "Manaflow"];
/// The game's "Fatality" group: Last Whisper, Mortal Reminder, Lord Dominik's Regards,
/// Serylda's Grudge, Black Cleaver and Terminus. Data Dragon does not mark it.
pub(crate) const ARMOUR_PENETRATION: [u32; 6] = [3035, 3033, 3036, 6694, 3071, 3302];

/// Quicksilver Sash.
const QUICKSILVER: u32 = 3140;

#[derive(Debug, Clone)]
pub struct Item {
    pub id: u32,
    pub name: String,
    pub total: u32,
    pub from: Vec<u32>,
    pub tags: Vec<String>,
    passives: Vec<String>,
    /// Cuts healing.
    pub wounds: bool,
    /// The item this one grows out of by itself (Muramana from Manamune).
    grows_from: Option<u32>,
}

impl Item {
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }
}

#[derive(Debug, Clone, Default)]
pub struct ItemBook(HashMap<u32, Item>);

fn between<'a>(text: &'a str, open: &str, close: &str) -> Vec<&'a str> {
    text.split(open)
        .skip(1)
        .filter_map(|rest| rest.split_once(close).map(|(inside, _)| inside))
        .collect()
}

impl ItemBook {
    /// Reads Data Dragon's `item.json`.
    pub fn parse(json: &str) -> Result<Self, serde_json::Error> {
        let file: Value = serde_json::from_str(json)?;
        let number = |v: &Value| v.as_u64().and_then(|n| u32::try_from(n).ok());
        let items = file["data"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(id, v)| {
                let id: u32 = id.parse().ok()?;
                let strings = |v: &Value| -> Vec<String> {
                    v.as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|s| s.as_str().map(str::to_owned))
                        .collect()
                };
                Some((
                    id,
                    Item {
                        id,
                        name: v["name"].as_str()?.to_owned(),
                        total: number(&v["gold"]["total"])?,
                        from: strings(&v["from"])
                            .iter()
                            .filter_map(|s| s.parse().ok())
                            .collect(),
                        tags: strings(&v["tags"]),
                        passives: between(
                            v["description"].as_str().unwrap_or_default(),
                            "<passive>",
                            "</passive>",
                        )
                        .into_iter()
                        .map(str::to_owned)
                        .collect(),
                        wounds: v["description"]
                            .as_str()
                            .is_some_and(|d| d.contains("Wounds")),
                        grows_from: number(&v["specialRecipe"]),
                    },
                ))
            })
            .collect();
        Ok(ItemBook(items))
    }

    pub fn get(&self, id: u32) -> Option<&Item> {
        self.0.get(&id)
    }

    /// Tagged as boots, or upgraded from boots: Data Dragon leaves the tag off some.
    pub fn is_boots(&self, id: u32) -> bool {
        self.get(id)
            .is_some_and(|i| i.has_tag("Boots") || i.from.iter().any(|&part| self.is_boots(part)))
    }

    /// Whether `part` is somewhere in the recipe of `whole`.
    pub fn builds_into(&self, part: u32, whole: u32) -> bool {
        self.get(whole).is_some_and(|w| {
            w.from
                .iter()
                .any(|&c| c == part || self.builds_into(part, c))
        })
    }

    /// Owned, or owned in a form that replaced it.
    pub fn owns(&self, id: u32, owned: &[u32]) -> bool {
        owned.iter().any(|&o| {
            o == id
                || self.get(o).is_some_and(|item| {
                    item.grows_from == Some(id)
                        || (self.is_boots(o)
                            && self.builds_into(id, o)
                            && self.get(id).is_some_and(|b| b.total > 500))
                })
        })
    }

    /// Gold still needed, after the components already held.
    pub fn cost_left(&self, id: u32, owned: &[u32]) -> u32 {
        if self.owns(id, owned) {
            return 0;
        }
        let mut pool = owned.to_vec();
        self.cost_from(id, &mut pool)
    }

    /// Each owned component is used once.
    fn cost_from(&self, id: u32, pool: &mut Vec<u32>) -> u32 {
        if let Some(i) = pool.iter().position(|&o| o == id) {
            pool.remove(i);
            return 0;
        }
        let Some(item) = self.get(id) else {
            return 0;
        };
        let mut left = item.total;
        for &child in &item.from {
            let full = self.get(child).map_or(0, |c| c.total);
            left = left.saturating_sub(full.saturating_sub(self.cost_from(child, pool)));
        }
        left
    }

    fn groups(&self, id: u32) -> Vec<&str> {
        let Some(item) = self.get(id) else {
            return Vec::new();
        };
        let mut groups: Vec<&str> = item
            .passives
            .iter()
            .map(String::as_str)
            .filter(|p| UNIQUE_PASSIVES.contains(p))
            .collect();
        if self.is_boots(id) {
            groups.push("boots");
        }
        if ARMOUR_PENETRATION.contains(&id) {
            groups.push("armour penetration");
        }
        groups
    }

    /// Whether an owned item rules this one out. Its own recipe never does.
    pub fn conflicts(&self, id: u32, owned: &[u32]) -> bool {
        let groups = self.groups(id);
        owned.iter().any(|&o| {
            o != id && !self.builds_into(o, id) && self.groups(o).iter().any(|g| groups.contains(g))
        })
    }

    /// What an item is bought for beyond its damage, as said to the player: "also cuts healing".
    pub fn jobs(&self, id: u32) -> Vec<&'static str> {
        let Some(item) = self.get(id) else {
            return Vec::new();
        };
        let has = |passive: &str| item.passives.iter().any(|p| p == passive);
        let magic = item.has_tag("SpellBlock");
        let jobs = [
            (item.wounds, "cuts healing"),
            (ARMOUR_PENETRATION.contains(&id), "pierces armour"),
            // A shield against magic alone is the magic job.
            (
                has("Rebirth") || has("Time Stop") || (has("Lifeline") && !magic),
                "survives burst",
            ),
            (magic, "blocks magic damage"),
            (
                id == QUICKSILVER || self.builds_into(QUICKSILVER, id),
                "breaks crowd control",
            ),
        ];
        jobs.iter().filter(|j| j.0).map(|j| j.1).collect()
    }

    /// Whether something is built from it.
    pub fn is_part(&self, id: u32) -> bool {
        self.0.values().any(|item| item.from.contains(&id))
    }

    /// Gold spent on physical and on magic damage. An item that gives both counts for both.
    pub fn damage(&self, ids: &[u32]) -> (u32, u32) {
        let spent = |counts: &dyn Fn(&Item) -> bool| {
            ids.iter()
                .filter_map(|&id| self.get(id))
                .filter(|i| counts(i))
                .map(|i| i.total)
                .sum()
        };
        // Enchanter items carry ability power too, but restore mana rather than add to it.
        let enchanter = |i: &Item| i.has_tag("ManaRegen") && !i.has_tag("Mana");
        (
            spent(&|i| i.has_tag("Damage") || i.has_tag("CriticalStrike")),
            spent(&|i| i.has_tag("SpellDamage") && !enchanter(i)),
        )
    }

    /// What the listed items cost to buy.
    pub fn value(&self, ids: &[u32]) -> u32 {
        ids.iter()
            .filter_map(|&id| self.get(id))
            .map(|i| i.total)
            .sum()
    }
}
