use peel_core::{
    live::{
        feed::Item,
        items::ItemBook,
        order::{first_item, options, plan, team_threats, Build, Threats},
    },
    stats::{Choice, ItemBuild, SiteBuild},
    traits::Traits,
};

fn book() -> ItemBook {
    ItemBook::parse(include_str!("fixtures/item.json")).unwrap()
}

fn choice(id: u32, games: u32, percent: u32) -> Choice {
    Choice {
        id,
        games,
        wins: games * percent / 100,
        picked: 0.25,
    }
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
        slots: vec![
            vec![
                choice(3036, 40_000, 62),
                choice(3033, 11_000, 57),
                choice(3072, 9000, 58),
            ],
            vec![
                choice(3072, 8000, 59),
                choice(3026, 13_000, 61),
                choice(3139, 150, 70),
            ],
            vec![choice(3026, 12, 50)],
        ],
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

/// An option's id, whether it is this game's, and its condition.
type Listed = (u32, bool, Option<String>);

/// Each slot's name and options.
fn listed(owned: &[u32], threats: Threats) -> Vec<(String, Vec<Listed>)> {
    let build = run(owned, 0.0, threats);
    options(&book(), &data(), &[], &build.steps, owned)
        .into_iter()
        .map(|slot| {
            let options = slot.options.into_iter();
            (
                slot.label,
                options.map(|o| (o.item.id, o.here, o.when)).collect(),
            )
        })
        .collect()
}

#[test]
fn each_slot_lists_its_options_and_when_to_take_them() {
    let slots = listed(&[], Threats::default());
    let some = |s: &str| Some(s.to_owned());
    assert_eq!(slots.len(), 2, "nothing in the sixth has enough games");
    assert_eq!(slots[0].0, "Fourth item");
    assert_eq!(
        slots[0].1,
        [
            (3036, true, some("Against two or more tanks.")),
            (3033, false, some("Against healing.")),
        ],
        "Bloodthirster is already the fifth"
    );
    assert_eq!(
        slots[1].1,
        [
            (3072, true, some("To heal in long fights.")),
            (3026, false, some("Against physical damage.")),
        ],
        "150 games are too few for Mercurial Scimitar"
    );
}

#[test]
fn the_answer_to_this_game_is_marked_with_its_reason() {
    let threats = Threats {
        magic: Some("Ahri".into()),
        ..Threats::default()
    };
    let build = run(&[], 0.0, threats);
    let slots = options(&book(), &data(), &[], &build.steps, &[]);
    let here: Vec<_> = slots
        .iter()
        .flat_map(|s| s.options.iter().filter(|o| o.here))
        .collect();
    let maw = here.iter().find(|o| o.item.id == 3156).unwrap();
    assert!(maw.when.as_ref().unwrap().contains("Ahri"));
    assert_eq!(
        (maw.games, maw.win_rate),
        (0, None),
        "not in the statistics"
    );
    assert!(slots.iter().all(|s| s.options.len() <= 4));
    assert!(slots
        .iter()
        .all(|s| s.options.iter().filter(|o| o.here).count() <= 1));
}

#[test]
fn a_slot_that_is_bought_is_no_longer_a_choice() {
    let slots = listed(&[6672, 3006, 3085, 3031, 3036], Threats::default());
    assert_eq!(slots.len(), 1);
    assert_eq!(slots[0].0, "Fifth item");
    assert!(slots[0].1.iter().all(|(id, ..)| *id != 3036));
}

#[test]
fn the_first_item_shows_what_is_played_and_what_wins_this_matchup() {
    let (book, build) = (book(), run(&[], 0.0, Threats::default()));
    let listed = [
        choice(3031, 4000, 50),
        choice(6672, 1200, 48),
        choice(3085, 1100, 55),
        // Better on paper, on games too few to trust, and a component.
        choice(3072, 150, 70),
        choice(1038, 900, 80),
    ];
    let slot = first_item(&book, &listed, &data(), &build.steps, "Tristana").unwrap();
    assert_eq!(slot.label, "First item against Tristana");
    let shown: Vec<_> = slot
        .options
        .iter()
        .map(|o| (o.item.id, o.here, o.win_rate, o.when.as_deref().unwrap()))
        .collect();
    assert_eq!(
        shown,
        [
            (6672, true, Some(48), "Most played overall."),
            (3031, false, Some(50), "Most played in this matchup."),
            (3085, false, Some(55), "Wins this matchup most."),
        ]
    );
}

#[test]
fn one_item_that_is_everything_is_listed_once_and_a_lucky_few_games_do_not_win() {
    let (book, build) = (book(), run(&[], 0.0, Threats::default()));
    // 57% of 210 games says less than 54% of 6,000.
    let listed = [choice(6672, 6000, 54), choice(3085, 210, 57)];
    let slot = first_item(&book, &listed, &data(), &build.steps, "Ashe").unwrap();
    assert_eq!(slot.options.len(), 1);
    assert_eq!(
        slot.options[0].when.as_deref(),
        Some("Most played overall, most played in this matchup, wins this matchup most.")
    );
    assert!(first_item(&book, &[], &data(), &build.steps, "Ashe").is_none());
    let bought = run(&[6672], 0.0, Threats::default());
    assert!(first_item(&book, &listed, &data(), &bought.steps, "Ashe").is_none());
}

/// A core with boots and two finished items, so its first list is the third item.
fn site(mut lists: Vec<Vec<Choice>>) -> SiteBuild {
    lists.iter_mut().flatten().for_each(|c| c.picked = 0.0);
    SiteBuild {
        core: vec![6672, 3006, 3085],
        lists,
        ..SiteBuild::default()
    }
}

#[test]
fn other_sites_add_options_and_the_largest_sample_gives_the_numbers() {
    let one = site(vec![
        vec![choice(3031, 90_000, 58)],
        vec![
            choice(3036, 50_000, 62),
            choice(3033, 12_000, 52),
            choice(3156, 3000, 60),
            choice(3139, 90, 99),
        ],
    ]);
    let two = site(vec![
        vec![],
        vec![choice(3036, 30_000, 55), choice(3033, 0, 0)],
    ]);
    let build = run(&[], 0.0, Threats::default());
    let slots = options(
        &book(),
        &data(),
        &[("U.GG", &one), ("Skill Capped", &two)],
        &build.steps,
        &[],
    );
    let shown: Vec<_> = slots[0]
        .options
        .iter()
        .map(|o| (o.item.id, o.games, o.source.as_str(), o.notes.join("; ")))
        .collect();
    assert_eq!(
        shown,
        [
            (
                3036,
                50_000,
                "U.GG",
                "Skill Capped: 55% won, 30,000 games".to_owned()
            ),
            (
                3033,
                12_000,
                "U.GG",
                "OP.GG: 57% won, 11,000 games; Picked by hand on Skill Capped".to_owned()
            ),
            (3156, 3000, "U.GG", String::new()),
        ]
    );
    assert_eq!(slots[0].options[2].pick_rate, None, "only OP.GG gives one");
}

#[test]
fn a_support_quest_item_takes_a_place_on_the_sites_as_it_does_on_opgg() {
    let mut quest = site(vec![vec![], vec![choice(3036, 50_000, 62)], vec![]]);
    quest.core = vec![3876, 3006, 3085];
    let build = run(&[], 0.0, Threats::default());
    let slots = options(&book(), &data(), &[("U.GG", &quest)], &build.steps, &[]);
    assert_eq!(
        slots[0].options[0].source, "U.GG",
        "only the boots shift its lists"
    );
}

/// The order given by Claude, and each slot's name with the item this game puts there.
fn slots_of(chosen: &[u32], owned: &[u32], data: &ItemBuild) -> Vec<(String, u32)> {
    let chosen: Vec<_> = chosen.iter().map(|&id| (id, String::new())).collect();
    let none = Threats::default();
    let build = plan(&book(), data, &held(owned), 0.0, &none, false, &chosen);
    let slots = options(&book(), data, &[], &build.steps, owned).into_iter();
    slots.map(|s| (s.label, s.options[0].item.id)).collect()
}

#[test]
fn a_slot_is_the_place_in_the_order_whatever_the_core_is() {
    let early = [3139, 3006, 6672, 3085, 3036, 3072];
    assert_eq!(
        slots_of(&early, &[], &data()),
        [("Fourth item".into(), 3036), ("Fifth item".into(), 3072)]
    );
    // Bought from outside the order, it still took the first place.
    assert_eq!(
        slots_of(&[6672, 3085, 3036, 3072], &[3139, 3006], &data())[0],
        ("Fourth item".into(), 3036)
    );
}

#[test]
fn a_core_of_five_items_still_has_a_fourth() {
    let mut support = data();
    support.core = vec![6672, 3085, 3031, 3036, 3072];
    assert_eq!(
        slots_of(&[], &[], &support)[0],
        ("Fourth item".into(), 3036)
    );
}

#[test]
fn an_enemy_ahead_is_answered_when_claude_gave_every_late_item_a_reason() {
    let chosen: Vec<(u32, String)> = [6672, 3006, 3085, 3031, 3036, 3072]
        .map(|id| {
            (
                id,
                if id == 3036 || id == 3072 { "Why." } else { "" }.to_owned(),
            )
        })
        .to_vec();
    let threats = Threats {
        physical: Some("Tristana".into()),
        ..Threats::default()
    };
    let build = plan(&book(), &data(), &[], 0.0, &threats, false, &chosen);
    assert_eq!(ids(&build), [6672, 3006, 3085, 3031, 3036, 3026]);
}
