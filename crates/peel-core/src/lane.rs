//! Which enemies are in the player's lane. The client usually does not say.

use crate::{
    catalog::Catalog,
    draft::Player,
    role::{Role, ADC, SUPPORT},
    traits::Traits,
};

/// The player's own correction of the guess.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Correction {
    pub adc: Option<u32>,
    pub support: Option<u32>,
    /// The opponent in a lane of one.
    pub solo: Option<u32>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Lane {
    /// Whose lane this is.
    pub role: &'static Role,
    pub solo: Option<u32>,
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
    lane.support = fixed_support.or_else(|| labelled(SUPPORT.position));
    if lane.support.is_none() {
        lane.support = best(false, lane.adc);
        lane.guessed |= lane.support.is_some();
    }
    lane
}

impl Lane {
    /// The enemy the player is matched against.
    pub fn opponent(&self) -> Option<u32> {
        match self.role.name {
            "adc" => self.adc,
            "support" => self.support,
            _ => self.solo,
        }
    }
}

/// Below this share of its games in a position, a champion is not taken to be there.
const RARE: f32 = 0.2;

/// The enemy in a lane of one: labelled, named by the player, else the visible one that
/// `shares` (champion, share of its games spent in this position) puts there most.
pub fn solo(
    theirs: &[Player],
    catalog: &Catalog,
    role: &'static Role,
    shares: &[(String, f32)],
    fix: &Correction,
) -> Lane {
    let visible = || theirs.iter().filter_map(|p| p.champion_id);
    let mut lane = Lane {
        role,
        ..Lane::default()
    };
    lane.solo = fix
        .solo
        .filter(|&id| visible().any(|v| v == id))
        .or_else(|| {
            theirs
                .iter()
                .find(|p| p.position.as_deref() == Some(role.position))
                .and_then(|p| p.champion_id)
        });
    if lane.solo.is_none() {
        let share = |id: u32| {
            let name = crate::name_key(&catalog.champion(id)?.name);
            shares
                .iter()
                .find(|(c, _)| crate::name_key(c) == name)
                .map(|s| s.1)
                .filter(|&s| s >= RARE)
        };
        lane.solo = visible()
            .filter_map(|id| Some((id, share(id)?)))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id);
        lane.guessed = lane.solo.is_some();
    }
    lane
}
