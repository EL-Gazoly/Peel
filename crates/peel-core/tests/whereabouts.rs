//! Where their jungler, mid and support probably are, from public events only.
#[path = "common/live.rs"]
mod live;

use live::*;
use peel_core::live::whereabouts::{estimate, Where};
use serde_json::Value;

fn of(g: &Value, role: &str) -> Where {
    estimate(&parsed(g))
        .into_iter()
        .find(|w| w.role == role)
        .unwrap()
}

#[test]
fn says_unknown_without_a_clue() {
    let all = estimate(&parsed(&game(600.0)));
    assert_eq!(
        all.iter().map(|w| w.champion.as_str()).collect::<Vec<_>>(),
        ["Amumu", "Ahri", "Lux"]
    );
    assert!(all.iter().all(|w| w.text == "unknown" && w.side.is_none()));
}

#[test]
fn an_objective_is_certain_and_goes_stale() {
    let mut g = game(620.0);
    event(&mut g, "DragonKill", 600.0, "Enemy 1", "Fire");
    assert_eq!(of(&g, "Jungle").text, "bot side, seen 10:00");
    let mut g = game(700.0);
    event(&mut g, "DragonKill", 600.0, "Enemy 1", "Fire");
    assert_eq!(of(&g, "Jungle").text, "unknown");
}

#[test]
fn a_fight_places_them_only_when_the_lanes_agree() {
    // Their jungler helps kill our top.
    let mut g = game(620.0);
    champion_kill(&mut g, 610.0, "Enemy 0", "Ally 0", &["Enemy 1"]);
    assert_eq!(of(&g, "Jungle").text, "probably top side, seen 10:10");
    // Their support roams mid; their mid in mid says nothing new.
    let mut g = game(620.0);
    champion_kill(&mut g, 610.0, "Enemy 2", "Ally 2", &["Enemy 4"]);
    assert_eq!(of(&g, "Support").text, "probably mid, seen 10:10");
    assert_eq!(of(&g, "Mid").text, "unknown");
    // Top and bottom in one fight: no claim.
    let mut g = game(620.0);
    champion_kill(&mut g, 610.0, "Enemy 1", "Ally 0", &["Ally 3"]);
    assert_eq!(of(&g, "Jungle").text, "unknown");
    // After laning, lanes stop meaning places.
    let mut g = game(1500.0);
    champion_kill(&mut g, 1490.0, "Enemy 1", "Ally 0", &[]);
    assert_eq!(of(&g, "Jungle").text, "unknown");
}

#[test]
fn the_dead_say_when_they_return() {
    let mut g = game(600.0);
    kill(&mut g, THEIR_JUNGLE, 20.0);
    assert_eq!(of(&g, "Jungle").text, "dead, back 10:20");
}

#[test]
fn a_respawned_enemy_is_not_left_where_they_died() {
    let mut g = game(640.0);
    champion_kill(&mut g, 600.0, "Enemy 1", "Ally 0", &[]);
    champion_kill(&mut g, 610.0, "Ally 0", "Enemy 1", &[]);
    assert_eq!(of(&g, "Jungle").text, "unknown");
}
