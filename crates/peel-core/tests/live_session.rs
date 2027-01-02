mod common;
#[path = "common/live.rs"]
mod live;

use std::sync::Arc;

use common::*;
use live::{event, game, give, parsed, score, ME, THEIR_ADC, THEIR_SUPPORT};
use peel_core::{
    ai::{BuildAdvice, BuildRequest},
    lane::Correction,
    live::{abilities::parse, items::ItemBook, Effect, Session},
    mode::Mode,
    settings::Switches,
    stats::{Choice, Data, ItemBuild, Query},
    traits::Traits,
};
use serde_json::json;

const ALL: Switches = Switches {
    strip: true,
    items: true,
    plan: true,
    watch_out: true,
    fed: true,
    recall: true,
    timers: true,
    jungle: true,
    review: false,
};

fn session(switches: Switches, has_ai: bool) -> Session {
    let book = ItemBook::parse(include_str!("fixtures/item.json")).unwrap();
    Session::new(
        switches,
        Arc::new(catalog()),
        Arc::new(book),
        Traits::builtin(),
        has_ai,
    )
}

fn build() -> ItemBuild {
    ItemBuild {
        starter: vec![1055, 2003],
        core: vec![6672, 3085, 3031],
        boots: vec![3006],
        fourth: vec![3036],
        fifth: vec![3072],
        sixth: vec![],
        games: 500,
        slots: vec![vec![Choice {
            id: 3036,
            games: 4000,
            wins: 2400,
            picked: 0.5,
        }]],
    }
}

/// Answers the lookups the way the runner would, and returns the other effects.
fn serve(session: &mut Session) -> Vec<Effect> {
    let mut rest = Vec::new();
    let mut waiting = session.advance();
    while !waiting.is_empty() {
        let effect = waiting.remove(0);
        match effect {
            Effect::Fetch(query) => {
                let data = match query {
                    Query::Items { .. } => Data::Items(build()),
                    Query::MatchupItems { .. } => Data::Choices(vec![Choice {
                        id: 3085,
                        games: 1000,
                        wins: 560,
                        picked: 0.4,
                    }]),
                    _ => Data::Rows(vec![row("Caitlyn", 5000, 47.0)]),
                };
                session.on_data(query, data);
            }
            Effect::Abilities { champion, .. } => {
                let json = json!({"data": {"X": {"spells": [
                    {"name": "Bind", "description": "Roots an enemy."}]}}});
                session.on_abilities(champion, parse(&json.to_string()));
            }
            other => rest.push(other),
        }
        waiting.extend(session.advance());
    }
    rest
}

#[test]
fn with_every_switch_off_nothing_is_looked_up_or_shown() {
    let mut session = session(Switches::default(), true);
    session.on_draft(
        &draft(JINX, THRESH, &[CAITLYN, LUX]),
        &Correction::default(),
        Mode::Rift,
    );
    session.on_feed(Some(parsed(&game(300.0))));
    assert!(session.advance().is_empty());
    assert!(session.view().is_none());
}

#[test]
fn loading_shows_the_plan_and_what_to_watch_for_from_the_draft() {
    let mut session = session(ALL, false);
    session.on_draft(
        &draft(JINX, THRESH, &[CAITLYN, LUX]),
        &Correction::default(),
        Mode::Rift,
    );
    serve(&mut session);
    let view = session.view().unwrap();
    assert!(view.loading);
    let plan = view.plan.unwrap();
    assert!(plan.lines[0].contains("Play safe"));
    // Freshness: the patch, and the games behind the matchup number.
    assert_eq!((view.patch.as_str(), plan.games), ("16.24.1", Some(5000)));
    assert!(view.watch_out.iter().any(|w| w.champion.name == "Lux"));
    let items = view.items.unwrap();
    assert_eq!(items.slots[0].label, "First item against Caitlyn");
    let option = &items.slots[1].options[0];
    assert_eq!((option.win_rate, option.pick_rate), (Some(60), Some(50)));
    assert!(items.next.unwrap().contains("Doran's Blade"));
    assert!(view.alerts.is_empty() && view.strip.lines.is_empty());
}

#[test]
fn a_restart_mid_game_is_rebuilt_from_the_feed() {
    let mut session = session(ALL, false);
    let mut g = game(900.0);
    give(&mut g, ME, &[6672, 1001]);
    session.on_feed(Some(parsed(&g)));
    serve(&mut session);
    let view = session.view().unwrap();
    assert!(!view.loading);
    let items = view.items.unwrap();
    assert!(items.steps[0].owned);
    assert!(items.next.unwrap().contains("Berserker's Greaves"));
    assert!(view.strip.next.is_some());
    assert!(view.strip.lines.len() <= 2);
    assert!(view.watch_out.iter().any(|w| w.champion.name == "Caitlyn"));
}

#[test]
fn each_switch_shows_only_its_own_part() {
    let only_timers = Switches {
        timers: true,
        ..Switches::default()
    };
    let mut session = session(only_timers, true);
    let mut g = game(260.0);
    score(&mut g, THEIR_ADC, 5, 0, 0);
    session.on_feed(Some(parsed(&g)));
    let effects = session.advance();
    assert!(effects.is_empty(), "{effects:?}");
    let view = session.view().unwrap();
    assert!(view.items.is_none() && view.plan.is_none());
    assert!(view.watch_out.is_empty() && view.players.is_empty());
    assert_eq!(view.alerts.len(), 1);
    assert!(view.strip.lines.is_empty(), "the strip has its own switch");
}

#[test]
fn claude_is_asked_for_one_plan_when_the_game_starts() {
    let mut early = session(ALL, true);
    early.on_draft(
        &draft(JINX, THRESH, &[CAITLYN, LUX]),
        &Correction::default(),
        Mode::Rift,
    );
    assert!(
        serve(&mut early).is_empty(),
        "nothing paid for in champion select, where picks still change"
    );
    early.on_feed(Some(parsed(&game(5.0))));
    let asked = serve(&mut early);
    let Some(Effect::AskPlan { version, context }) = asked.first() else {
        panic!("{asked:?}")
    };
    assert!(context.contains("Caitlyn") && context.contains("Jinx"));
    early.on_feed(Some(parsed(&game(6.0))));
    assert!(serve(&mut early).is_empty(), "not twice");
    early.on_plan_advice(*version, Ok(vec!["Claude says".into()]));
    let plan = early.view().unwrap().plan.unwrap();
    assert_eq!(
        (plan.source.as_str(), plan.lines[0].as_str()),
        ("ai", "Claude says")
    );

    let mut late = session(ALL, true);
    late.on_feed(Some(parsed(&game(900.0))));
    assert!(serve(&mut late).is_empty());
}

#[test]
fn the_end_of_a_game_clears_everything() {
    let mut session = session(ALL, false);
    session.on_feed(Some(parsed(&game(900.0))));
    serve(&mut session);
    session.clear();
    let view = session.view().unwrap();
    assert!(view.items.is_none() && view.plan.is_none() && view.alerts.is_empty());
    assert!(view.message.is_some());
    // Looked up again next game.
    session.on_feed(Some(parsed(&game(10.0))));
    assert!(!session.advance().is_empty());
}

#[test]
fn another_map_gets_no_advice() {
    let mut session = session(ALL, false);
    let mut g = game(300.0);
    g["gameData"]["mapNumber"] = json!(12);
    session.on_feed(Some(parsed(&g)));
    assert!(session.view().unwrap().message.unwrap().contains("Rift"));
}

#[test]
fn recall_advice_knows_the_next_item_with_the_item_list_off() {
    let only_recall = Switches {
        recall: true,
        ..Switches::default()
    };
    let mut session = session(only_recall, false);
    let mut g = game(700.0);
    g["activePlayer"]["currentGold"] = json!(4000.0);
    live::event(&mut g, "DragonKill", 650.0, "Ally 1", "Fire");
    session.on_feed(Some(parsed(&g)));
    serve(&mut session);
    let view = session.view().unwrap();
    assert!(view.items.is_none());
    assert!(
        view.alerts[0].text.contains("Kraken Slayer"),
        "{:?}",
        view.alerts
    );
}

#[test]
fn the_review_switch_reads_the_game_but_shows_no_advice() {
    let switches = Switches {
        review: true,
        ..Switches::default()
    };
    assert!(switches.any() && !switches.advises());
    let mut s = session(switches, true);
    s.on_feed(Some(parsed(&game(1500.0))));
    let effects = serve(&mut s);
    assert!(effects.is_empty(), "no Claude request: {effects:?}");
    assert!(s.view().is_none());
    assert_eq!(s.items_followed(), Some((0, 4)));
    let mut off = session(Switches::default(), false);
    off.on_feed(Some(parsed(&game(1500.0))));
    assert_eq!(off.items_followed(), None);
}

#[test]
fn no_review_of_a_game_peel_does_not_help_with() {
    let switches = Switches {
        review: true,
        ..Switches::default()
    };
    let mut s = session(switches, false);
    let mut g = game(1500.0);
    g["gameData"]["mapNumber"] = json!(12);
    s.on_feed(Some(parsed(&g)));
    serve(&mut s);
    assert!(s.reviewable().is_none() && s.items_followed().is_none());
}

#[test]
fn a_champion_select_peel_stays_quiet_in_leaves_nothing_for_the_loading_screen() {
    let aram = draft(JINX, THRESH, &[CAITLYN, LUX]);
    let mut s = session(ALL, false);
    s.on_draft(&aram, &Correction::default(), Mode::Other);
    assert!(s.advance().is_empty());
    assert!(s.view().unwrap().plan.is_none());
}

#[test]
fn numbers_from_an_earlier_visit_are_labelled() {
    let mut s = session(ALL, false);
    s.on_feed(Some(parsed(&game(300.0))));
    serve(&mut s);
    assert!(s.view().unwrap().notices.is_empty());
    s.on_stale();
    assert!(s.view().unwrap().notices[0].contains("earlier visit"));
    s.clear();
    s.on_feed(Some(parsed(&game(10.0))));
    assert!(s.view().unwrap().notices.is_empty());
}

fn next_at(session: &mut Session, time: f64, items: &[u32]) -> String {
    let mut state = game(time);
    give(&mut state, ME, items);
    session.on_feed(Some(parsed(&state)));
    serve(session);
    session.view().unwrap().items.unwrap().next.unwrap()
}

#[test]
fn a_failed_claude_plan_says_so() {
    let mut session = session(ALL, true);
    session.on_feed(Some(parsed(&game(100.0))));
    let asked = serve(&mut session);
    let Some(Effect::AskPlan { version, .. }) = asked.first() else {
        panic!("no plan was asked for: {asked:?}");
    };
    session.on_plan_advice(*version, Err("timed out".into()));
    let view = session.view().unwrap();
    assert!(view.notices.iter().any(|n| n.contains("timed out")));
    assert_eq!(view.plan.unwrap().source, "rules");
}

// The bot quest moves boots to a slot the game's feed leaves out.
#[test]
fn boots_that_leave_the_inventory_are_not_asked_for_again() {
    let mut session = session(ALL, false);
    assert!(next_at(&mut session, 600.0, &[6672]).contains("Berserker"));
    assert!(next_at(&mut session, 700.0, &[6672, 1001]).contains("Berserker"));
    // Gone: the quest is done.
    assert!(next_at(&mut session, 720.0, &[6672]).contains("Runaan"));
    let step = &session.view().unwrap().items.unwrap().steps[1];
    assert!(step.owned && step.reason.as_deref().unwrap().contains("quest slot"));
}

#[test]
fn late_in_the_game_unseen_boots_are_taken_to_be_in_the_quest_slot() {
    let mut session = session(ALL, false);
    assert!(next_at(&mut session, 960.0, &[6672]).contains("Runaan"));
    // A new game starts from nothing.
    session.clear();
    assert!(next_at(&mut session, 600.0, &[6672]).contains("Berserker"));
}

#[test]
fn the_game_keeps_the_skin_you_picked_as_its_art() {
    let mut session = session(ALL, false);
    let mut g = game(300.0);
    let mine = g["allPlayers"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|p| p["rawChampionName"].as_str().unwrap().ends_with("Jinx"))
        .unwrap();
    mine["skinID"] = json!(4);
    session.on_feed(Some(parsed(&g)));
    serve(&mut session);
    assert_eq!(
        session.view().unwrap().art.as_deref(),
        Some("splash/Jinx_4")
    );
}

#[test]
fn claudes_order_is_followed_in_the_game() {
    let mut session = session(ALL, false);
    let mut g = game(600.0);
    give(&mut g, ME, &[3031]);
    session.on_feed(Some(parsed(&g)));
    serve(&mut session);
    session.set_chosen(
        JINX,
        vec![
            (3031, "Crit first.".into()),
            (3006, String::new()),
            (6672, String::new()),
        ],
    );
    let items = session.view().unwrap().items.unwrap();
    assert!(items.steps[0].owned);
    assert!(items.next.unwrap().contains("Berserker's Greaves"));
    assert_eq!(items.steps.iter().filter(|s| s.owned).count(), 1);
}

#[test]
fn a_jungler_gets_jungle_items_and_reminders_without_lane_talk() {
    let mut s = session(ALL, false);
    let mut g = game(190.0);
    g["allPlayers"][ME]["position"] = json!("JUNGLE");
    s.on_feed(Some(parsed(&g)));
    let asked = s.advance();
    assert!(asked.iter().any(
        |e| matches!(e, Effect::Fetch(Query::Items { position, .. }) if position == "jungle")
    ));
    let view = s.view().unwrap();
    assert!(view.message.is_none());
    let said: Vec<&str> = view.alerts.iter().map(|a| a.text.as_str()).collect();
    assert!(
        said.contains(&"First clear done? Look for a gank"),
        "{said:?}"
    );
    assert!(!said.iter().any(|t| t.contains("your support")), "{said:?}");
}

#[test]
fn a_support_is_advised_as_a_support() {
    let mut s = session(ALL, false);
    let mut g = game(300.0);
    g["allPlayers"][ME]["position"] = json!("UTILITY");
    s.on_feed(Some(parsed(&g)));
    let asked = s.advance();
    assert!(asked.iter().any(
        |e| matches!(e, Effect::Fetch(Query::Items { position, .. }) if position == "support")
    ));
    assert!(s.view().unwrap().message.is_none());
}

#[test]
fn the_coachs_goal_needs_the_review_switch_and_stays_off_the_abyss() {
    let said = |review: bool, aram: bool| {
        let mut s = session(Switches { review, ..ALL }, false);
        s.set_goal(Some("objective".into()));
        let mut g = game(270.0);
        if aram {
            g["gameData"]["gameMode"] = json!("ARAM");
            g["gameData"]["mapNumber"] = json!(12);
        }
        s.on_feed(Some(parsed(&g)));
        serve(&mut s);
        let view = s.view().unwrap();
        view.alerts.iter().any(|a| a.kind == "goal")
    };
    assert!(said(true, false));
    assert!(!said(false, false));
    assert!(!said(true, true));
}

/// Puts `key` in an enemy's place with a score and items, and reads the build's reasons.
fn reasons_against(
    index: usize,
    key: &str,
    kills: u32,
    items: &[u32],
    chosen: &[(u32, String)],
) -> Vec<(u32, String)> {
    let mut session = session(ALL, false);
    let mut g = game(900.0);
    // Nobody else in the enemy team calls for anything.
    for (i, calm) in [(5, "Darius"), (6, "Nidalee"), (7, "Orianna")] {
        rename(&mut g, i, calm);
    }
    rename(&mut g, index, key);
    score(&mut g, index, kills, 0, 0);
    give(&mut g, index, items);
    session.on_feed(Some(parsed(&g)));
    serve(&mut session);
    session.set_chosen(JINX, chosen.to_vec());
    let steps = session.view().unwrap().items.unwrap().steps;
    steps
        .into_iter()
        // Boots carry a note of their own about the quest slot.
        .filter(|s| s.item.id != 3006)
        .filter_map(|s| Some((s.item.id, s.reason?)))
        .collect()
}

fn rename(g: &mut serde_json::Value, index: usize, key: &str) {
    g["allPlayers"][index]["championName"] = json!(key);
    g["allPlayers"][index]["rawChampionName"] = json!(format!("game_character_displayname_{key}"));
}

#[test]
fn an_engage_support_on_no_damage_calls_for_nothing() {
    for (kills, items) in [
        (0, &[][..]),
        (0, &[3107]),
        (3, &[3107]),
        (3, &[3107, 2065]),
        (4, &[3145]),
    ] {
        assert_eq!(
            reasons_against(THEIR_SUPPORT, "Rakan", kills, items, &[]),
            [],
            "{kills} kills with {items:?}"
        );
    }
    // The same champion who did buy damage is another matter.
    let built = reasons_against(THEIR_SUPPORT, "Rakan", 5, &[6655], &[]);
    assert!(built.iter().any(|(id, _)| *id == 3156));
}

#[test]
fn a_fed_physical_carry_is_answered() {
    let is_answer = |reasons: Vec<(u32, String)>| {
        reasons
            .iter()
            .any(|(id, why)| *id == 3026 && why.contains("Tristana"))
    };
    let against = |kills, chosen: &[(u32, String)]| {
        reasons_against(THEIR_ADC, "Tristana", kills, &[6672, 3031], chosen)
    };
    assert!(is_answer(against(7, &[])));
    let chosen = [(6672, String::new()), (3006, String::new())];
    assert!(is_answer(against(7, &chosen)), "over Claude's order too");
    assert_eq!(against(0, &[]), [], "not ahead: the usual build");
}

#[test]
fn purchases_decide_what_a_mixed_champion_deals() {
    let ids = |items: &[u32]| -> Vec<u32> {
        reasons_against(THEIR_ADC, "Kaisa", 6, items, &[])
            .into_iter()
            .map(|(id, _)| id)
            .collect()
    };
    assert_eq!(ids(&[6655]), [3156]);
    assert_eq!(ids(&[6672]), [3026]);
    assert_eq!(ids(&[1001]), [0; 0], "nothing bought says which");
}

#[test]
fn a_tank_ahead_without_damage_is_no_burst_threat() {
    let ids: Vec<u32> = reasons_against(5, "Malphite", 5, &[1029], &[])
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert!(!ids.contains(&3156) && !ids.contains(&3026));
}

#[test]
fn a_fed_enemy_comes_before_one_the_draft_warned_of() {
    let reasons = reasons_against(THEIR_ADC, "Tristana", 7, &[6672], &[]);
    assert!(reasons.iter().all(|(_, why)| !why.contains("Ahri")));
    // Ahri is in the usual enemy team here, and has done nothing.
    let mut session = session(ALL, false);
    session.on_feed(Some(parsed(&game(900.0))));
    serve(&mut session);
    let steps = session.view().unwrap().items.unwrap().steps;
    assert!(
        steps.iter().all(|s| s.item.id != 3156),
        "judged from the game"
    );
}

fn asked_items(effects: Vec<Effect>) -> Option<(u64, BuildRequest)> {
    effects.into_iter().find_map(|e| match e {
        Effect::AskItems { version, request } => Some((version, request)),
        _ => None,
    })
}

/// Caitlyn ahead with two damage items, and me with Kraken Slayer.
fn caitlyn_ahead(has_ai: bool) -> (Session, Option<(u64, BuildRequest)>) {
    let mut session = session(ALL, has_ai);
    session.on_feed(Some(parsed(&game(60.0))));
    let mut game = game(600.0);
    session.on_feed(Some(parsed(&game)));
    assert!(
        asked_items(serve(&mut session)).is_none(),
        "nobody is ahead"
    );
    score(&mut game, THEIR_ADC, 7, 0, 0);
    give(&mut game, THEIR_ADC, &[6672, 3031]);
    give(&mut game, ME, &[6672]);
    session.on_feed(Some(parsed(&game)));
    let asked = asked_items(serve(&mut session));
    (session, asked)
}

#[test]
fn once_an_enemy_is_ahead_claude_is_asked_once_for_the_items_still_to_buy() {
    let (mut session, asked) = caitlyn_ahead(true);
    let (version, request) = asked.expect("asked");
    assert!(request.context.contains("Caitlyn 7/0/0"));
    assert!(request.context.contains("Ahead: Caitlyn"));
    assert!(request.context.contains("3036 Lord Dominik's Regards"));
    assert!(!request.items.contains(&6672), "owned");
    assert!(request.items.contains(&3036));
    let names = parsed(&game(900.0));
    for name in names.players.iter().flat_map(|p| &p.names) {
        assert!(!request.context.contains(name.as_str()), "no player names");
    }

    let answer = BuildAdvice {
        items: vec![(3036, "Caitlyn's guard is down.".into())],
    };
    let source = |s: &Session| s.view().unwrap().items.unwrap().source;
    assert_eq!(source(&session), "data");
    session.on_items_advice(version, Ok(answer));
    assert_eq!(source(&session), "ai");
    let steps = session.view().unwrap().items.unwrap().steps;
    let next = steps.iter().find(|s| s.next).unwrap();
    assert_eq!(next.item.id, 3036);
    assert!(next.reason.as_ref().unwrap().contains("guard"));
    assert!(
        steps.iter().all(|s| s.item.id != 3026),
        "the rules do not answer again what Claude was told"
    );
    assert!(asked_items(session.advance()).is_none(), "once a game");
}

#[test]
fn an_answer_that_does_not_hold_up_leaves_the_rules() {
    for bad in [vec![], vec![6672], vec![1055], vec![3036, 3036]] {
        let (mut session, asked) = caitlyn_ahead(true);
        let items = bad.iter().map(|&id| (id, String::new())).collect();
        session.on_items_advice(asked.unwrap().0, Ok(BuildAdvice { items }));
        let steps = session.view().unwrap().items.unwrap().steps;
        assert!(steps.iter().any(|s| s.item.id == 3026), "{bad:?}");
    }
    let (session, asked) = caitlyn_ahead(false);
    assert!(asked.is_none(), "no key, no question");
    let steps = session.view().unwrap().items.unwrap().steps;
    assert!(steps.iter().any(|s| s.item.id == 3026));
}

#[test]
fn an_item_bought_while_claude_thinks_does_not_waste_the_answer() {
    let (mut session, asked) = caitlyn_ahead(true);
    let mut g = game(910.0);
    score(&mut g, THEIR_ADC, 7, 0, 0);
    give(&mut g, THEIR_ADC, &[6672, 3031]);
    give(&mut g, ME, &[6672, 3085]);
    session.on_feed(Some(parsed(&g)));
    let items = vec![(3085, String::new()), (3036, "Armour.".into())];
    session.on_items_advice(asked.unwrap().0, Ok(BuildAdvice { items }));
    let items = session.view().unwrap().items.unwrap();
    assert_eq!(items.source, "ai");
    assert_eq!(items.steps.iter().find(|s| s.next).unwrap().item.id, 3036);
}

#[test]
fn a_restart_in_the_middle_of_a_game_does_not_pay_again() {
    let mut session = session(ALL, true);
    let mut g = game(900.0);
    score(&mut g, THEIR_ADC, 7, 0, 0);
    give(&mut g, THEIR_ADC, &[6672, 3031]);
    session.on_feed(Some(parsed(&g)));
    assert!(asked_items(serve(&mut session)).is_none());
}

#[test]
fn a_champion_built_as_ability_power_looks_up_the_mid_lane_items() {
    let mut session = session(ALL, false);
    session.on_draft(
        &draft(JINX, THRESH, &[CAITLYN, LUX]),
        &Correction::default(),
        Mode::Rift,
    );
    session.set_alt(Some(JINX));
    let asked = session.advance();
    let positions: Vec<&str> = asked
        .iter()
        .filter_map(|e| match e {
            Effect::Fetch(Query::Items { position, .. }) => Some(position.as_str()),
            Effect::Fetch(Query::MatchupItems { .. }) => Some("lane"),
            _ => None,
        })
        .collect();
    assert_eq!(positions, ["mid"]);
}

fn plan_of(session: &Session) -> (&'static str, Vec<String>) {
    let plan = session.view().unwrap().plan.unwrap();
    (plan.phase, plan.lines)
}

fn see(session: &mut Session, state: &serde_json::Value) -> Vec<Effect> {
    session.on_feed(Some(parsed(state)));
    serve(session)
}

#[test]
fn the_plan_moves_on_from_the_lane_as_the_game_does() {
    let mut s = session(ALL, false);
    see(&mut s, &game(600.0));
    let (phase, early) = plan_of(&s);
    assert_eq!(phase, "early");

    see(&mut s, &game(900.0));
    let (phase, mid) = plan_of(&s);
    assert_eq!(phase, "mid");
    assert_ne!(early, mid);
    assert!(mid.iter().any(|l| l.starts_with("Dragon is up")), "{mid:?}");
    let games = s.view().unwrap().plan.unwrap().games;
    assert_eq!(games, None, "the lane's numbers say nothing any more");

    see(&mut s, &game(1600.0));
    let (phase, late) = plan_of(&s);
    assert_eq!(phase, "late");
    assert!(
        late.iter().any(|l| l.starts_with("Baron is up")),
        "{late:?}"
    );
}

#[test]
fn a_turret_taken_by_your_lane_ends_the_laning() {
    let mut s = session(ALL, false);
    let mut state = game(600.0);
    event(&mut state, "TurretKilled", 590.0, "Enemy 0", "");
    see(&mut s, &state);
    assert_eq!(
        plan_of(&s).0,
        "early",
        "their top tower run says nothing of bot"
    );
    event(&mut state, "TurretKilled", 595.0, "Enemy 3", "");
    see(&mut s, &state);
    assert_eq!(plan_of(&s).0, "mid");
}

#[test]
fn the_plan_follows_who_is_ahead() {
    let mut s = session(ALL, false);
    let mut state = game(900.0);
    score(&mut state, THEIR_ADC, 8, 0, 0);
    see(&mut s, &state);
    let behind = plan_of(&s).1;
    assert!(behind[0].starts_with("You are behind"), "{behind:?}");
    assert!(
        behind.iter().any(|l| l.contains("Caitlyn is fed (8/0)")),
        "{behind:?}"
    );

    score(&mut state, THEIR_ADC, 0, 0, 0);
    score(&mut state, ME, 8, 0, 0);
    see(&mut s, &state);
    let ahead = plan_of(&s).1;
    assert!(ahead[0].starts_with("You are ahead"), "{ahead:?}");
    let unique: std::collections::HashSet<_> = ahead.iter().collect();
    assert_eq!(unique.len(), ahead.len());
}

#[test]
fn a_change_of_phase_is_said_once_it_is_seen_happening() {
    let said = |s: &Session| s.view().unwrap().alerts.iter().any(|a| a.kind == "phase");
    let mut s = session(ALL, false);
    see(&mut s, &game(900.0));
    assert!(!said(&s), "first seen after laning: nothing changed");

    let mut s = session(ALL, false);
    see(&mut s, &game(830.0));
    see(&mut s, &game(845.0));
    assert!(said(&s));
    see(&mut s, &game(900.0));
    assert!(!said(&s));
}

fn asked(effects: &[Effect]) -> Option<(u64, String)> {
    effects.iter().find_map(|e| match e {
        Effect::AskPlan { version, context } => Some((*version, context.clone())),
        _ => None,
    })
}

#[test]
fn claude_is_asked_again_every_five_minutes_and_when_laning_ends() {
    let mut s = session(ALL, true);
    let (first, _) = asked(&see(&mut s, &game(100.0))).expect("at the start");
    s.on_plan_advice(first, Ok(vec!["Opening plan.".into()]));
    assert_eq!(asked(&see(&mut s, &game(399.0))), None);

    let (second, context) = asked(&see(&mut s, &game(400.0))).expect("five minutes on");
    assert!(context.contains("6 minutes old"), "{context}");
    assert!(
        !context.contains("Enemy 3"),
        "no player's name is sent: {context}"
    );
    // Still the lane: its opponents are named, and no mid game advice is handed over.
    assert!(
        context.contains("Enemy bot lane: Caitlyn and Lux"),
        "{context}"
    );
    assert!(!context.contains("Take mid lane"), "{context}");
    // The last answer stands while the next is on its way, and a late one is dropped.
    assert_eq!(plan_of(&s).1, ["Opening plan."]);
    s.on_plan_advice(first, Ok(vec!["Stale.".into()]));
    assert_eq!(plan_of(&s).1, ["Opening plan."]);
    s.on_plan_advice(second, Ok(vec!["Lane plan.".into()]));
    assert_eq!(plan_of(&s).1, ["Lane plan."]);

    assert!(asked(&see(&mut s, &game(700.0))).is_some());
    // Laning ends at 14:00, before the next five minutes are up.
    let (mid, _) = asked(&see(&mut s, &game(841.0))).expect("when laning ends");
    let view = s.view().unwrap().plan.unwrap();
    assert_eq!((view.source.as_str(), view.phase), ("rules", "mid"));
    s.on_plan_advice(mid, Ok(vec!["Take mid.".into()]));
    assert_eq!(plan_of(&s).1, ["Take mid."]);
}

#[test]
fn a_game_first_seen_late_waits_before_asking_claude() {
    let mut s = session(ALL, true);
    assert_eq!(asked(&see(&mut s, &game(900.0))), None);
    assert_eq!(asked(&see(&mut s, &game(1100.0))), None);
    assert!(asked(&see(&mut s, &game(1200.0))).is_some());
}

#[test]
fn a_failed_update_keeps_the_last_plan_and_says_which_it_is() {
    let mut s = session(ALL, true);
    let (first, _) = asked(&see(&mut s, &game(100.0))).unwrap();
    s.on_plan_advice(first, Ok(vec!["Opening plan.".into()]));
    let (second, _) = asked(&see(&mut s, &game(400.0))).unwrap();
    s.on_plan_advice(second, Err("timed out".into()));
    assert_eq!(plan_of(&s).1, ["Opening plan."]);
    let notices = s.view().unwrap().notices;
    assert!(notices[0].contains("its last plan"), "{notices:?}");
}

#[test]
fn the_late_game_alone_is_not_another_paid_question() {
    let mut s = session(ALL, true);
    see(&mut s, &game(100.0));
    let (mid, context) = asked(&see(&mut s, &game(1400.0))).unwrap();
    assert!(context.contains("mid game"), "{context}");
    s.on_plan_advice(mid, Ok(vec!["Take mid.".into()]));
    assert_eq!(asked(&see(&mut s, &game(1500.0))), None);
    assert_eq!(plan_of(&s), ("late", vec!["Take mid.".to_owned()]));
}

#[test]
fn the_games_positions_replace_the_players_guess_of_the_lane() {
    // The player had them the wrong way round in champion select.
    let guess = Correction {
        adc: Some(LUX),
        support: Some(CAITLYN),
        solo: None,
    };
    let lane_of = |labelled: bool| {
        let mut s = session(ALL, true);
        s.on_draft(&draft(JINX, THRESH, &[CAITLYN, LUX]), &guess, Mode::Rift);
        let mut g = game(100.0);
        if !labelled {
            for i in 5..10 {
                g["allPlayers"][i]["position"] = json!("");
            }
        }
        asked(&see(&mut s, &g)).unwrap().1
    };
    assert!(lane_of(true).contains("Enemy bot lane: Caitlyn and Lux"));
    assert!(lane_of(false).contains("Enemy bot lane: Lux and Caitlyn"));
}

#[test]
fn claude_may_answer_with_items_the_statistics_do_not_list() {
    let (mut session, asked) = caitlyn_ahead(true);
    let (version, request) = asked.unwrap();
    for id in [3153, 6673] {
        assert!(request.items.contains(&id), "{id}");
    }
    assert!(request
        .context
        .contains("at most one of Immortal Shieldbow"));
    let items = [3153, 3036, 6673].map(|id| (id, "Why.".to_owned()));
    session.on_items_advice(
        version,
        Ok(BuildAdvice {
            items: items.into(),
        }),
    );
    let view = session.view().unwrap().items.unwrap();
    assert_eq!(view.source, "ai");
    let steps: Vec<u32> = view.steps.iter().map(|s| s.item.id).collect();
    assert!(
        [3153, 3036, 6673].iter().all(|id| steps.contains(id)),
        "{steps:?}"
    );
}

#[test]
fn claude_is_asked_about_items_again_when_laning_ends_and_no_more() {
    let (mut s, asked) = caitlyn_ahead(true);
    let (first, _) = asked.unwrap();
    let mut later = game(900.0);
    give(&mut later, THEIR_ADC, &[6672, 3031]);
    // Not while the first answer is still on its way.
    assert!(asked_items(see(&mut s, &later)).is_none());
    s.on_items_advice(first, Err("Claude took too long".into()));
    let (second, _) = asked_items(see(&mut s, &later)).expect("laning is over");
    assert_ne!(first, second);
    s.on_items_advice(second, Err("Claude took too long".into()));
    score(&mut later, THEIR_SUPPORT, 9, 0, 0);
    assert!(asked_items(see(&mut s, &later)).is_none(), "two a game");
}

#[test]
fn laning_ending_asks_about_items_with_nobody_ahead() {
    let mut s = session(ALL, true);
    see(&mut s, &game(100.0));
    assert!(asked_items(see(&mut s, &game(600.0))).is_none());
    assert!(asked_items(see(&mut s, &game(900.0))).is_some());
    assert!(asked_items(see(&mut s, &game(1000.0))).is_none());
}

#[test]
fn a_second_question_that_fails_leaves_the_rules_answering_the_new_threat() {
    let (mut s, asked) = caitlyn_ahead(true);
    let items = vec![(3153, "Why.".to_owned())];
    s.on_items_advice(asked.unwrap().0, Ok(BuildAdvice { items }));
    let mut later = game(900.0);
    give(&mut later, THEIR_ADC, &[6672, 3031]);
    score(&mut later, THEIR_SUPPORT, 9, 0, 0);
    give(&mut later, THEIR_SUPPORT, &[6655]);
    give(&mut later, ME, &[6672]);
    let (second, _) = asked_items(see(&mut s, &later)).expect("laning is over");
    let has = |s: &Session, id: u32| {
        let steps = s.view().unwrap().items.unwrap().steps;
        steps.iter().any(|step| step.item.id == id)
    };
    assert!(has(&s, 3156), "while it is on its way");
    s.on_items_advice(second, Err("Claude took too long".into()));
    assert!(has(&s, 3156) && has(&s, 3153));
}

#[test]
fn a_clashing_pair_costs_one_item_and_not_the_answer() {
    let (mut s, asked) = caitlyn_ahead(true);
    let items = [3153, 6673, 3156].map(|id| (id, "Why.".to_owned()));
    s.on_items_advice(
        asked.unwrap().0,
        Ok(BuildAdvice {
            items: items.into(),
        }),
    );
    let view = s.view().unwrap().items.unwrap();
    assert_eq!(view.source, "ai");
    let steps: Vec<u32> = view.steps.iter().map(|s| s.item.id).collect();
    assert!(steps.contains(&3153) && steps.contains(&6673));
    assert!(!steps.contains(&3156), "{steps:?}");
}
