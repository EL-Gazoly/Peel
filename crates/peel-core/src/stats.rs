//! Statistics as the rest of the app sees them, wherever they come from.

use serde::{Deserialize, Serialize};

use crate::runes::RunePage;

/// Fewer games than this are not trusted on their own.
pub const ENOUGH_GAMES: u32 = 200;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub champion: String,
    pub games: u32,
    pub wins: u32,
}

impl Row {
    /// Percent.
    pub fn win_rate(&self) -> f32 {
        if self.games == 0 {
            return 50.0;
        }
        self.wins as f32 * 100.0 / self.games as f32
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuildPage {
    pub page: RunePage,
    pub spells: [u32; 2],
    pub games: u32,
    pub wins: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Query {
    /// Same-lane opponents of `champion`. The named opponent only picks the guide page.
    Matchups {
        champion: String,
        position: String,
        opponent: String,
    },
    Synergies {
        champion: String,
        position: String,
        partner: String,
    },
    /// Champion-wide runes and spells.
    Build { champion: String, position: String },
    /// Runes and spells listed for one matchup: extra choices, often from few games.
    MatchupBuild {
        champion: String,
        opponent: String,
        position: String,
    },
    /// A player's ranked champions this season. `riot_id` is `name#tag`.
    Pool { riot_id: String, region: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Data {
    Rows(Vec<Row>),
    Pages(Vec<BuildPage>),
    /// Why there is nothing.
    Missing(String),
}
