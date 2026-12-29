use peel_core::{
    live::{
        feed::Item,
        items::ItemBook,
        order::{plan, team_threats, Build, Threats},
    },
    stats::ItemBuild,
    traits::Traits,
};

fn book() -> ItemBook {
    ItemBook::parse(include_str!("fixtures/item.json")).unwrap()
}

fn data() -> ItemBuild {
    ItemBuild {
        starter: vec![1055, 2003],
        core: vec![6672, 3085, 3031],
        boots: vec![3006],
        fourth: vec![3036, 3072],
        fifth: vec![3072, 3026],
        sixth: vec![3026],
        games: 500,
    }
}

fn held(ids: &[u32]) -> Vec<Item> {
    ids.iter()
        .enumerate()
        .map(|(slot, &id)| Item {
            id,
            slot: slot as u32,
        })
        .collect()
}

fn run(owned: &[u32], gold: f32, threats: Threats) -> Build {
    plan(&book(), &data(), &held(owned), gold, &threats, false, &[])
}

fn ids(build: &Build) -> Vec<u32> {
    build.steps.iter().map(|s| s.id).collect()
}

#[test]
fn the_full_order_is_core_boots_and_two_more() {
    let build = run(&[], 0.0, Threats::default());
    assert_eq!(ids(&build), [6672, 3006, 3085, 3031, 3036, 3072]);
    assert_eq!(build.starter, [1055, 2003]);
    let next = build.next.unwrap();
    assert_eq!((next.id, next.cost_left, next.sell), (6672, 3000, None));
}

#[test]
fn owned_items_are_skipped_and_their_parts_count() {
    let build = run(&[6672, 3172, 1038], 100.0, Threats::default());
    assert!(
        build.steps[0].owned && build.steps[1].owned,
        "upgraded boots count"
    );
    let next = build.next.unwrap();
    assert_eq!((next.id, next.cost_left), (3085, 2650));
}

#[test]
fn a_clashing_item_is_never_suggested() {
    // The player bought Plated Steelcaps and Mortal Reminder instead.
    let build = run(&[3047, 3033], 0.0, Threats::default());
    assert!(!ids(&build).contains(&3006) && !ids(&build).contains(&3036));
    assert!(build.steps.len() <= 4, "six slots, two already taken");
}

#[test]
fn a_full_inventory_says_what_to_sell() {
    let owned = [6672, 3006, 3085, 3031, 3036, 1055];
    let next = run(&owned, 3000.0, Threats::default()).next.unwrap();
    assert_eq!((next.id, next.sell), (3072, Some(1055)));
    // Building from a held part needs no room.
    let owned = [6672, 3006, 3085, 3031, 3036, 1038];
    assert_eq!(
        run(&owned, 0.0, Threats::default()).next.unwrap().sell,
        None
    );
    // Nothing left to buy.
    let owned = [6672, 3006, 3085, 3031, 3036, 3072];
    assert!(run(&owned, 0.0, Threats::default()).next.is_none());
}

#[test]
fn healing_brings_anti_heal_with_a_reason_and_the_usual_choice() {
    let threats = Threats {
        healer: Some("Aatrox".into()),
        ..Threats::default()
    };
    let build = run(&[], 0.0, threats);
    let step = build.steps.iter().find(|s| s.id == 3033).unwrap();
    assert!(step.reason.as_ref().unwrap().contains("Aatrox"));
    assert_eq!(step.alternative, Some(3036));
    assert!(!ids(&build).contains(&3036), "only one of the two");
}

#[test]
fn fed_enemies_bring_protection_but_not_twice() {
    let magic = Threats {
        magic: Some("Ahri".into()),
        ..Threats::default()
    };
    assert!(ids(&run(&[], 0.0, magic)).contains(&3156));
    let burst = Threats {
        diver: Some("Zed".into()),
        ..Threats::default()
    };
    let build = run(&[], 0.0, burst.clone());
    assert_eq!(build.steps[4].id, 3026, "before the usual fourth item");
    assert_eq!(build.steps.iter().filter(|s| s.id == 3026).count(), 1);
    // Already owned: nothing to add.
    assert_eq!(
        run(&[3026], 0.0, burst)
            .steps
            .iter()
            .filter(|s| s.id == 3026)
            .count(),
        0
    );
}

#[test]
fn items_the_cache_does_not_know_are_left_out() {
    let mut build = data();
    build.core = vec![123_456, 3031];
    let plan = plan(&book(), &build, &[], 0.0, &Threats::default(), false, &[]);
    assert!(!ids(&plan).contains(&123_456));
}

#[test]
fn the_quest_slot_leaves_room_for_one_more_item() {
    let mut build_data = data();
    build_data.sixth = vec![3139];
    let owned = held(&[6672, 3085, 3031, 3036, 3072]);
    let build = plan(
        &book(),
        &build_data,
        &owned,
        0.0,
        &Threats::default(),
        true,
        &[],
    );
    let next = build.next.expect("a sixth item");
    assert_eq!((next.id, next.sell), (3139, None));
}

#[test]
fn only_one_armour_penetration_item_is_ever_listed() {
    // Terminus is owned: Lord Dominik's gives up its place.
    for owned in [3302, 3071, 3035] {
        let build = run(&[owned], 0.0, Threats::default());
        if owned != 3035 {
            assert!(!ids(&build).contains(&3036), "{owned} and Lord Dominik's");
        }
    }
    let book = book();
    assert!(book.conflicts(3036, &[3302]) && book.conflicts(3302, &[3036]));
    assert!(
        book.conflicts(3302, &[3035]),
        "Last Whisper does not build into Terminus"
    );
    assert!(
        !book.conflicts(3036, &[3035]),
        "but it does into Lord Dominik's"
    );
}

#[test]
fn the_enemy_team_shapes_the_order_before_a_blow_is_struck() {
    let traits = Traits::builtin();
    let team = |names: &[&str]| {
        let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
        team_threats(&traits, &names)
    };
    // Two tanks: armour penetration comes right after the second core item.
    let tanks = run(&[], 0.0, team(&["Ornn", "Malphite"]));
    assert_eq!(ids(&tanks)[3], 3036);
    assert!(tanks.steps[3].reason.as_deref().unwrap().contains("armour"));
    let healing = team(&["Soraka"]);
    assert_eq!(healing.healer.as_deref(), Some("Soraka"));
    assert_eq!(team(&["Ornn"]).healer, None, "a tank, not a healer");
    assert_eq!(team(&["Zed", "Vi"]).diver.as_deref(), Some("Zed"));
    assert_eq!(team(&["Caitlyn", "Lux"]), Threats::default());
    assert_eq!(
        team(&["Rakan"]),
        Threats::default(),
        "an engage support brings no burst"
    );
    assert_eq!(team(&["Ahri"]).magic.as_deref(), Some("Ahri"));
}

#[test]
fn a_chosen_order_is_followed() {
    let chosen = [(3031, "Crit first.".to_owned()), (3006, String::new())];
    let build = plan(
        &book(),
        &data(),
        &[],
        0.0,
        &Threats::default(),
        false,
        &chosen,
    );
    assert_eq!(ids(&build)[..2], [3031, 3006]);
    assert_eq!(build.steps[0].reason.as_deref(), Some("Crit first."));
    assert_eq!(build.steps[1].reason, None);
    assert_eq!(build.steps.len(), 6, "the usual items fill what is left");
}

#[test]
fn armour_penetration_is_not_forced_on_a_build_without_it() {
    // A magic damage champion: none of its listed items pierces armour.
    let mut magic = data();
    magic.fourth = vec![3072];
    magic.fifth = vec![3026];
    magic.sixth = vec![];
    let traits = Traits::builtin();
    let team = ["Ornn".to_owned(), "Malphite".to_owned()];
    let build = plan(
        &book(),
        &magic,
        &[],
        0.0,
        &team_threats(&traits, &team),
        false,
        &[],
    );
    assert!(!ids(&build).contains(&3036));
}

#[test]
fn a_fed_physical_carry_brings_armour_once() {
    let carry = Threats {
        physical: Some("Tristana".into()),
        ..Threats::default()
    };
    let build = run(&[], 0.0, carry.clone());
    let step = build.steps.iter().find(|s| s.id == 3026).unwrap();
    assert!(step.reason.as_ref().unwrap().contains("Tristana"));
    let both = Threats {
        diver: Some("Zed".into()),
        ..carry
    };
    let build = run(&[], 0.0, both);
    let why: Vec<_> = build
        .steps
        .iter()
        .filter_map(|s| s.reason.as_ref())
        .collect();
    assert_eq!(why.len(), 1, "one item answers both");
    assert!(why[0].contains("Zed"));
}

#[test]
fn what_an_enemy_bought_says_what_damage_they_deal() {
    let book = book();
    assert_eq!(book.damage(&[6672, 1038]), (4300, 0));
    assert_eq!(book.damage(&[6655]), (0, 2750));
    assert_eq!(book.damage(&[3085]), (2650, 0), "attack speed and crit");
    assert_eq!(
        book.damage(&[3107, 2065, 1001]),
        (0, 0),
        "a healer's items are not for damage"
    );
}
