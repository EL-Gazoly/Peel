#[path = "common/live.rs"]
mod live;

use live::*;
use peel_core::live::feed::parse;
use serde_json::json;

#[test]
fn reads_the_player_the_teams_and_the_events() {
    let mut g = game(754.5);
    g["activePlayer"]["currentGold"] = json!(1234.7);
    give(&mut g, ME, &[1055, 3006]);
    score(&mut g, THEIR_ADC, 3, 1, 2);
    kill(&mut g, THEIR_SUPPORT, 21.5);
    event(&mut g, "DragonKill", 600.0, "Enemy 1", "Fire");
    let game = parsed(&g);
    assert_eq!((game.time, game.map, game.me.index), (754.5, 11, ME));
    assert_eq!(game.mine().key, "Jinx");
    assert_eq!(game.mine().items.len(), 2);
    assert_eq!(game.enemies().count(), 5);
    assert_eq!(game.players[THEIR_ADC].kills, 3);
    assert!(game.players[THEIR_SUPPORT].dead);
    assert!(game.players[THEIR_JUNGLE].smite && !game.mine().smite);
    assert_eq!(game.by_name("Enemy 1").unwrap().key, "Amumu");
    assert_eq!(game.events.last().unwrap().dragon, "Fire");
}

#[test]
fn a_translated_client_still_names_champions_by_id() {
    let mut g = game(10.0);
    g["allPlayers"][ME]["championName"] = json!("金克丝");
    assert_eq!(parsed(&g).mine().key, "Jinx");
}

#[test]
fn not_a_game_yet_or_spectating_is_nothing() {
    assert!(parse("").is_none());
    assert!(parse(r#"{"errorCode":"RESOURCE_NOT_FOUND","httpStatus":404}"#).is_none());
    let mut g = game(10.0);
    g["activePlayer"] = json!({"error": "Spectator mode doesn't currently support this feature"});
    assert!(parse(&g.to_string()).is_none());
}
