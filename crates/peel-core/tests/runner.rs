//! The whole app without its windows, against stand-ins for League, OP.GG and Data Dragon.
mod common;
#[path = "common/live.rs"]
mod live;
#[path = "common/server.rs"]
mod server;

use std::time::Duration;

use common::*;
use peel_core::{
    runner::{run, Command, Config, LeagueSource, Snapshot},
    settings::Settings,
};
use serde_json::{json, Value};
use server::{temp_dir, Server};
use tokio::sync::{mpsc, watch};

fn text(t: &str) -> Vec<u8> {
    json!({"result":{"content":[{"type":"text","text":t}]}})
        .to_string()
        .into_bytes()
}

async fn internet() -> Server {
    Server::start(|r| {
        let body: Value = serde_json::from_str(&r.body).unwrap_or_default();
        if r.method == "POST" {
            let analysis = "class A: data\nclass Data: summoner_spells,runes\nclass S: ids,play,win\nclass R: primary_page_id,primary_rune_ids,secondary_page_id,secondary_rune_ids,stat_mod_ids,play,win\n\nA(Data(S([4,21],10,5),R(8000,[8008,8009,9103,8017],8300,[8313,8321],[5005,5008,5011],100,50)))";
            return match body["params"]["name"].as_str() {
                Some("lol_get_champion_analysis") => (200, text(analysis)),
                _ => (200, text("nothing")),
            };
        }
        if r.path.contains("/data/en_US/champion/") {
            let spells = json!({"data": {"X": {"spells": [
                {"name": "Trap", "description": "Roots the first enemy."}]}}});
            return (200, spells.to_string().into_bytes());
        }
        let file: &[u8] = if r.path == "/api/versions.json" {
            br#"["16.24.1"]"#
        } else if r.path.ends_with("champion.json") {
            include_bytes!("fixtures/champion.json")
        } else if r.path.ends_with("runesReforged.json") {
            include_bytes!("fixtures/runes.json")
        } else if r.path.ends_with("summoner.json") {
            include_bytes!("fixtures/summoner.json")
        } else if r.path.ends_with("item.json") {
            br#"{"data":{}}"#
        } else {
            return (404, vec![]);
        };
        (200, file.to_vec())
    })
    .await
}

/// A champion select in its last seconds, with Jinx locked and no free rune page.
async fn league() -> Server {
    Server::start(|r| {
        let body = match (r.method.as_str(), r.path.as_str()) {
            ("GET", "/lol-gameflow/v1/session") => json!({"phase":"ChampSelect","map":{"id":11}}),
            ("GET", "/lol-champ-select/v1/session") => json!({
                "localPlayerCellId":0,"timer":{"phase":"FINALIZATION"},
                "myTeam":[{"cellId":0,"championId":222,"assignedPosition":"bottom"}],
                "theirTeam":[{"cellId":5,"championId":51}]}),
            ("GET", "/lol-perks/v1/pages") => json!([{"id":3,"name":"Mine","isDeletable":true}]),
            ("GET", "/lol-perks/v1/inventory") => json!({"ownedPageCount":1}),
            ("PUT", _) | ("PATCH", _) => return (204, vec![]),
            _ => return (404, b"{}".to_vec()),
        };
        (200, body.to_string().into_bytes())
    })
    .await
}

async fn until(out: &mut watch::Receiver<Snapshot>, what: &str, done: impl Fn(&Snapshot) -> bool) {
    let waited = tokio::time::timeout(Duration::from_secs(10), out.wait_for(|s| done(s))).await;
    let ok = matches!(waited, Ok(Ok(_)));
    drop(waited);
    assert!(ok, "never saw: {what}; last {:?}", out.borrow().view);
}

#[tokio::test]
async fn champion_select_to_applied_runes() {
    let (internet, league) = (internet().await, league().await);
    let dir = temp_dir("runner");
    let mut settings = Settings {
        auto_apply: true,
        ..Settings::default()
    };
    settings.set_groups([vec![JINX], vec![], vec![]]);
    settings.save(&dir.join("settings.json")).unwrap();

    let (commands, inbox) = mpsc::channel(8);
    let (publish, mut out) = watch::channel(Snapshot::default());
    let config = Config {
        data_dir: dir.clone(),
        opgg_url: internet.url.clone(),
        ddragon_url: internet.url.clone(),
        anthropic_url: None,
        live_url: "http://127.0.0.1:1".into(),
        league: LeagueSource::Fixed {
            url: league.url.clone(),
            password: "pw".into(),
        },
    };
    tokio::spawn(run(config, None, inbox, publish));

    until(&mut out, "a page to choose", |s| !s.pages_needed.is_empty()).await;
    let snapshot = out.borrow().clone();
    assert_eq!(snapshot.view.status, "select");
    assert_eq!(snapshot.view.pick.source, "locked");
    assert!(!snapshot.has_key);
    assert_eq!(snapshot.champions.len(), 16);
    assert!(snapshot.assets.is_some());

    commands.send(Command::ChoosePage(3)).await.unwrap();
    until(&mut out, "runes applied", |s| {
        s.view.runes.as_ref().is_some_and(|r| r.applied) && s.pages_needed.is_empty()
    })
    .await;
    let calls: Vec<String> = league
        .seen()
        .iter()
        .filter(|r| r.method != "GET")
        .map(|r| format!("{} {}", r.method, r.path))
        .collect();
    assert!(
        calls.contains(&"PUT /lol-perks/v1/pages/3".to_string()),
        "{calls:?}"
    );
    assert!(calls.contains(&"PATCH /lol-champ-select/v1/session/my-selection".to_string()));
    assert_eq!(
        Settings::load(&dir.join("settings.json")).0.overwrite_page,
        Some(3)
    );

    let mut changed = out.borrow().settings.clone();
    changed.text_scale = 125;
    commands
        .send(Command::SaveSettings(Box::new(changed)))
        .await
        .unwrap();
    until(&mut out, "saved settings", |s| s.settings.text_scale == 125).await;
    assert_eq!(
        Settings::load(&dir.join("settings.json")).0.overwrite_page,
        Some(3)
    );

    // League closes in the middle of champion select: nothing stale stays up.
    league.stop();
    until(&mut out, "waiting again", |s| {
        s.view.status == "waiting" && s.view.runes.is_none()
    })
    .await;
}

/// A game in progress, with Jinx as the player.
async fn league_in_game() -> Server {
    Server::start(|r| match r.path.as_str() {
        "/lol-gameflow/v1/session" => (
            200,
            json!({"phase":"InProgress","map":{"id":11}})
                .to_string()
                .into_bytes(),
        ),
        _ => (404, b"{}".to_vec()),
    })
    .await
}

async fn feed() -> Server {
    Server::start(|_| (200, live::game(600.0).to_string().into_bytes())).await
}

fn config(dir: &std::path::Path, internet: &Server, league: &Server, feed: &Server) -> Config {
    Config {
        data_dir: dir.to_owned(),
        opgg_url: internet.url.clone(),
        ddragon_url: internet.url.clone(),
        anthropic_url: None,
        league: LeagueSource::Fixed {
            url: league.url.clone(),
            password: "x".into(),
        },
        live_url: feed.url.clone(),
    }
}

#[tokio::test]
async fn a_game_is_read_only_when_a_live_switch_is_on() {
    let (internet, league, feed) = (internet().await, league_in_game().await, feed().await);
    let dir = temp_dir("runner-live");
    let (commands, inbox) = mpsc::channel(4);
    let (publish, mut out) = watch::channel(Snapshot::default());
    tokio::spawn(run(
        config(&dir, &internet, &league, &feed),
        None,
        inbox,
        publish,
    ));

    until(&mut out, "in game", |s| s.view.status == "in_game").await;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert!(feed.seen().is_empty(), "every switch is off");
    assert!(out.borrow().view.live.is_none());

    let mut settings = out.borrow().settings.clone();
    settings.live.watch_out = true;
    settings.live.items = true;
    commands
        .send(Command::SaveSettings(Box::new(settings)))
        .await
        .unwrap();
    until(&mut out, "what to watch for", |s| {
        s.view
            .live
            .as_ref()
            .is_some_and(|l| !l.watch_out.is_empty())
    })
    .await;
    assert!(feed
        .seen()
        .iter()
        .all(|r| r.method == "GET" && r.path == "/liveclientdata/allgamedata"));

    // Some players close the client during a game: the game itself still answers.
    league.stop();
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let snapshot = out.borrow().clone();
    assert_eq!(snapshot.view.status, "in_game");
    feed.stop();
    until(&mut out, "game over", |s| s.view.status == "waiting").await;
}
