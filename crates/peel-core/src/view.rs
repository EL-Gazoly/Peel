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
    /// The record against the opponent in lane, once they show a champion.
    pub vs: Option<Record>,
    /// The record beside the lane partner, once they show a champion.
    pub with: Option<Record>,
    /// ARAM: the champion's own record there, to weigh the bench by.
    #[serde(skip)]
    pub abyss_rate: Option<f32>,
}

/// The champion's record with or against one other, across all players.
#[derive(Debug, Clone, Serialize)]
pub struct Record {
    pub name: String,
    /// `None` when the statistics have no such pair.
    pub win_rate: Option<f32>,
    pub games: u32,
}

/// One place in a team, top to bottom as the client lists them.
#[derive(Debug, Clone, Serialize)]
pub struct Seat {
    pub champion: Option<Champ>,
    /// "Top", "Jungle", "Mid", "Bot" or "Support"; empty where the client does not say.
    pub role: String,
    pub you: bool,
    /// The player's support.
    pub support: bool,
    /// One of the two enemies judged to be in the bot lane.
    pub lane: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct TeamView {
    pub mine: Vec<Seat>,
    pub theirs: Vec<Seat>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Verdict {
    pub title: String,
    pub why: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanLine {
    pub title: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub id: u32,
    pub name: String,
    pub image: String,
    pub cost: u32,
}

/// One place in the build and what can fill it.
#[derive(Debug, Clone, Serialize)]
pub struct Slot {
    /// "Fourth item" and so on.
    pub label: String,
    pub options: Vec<SlotOption>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SlotOption {
    pub item: Item,
    /// Percentages; `None` when the statistics do not list the item here.
    pub win_rate: Option<u32>,
    pub pick_rate: Option<u32>,
    pub games: u32,
    /// Whose numbers these are: the largest sample.
    pub source: String,
    /// Sources that say something else, and who picked it by hand.
    pub notes: Vec<String>,
    /// The one in this game's order.
    pub here: bool,
    /// When to take it, or for this game's item, why.
    pub when: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Skill {
    pub key: String,
    pub name: String,
    /// Empty until the icon's file is known.
    pub image: String,
}

/// Something the best players take, and in how many of their games, in percent.
#[derive(Debug, Clone, Serialize)]
pub struct Share {
    pub icon: Icon,
    pub share: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct TopView {
    pub games: u32,
    pub win_rate: u32,
    /// Most common first.
    pub items: Vec<Share>,
    pub keystones: Vec<Share>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BuildView {
    pub champion: Champ,
    pub starter: Vec<Item>,
    pub order: Vec<Item>,
    pub slots: Vec<Slot>,
    /// What the best players of the champion build.
    pub top: Option<TopView>,
    /// Games behind the core items.
    pub games: u32,
    /// Why the order differs from the usual one.
    pub notes: Vec<String>,
    /// "ai" or "data".
    pub source: String,
    pub max_order: Vec<Skill>,
    /// The order is of upgrades, not of abilities (Aphelios).
    pub upgrade: bool,
}

/// What kind of damage the enemies shown deal.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct DamageSplit {
    pub physical: u32,
    pub magic: u32,
    pub mixed: u32,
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
    /// The opponent in a lane of one.
    pub opponent: Option<Champ>,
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

/// A rune page worth choosing, and what it is best at.
#[derive(Debug, Clone, Serialize)]
pub struct RuneCandidate {
    pub label: String,
    pub keystone: Icon,
    pub secondary_tree: Icon,
    /// Runes the page on screen does not have.
    pub other: Vec<String>,
    pub numbers: String,
    /// The page on screen.
    pub here: bool,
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
    /// Every rune of the two trees, for showing the page whole. Keystones first.
    pub primary_rows: Vec<Vec<Icon>>,
    pub secondary_rows: Vec<Vec<Icon>>,
    pub source: String,
    pub reason: Option<String>,
    /// A summoner spell worth thinking about; Apply does not set it.
    pub spell_note: Option<String>,
    /// Empty unless there is more than one.
    pub candidates: Vec<RuneCandidate>,
    pub games: u32,
    pub frozen: bool,
    pub applied: bool,
    pub applying: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct View {
    /// The player's skin as a picture, e.g. "splash/Jinx_4".
    pub art: Option<String>,
    /// "waiting", "quiet", "in_game" or "select".
    pub status: String,
    /// "rift", "aram" or "mayhem", in champion select.
    pub mode: String,
    /// "adc", "support", "mid", "top" or "jungle", in champion select.
    pub role: String,
    /// Mayhem only, where there is no rune page to carry the spells.
    pub spells: Vec<Icon>,
    /// Mayhem only.
    pub augments: Vec<crate::stats::Augment>,
    pub message: Option<String>,
    pub notices: Vec<String>,
    pub patch: String,
    pub pick: PickView,
    pub support: SupportView,
    pub lane: LaneView,
    pub runes: Option<RunesView>,
    pub team: TeamView,
    pub verdict: Option<Verdict>,
    pub plan: Vec<PlanLine>,
    pub watch_out: Vec<crate::live::WatchView>,
    pub build: Option<BuildView>,
    pub damage: Option<DamageSplit>,
    /// Help during the game; `None` while every live switch is off.
    pub live: Option<crate::live::LiveView>,
    /// Games behind the main suggestion.
    pub games: u32,
    pub low_data: bool,
}
