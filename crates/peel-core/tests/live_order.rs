use peel_core::{
    live::{
        feed::Item,
        items::ItemBook,
        order::{first_item, options, plan, team_threats, Build, Kit, Threats},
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

fn reason(build: &Build, id: u32) -> String {
    let step = build.steps.iter().find(|s| s.id == id).unwrap();
    step.reason.clone().unwrap_or_default()
}

#[test]
fn parts_of_a_later_item_bring_it_forward() {
    // Of what is planned, Last Whisper goes into Lord Dominik's alone.
    let build = run(&[6672, 3006, 3035], 0.0, Threats::default());
    assert_eq!(ids(&build), [6672, 3006, 3036, 3085, 3031, 3072]);
    assert_eq!(build.next.as_ref().unwrap().id, 3036);
    assert_eq!(
        build.notes,
        ["Lord Dominik's Regards is next: you hold Last Whisper."]
    );
}

#[test]
fn two_parts_that_agree_bring_an_item_forward() {
    // B. F. Sword and Pickaxe: Infinity Edge and Bloodthirster take both, so it is unclear.
    let build = run(&[6672, 3006, 1038, 1037], 0.0, Threats::default());
    assert_eq!(build.next.as_ref().unwrap().id, 3085, "two items take both");
    assert!(build.notes.is_empty());
    // With the Cloak too, only Infinity Edge takes all three.
    let build = run(&[6672, 3006, 1038, 1037, 1018], 0.0, Threats::default());
    assert_eq!(build.next.unwrap().id, 3031);
}

#[test]
fn a_shared_or_small_part_changes_nothing() {
    let usual = ids(&run(&[6672, 3006], 0.0, Threats::default()));
    for part in [1038, 1037, 1036, 1018, 1029] {
        let build = run(&[6672, 3006, part], 0.0, Threats::default());
        assert_eq!(ids(&build), usual, "{part}");
        assert!(build.notes.is_empty(), "{part}");
    }
    // A part of the next item says nothing new.
    let build = run(&[6672, 3006, 3086], 0.0, Threats::default());
    assert_eq!((ids(&build), build.notes.len()), (usual, 0));
}

#[test]
fn parts_of_a_listed_option_outside_the_order_count_too() {
    // Executioner's Calling goes into Mortal Reminder alone, an option for the fourth place.
    let build = run(&[6672, 3006, 3123], 0.0, Threats::default());
    assert_eq!(build.next.as_ref().unwrap().id, 3033);
    assert!(
        !ids(&build).contains(&3036),
        "the two cannot be held together"
    );
    assert!(build.steps.len() <= 6);
}

#[test]
fn a_bought_item_that_does_a_planned_ones_job_replaces_it() {
    let mut data = data();
    data.fifth = vec![3026];
    let build = |owned: &[u32]| {
        plan(
            &book(),
            &data,
            &held(owned),
            0.0,
            &Threats::default(),
            false,
            &[],
        )
    };
    assert!(ids(&build(&[6672, 3006])).contains(&3026));
    let after = build(&[6672, 3006, 6673]);
    assert!(!ids(&after).contains(&3026));
    assert!(ids(&after).contains(&3036), "not the last one by chance");
    assert_eq!(
        after.notes,
        ["Guardian Angel is left out: your Immortal Shieldbow also survives burst."]
    );
}

#[test]
fn one_shared_job_does_not_drop_an_item_that_does_more() {
    let mut data = data();
    data.fourth = vec![3139];
    let control = Threats {
        control: Some("Leona".into()),
        ..Threats::default()
    };
    for threats in [Threats::default(), control] {
        let owned = held(&[6672, 3006, 3156]);
        let build = plan(&book(), &data, &owned, 0.0, &threats, false, &[]);
        assert!(ids(&build).contains(&3139), "Maw breaks no stun");
        assert!(build.notes.is_empty());
    }
}

#[test]
fn the_rules_do_not_add_a_job_that_is_already_done() {
    let diver = Threats {
        diver: Some("Zed".into()),
        ..Threats::default()
    };
    assert!(ids(&run(&[], 0.0, diver.clone())).contains(&3026));
    let build = run(&[6672, 3006, 6673], 0.0, diver);
    assert!(!ids(&build).contains(&3026), "Shieldbow survives the burst");
    assert!(reason(&build, 3085).is_empty());
}

#[test]
fn the_parts_of_the_next_item_come_best_first() {
    let mut data = data();
    data.core = vec![6676, 3085, 3031];
    let parts = |owned: &[u32], threats: Threats| {
        let build = plan(&book(), &data, &held(owned), 0.0, &threats, false, &[]);
        build.next.unwrap().parts
    };
    assert_eq!(
        parts(&[], Threats::default()),
        [3134, 1037, 1018],
        "crit last"
    );
    assert_eq!(parts(&[3134], Threats::default()), [1037, 1018]);

    data.core = vec![3033, 3085, 3031];
    let parts = |threats: Threats| {
        let build = plan(&book(), &data, &[], 0.0, &threats, false, &[]);
        build.next.unwrap().parts
    };
    assert_eq!(parts(Threats::default()), [3035, 3123]);
    let healer = Threats {
        healer: Some("Aatrox".into()),
        ..Threats::default()
    };
    assert_eq!(parts(healer), [3123, 3035], "their healing comes first");
}

#[test]
fn a_bought_item_never_drops_a_core_one() {
    let mut data = data();
    data.core = vec![6672, 3085, 6673];
    let owned = held(&[6672, 3006, 3026]);
    let build = plan(&book(), &data, &owned, 0.0, &Threats::default(), false, &[]);
    assert!(ids(&build).contains(&6673) && build.notes.is_empty());
}

#[test]
fn a_part_that_an_unplanned_option_also_takes_moves_nothing() {
    let mut data = data();
    data.core = vec![6672, 3085, 6673];
    let run = |owned: &[u32]| {
        let owned = held(owned);
        plan(&book(), &data, &owned, 0.0, &Threats::default(), false, &[])
    };
    // B. F. Sword: Bloodthirster is planned, Guardian Angel could be bought beside it.
    let build = run(&[6672, 3006, 1038]);
    assert_eq!(ids(&build), ids(&run(&[6672, 3006])));
    assert!(build.notes.is_empty());
}

#[test]
fn a_full_list_keeps_what_answers_a_threat() {
    let mut data = data();
    let mut shieldbow = data.slots[0][0].clone();
    shieldbow.id = 6673;
    data.slots[1].push(shieldbow);
    data.core = vec![6672, 3085, 3004];
    let threats = Threats {
        healer: Some("Aatrox".into()),
        diver: Some("Zed".into()),
        ..Threats::default()
    };
    let owned = held(&[6672, 3006, 1037, 1018]);
    let build = plan(&book(), &data, &owned, 0.0, &threats, false, &[]);
    assert!(ids(&build).contains(&6673), "what is being built stays");
    assert!(ids(&build).contains(&3026), "and so does the answer to Zed");
    assert!(build.steps.len() <= 6);
}

#[test]
fn a_full_list_never_cuts_what_is_being_built() {
    let mut data = data();
    let mut shieldbow = data.slots[0][0].clone();
    shieldbow.id = 6673;
    data.slots[1].push(shieldbow);
    let threats = Threats {
        healer: Some("Aatrox".into()),
        diver: Some("Zed".into()),
        ..Threats::default()
    };
    let owned = held(&[6672, 3006, 3085, 3031, 1037, 1018]);
    let build = plan(&book(), &data, &owned, 0.0, &threats, false, &[]);
    assert_eq!(build.next.unwrap().id, 6673);
    assert!(build.notes[0].starts_with("Immortal Shieldbow is next"));
    assert!(build.steps.len() <= 6);
}

#[test]
fn a_full_list_keeps_boots_that_are_still_to_buy() {
    let chosen: Vec<(u32, String)> = [6672, 3006, 3085, 3031, 3036, 3072]
        .map(|id| {
            let why = if id == 6672 || id == 3006 { "" } else { "Why." };
            (id, why.to_owned())
        })
        .to_vec();
    let owned = held(&[6672, 3139]);
    let none = Threats::default();
    let build = plan(&book(), &data(), &owned, 0.0, &none, false, &chosen);
    assert!(ids(&build).contains(&3006), "boots stay");
    assert_eq!(build.steps.len(), 5);
}

/// What the first trip home should buy, with `first` as the first item.
fn first_buy(first: u32, owned: &[u32], gold: f32, threats: Threats) -> Vec<u32> {
    let mut data = data();
    data.core = vec![first, 3085, 3031];
    let build = plan(&book(), &data, &held(owned), gold, &threats, false, &[]);
    build.next.unwrap().first_buy
}

#[test]
fn the_first_buy_is_the_best_row_the_gold_covers() {
    let at = |gold| first_buy(6672, &[1055, 2003], gold, Threats::default());
    assert_eq!(at(340.0), [0; 0]);
    assert_eq!(at(350.0), [1036]);
    assert_eq!(at(499.0), [1083]);
    assert_eq!(at(650.0), [1001, 1036]);
    assert_eq!(at(700.0), [1036, 1036]);
    assert_eq!(at(874.0), [1036, 1036, 2031]);
    assert_eq!(at(1299.0), [1036, 1036, 2031], "no part worth more yet");
    assert_eq!(at(1300.0), [0; 0], "B. F. Sword, by the usual rule");
}

#[test]
fn some_rows_suit_one_first_item_only() {
    let at = |first, gold| first_buy(first, &[], gold, Threats::default());
    assert_eq!(at(2523, 875.0), [1037]);
    assert_eq!(at(3032, 875.0), [1036, 1036, 2031]);
    assert_eq!(at(3032, 1300.0), [1038]);
}

#[test]
fn the_table_is_only_for_the_first_buy_of_an_ad_champion() {
    let none = |first, owned: &[u32], threats| first_buy(first, owned, 850.0, threats).is_empty();
    assert!(none(6672, &[1036], Threats::default()), "a part is bought");
    assert!(none(6672, &[1083], Threats::default()), "Cull is bought");
    assert!(none(6655, &[], Threats::default()), "a magic item");
    let tank = Threats {
        kit: Kit::Tank,
        ..Threats::default()
    };
    assert!(none(6672, &[], tank));
    let healer = Threats {
        healer: Some("Aatrox".into()),
        ..Threats::default()
    };
    assert!(none(3033, &[], healer), "Executioner's Calling comes first");
}

#[test]
fn a_finished_item_or_unseen_boots_end_the_first_buy() {
    let none = Threats::default();
    let build = plan(&book(), &data(), &held(&[6672]), 500.0, &none, false, &[]);
    assert!(
        build.next.unwrap().first_buy.is_empty(),
        "Kraken Slayer is finished"
    );
    let build = plan(&book(), &data(), &[], 750.0, &none, true, &[]);
    assert!(build.next.unwrap().first_buy.is_empty(), "boots are bought");
}
