//! Which enemies are in the bot lane. The client usually does not say.

use crate::{catalog::Catalog, draft::Player, role::ADC, traits::Traits};

/// The player's own correction of the guess.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Correction {
    pub adc: Option<u32>,
    pub support: Option<u32>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Lane {
    pub adc: Option<u32>,
    pub support: Option<u32>,
    /// True when either came from guessing rather than labels or the player.
    pub guessed: bool,
}

pub fn guess(theirs: &[Player], catalog: &Catalog, traits: &Traits, fix: &Correction) -> Lane {
    let visible: Vec<&Player> = theirs.iter().filter(|p| p.champion_id.is_some()).collect();
    let present =
        |id: Option<u32>| id.filter(|&id| visible.iter().any(|p| p.champion_id == Some(id)));
    let labelled = |position: &str| {
        visible
            .iter()
            .find(|p| p.position.as_deref() == Some(position))
            .and_then(|p| p.champion_id)
    };
    // How likely a champion is to be in that role: traits first, then Data Dragon's tag.
    let score = |id: u32, adc: bool| -> u8 {
        let Some(champion) = catalog.champion(id) else {
            return 0;
        };
        let tag = if adc { "Marksman" } else { "Support" };
        let tagged = u8::from(champion.tags.first().is_some_and(|t| t == tag));
        let listed = traits
            .get(&champion.name)
            .map_or(0, |t| u8::from(if adc { t.adc } else { t.support }));
        // A champion that is only a support outranks one that can also carry.
        let only = traits
            .get(&champion.name)
            .map_or(0, |t| u8::from(!(if adc { t.support } else { t.adc })));
        listed * (4 + only) + tagged * 2
    };
    let best = |adc: bool, taken: Option<u32>| {
        visible
            .iter()
            .filter_map(|p| p.champion_id)
            .filter(|&id| Some(id) != taken && score(id, adc) > 0)
            .max_by_key(|&id| score(id, adc))
    };
    let mut lane = Lane::default();
    let fixed_support = present(fix.support);
    lane.adc = present(fix.adc).or_else(|| labelled(ADC.position));
    if lane.adc.is_none() {
        lane.adc = best(true, fixed_support);
        lane.guessed |= lane.adc.is_some();
    }
    lane.support = fixed_support.or_else(|| labelled(ADC.partner_position));
    if lane.support.is_none() {
        lane.support = best(false, lane.adc);
        lane.guessed |= lane.support.is_some();
    }
    lane
}
