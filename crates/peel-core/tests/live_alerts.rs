#[path = "common/live.rs"]
mod live;

use live::*;
use peel_core::{
    live::{
        alerts::{Alert, Watcher, LINE},
        items::ItemBook,
        order::Next,
    },
    settings::Switches,
    traits::Traits,
};
use serde_json::{json, Value};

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

fn book() -> ItemBook {
    ItemBook::parse(include_str!("fixtures/item.json")).unwrap()
}

/// Infinity Edge, and the gold for it.
fn rich() -> Option<Next> {
    Some(Next {
        id: 3031,
        cost_left: 3500,
        sell: None,
        affordable: true,
        parts: vec![],
        first_buy: vec![],
    })
}

fn watch(watcher: &mut Watcher, g: &Value, next: Option<Next>, switches: Switches) -> Vec<Alert> {
    let game = parsed(g);
    let book = book();
    watcher.observe(&game, &book);
    watcher.alerts(&game, &switches, next.as_ref(), &book, &Traits::builtin())
}

fn once(g: &Value, next: Option<Next>) -> Vec<Alert> {
    watch(&mut Watcher::default(), g, next, ALL)
}

fn of(alerts: &[Alert], kind: &str) -> Option<String> {
    alerts
        .iter()
        .find(|a| a.kind == kind)
        .map(|a| a.text.clone())
}

fn health(g: &mut Value, share: f64) {
    g["activePlayer"]["championStats"]["currentHealth"] = json!(1000.0 * share);
}

#[test]
fn enough_gold_low_health_and_low_mana_each_suggest_a_recall() {
    let g = game(600.0);
    assert!(of(&once(&g, rich()), "recall")
        .unwrap()
        .contains("Infinity Edge"));
    let mut g = game(600.0);
    health(&mut g, 0.2);
    assert!(of(&once(&g, None), "recall").unwrap().contains("health"));
    let mut g = game(600.0);
    g["activePlayer"]["championStats"]["resourceValue"] = json!(20.0);
    assert!(of(&once(&g, None), "recall").unwrap().contains("mana"));
    assert!(of(&once(&game(600.0), None), "recall").is_none());
}

#[test]
fn no_recall_advice_while_dead_or_in_base() {
    let mut g = game(600.0);
    health(&mut g, 0.0);
    kill(&mut g, ME, 20.0);
    assert!(of(&once(&g, rich()), "recall").is_none());
    // Just respawned.
    let mut watcher = Watcher::default();
    watch(&mut watcher, &g, rich(), ALL);
    let mut still = game(619.0);
    kill(&mut still, ME, 1.0);
    watch(&mut watcher, &still, rich(), ALL);
    assert!(of(&watch(&mut watcher, &game(625.0), rich(), ALL), "recall").is_none());
    assert!(of(&watch(&mut watcher, &game(660.0), rich(), ALL), "recall").is_some());
    // Just bought something.
    let mut watcher = Watcher::default();
    watch(&mut watcher, &game(600.0), None, ALL);
    let mut g = game(601.0);
    give(&mut g, ME, &[1038]);
    assert!(of(&watch(&mut watcher, &g, rich(), ALL), "recall").is_none());
}

#[test]
fn low_health_does_not_flicker_around_the_line() {
    let mut watcher = Watcher::default();
    let mut shown = |share: f64, time: f64| {
        let mut g = game(time);
        health(&mut g, share);
        of(&watch(&mut watcher, &g, None, ALL), "recall").is_some()
    };
    assert!(shown(0.34, 600.0));
    assert!(shown(0.38, 601.0), "still low");
    assert!(!shown(0.50, 602.0));
    assert!(!shown(0.38, 603.0), "not low enough to start again");
}

#[test]
fn a_dead_enemy_bot_lane_makes_it_a_good_time() {
    let mut g = game(600.0);
    kill(&mut g, THEIR_ADC, 30.0);
    let text = of(&once(&g, rich()), "recall").unwrap();
    assert!(text.starts_with("Good time to recall"), "{text}");
}

#[test]
fn an_objective_before_you_can_be_back_replaces_the_recall() {
    // Dragon at 5:00; recall plus walk is about 38 s.
    let alerts = once(&game(270.0), rich());
    assert!(of(&alerts, "recall").is_none());
    assert!(of(&alerts, "objective").unwrap().contains("Dragon at 5:00"));
    // With the timers off the recall advice still must not send them away.
    let off = Switches {
        timers: false,
        ..ALL
    };
    let alerts = watch(&mut Watcher::default(), &game(270.0), rich(), off);
    assert!(of(&alerts, "objective").unwrap().contains("Dragon"));
    assert!(of(&alerts, "recall").is_none());
}

#[test]
fn baron_makes_the_recall_shorter() {
    // Dragon respawns at 1300: 40 s away. 8 + 30 + 5 is too close at 40 s; 4 + 30 + 5 is not.
    let mut g = game(1260.0);
    event(&mut g, "DragonKill", 1000.0, "Enemy 1", "Fire");
    assert!(of(&once(&g, rich()), "recall").is_none());
    event(&mut g, "BaronKill", 1200.0, "Ally 1", "");
    assert!(of(&once(&g, rich()), "recall").is_some());
}

#[test]
fn dragon_timers_follow_the_kills_and_turn_into_elder() {
    let mut g = game(850.0);
    event(&mut g, "DragonKill", 600.0, "Enemy 1", "Fire");
    assert!(of(&once(&g, None), "objective")
        .unwrap()
        .contains("Dragon at 15:00"));
    let mut g = game(1810.0);
    for (i, t) in [400.0, 750.0, 1100.0, 1500.0].iter().enumerate() {
        event(
            &mut g,
            "DragonKill",
            *t,
            "Ally 1",
            ["Fire", "Water", "Air", "Earth"][i],
        );
    }
    assert!(of(&once(&g, None), "objective")
        .unwrap()
        .contains("Elder at 31:00"));
}

#[test]
fn a_taken_objective_is_not_announced() {
    let mut g = game(905.0);
    event(&mut g, "DragonKill", 800.0, "Enemy 1", "Fire");
    event(&mut g, "HeraldKill", 902.0, "Enemy 1", "");
    assert!(of(&once(&g, None), "objective").is_none());
}

#[test]
fn an_early_first_kill_is_not_fed() {
    let mut g = game(200.0);
    score(&mut g, THEIR_ADC, 1, 0, 0);
    let game = parsed(&g);
    assert!(Watcher::default()
        .fed(&game, &book(), &Traits::builtin())
        .is_empty());
}

#[test]
fn kills_or_a_gold_lead_make_a_player_fed_and_the_alert_passes() {
    let mut g = game(800.0);
    score(&mut g, 6, 4, 1, 0);
    score(&mut g, THEIR_ADC, 2, 1, 0);
    give(&mut g, THEIR_ADC, &[3031]);
    score(&mut g, ME, 5, 0, 0);
    let fed = Watcher::default().fed(&parsed(&g), &book(), &Traits::builtin());
    let names: Vec<(&str, bool)> = fed.iter().map(|f| (f.champion.as_str(), f.enemy)).collect();
    assert_eq!(names, [("Amumu", true), ("Caitlyn", true), ("Jinx", false)]);
    let mut watcher = Watcher::default();
    assert!(of(&watch(&mut watcher, &g, None, ALL), "threat")
        .unwrap()
        .contains("fed"));
    let mut later = g.clone();
    later["gameData"]["gameTime"] = json!(860.0);
    assert!(of(&watch(&mut watcher, &later, None, ALL), "threat").is_none());
}

#[test]
fn jungle_reminders_use_only_the_clock_and_the_feed() {
    assert!(of(&once(&game(170.0), None), "jungle")
        .unwrap()
        .contains("ward"));
    let mut g = game(700.0);
    kill(&mut g, THEIR_JUNGLE, 30.0);
    assert!(of(&once(&g, None), "jungle").unwrap().contains("dead"));
    let mut g = game(700.0);
    event(&mut g, "DragonKill", 690.0, "Enemy 1", "Fire");
    assert!(of(&once(&g, None), "jungle").unwrap().contains("dragon"));
}

#[test]
fn level_six_is_said_once() {
    let mut watcher = Watcher::default();
    watch(&mut watcher, &game(400.0), None, ALL);
    let mut g = game(401.0);
    g["allPlayers"][THEIR_ADC]["level"] = json!(6);
    assert!(of(&watch(&mut watcher, &g, None, ALL), "level")
        .unwrap()
        .contains("Caitlyn"));
    g["gameData"]["gameTime"] = json!(460.0);
    assert!(of(&watch(&mut watcher, &g, None, ALL), "level").is_none());
    // Opening Peel late says nothing about old news.
    assert!(of(&once(&g, None), "level").is_none());
}

#[test]
fn switched_off_groups_say_nothing() {
    let mut g = game(270.0);
    score(&mut g, 6, 4, 0, 0);
    kill(&mut g, THEIR_JUNGLE, 30.0);
    health(&mut g, 0.1);
    let alerts = watch(&mut Watcher::default(), &g, rich(), Switches::default());
    assert!(alerts.is_empty(), "{alerts:?}");
}

#[test]
fn the_most_urgent_come_first_and_every_line_fits_the_strip() {
    let mut g = game(700.0);
    score(&mut g, 6, 4, 0, 0);
    kill(&mut g, THEIR_JUNGLE, 30.0);
    health(&mut g, 0.1);
    event(&mut g, "DragonKill", 450.0, "Ally 1", "Fire");
    let kinds: Vec<&str> = once(&g, None).iter().map(|a| a.kind).collect();
    assert_eq!(kinds, ["objective", "recall", "threat", "jungle"]);
    let mut g = game(600.0);
    g["allPlayers"][THEIR_ADC]["championName"] = json!("A".repeat(80));
    score(&mut g, THEIR_ADC, 9, 0, 0);
    assert!(once(&g, None)
        .iter()
        .all(|a| a.text.chars().count() <= LINE));
}

#[test]
fn no_timers_outside_the_normal_rules() {
    let at = |mode: &str| {
        let mut g = game(290.0);
        g["gameData"]["gameMode"] = json!(mode);
        of(&once(&g, None), "objective")
    };
    assert!(at("CLASSIC").is_some());
    assert!(at("PRACTICETOOL").is_some());
    assert!(at("SWIFTPLAY").is_none());
}

fn macro_line(g: &Value) -> Option<String> {
    of(&once(g, None), "macro")
}

#[test]
fn no_habit_line_shows_when_nothing_is_true_right_now() {
    for t in 0..30 {
        assert!(macro_line(&game(f64::from(t) * 60.0 + 185.0)).is_none());
    }
}

#[test]
fn what_just_happened_outranks_the_routine_reminder() {
    let mut g = game(600.0);
    g["allPlayers"][THEIR_ADC]["isDead"] = json!(true);
    g["allPlayers"][THEIR_ADC]["respawnTimer"] = json!(20.0);
    assert!(macro_line(&g).unwrap().contains("plates"));

    let mut g = game(1600.0);
    for enemy in [THEIR_ADC, THEIR_SUPPORT, THEIR_JUNGLE] {
        g["allPlayers"][enemy]["isDead"] = json!(true);
        g["allPlayers"][enemy]["respawnTimer"] = json!(30.0);
    }
    assert!(macro_line(&g).unwrap().contains("3 of them are down"));

    let mut g = game(1300.0);
    event(&mut g, "BaronKill", 1290.0, "Ally 1", "");
    assert!(macro_line(&g).unwrap().contains("Baron buff"));
}

#[test]
fn macro_reminders_come_with_the_game_plan_switch() {
    let off = Switches { plan: false, ..ALL };
    let g = game(185.0);
    assert!(of(&watch(&mut Watcher::default(), &g, None, off), "macro").is_none());
}

#[test]
fn a_support_is_never_told_to_stay_with_their_support() {
    for t in 0..12 {
        let mut watcher = Watcher::default();
        watcher.role = &peel_core::role::SUPPORT;
        let g = game(f64::from(t) * 120.0 + 1505.0);
        let shown = watch(&mut watcher, &g, None, ALL);
        assert!(shown.iter().all(|a| !a.text.contains("your support")));
    }
}

#[test]
fn dying_gives_one_plan_with_the_respawn_time_the_buy_and_where_to_go() {
    let mut g = game(270.0);
    kill(&mut g, ME, 20.0);
    let alerts = once(&g, rich());
    assert_eq!(alerts[0].kind, "death");
    assert_eq!(alerts[0].text, "Back 4:50: buy Infinity Edge, then Dragon");
    // Nothing to buy and no objective near.
    let mut g = game(600.0);
    kill(&mut g, ME, 20.0);
    event(&mut g, "DragonKill", 500.0, "Enemy 1", "Fire");
    event(&mut g, "HordeKill", 500.0, "Enemy 1", "");
    assert_eq!(
        of(&once(&g, None), "death").unwrap(),
        "Back 10:20: then your lane"
    );
    // Alive, or with recall tips off, there is none.
    assert!(of(&once(&game(270.0), rich()), "death").is_none());
    let off = Switches {
        recall: false,
        ..ALL
    };
    assert!(of(&watch(&mut Watcher::default(), &g, None, off), "death").is_none());
}

#[test]
fn shopping_says_where_to_go_next() {
    let mut watcher = Watcher::default();
    watch(&mut watcher, &game(600.0), None, ALL);
    let mut g = game(601.0);
    give(&mut g, ME, &[1038]);
    let text = of(&watch(&mut watcher, &g, None, ALL), "back").unwrap();
    assert_eq!(text, "Shopped: ward, then catch your wave");
    let mut later = game(630.0);
    give(&mut later, ME, &[1038]);
    assert!(of(&watch(&mut watcher, &later, None, ALL), "back").is_none());
}

#[test]
fn a_new_finished_item_between_you_and_your_opponent_is_news_once() {
    let mut watcher = Watcher::default();
    watch(&mut watcher, &game(600.0), None, ALL);
    let mut g = game(601.0);
    give(&mut g, ME, &[3031]);
    assert_eq!(
        of(&watch(&mut watcher, &g, None, ALL), "spike").unwrap(),
        "Item up on Caitlyn (last seen): look to trade"
    );
    let mut later = game(640.0);
    give(&mut later, ME, &[3031]);
    assert!(of(&watch(&mut watcher, &later, None, ALL), "spike").is_none());
    let mut behind = game(700.0);
    give(&mut behind, ME, &[3031]);
    give(&mut behind, THEIR_ADC, &[3031, 3031]);
    assert_eq!(
        of(&watch(&mut watcher, &behind, None, ALL), "spike").unwrap(),
        "Caitlyn, last seen, has an item on you: play safe"
    );
    // Already there when Peel first looks: old news.
    let mut old = game(900.0);
    give(&mut old, ME, &[3031]);
    assert!(of(&once(&old, None), "spike").is_none());
}

#[test]
fn your_goal_is_said_only_when_it_matters() {
    let goal = |habit: &str, g: &Value| {
        let mut watcher = Watcher::default();
        watcher.goal = Some(habit.into());
        let on = Switches {
            review: true,
            ..ALL
        };
        of(&watch(&mut watcher, g, None, on), "goal")
    };
    assert_eq!(
        goal("objective", &game(270.0)).unwrap(),
        "Your goal: stay alive for Dragon at 5:00"
    );
    assert!(goal("objective", &game(100.0)).is_none());
    assert!(goal("ganked", &game(180.0)).is_some());
    assert!(goal("ganked", &game(600.0)).is_none());
    let mut g = game(600.0);
    score(&mut g, ME, 0, 3, 0);
    assert!(goal("deaths", &g).is_none(), "only while you wait");
    kill(&mut g, ME, 10.0);
    assert_eq!(
        goal("deaths", &g).unwrap(),
        "Your goal: die less. That is 3 deaths"
    );
}

#[test]
fn a_jungler_seen_near_a_lane_says_what_it_means_for_yours() {
    let line = |at: usize, victim: &str| {
        let mut g = game(620.0);
        champion_kill(&mut g, 610.0, "Enemy 1", victim, &[&format!("Enemy {at}")]);
        of(&once(&g, None), "jungle").unwrap()
    };
    // The player is in the bot lane.
    assert_eq!(
        line(0, "Ally 0"),
        "Their jungler is probably top: safer to push"
    );
    assert_eq!(
        line(3, "Ally 3"),
        "Their jungler is probably bot: play safe"
    );
    assert_eq!(
        line(2, "Ally 2"),
        "Their jungler is probably mid: safer to push"
    );
}

/// The Collector is next and I have this much.
fn collector(gold: f64) -> Option<String> {
    let mut g = game(600.0);
    g["activePlayer"]["currentGold"] = json!(gold);
    let next = Next {
        id: 6676,
        cost_left: 3000,
        sell: None,
        affordable: false,
        parts: vec![3134, 1037, 1018],
        first_buy: vec![],
    };
    of(&once(&g, Some(next)), "recall")
}

#[test]
fn the_recall_waits_for_the_best_part_when_it_is_close() {
    assert_eq!(collector(700.0), None, "nothing worth a trip");
    assert_eq!(
        collector(900.0).unwrap(),
        "Stay for 1,000 gold: Serrated Dirk before Pickaxe"
    );
    assert!(collector(1000.0)
        .unwrap()
        .ends_with("gold for Serrated Dirk"));
}

#[test]
fn gold_does_not_wait_for_a_part_that_is_far_away() {
    let mut g = game(600.0);
    g["activePlayer"]["currentGold"] = json!(900.0);
    let next = Next {
        id: 3031,
        cost_left: 3500,
        sell: None,
        affordable: false,
        parts: vec![1038, 1037, 1018],
        first_buy: vec![],
    };
    let text = of(&once(&g, Some(next)), "recall").unwrap();
    assert!(text.ends_with("gold for Pickaxe"), "{text}");
}

/// My first trip home, with this to buy.
fn first_trip(row: &[u32], dead: bool) -> Vec<Alert> {
    let mut g = game(600.0);
    g["activePlayer"]["currentGold"] = json!(900.0);
    if dead {
        kill(&mut g, ME, 20.0);
    }
    let next = Next {
        id: 6672,
        cost_left: 3000,
        sell: None,
        affordable: false,
        parts: vec![1038, 1042],
        first_buy: row.to_vec(),
    };
    once(&g, Some(next))
}

#[test]
fn the_first_recall_names_what_the_gold_should_become() {
    let text = of(&first_trip(&[1036, 1036, 2031], false), "recall").unwrap();
    assert_eq!(text, "Recall: gold for 2 Long Swords + Refillable Potion");
    let text = of(&first_trip(&[1083, 1036], false), "recall").unwrap();
    assert!(text.ends_with("gold for Cull + Long Sword"), "{text}");
    assert!(text.chars().count() <= LINE);
    let cheap = first_trip(&[1036, 1036], false);
    assert_eq!(of(&cheap, "recall"), None, "700 is not worth a trip");
    let text = of(&first_trip(&[1036, 1036], true), "death").unwrap();
    assert!(text.contains("buy 2 Long Swords"), "{text}");
}

#[test]
fn a_recall_for_health_or_mana_names_the_first_buy_too() {
    let recall = |row: &[u32], mana: bool| {
        let mut g = game(600.0);
        if mana {
            g["activePlayer"]["championStats"]["resourceValue"] = json!(20.0);
        } else {
            health(&mut g, 0.2);
        }
        let next = Next {
            id: 6672,
            cost_left: 3000,
            sell: None,
            affordable: false,
            parts: vec![1038, 1042],
            first_buy: row.to_vec(),
        };
        let text = of(&once(&g, Some(next)), "recall").unwrap();
        assert!(text.chars().count() <= LINE, "{text}");
        text
    };
    assert_eq!(
        recall(&[1036, 1036], false),
        "Recall: low health, buy 2 Long Swords"
    );
    let longest = [1036, 1036, 2031];
    assert_eq!(
        recall(&longest, false),
        "Low health: buy 2 Long Swords + Refillable Potion"
    );
    assert_eq!(
        recall(&longest, true),
        "Recall: low mana, buy 2 Long Swords + Refillable Potion"
    );
}
