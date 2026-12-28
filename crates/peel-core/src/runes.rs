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
