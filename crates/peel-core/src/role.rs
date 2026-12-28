//! What differs between roles, kept in one place. ADC is the first.

#[derive(Debug)]
pub struct Role {
    pub name: &'static str,
    /// The League client's name for the position.
    pub position: &'static str,
    /// OP.GG's name for it.
    pub stats_position: &'static str,
    /// The lane partner who gets a suggestion.
    pub partner_position: &'static str,
    pub partner_stats_position: &'static str,
}

pub const ADC: Role = Role {
    name: "adc",
    position: "bottom",
    stats_position: "adc",
    partner_position: "utility",
    partner_stats_position: "support",
};
