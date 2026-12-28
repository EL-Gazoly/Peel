//! Rune pages.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunePage {
    pub primary_tree: u32,
    /// Keystone first.
    pub primary: [u32; 4],
    pub secondary_tree: u32,
    pub secondary: [u32; 2],
    pub shards: [u32; 3],
}

pub struct Shard {
    pub id: u32,
    pub name: &'static str,
    pub icon: &'static str,
}

/// Stat shards are not in Data Dragon's rune file.
pub const SHARDS: [Shard; 7] = [
    Shard { id: 5008, name: "Adaptive Force", icon: "StatModsAdaptiveForceIcon" },
    Shard { id: 5005, name: "Attack Speed", icon: "StatModsAttackSpeedIcon" },
    Shard { id: 5007, name: "Ability Haste", icon: "StatModsCDRScalingIcon" },
    Shard { id: 5010, name: "Move Speed", icon: "StatModsMovementSpeedIcon" },
    Shard { id: 5001, name: "Health Scaling", icon: "StatModsHealthScalingIcon" },
    Shard { id: 5011, name: "Health", icon: "StatModsHealthPlusIcon" },
    Shard { id: 5013, name: "Tenacity", icon: "StatModsTenacityIcon" },
];

/// The shards each of the three rows offers.
pub const SHARD_ROWS: [[u32; 3]; 3] = [[5008, 5005, 5007], [5008, 5010, 5001], [5011, 5013, 5001]];
