mod common;
#[path = "common/server.rs"]
mod server;

use common::*;
use peel_core::client::{ApplyError, League};
use peel_core::mode::Mode;
use serde_json::{json, Value};
use server::Server;

/// `pages` is (id, name, can be edited); `owned` is how many the account has.
async fn fake(pages: &'static [(u64, &'static str, bool)], owned: u32, refuse: bool) -> Server {
    Server::start(move |r| {
        let listed: Vec<Value> = pages
            .iter()
            .map(|(id, name, edit)| json!({"id": id, "name": name, "isDeletable": edit}))
            .collect();
        let body = match (r.method.as_str(), r.path.as_str()) {
            ("GET", "/lol-perks/v1/pages") => json!(listed),
            ("GET", "/lol-perks/v1/inventory") => json!({"ownedPageCount": owned}),
            ("POST", "/lol-perks/v1/pages") if refuse => return (400, b"{}".to_vec()),
            ("POST", "/lol-perks/v1/pages") => json!({"id": 99}),
            ("PUT", _) | ("PATCH", _) => return (204, vec![]),
            ("GET", "/lol-gameflow/v1/session") => json!({"phase":"ChampSelect","map":{"id":11}}),
            ("GET", "/lol-summoner/v1/current-summoner") => {
                json!({"gameName":"Me","tagLine":"EUW"})
            }
            ("GET", "/riotclient/region-locale") => json!({"region":"EUW"}),
            ("GET", "/lol-summoner/v2/summoners/puuid/duo") => {
                json!({"gameName":"Duo","tagLine":"123"})
            }
            ("GET", "/lol-summoner/v2/summoners/puuid/hidden") => {
                json!({"gameName":"","tagLine":""})
            }
            _ => return (404, b"{}".to_vec()),
        };
        (200, body.to_string().into_bytes())
    })
    .await
}

fn league(server: &Server) -> League {
    League::at(&server.url, "pw")
}

fn sent(server: &Server) -> Vec<(String, String)> {
    server
        .seen()
        .iter()
        .filter(|r| r.method != "GET")
        .map(|r| (r.method.clone(), r.path.clone()))
        .collect()
}

fn call(method: &str, path: &str) -> (String, String) {
    (method.into(), path.into())
}

#[tokio::test]
async fn reads_the_game_the_player_and_partners() {
    let server = fake(&[], 2, false).await;
    let lol = league(&server);
    assert_eq!(
        lol.game().await.unwrap(),
        ("ChampSelect".into(), Mode::Rift)
    );
    assert_eq!(lol.me().await.as_deref(), Some("Me#EUW"));
    assert_eq!(lol.region().await.as_deref(), Some("EUW"));
    assert_eq!(lol.riot_id("duo").await.as_deref(), Some("Duo#123"));
    assert_eq!(lol.riot_id("hidden").await, None);
    assert_eq!(lol.riot_id("../x").await, None);
    assert_eq!(lol.draft().await.unwrap(), None);
    assert!(server.seen()[0].headers.contains("authorization: basic"));
}

#[tokio::test]
async fn the_apps_own_page_is_reused() {
    let server = fake(&[(1, "Mine", true), (7, "Peel: Ashe", true)], 2, false).await;
    league(&server)
        .apply_runes("Jinx", &page(8008), None)
        .await
        .unwrap();
    assert_eq!(
        sent(&server),
        vec![
            call("PUT", "/lol-perks/v1/pages/7"),
            call("PUT", "/lol-perks/v1/currentpage")
        ]
    );
    let body: Value = serde_json::from_str(
        &server
            .seen()
            .iter()
            .find(|r| r.method == "PUT")
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(body["name"], "Peel: Jinx");
    assert_eq!(body["primaryStyleId"], 8000);
    assert_eq!(
        body["selectedPerkIds"],
        json!([8008, 8009, 9103, 8017, 8313, 8321, 5005, 5008, 5011])
    );
}

#[tokio::test]
async fn a_free_slot_gets_a_new_page() {
    let server = fake(&[(1, "Mine", true), (50, "Preset", false)], 2, false).await;
    league(&server)
        .apply_runes("Jinx", &page(8008), None)
        .await
        .unwrap();
    assert_eq!(sent(&server)[0], call("POST", "/lol-perks/v1/pages"));
}

#[tokio::test]
async fn with_no_slot_it_asks_then_overwrites_the_chosen_page() {
    let server = fake(&[(1, "A", true), (2, "B", true)], 2, false).await;
    let result = league(&server).apply_runes("Jinx", &page(8008), None).await;
    let Err(ApplyError::NeedsPage(pages)) = result else {
        panic!("{result:?}")
    };
    assert_eq!(pages.len(), 2);
    assert!(
        sent(&server).is_empty(),
        "nothing is touched without the player's choice"
    );
    // A remembered page that is gone means asking again.
    let gone = league(&server)
        .apply_runes("Jinx", &page(8008), Some(5))
        .await;
    assert!(matches!(gone, Err(ApplyError::NeedsPage(_))));
    league(&server)
        .apply_runes("Jinx", &page(8008), Some(2))
        .await
        .unwrap();
    assert_eq!(sent(&server)[0], call("PUT", "/lol-perks/v1/pages/2"));
}

#[tokio::test]
async fn a_refused_page_is_an_error() {
    let server = fake(&[], 2, true).await;
    let result = league(&server).apply_runes("Jinx", &page(8008), None).await;
    assert!(matches!(result, Err(ApplyError::Failed(_))));
}

#[tokio::test]
async fn spells_are_set_on_the_players_selection() {
    let server = fake(&[], 2, false).await;
    league(&server).set_spells([21, 4]).await.unwrap();
    let request = &server.seen()[0];
    assert_eq!(
        (request.method.as_str(), request.path.as_str()),
        ("PATCH", "/lol-champ-select/v1/session/my-selection")
    );
    assert_eq!(
        serde_json::from_str::<Value>(&request.body).unwrap(),
        json!({"spell1Id":21,"spell2Id":4})
    );
}

#[tokio::test]
async fn a_closed_client_is_not_running() {
    assert!(League::at("http://127.0.0.1:1", "x").game().await.is_err());
}

#[tokio::test]
async fn the_abyss_modes_are_read_from_the_queue_or_else_the_map() {
    for (queue, map, mode) in [
        ("ARAM", "", Mode::Aram),
        ("KIWI", "", Mode::Mayhem),
        ("", "KIWI", Mode::Mayhem),
    ] {
        let server = Server::start(move |_| {
            let session = json!({"phase":"ChampSelect","map":{"id":12,"gameMode":map},
                                 "gameData":{"queue":{"gameMode":queue}}});
            (200, session.to_string().into_bytes())
        })
        .await;
        assert_eq!(
            league(&server).game().await.unwrap().1,
            mode,
            "{queue}/{map}"
        );
    }
}
