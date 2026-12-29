//! Builds a Live Client Data reply shaped like Riot's published sample.
#![allow(dead_code)]
use serde_json::{json, Value};

/// Champion keys in team order: top, jungle, middle, bottom, utility.
pub const ORDER: [&str; 5] = ["Darius", "Zed", "Yasuo", "Jinx", "Thresh"];
pub const CHAOS: [&str; 5] = ["Aatrox", "Amumu", "Ahri", "Caitlyn", "Lux"];
const POSITIONS: [&str; 5] = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "UTILITY"];
/// Index of the player, and of the enemy jungler and bot lane, in `allPlayers`.
pub const ME: usize = 3;
pub const THEIR_JUNGLE: usize = 6;
pub const THEIR_ADC: usize = 8;
pub const THEIR_SUPPORT: usize = 9;

pub fn player(key: &str, team: &str, position: &str, name: &str) -> Value {
    json!({
        "championName": key, "rawChampionName": format!("game_character_displayname_{key}"),
        "team": team, "position": position, "isDead": false, "respawnTimer": 0.0,
        "level": 1, "items": [],
        "scores": {"kills": 0, "deaths": 0, "assists": 0, "creepScore": 0},
        "riotId": format!("{name}#TAG"), "riotIdGameName": name, "summonerName": name,
        "summonerSpells": {"summonerSpellOne": {"rawDisplayName": "GeneratedTip_SummonerSpell_SummonerFlash_DisplayName"},
                           "summonerSpellTwo": {"rawDisplayName": "GeneratedTip_SummonerSpell_SummonerHeal_DisplayName"}},
    })
}

/// A healthy player with full bars, at `time` seconds.
pub fn game(time: f64) -> Value {
    let mut players = Vec::new();
    for (team, champions, prefix) in [("ORDER", ORDER, "Ally"), ("CHAOS", CHAOS, "Enemy")] {
        for (i, key) in champions.iter().enumerate() {
            players.push(player(key, team, POSITIONS[i], &format!("{prefix} {i}")));
        }
    }
    players[THEIR_JUNGLE]["summonerSpells"]["summonerSpellTwo"]["rawDisplayName"] =
        json!("GeneratedTip_SummonerSpell_SummonerSmite_DisplayName");
    json!({
        "activePlayer": {"riotId": "Ally 3#TAG", "summonerName": "Ally 3", "currentGold": 0.0,
            "championStats": {"currentHealth": 1000.0, "maxHealth": 1000.0, "resourceType": "MANA",
                              "resourceValue": 400.0, "resourceMax": 400.0}},
        "allPlayers": players,
        "events": {"Events": [{"EventID": 0, "EventName": "GameStart", "EventTime": 0.0}]},
        "gameData": {"gameMode": "CLASSIC", "gameTime": time, "mapNumber": 11},
    })
}

pub fn give(game: &mut Value, player: usize, items: &[u32]) {
    game["allPlayers"][player]["items"] = items
        .iter()
        .enumerate()
        .map(|(slot, id)| json!({"itemID": id, "slot": slot, "count": 1}))
        .collect();
}

pub fn score(game: &mut Value, player: usize, kills: u32, deaths: u32, assists: u32) {
    game["allPlayers"][player]["scores"] =
        json!({"kills": kills, "deaths": deaths, "assists": assists, "creepScore": 0});
}

pub fn kill(game: &mut Value, player: usize, seconds: f32) {
    game["allPlayers"][player]["isDead"] = json!(true);
    game["allPlayers"][player]["respawnTimer"] = json!(seconds);
}

pub fn event(game: &mut Value, name: &str, time: f64, killer: &str, dragon: &str) {
    game["events"]["Events"].as_array_mut().unwrap().push(
        json!({"EventName": name, "EventTime": time, "KillerName": killer, "DragonType": dragon}),
    );
}

pub fn parsed(game: &Value) -> peel_core::live::feed::Game {
    peel_core::live::feed::parse(&game.to_string()).expect("a game")
}

pub fn champion_kill(game: &mut Value, time: f64, killer: &str, victim: &str, assisters: &[&str]) {
    game["events"]["Events"]
        .as_array_mut()
        .unwrap()
        .push(json!({"EventName": "ChampionKill",
        "EventTime": time, "KillerName": killer, "VictimName": victim, "Assisters": assisters}));
}
