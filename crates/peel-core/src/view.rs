//! What the screens show. The engine builds it; Svelte only draws it.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Champ {
    pub id: u32,
    pub name: String,
    /// "champion/Jinx", served from the image cache.
    pub image: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Card {
    pub champion: Champ,
    /// "main", "secondary" or "third"; empty for supports.
    pub group: String,
    pub reasons: Vec<String>,
    pub thin: bool,
    pub games: u32,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct PickView {
    pub best: Option<Card>,
    pub others: Vec<Card>,
    /// "data", "ai" or "locked".
    pub source: String,
    pub message: Option<String>,
    /// An AI answer is on its way.
    pub thinking: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SupportView {
    pub suggestions: Vec<Card>,
    pub message: Option<String>,
    /// Where the champions came from, or whose profile was used.
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct LaneView {
    /// The ally in the support position, once they show a champion.
    pub my_support: Option<Champ>,
    pub enemy_adc: Option<Champ>,
    pub enemy_support: Option<Champ>,
    pub guessed: bool,
    /// How the lane is likely to be played, judged from what the enemies do.
    pub note: Option<String>,
    /// Every visible enemy, for correcting the guess.
    pub enemies: Vec<Champ>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Icon {
    pub id: u32,
    pub name: String,
    pub image: String,
    /// The AI chose something other than the data page here.
    pub changed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct RunesView {
    pub champion: Champ,
    pub primary_tree: Icon,
    /// Keystone first.
    pub primary: Vec<Icon>,
    pub secondary_tree: Icon,
    pub secondary: Vec<Icon>,
    pub shards: Vec<Icon>,
    /// D then F.
    pub spells: Vec<Icon>,
    pub source: String,
    pub reason: Option<String>,
    pub games: u32,
    pub frozen: bool,
    pub applied: bool,
    pub applying: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct View {
    /// "waiting", "quiet", "in_game" or "select".
    pub status: String,
    pub message: Option<String>,
    pub notices: Vec<String>,
    pub patch: String,
    pub pick: PickView,
    pub support: SupportView,
    pub lane: LaneView,
    pub runes: Option<RunesView>,
    /// Help during the game; `None` while every live switch is off.
    pub live: Option<crate::live::LiveView>,
    /// Games behind the main suggestion.
    pub games: u32,
    pub low_data: bool,
}
