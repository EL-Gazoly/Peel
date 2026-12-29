//! What differs between the five positions, kept in one place.

#[derive(Debug, PartialEq, Eq)]
pub struct Role {
    pub name: &'static str,
    /// How it is said to the player.
    pub label: &'static str,
    /// The League client's name for the position.
    pub position: &'static str,
    /// OP.GG's name for it.
    pub stats_position: &'static str,
    /// The lane partner who gets a suggestion, by client position.
    pub partner_position: Option<&'static str>,
    /// Allies whose record beside the champion counts.
    pub allies: &'static [&'static str],
}

pub const ADC: Role = Role {
    name: "adc",
    label: "ADC",
    position: "bottom",
    stats_position: "adc",
    partner_position: Some("utility"),
    allies: &["utility"],
};
pub const SUPPORT: Role = Role {
    name: "support",
    label: "support",
    position: "utility",
    stats_position: "support",
    partner_position: Some("bottom"),
    allies: &["bottom"],
};
pub const MID: Role = Role {
    name: "mid",
    label: "mid",
    position: "middle",
    stats_position: "mid",
    partner_position: None,
    allies: &["jungle"],
};
pub const TOP: Role = Role {
    name: "top",
    label: "top",
    position: "top",
    stats_position: "top",
    partner_position: None,
    allies: &["jungle"],
};
pub const JUNGLE: Role = Role {
    name: "jungle",
    label: "jungle",
    position: "jungle",
    stats_position: "jungle",
    partner_position: None,
    allies: &["middle", "top"],
};

pub const ALL: [&Role; 5] = [&ADC, &SUPPORT, &MID, &TOP, &JUNGLE];

impl Default for &'static Role {
    fn default() -> Self {
        &ADC
    }
}

impl Role {
    pub fn named(name: &str) -> Option<&'static Role> {
        ALL.into_iter().find(|r| r.name == name)
    }

    pub fn at(position: &str) -> Option<&'static Role> {
        ALL.into_iter().find(|r| r.position == position)
    }

    /// The client's position, or the player's usual role where it gives none.
    pub fn of(position: Option<&str>, usual: &str) -> &'static Role {
        position
            .and_then(Role::at)
            .or_else(|| Role::named(usual))
            .unwrap_or(&ADC)
    }

    /// Bot lane: two players against two.
    pub fn duo(&self) -> bool {
        self.partner_position.is_some()
    }

    pub fn partner(&self) -> Option<&'static Role> {
        self.partner_position.and_then(Role::at)
    }
}
