//! The item order: the most played build, adjusted to the game in front of the player.

use crate::{
    live::{feed, items::ItemBook},
    stats::ItemBuild,
};

/// Slots 0 to 5; the trinket has its own.
const SLOTS: usize = 6;
/// An item at or above this price counts as finished.
const FINISHED: u32 = 2000;

const MORTAL_REMINDER: u32 = 3033;
const LORD_DOMINIKS: u32 = 3036;
const MAW: u32 = 3156;
const MERCURIAL: u32 = 3139;
const GUARDIAN_ANGEL: u32 = 3026;

/// Who in the enemy team calls for a change, by name.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Threats {
    pub healer: Option<String>,
    /// Stacking armour.
    pub armoured: Option<String>,
    /// Fed, and deals magic damage.
    pub magic: Option<String>,
    /// Fed, with heavy crowd control.
    pub control: Option<String>,
    /// Fed, and reaches the back line.
    pub diver: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub id: u32,
    pub owned: bool,
    /// Why this differs from the usual build.
    pub reason: Option<String>,
    /// The usual choice it displaced.
    pub alternative: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Next {
    pub id: u32,
    pub cost_left: u32,
    /// What to sell first when there is no room.
    pub sell: Option<u32>,
    pub affordable: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Build {
    pub starter: Vec<u32>,
    pub steps: Vec<Step>,
    pub next: Option<Next>,
}

fn step(id: u32) -> Step {
    Step {
        id,
        owned: false,
        reason: None,
        alternative: None,
    }
}

/// Whether `id` can join what is owned and already planned.
fn fits(book: &ItemBook, id: u32, held: &[u32], steps: &[Step]) -> bool {
    let planned: Vec<u32> = steps.iter().map(|s| s.id).collect();
    book.get(id).is_some()
        && !planned.contains(&id)
        && (book.owns(id, held) || (!book.conflicts(id, held) && !book.conflicts(id, &planned)))
}

pub(crate) fn usual(book: &ItemBook, data: &ItemBuild, held: &[u32], slots: usize) -> Vec<Step> {
    let mut steps: Vec<Step> = Vec::new();
    let add = |steps: &mut Vec<Step>, choices: &[u32]| {
        if let Some(&id) = choices.iter().find(|&&id| fits(book, id, held, steps)) {
            steps.push(step(id));
        }
    };
    let mut core = data.core.iter();
    if let Some(&first) = core.next() {
        add(&mut steps, &[first]);
    }
    add(&mut steps, &data.boots);
    for &id in core {
        add(&mut steps, &[id]);
    }
    for slot in [&data.fourth, &data.fifth, &data.sixth] {
        if steps.len() < slots {
            add(&mut steps, slot);
        }
    }
    steps
}

/// Puts `id` at `at`, keeping the displaced choice as the alternative.
fn swap_in(
    book: &ItemBook,
    steps: &mut Vec<Step>,
    held: &[u32],
    at: usize,
    id: u32,
    reason: String,
) {
    if book.get(id).is_none() || book.owns(id, held) || book.conflicts(id, held) {
        return;
    }
    if let Some(found) = steps.iter_mut().find(|s| s.id == id) {
        found.reason = Some(reason);
        return;
    }
    // A planned item it cannot sit beside gives up its place.
    let clash = steps
        .iter()
        .position(|s| !s.owned && book.conflicts(id, &[s.id]));
    let at = clash.unwrap_or(at);
    let changed = Step {
        reason: Some(reason),
        ..step(id)
    };
    match steps.get(at) {
        Some(old) if !old.owned => {
            let alternative = Some(old.id);
            steps[at] = Step {
                alternative,
                ..changed
            };
        }
        _ => steps.push(changed),
    }
}

fn adjust(book: &ItemBook, steps: &mut Vec<Step>, held: &[u32], threats: &Threats) {
    // The fourth and fifth places are where builds flex; fill from the later one
    // so two threats do not overwrite each other.
    let free = |steps: &[Step]| {
        (4..SLOTS.min(steps.len()))
            .find(|&i| !steps[i].owned && steps[i].reason.is_none())
            .unwrap_or(steps.len())
    };
    if let Some(who) = &threats.healer {
        let at = free(steps);
        let why = format!("{who} heals a lot: this cuts healing.");
        swap_in(book, steps, held, at, MORTAL_REMINDER, why);
    } else if let Some(who) = &threats.armoured {
        let at = free(steps);
        let why = format!("{who} is stacking armour.");
        swap_in(book, steps, held, at, LORD_DOMINIKS, why);
    }
    for (who, id, why) in [
        (&threats.diver, GUARDIAN_ANGEL, "is fed and can reach you."),
        (
            &threats.control,
            MERCURIAL,
            "is fed: this breaks their hold.",
        ),
        (&threats.magic, MAW, "is fed and deals magic damage."),
    ] {
        if let Some(who) = who {
            let at = free(steps);
            swap_in(book, steps, held, at, id, format!("{who} {why}"));
        }
    }
}

pub fn plan(
    book: &ItemBook,
    data: &ItemBuild,
    owned: &[feed::Item],
    gold: f32,
    threats: &Threats,
    // Boots are bought, but in the quest slot, which the feed leaves out.
    boots_unseen: bool,
) -> Build {
    let boots = |id: u32| book.is_boots(id);
    // Boots in the quest slot leave all six for other items.
    let slots = SLOTS + usize::from(boots_unseen);
    // Boots count from any slot, should the feed ever report the quest one.
    let held: Vec<u32> = owned
        .iter()
        .filter(|i| (i.slot as usize) < SLOTS || boots(i.id))
        .map(|i| i.id)
        .collect();
    let carried = owned.iter().filter(|i| (i.slot as usize) < SLOTS).count();
    let mut steps = usual(book, data, &held, slots);
    for step in &mut steps {
        step.owned = book.owns(step.id, &held);
        if boots_unseen && boots(step.id) {
            step.owned = true;
            step.reason =
                Some("Peel cannot see the quest slot, so it takes boots as bought.".into());
        }
    }
    adjust(book, &mut steps, &held, threats);
    // Finished items bought outside the plan take up room in it.
    let others = held
        .iter()
        .filter(|&&id| {
            book.get(id)
                .is_some_and(|i| i.total >= FINISHED || (boots(id) && i.total > 500))
                && !steps.iter().any(|s| book.owns(s.id, &[id]))
        })
        .count();
    while steps.len() > slots.saturating_sub(others) && steps.last().is_some_and(|s| !s.owned) {
        steps.pop();
    }
    let next = steps.iter().find(|s| !s.owned).and_then(|s| {
        let room = carried < SLOTS || held.iter().any(|&h| book.builds_into(h, s.id));
        let sell = if room {
            None
        } else {
            Some(spare(book, &held, &steps)?)
        };
        let cost_left = book.cost_left(s.id, &held);
        Some(Next {
            id: s.id,
            cost_left,
            sell,
            affordable: gold >= cost_left as f32,
        })
    });
    Build {
        starter: data
            .starter
            .iter()
            .copied()
            .filter(|&id| book.get(id).is_some())
            .collect(),
        steps,
        next,
    }
}

/// The cheapest held item that the plan has no use for.
fn spare(book: &ItemBook, held: &[u32], steps: &[Step]) -> Option<u32> {
    held.iter()
        .copied()
        .filter(|&id| !steps.iter().any(|s| book.owns(s.id, &[id])))
        .min_by_key(|&id| book.get(id).map_or(0, |i| i.total))
}
