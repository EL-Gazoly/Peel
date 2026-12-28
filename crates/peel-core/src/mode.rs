//! Which kind of game this is, from the map and the client's name for the mode.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    /// Summoner's Rift, or not said yet.
    #[default]
    Rift,
    Aram,
    Mayhem,
    /// A game Peel does not help with.
    Other,
}

const RIFT: u32 = 11;
const ABYSS: u32 = 12;

impl Mode {
    /// Never by queue id: Mayhem alone has several.
    pub fn of(map: Option<u32>, game_mode: &str) -> Self {
        match (map, game_mode) {
            (None | Some(RIFT), _) => Mode::Rift,
            (Some(ABYSS), "ARAM") => Mode::Aram,
            (Some(ABYSS), "KIWI") => Mode::Mayhem,
            _ => Mode::Other,
        }
    }

    /// Howling Abyss: one lane, champions dealt out.
    pub fn abyss(self) -> bool {
        matches!(self, Mode::Aram | Mode::Mayhem)
    }

    pub fn name(self) -> &'static str {
        match self {
            Mode::Rift => "rift",
            Mode::Aram => "aram",
            Mode::Mayhem => "mayhem",
            Mode::Other => "other",
        }
    }
}

/// What statistics queries say instead of a lane for Howling Abyss games.
pub const ARAM_POSITION: &str = "aram";
