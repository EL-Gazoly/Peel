//! The item order: the most played build, adjusted to the game in front of the player.

use crate::{
    live::{
        feed,
        items::{self, ItemBook, ARMOUR_PENETRATION},
    },
    role::{Role, ADC, SUPPORT},
    stats::{cautious, percent, Choice, ItemBuild, SiteBuild, ENOUGH_GAMES},
    traits::{Style, Traits},
    view::{Item, Slot, SlotOption},
};

/// Slots 0 to 5; the trinket has its own.
const SLOTS: usize = 6;
/// An item at or above this price counts as finished.
pub(crate) const FINISHED: u32 = 2000;

/// What a champion is built as, which decides the items that answer an enemy.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Kit {
    #[default]
    Marksman,
    Fighter,
    Mage,
    Tank,
    Enchanter,
    /// Not in the traits table: the statistics' items only.
    Unknown,
}

impl Kit {
    /// Every ADC is built as a marksman; elsewhere it goes by what the champion is.
    pub fn of(role: &Role, traits: Option<&crate::traits::Trait>) -> Kit {
        if role == &ADC {
            return Kit::Marksman;
        }
        let Some(t) = traits else {
            return Kit::Unknown;
        };
        let support = role == &SUPPORT;
        if t.front >= 3 || (support && t.front >= 2) {
            Kit::Tank
        } else if t.magic == 2 {
            if support && matches!(t.style, Style::Sustain | Style::Utility) {
                Kit::Enchanter
            } else {
                Kit::Mage
            }
        } else if t.adc && t.magic == 0 {
            Kit::Marksman
        } else {
            Kit::Fighter
        }
    }

    /// Against: healing, divers, crowd control, magic burst.
    fn answers(self) -> [Option<u32>; 4] {
        match self {
            Kit::Marksman => [MORTAL_REMINDER, GUARDIAN_ANGEL, MERCURIAL, MAW].map(Some),
            Kit::Fighter => [Some(CHAINSWORD), Some(DEATHS_DANCE), None, Some(MAW)],
            Kit::Mage => [Some(MORELLOS), Some(ZHONYAS), None, None],
            Kit::Tank => [Some(THORNMAIL), Some(RANDUINS), None, Some(FORCE_OF_NATURE)],
            Kit::Enchanter => [Some(MORELLOS), None, Some(MIKAELS), None],
            Kit::Unknown => [None; 4],
        }
    }

    /// What the rules may bring in beyond the statistics' own lists.
    pub(crate) fn counters(self) -> Vec<u32> {
        let mut ids: Vec<u32> = self.answers().into_iter().flatten().collect();
        if self == Kit::Marksman {
            // Against health, against burst, and to heal: for Claude to choose from.
            ids.extend([BLADE_OF_THE_RUINED_KING, SHIELDBOW, BLOODTHIRSTER]);
            ids.push(LORD_DOMINIKS);
        }
        ids
    }
}
const MORTAL_REMINDER: u32 = 3033;
const LORD_DOMINIKS: u32 = 3036;
const MAW: u32 = 3156;
const MERCURIAL: u32 = 3139;
const GUARDIAN_ANGEL: u32 = 3026;
const CHAINSWORD: u32 = 6609;
const DEATHS_DANCE: u32 = 6333;
const MORELLOS: u32 = 3165;
const ZHONYAS: u32 = 3157;
const THORNMAIL: u32 = 3075;
const RANDUINS: u32 = 3143;
const FORCE_OF_NATURE: u32 = 4401;
const MIKAELS: u32 = 3222;
const BLADE_OF_THE_RUINED_KING: u32 = 3153;
const SHIELDBOW: u32 = 6673;
const BLOODTHIRSTER: u32 = 3072;

/// Who in the enemy team calls for a change, by name.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Threats {
    /// Whose items these threats call for.
    pub kit: Kit,
    pub healer: Option<String>,
    /// Stacking armour.
    pub armoured: Option<String>,
    /// Fed, and deals magic damage.
    pub magic: Option<String>,
    /// Fed, with heavy crowd control.
    pub control: Option<String>,
    /// Fed, and reaches the back line.
    pub diver: Option<String>,
    /// Fed, and deals physical damage from where they stand.
    pub physical: Option<String>,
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
    /// Its parts still to buy, the one that helps most now first.
    pub parts: Vec<u32>,
    /// The first trip home: what the gold in hand should become. Empty at other times.
    pub first_buy: Vec<u32>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Build {
    pub starter: Vec<u32>,
    pub steps: Vec<Step>,
    pub next: Option<Next>,
    /// What the player's own purchases changed, in one line each.
    pub notes: Vec<String>,
}

fn step(id: u32) -> Step {
    Step {
        id,
        owned: false,
        reason: None,
        alternative: None,
    }
}

/// What the enemy champions call for by what they are, before anything happens.
pub fn team_threats(traits: &Traits, enemies: &[String]) -> Threats {
    let team: Vec<_> = enemies
        .iter()
        .filter_map(|name| Some((name, traits.get(name)?)))
        .collect();
    let first = |wanted: &dyn Fn(&crate::traits::Trait) -> bool| {
        team.iter()
            .find(|(_, t)| wanted(t))
            .map(|(name, _)| (*name).clone())
    };
    let tanks = team.iter().filter(|(_, t)| t.front >= 2).count();
    let diver = first(&|t| t.dive == 3 && t.magic == 0);
    Threats {
        kit: Kit::default(),
        // A tank that wins long lanes is not thereby a healer.
        healer: first(&|t| t.style == Style::Sustain && t.front < 3),
        armoured: first(&|t| t.front == 3).filter(|_| tanks >= 2),
        // One defensive item from the draft is enough.
        // A tank or an engage support that reaches you is no burst threat.
        magic: first(&|t| {
            t.dive >= 2 && t.magic == 2 && t.front < 2 && !(t.support && t.engage == 3)
        })
        .filter(|_| diver.is_none()),
        diver,
        control: None,
        physical: None,
    }
}

/// The order as champion select shows it.
pub fn draft_order(
    book: &ItemBook,
    data: &ItemBuild,
    threats: &Threats,
    chosen: &[(u32, String)],
) -> Vec<Step> {
    plan(book, data, &[], 0.0, threats, false, chosen).steps
}

/// What an item is for, in the words the screens use.
fn purpose(book: &ItemBook, id: u32) -> Option<&'static str> {
    let item = book.get(id)?;
    Some(if item.wounds {
        "Against healing."
    } else if [MERCURIAL, MIKAELS].contains(&id) {
        "Against heavy crowd control."
    } else if ARMOUR_PENETRATION.contains(&id) {
        "Against two or more tanks."
    } else if item.has_tag("MagicPenetration") {
        "Against magic resistance."
    } else if item.has_tag("SpellBlock") {
        "Against magic damage."
    } else if item.has_tag("Armor") {
        "Against physical damage."
    } else if item.has_tag("LifeSteal") {
        "To heal in long fights."
    } else {
        return None;
    })
}

fn option(
    book: &ItemBook,
    id: u32,
    known: Option<(&str, &Choice)>,
    here: bool,
    when: Option<String>,
) -> Option<SlotOption> {
    let item = book.get(id)?;
    Some(SlotOption {
        item: Item {
            id,
            name: item.name.clone(),
            image: format!("item/{id}"),
            cost: item.total,
        },
        win_rate: known.map(|(_, c)| percent(c.wins, c.games)),
        pick_rate: known
            .filter(|(_, c)| c.picked > 0.0)
            .map(|(_, c)| (c.picked * 100.0).round() as u32),
        games: known.map_or(0, |(_, c)| c.games),
        source: known.map_or_else(String::new, |(source, _)| source.to_owned()),
        notes: Vec::new(),
        here,
        when,
    })
}

/// What the numbers can say for a page or an item.
pub const OVERALL: &str = "Most played overall";
pub const PLAYED: &str = "Most played in this matchup";
pub const WINS: &str = "Wins this matchup most";
pub const RECOMMENDED: &str = "Recommended by U.GG";

/// "Most played overall, wins this matchup most".
pub fn labels(all: &[&str]) -> String {
    let joined = all.join(", ");
    [OVERALL, PLAYED, WINS, RECOMMENDED]
        .iter()
        .fold(joined, |text, label| {
            let (first, rest) = label.split_at(1);
            let inside = format!(", {}{rest}", first.to_lowercase());
            text.replace(&format!(", {label}"), &inside)
        })
}

/// The first item until it is bought: the usual one, the one most played against this
/// opponent and the one that wins most against them.
pub fn first_item(
    book: &ItemBook,
    listed: &[Choice],
    data: &ItemBuild,
    steps: &[Step],
    opponent: &str,
) -> Option<Slot> {
    let here = steps.iter().find(|s| !book.is_boots(s.id))?;
    if here.owned {
        return None;
    }
    let trusted: Vec<&Choice> = listed
        .iter()
        .filter(|c| c.games >= ENOUGH_GAMES && book.get(c.id).is_some_and(|i| i.total >= FINISHED))
        .collect();
    let score = |c: &&&Choice| cautious(c.wins, c.games);
    let played = trusted.iter().max_by_key(|c| c.games)?.id;
    let wins = trusted
        .iter()
        .max_by(|a, b| score(a).total_cmp(&score(b)))?
        .id;
    let best_at = [
        (data.core.first().copied(), OVERALL),
        (Some(played), PLAYED),
        (Some(wins), WINS),
    ];
    let mut ids: Vec<u32> = vec![here.id];
    for id in best_at.iter().filter_map(|(id, _)| *id) {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    let options = ids
        .into_iter()
        .filter_map(|id| {
            let labels: Vec<&str> = best_at
                .iter()
                .filter(|(best, _)| *best == Some(id))
                .map(|(_, label)| *label)
                .collect();
            let when = if labels.is_empty() {
                here.reason.clone()
            } else {
                Some(format!("{}.", self::labels(&labels)))
            };
            let known = trusted.iter().find(|c| c.id == id).map(|&c| (OPGG, c));
            option(book, id, known, id == here.id, when)
        })
        .collect();
    Some(Slot {
        label: format!("First item against {opponent}"),
        options,
    })
}

/// The slots as Claude reads them: every candidate by id, with its numbers and condition.
pub fn describe(slots: &[Slot]) -> String {
    let option = |o: &SlotOption| {
        let mut said: Vec<String> = Vec::new();
        if let Some(rate) = o.win_rate {
            let games = crate::picks::thousands(o.games);
            said.push(format!("{}: {rate}% won, {games} games", o.source));
        }
        said.extend(o.pick_rate.map(|p| format!("{p}% build it here")));
        said.extend(o.notes.iter().cloned());
        said.extend(o.when.clone());
        if o.here {
            said.push("in the usual order".into());
        }
        format!("- {} {} ({})", o.item.id, o.item.name, said.join("; "))
    };
    slots
        .iter()
        .map(|slot| {
            let options: Vec<String> = slot.options.iter().map(option).collect();
            format!("{}:\n{}\n", slot.label, options.join("\n"))
        })
        .collect()
}

/// Options shown for one slot.
const SHOWN_OPTIONS: usize = 4;
const OPGG: &str = "OP.GG";
/// Win rates this many points apart are a disagreement worth showing.
const APART: u32 = 2;

/// A site's list for the `place`th item after three finished ones. Sites count boots as
/// one of them and OP.GG does not; all of them count the support quest's item.
fn listed_at<'a>(book: &ItemBook, build: &'a SiteBuild, place: usize) -> &'a [Choice] {
    let finished = build.core.iter().filter(|&&id| !book.is_boots(id)).count();
    let skipped = 3_usize.saturating_sub(finished);
    build.lists.get(skipped + place).map_or(&[], Vec::as_slice)
}

/// The slots after the core that are still to buy, each with this game's item first
/// and the others the statistics have enough games for.
pub fn options(
    book: &ItemBook,
    data: &ItemBuild,
    sites: &[(&str, &SiteBuild)],
    steps: &[Step],
    held: &[u32],
) -> Vec<Slot> {
    let finished = |id: u32| book.get(id).is_some_and(|i| i.total >= FINISHED);
    let bought = held
        .iter()
        .filter(|&&id| finished(id) && !book.is_boots(id))
        .count();
    let to_buy: Vec<&Step> = steps
        .iter()
        .filter(|s| !s.owned && !book.is_boots(s.id))
        .collect();
    let labels = ["Fourth item", "Fifth item", "Sixth item"];
    let mut slots = Vec::new();
    for (i, label) in labels.iter().enumerate() {
        let sources: Vec<(&str, &[Choice])> =
            std::iter::once((OPGG, data.slots.get(i).map_or(&[][..], Vec::as_slice)))
                .chain(sites.iter().map(|(name, s)| (*name, listed_at(book, s, i))))
                .collect();
        // The place in the order, counting what is bought: 3 is the fourth item.
        let Some(ahead) = (3 + i).checked_sub(bought) else {
            continue;
        };
        let here = to_buy.get(ahead);
        // What the rest of the order and the bag rule out.
        let others: Vec<u32> = steps
            .iter()
            .map(|s| s.id)
            .filter(|id| here.is_none_or(|h| h.id != *id))
            .chain(held.iter().copied())
            .collect();
        let condition = |id: u32| purpose(book, id).map(str::to_owned);
        // Every source's numbers for an item, the largest sample first.
        let numbers = |id: u32| {
            let mut found: Vec<(&str, &Choice)> = sources
                .iter()
                .flat_map(|(name, list)| list.iter().map(move |c| (*name, c)))
                .filter(|(_, c)| c.id == id && c.games >= ENOUGH_GAMES)
                .collect();
            found.sort_by_key(|(_, c)| std::cmp::Reverse(c.games));
            found
        };
        let build = |id: u32, here: bool, when: Option<String>| {
            let known = numbers(id);
            let best = known.first().copied();
            let mut made = option(book, id, best, here, when)?;
            // Only OP.GG says how often it is built.
            made.pick_rate = known
                .iter()
                .find(|(_, c)| c.picked > 0.0)
                .map(|(_, c)| (c.picked * 100.0).round() as u32);
            let rate = |c: &Choice| percent(c.wins, c.games);
            let differs =
                |c: &Choice| best.is_some_and(|(_, b)| rate(b).abs_diff(rate(c)) >= APART);
            made.notes = known
                .iter()
                .skip(1)
                .filter(|(_, c)| differs(c))
                .map(|(name, c)| {
                    let games = crate::picks::thousands(c.games);
                    format!("{name}: {}% won, {games} games", rate(c))
                })
                .collect();
            let by_hand = sources
                .iter()
                .filter(|(_, list)| list.iter().any(|c| c.id == id && c.games == 0));
            made.notes
                .extend(by_hand.map(|(name, _)| format!("Picked by hand on {name}")));
            Some(made)
        };
        let first = here.and_then(|s| {
            let when = s.reason.clone().or_else(|| condition(s.id));
            build(s.id, true, when)
        });
        let mut ids: Vec<u32> = Vec::new();
        for c in sources.iter().flat_map(|(_, list)| list.iter()) {
            if c.games >= ENOUGH_GAMES && !ids.contains(&c.id) {
                ids.push(c.id);
            }
        }
        let rest = ids
            .into_iter()
            .filter(|id| here.is_none_or(|h| h.id != *id))
            .filter(|&id| !book.owns(id, &others) && !book.conflicts(id, &others))
            .filter_map(|id| build(id, false, condition(id)));
        let options: Vec<SlotOption> = first.into_iter().chain(rest).take(SHOWN_OPTIONS).collect();
        // This game's item alone, without a number, says nothing the order does not.
        if options.iter().any(|o| o.win_rate.is_some()) {
            slots.push(Slot {
                label: (*label).to_owned(),
                options,
            });
        }
    }
    slots
}

/// Claude's order first, then the usual items in whatever room is left.
fn ordered(
    book: &ItemBook,
    data: &ItemBuild,
    held: &[u32],
    slots: usize,
    chosen: &[(u32, String)],
) -> Vec<Step> {
    let mut steps: Vec<Step> = Vec::new();
    for (id, reason) in chosen {
        if steps.len() < slots && fits(book, *id, held, &steps) {
            steps.push(Step {
                reason: Some(reason.clone()).filter(|r| !r.is_empty()),
                ..step(*id)
            });
        }
    }
    for usual in usual(book, data, held, slots) {
        let boots_there = book.is_boots(usual.id) && steps.iter().any(|s| book.is_boots(s.id));
        if steps.len() < slots && !boots_there && fits(book, usual.id, held, &steps) {
            steps.push(usual);
        }
    }
    steps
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
    // What it is wanted for, in `ItemBook::jobs`' words.
    job: &str,
    reason: String,
) {
    if book.get(id).is_none() || book.owns(id, held) || book.conflicts(id, held) {
        return;
    }
    // Something bought already does this.
    if finished(book, held).any(|h| book.jobs(h).contains(&job)) {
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

fn adjust(
    book: &ItemBook,
    data: &ItemBuild,
    steps: &mut Vec<Step>,
    held: &[u32],
    threats: &Threats,
) {
    let marksman = threats.kit == Kit::Marksman;
    let [anti_heal, anti_dive, cleanse, anti_magic] = threats.kit.answers();
    // A marksman build whose statistics never pierce armour is not one to force it on.
    let pierces = [&data.core, &data.fourth, &data.fifth, &data.sixth]
        .into_iter()
        .flatten()
        .any(|id| ARMOUR_PENETRATION.contains(id));
    // The fourth and fifth places are where builds flex; fill from the later one
    // so two threats do not overwrite each other.
    let free = |steps: &[Step]| {
        (4..SLOTS.min(steps.len()))
            .find(|&i| !steps[i].owned && steps[i].reason.is_none())
            .unwrap_or(steps.len())
    };
    // Someone ahead comes before a reason Claude gave earlier.
    let given: Vec<u32> = steps
        .iter()
        .filter(|s| s.reason.is_some())
        .map(|s| s.id)
        .collect();
    let healer = threats.healer.as_ref().filter(|_| pierces || !marksman);
    if let (Some(who), Some(item)) = (healer, anti_heal) {
        let at = free(steps);
        let why = format!("{who} heals a lot: this cuts healing.");
        swap_in(book, steps, held, at, item, "cuts healing", why);
    } else if let Some(who) = threats
        .armoured
        .as_ref()
        // Terminus or the like in the plan already answers armour.
        .filter(|_| {
            marksman && pierces && !steps.iter().any(|s| book.conflicts(LORD_DOMINIKS, &[s.id]))
        })
    {
        let at = free(steps);
        let why = format!("{who} brings armour.");
        swap_in(book, steps, held, at, LORD_DOMINIKS, "pierces armour", why);
        // Against armour it cannot wait: third after the boots.
        if let Some(i) = steps.iter().position(|s| s.id == LORD_DOMINIKS) {
            if i > 3 && !steps[3].owned {
                let item = steps.remove(i);
                steps.insert(3, item);
            }
        }
    }
    // The same item answers both.
    let carry = threats.physical.clone().filter(|_| threats.diver.is_none());
    for (who, id, job, why) in [
        (
            &threats.diver,
            anti_dive,
            "survives burst",
            "can reach you.",
        ),
        (
            &carry,
            anti_dive,
            "survives burst",
            "is ahead and deals physical damage.",
        ),
        (
            &threats.control,
            cleanse,
            "breaks crowd control",
            "holds you down: this breaks it.",
        ),
        (
            &threats.magic,
            anti_magic,
            "blocks magic damage",
            "can burst you with magic.",
        ),
    ] {
        if let (Some(who), Some(id)) = (who, id) {
            let mut at = free(steps);
            if at == steps.len() {
                let earlier = |s: &Step| !s.owned && given.contains(&s.id);
                at = (4..at).rev().find(|&i| earlier(&steps[i])).unwrap_or(at);
            }
            swap_in(book, steps, held, at, id, job, format!("{who} {why}"));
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
    // Claude's order, if it gave one.
    chosen: &[(u32, String)],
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
    let mut steps = ordered(book, data, &held, slots, chosen);
    for step in &mut steps {
        step.owned = book.owns(step.id, &held);
        if boots_unseen && boots(step.id) {
            step.owned = true;
            step.reason =
                Some("Peel cannot see the quest slot, so it takes boots as bought.".into());
        }
    }
    let mut notes = stand_in(book, data, &mut steps, &held);
    adjust(book, data, &mut steps, &held, threats);
    notes.extend(follow_parts(book, data, &mut steps, &held));
    // Finished items bought outside the plan take up room in it.
    let others = held
        .iter()
        .filter(|&&id| {
            book.get(id)
                .is_some_and(|i| i.total >= FINISHED || (boots(id) && i.total > 500))
                && !steps.iter().any(|s| book.owns(s.id, &[id]))
        })
        .count();
    // What is next to buy, boots, and what has a reason against this game go last.
    while steps.len() > slots.saturating_sub(others) {
        let next = steps.iter().position(|s| !s.owned);
        let spare = (0..steps.len())
            .rev()
            .find(|&i| {
                let s = &steps[i];
                !s.owned && s.reason.is_none() && Some(i) != next && !boots(s.id)
            })
            .or_else(|| steps.iter().rposition(|s| !s.owned));
        let Some(spare) = spare else {
            break;
        };
        steps.remove(spare);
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
            parts: parts(book, s.id, &held, threats),
            // Boots in the unseen slot are a buy already made.
            first_buy: if boots_unseen {
                Vec::new()
            } else {
                first_buy(book, s.id, &held, gold, threats)
            },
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
        notes,
    }
}

fn finished<'a>(book: &'a ItemBook, held: &'a [u32]) -> impl Iterator<Item = u32> + 'a {
    let whole = |id: &u32| book.get(*id).is_some_and(|i| i.total >= FINISHED);
    held.iter().copied().filter(whole)
}

/// A finished item from outside the plan stands in for a planned one with the same job.
/// The core stays: it is what the champion is built on.
fn stand_in(book: &ItemBook, data: &ItemBuild, steps: &mut Vec<Step>, held: &[u32]) -> Vec<String> {
    let mut notes = Vec::new();
    for bought in finished(book, held) {
        if book.is_boots(bought) || steps.iter().any(|s| book.owns(s.id, &[bought])) {
            continue;
        }
        let jobs = book.jobs(bought);
        // Only an item with nothing more to give than what is bought.
        let same = |s: &Step| {
            let wanted = book.jobs(s.id);
            (!s.owned && !data.core.contains(&s.id) && wanted.iter().all(|j| jobs.contains(j)))
                .then(|| wanted.first().copied())
                .flatten()
        };
        let found = steps
            .iter()
            .enumerate()
            .find_map(|(i, s)| Some((i, same(s)?)));
        if let Some((i, job)) = found {
            let gone = steps.remove(i);
            notes.push(format!(
                "{} is left out: your {} also {job}.",
                name(book, gone.id),
                name(book, bought)
            ));
        }
    }
    notes
}

/// Cheaper parts go into too many items to mean anything.
const TELLING_PART: u32 = 600;

/// The item the held parts point to, moved to be next. Nothing moves when it is unclear.
fn follow_parts(
    book: &ItemBook,
    data: &ItemBuild,
    steps: &mut Vec<Step>,
    held: &[u32],
) -> Option<String> {
    let at = steps.iter().position(|s| !s.owned)?;
    let parts: Vec<u32> = held
        .iter()
        .copied()
        .filter(|&id| {
            !book.is_boots(id)
                && book
                    .get(id)
                    .is_some_and(|i| (TELLING_PART..FINISHED).contains(&i.total))
        })
        .collect();
    let used = |id: u32| parts.iter().filter(|&&p| book.builds_into(p, id)).count();
    let options = data.slots.iter().flatten();
    let options = options.filter(|c| c.games >= ENOUGH_GAMES).map(|c| c.id);
    let mut ids: Vec<u32> = Vec::new();
    for id in steps
        .iter()
        .filter(|s| !s.owned)
        .map(|s| s.id)
        .chain(options)
    {
        if !ids.contains(&id) && !book.owns(id, held) && !book.conflicts(id, held) {
            ids.push(id);
        }
    }
    let most = ids.iter().map(|&id| used(id)).max().filter(|&n| n > 0)?;
    // What is planned wins a tie only over items that could not be bought as well.
    let (planned, others): (Vec<u32>, Vec<u32>) = ids
        .into_iter()
        .filter(|&id| used(id) == most)
        .partition(|&id| steps.iter().any(|s| s.id == id));
    let id = match (planned.as_slice(), others.as_slice()) {
        (&[id], others) if others.iter().all(|&o| book.conflicts(id, &[o])) => id,
        (&[], &[id]) => id,
        _ => return None,
    };
    if id == steps[at].id {
        return None;
    }
    let holding: Vec<String> = parts
        .iter()
        .filter(|&&p| book.builds_into(p, id))
        .map(|&p| name(book, p))
        .collect();
    let moved = match steps.iter().position(|s| s.id == id) {
        Some(i) => steps.remove(i),
        None => {
            steps.retain(|s| s.owned || !book.conflicts(id, &[s.id]));
            step(id)
        }
    };
    steps.insert(at.min(steps.len()), moved);
    Some(format!(
        "{} is next: you hold {}.",
        name(book, id),
        holding.join(" and ")
    ))
}

fn name(book: &ItemBook, id: u32) -> String {
    book.get(id).map_or_else(String::new, |i| i.name.clone())
}

/// A part this dear is worth a trip home by itself.
pub(crate) const WORTH_A_TRIP: u32 = 800;

/// The owner's table of first buys (`docs/superpowers/reference/ad-first-back.md`), for every AD
/// champion but tanks: Long Sword, Cull, Refillable Potion and Boots.
const FIRST_BUYS: [&[u32]; 9] = [
    &[1036],
    &[CULL],
    &[1036, 2031],
    &[CULL, 2031],
    &[1001, 1036],
    &[1036, 1036],
    &[CULL, 1001],
    &[CULL, 1036],
    &[1036, 1036, 2031],
];
/// Its rows for one first item: (the item, the part). Pickaxe and B. F. Sword.
const FIRST_BUYS_FOR: [(u32, u32); 2] = [(2523, 1037), (3032, 1038)];
/// Not part of any recipe, but a first buy all the same.
const CULL: u32 = 1083;

/// The best row the gold covers on the first trip home. Empty when the usual rule decides.
fn first_buy(book: &ItemBook, next: u32, held: &[u32], gold: f32, threats: &Threats) -> Vec<u32> {
    let attack = book.get(next).is_some_and(|i| i.has_tag("Damage"));
    let finished = |h: u32| book.value(&[h]) >= FINISHED;
    let bought = held
        .iter()
        .any(|&h| h == CULL || book.is_part(h) || finished(h));
    if threats.kit == Kit::Tank || !attack || bought {
        return Vec::new();
    }
    let affords = |id: u32| book.get(id).is_some_and(|i| gold >= i.total as f32);
    let worth = |id: u32| affords(id) && book.value(&[id]) >= WORTH_A_TRIP;
    let parts = parts(book, next, held, threats);
    // A part that answers this game jumps the queue.
    if parts
        .iter()
        .any(|&p| affords(p) && answers(book, p, threats))
    {
        return Vec::new();
    }
    if let Some(&(_, part)) = FIRST_BUYS_FOR
        .iter()
        .find(|(item, part)| *item == next && affords(*part))
    {
        return vec![part];
    }
    // Above the table's rows, a real part is worth more.
    let top = book.value(FIRST_BUYS[FIRST_BUYS.len() - 1]);
    if gold > top as f32 && parts.iter().any(|&p| worth(p)) {
        return Vec::new();
    }
    FIRST_BUYS
        .iter()
        .filter(|row| gold >= book.value(row) as f32)
        .max_by_key(|row| book.value(row))
        .map_or_else(Vec::new, |row| row.to_vec())
}

/// Whether `part` answers something in this game.
fn answers(book: &ItemBook, part: u32, threats: &Threats) -> bool {
    let jobs = book.jobs(part);
    let armour = book.get(part).is_some_and(|i| i.has_tag("Armor"));
    (threats.healer.is_some() && jobs.contains(&"cuts healing"))
        || (threats.armoured.is_some() && jobs.contains(&"pierces armour"))
        || (threats.magic.is_some() && jobs.contains(&"blocks magic damage"))
        || (threats.control.is_some() && jobs.contains(&"breaks crowd control"))
        || (threats.diver.is_some() || threats.physical.is_some()) && armour
}

/// The parts of `id` still to buy, best first: one that answers this game, then the listed
/// ones, then the dearest. That puts critical strike, weak alone and cheapest, last.
fn parts(book: &ItemBook, id: u32, held: &[u32], threats: &Threats) -> Vec<u32> {
    let Some(item) = book.get(id) else {
        return Vec::new();
    };
    let order = first_parts(&item.name);
    let mut left: Vec<&items::Item> = item
        .from
        .iter()
        .filter(|part| !held.contains(part))
        .filter_map(|&part| book.get(part))
        .collect();
    left.sort_by_key(|part| {
        let listed = order.iter().position(|n| *n == part.name);
        (
            !answers(book, part.id, threats),
            listed.unwrap_or(order.len()),
            std::cmp::Reverse(part.total),
        )
    });
    let mut ids: Vec<u32> = left.iter().map(|p| p.id).collect();
    ids.dedup();
    ids
}

/// The rows of `data/components.csv`: which parts of an item to buy first.
fn first_parts(item: &str) -> Vec<&'static str> {
    include_str!("../../data/components.csv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split(',').map(str::trim).collect::<Vec<_>>())
        .find(|row| row.first() == Some(&item))
        .map_or_else(Vec::new, |row| row[1..].to_vec())
}

/// The cheapest held item that the plan has no use for.
fn spare(book: &ItemBook, held: &[u32], steps: &[Step]) -> Option<u32> {
    held.iter()
        .copied()
        .filter(|&id| !steps.iter().any(|s| book.owns(s.id, &[id])))
        .min_by_key(|&id| book.get(id).map_or(0, |i| i.total))
}
