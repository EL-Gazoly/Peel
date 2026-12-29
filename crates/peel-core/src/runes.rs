//! Rune pages.

use serde::{Deserialize, Serialize};

use crate::catalog::Catalog;

const FLASH: u32 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunePage {
    pub primary_tree: u32,
    /// Keystone first.
    pub primary: [u32; 4],
    pub secondary_tree: u32,
    pub secondary: [u32; 2],
    pub shards: [u32; 3],
}

impl RunePage {
    /// The order of the two secondary runes means nothing.
    pub fn same(&self, other: &RunePage) -> bool {
        let sorted = |page: &RunePage| {
            let mut page = *page;
            page.secondary.sort_unstable();
            page
        };
        sorted(self) == sorted(other)
    }
}

/// Puts runes listed in no order where they go. `None` if they do not make a page.
pub fn arrange(
    trees: [u32; 2],
    runes: &[u32],
    shards: [u32; 3],
    catalog: &Catalog,
) -> Option<RunePage> {
    let [primary, secondary] = trees.map(|id| catalog.runes.iter().find(|t| t.id == id));
    let picked = |tree: &crate::catalog::RuneTree| -> Vec<u32> {
        tree.slots
            .iter()
            .filter_map(|s| s.runes.iter().map(|r| r.id).find(|id| runes.contains(id)))
            .collect()
    };
    Some(RunePage {
        primary_tree: trees[0],
        primary: picked(primary?).try_into().ok()?,
        secondary_tree: trees[1],
        secondary: picked(secondary?).try_into().ok()?,
        shards,
    })
}

pub struct Shard {
    pub id: u32,
    pub name: &'static str,
    pub icon: &'static str,
}

/// Stat shards are not in Data Dragon's rune file.
pub const SHARDS: [Shard; 7] = [
    Shard {
        id: 5008,
        name: "Adaptive Force",
        icon: "StatModsAdaptiveForceIcon",
    },
    Shard {
        id: 5005,
        name: "Attack Speed",
        icon: "StatModsAttackSpeedIcon",
    },
    Shard {
        id: 5007,
        name: "Ability Haste",
        icon: "StatModsCDRScalingIcon",
    },
    Shard {
        id: 5010,
        name: "Move Speed",
        icon: "StatModsMovementSpeedIcon",
    },
    Shard {
        id: 5001,
        name: "Health Scaling",
        icon: "StatModsHealthScalingIcon",
    },
    Shard {
        id: 5011,
        name: "Health",
        icon: "StatModsHealthPlusIcon",
    },
    Shard {
        id: 5013,
        name: "Tenacity",
        icon: "StatModsTenacityIcon",
    },
];

/// The shards each of the three rows offers.
pub const SHARD_ROWS: [[u32; 3]; 3] = [[5008, 5005, 5007], [5008, 5010, 5001], [5011, 5013, 5001]];

/// A rune page and spells as listed in the statistics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuildPage {
    pub page: RunePage,
    pub spells: [u32; 2],
    pub games: u32,
    pub wins: u32,
}

/// Accepts a page only if the client would, and only if every part of it appears
/// in the champion's data.
pub fn validate(
    page: &RunePage,
    spells: [u32; 2],
    catalog: &Catalog,
    data: &[BuildPage],
) -> Result<(), String> {
    let tree = |id: u32| {
        catalog
            .runes
            .iter()
            .find(|t| t.id == id)
            .ok_or(format!("unknown rune tree {id}"))
    };
    let primary = tree(page.primary_tree)?;
    let secondary = tree(page.secondary_tree)?;
    if page.primary_tree == page.secondary_tree {
        return Err("both trees are the same".into());
    }
    let in_slot = |t: &crate::catalog::RuneTree, id: u32| {
        t.slots
            .iter()
            .position(|s| s.runes.iter().any(|r| r.id == id))
    };
    for (slot, &id) in page.primary.iter().enumerate() {
        if in_slot(primary, id) != Some(slot) {
            return Err(format!("rune {id} does not go in that slot"));
        }
    }
    let slots = page.secondary.map(|id| in_slot(secondary, id));
    match slots {
        [Some(a), Some(b)] if a != b && a > 0 && b > 0 => {}
        _ => return Err("the secondary runes do not fit together".into()),
    }
    for (row, id) in page.shards.iter().enumerate() {
        if !SHARD_ROWS[row].contains(id) {
            return Err(format!("shard {id} does not go in that row"));
        }
    }
    let listed = |found: fn(&BuildPage, u32) -> bool, id: u32| data.iter().any(|p| found(p, id));
    let rune = |p: &BuildPage, id| p.page.primary.contains(&id) || p.page.secondary.contains(&id);
    let shard = |p: &BuildPage, id| p.page.shards.contains(&id);
    let spell = |p: &BuildPage, id| p.spells.contains(&id);
    let unlisted = page
        .primary
        .iter()
        .chain(&page.secondary)
        .any(|&id| !listed(rune, id))
        || page.shards.iter().any(|&id| !listed(shard, id))
        || spells.iter().any(|&id| !listed(spell, id));
    if unlisted {
        return Err("part of the page is not in this champion's data".into());
    }
    if spells[0] == spells[1] {
        return Err("the two spells are the same".into());
    }
    Ok(())
}

/// Which slots differ from the data page. Order within the secondary runes and
/// the spells does not matter.
pub fn changes(
    base: &RunePage,
    base_spells: [u32; 2],
    new: &RunePage,
    spells: [u32; 2],
) -> Vec<String> {
    let mut changed = Vec::new();
    for (i, name) in ["keystone", "primary1", "primary2", "primary3"]
        .iter()
        .enumerate()
    {
        if base.primary[i] != new.primary[i] {
            changed.push(name.to_string());
        }
    }
    let sorted = |mut pair: [u32; 2]| {
        pair.sort_unstable();
        pair
    };
    if sorted(base.secondary) != sorted(new.secondary) {
        changed.push("secondary".into());
    }
    for i in 0..3 {
        if base.shards[i] != new.shards[i] {
            changed.push(format!("shard{}", i + 1));
        }
    }
    if sorted(base_spells) != sorted(spells) {
        changed.push("spells".into());
    }
    changed
}

/// `[D, F]`, with Flash on the key the player uses for it.
pub fn order_spells(spells: [u32; 2], flash_on_f: bool) -> [u32; 2] {
    let [a, b] = spells;
    let wrong = (flash_on_f && a == FLASH) || (!flash_on_f && b == FLASH);
    if wrong {
        [b, a]
    } else {
        spells
    }
}
