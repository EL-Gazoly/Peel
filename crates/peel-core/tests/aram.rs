mod common;
#[path = "common/live.rs"]
mod live;
#[path = "common/server.rs"]
mod server;

use std::{sync::Arc, time::Duration};

use common::*;
use live::{game, parsed};
use peel_core::{
    draft::{parse_session, Draft},
    engine::{Effect, Engine},
    live::{items::ItemBook, Session},
    mode::Mode,
    opgg::Opgg,
    settings::{Settings, Switches},
    stats::{Augment, Data, ItemBuild, Query, Row},
    traits::Traits,
};
use serde_json::{json, Value};
use server::Server;

fn at(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

#[test]
fn the_map_and_game_mode_name_the_mode() {
    assert_eq!(Mode::of(Some(11), "CLASSIC"), Mode::Rift);
    assert_eq!(Mode::of(None, ""), Mode::Rift);
    assert_eq!(Mode::of(Some(12), "ARAM"), Mode::Aram);
    assert_eq!(Mode::of(Some(12), "KIWI"), Mode::Mayhem);
    assert_eq!(Mode::of(Some(12), "KINGPORO"), Mode::Other);
    assert_eq!(Mode::of(Some(30), "CHERRY"), Mode::Other);
}

#[test]
fn champion_select_reads_the_bench() {
    let json = r#"{"localPlayerCellId":0,"benchChampions":[{"championId":51,"isPriority":false},{"championId":0}],
        "myTeam":[{"cellId":0,"championId":222}]}"#;
    assert_eq!(parse_session(json).unwrap().bench, vec![CAITLYN]);
}

fn reply(text: &str) -> Vec<u8> {
    json!({"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":text}]}})
        .to_string()
        .into_bytes()
}

#[tokio::test]
async fn aram_queries_ask_for_aram_and_single_items() {
    const ITEMS: &str = "class A: data\nclass D: starter_items,boots,last_items,fourth_items,fifth_items,sixth_items\nclass I: ids,play,win\n\nA(D(I([1038,2003],148,74),I([3006],39443,20468),[I([3085],4415,2429),I([3032],3703,2013),I([3031],3537,1944)],[I([3036],12814,6996)],[I([3072],4067,2261)],[I([3153],900,400)]))";
    const RECORD: &str = "class A: data\nclass D: summary\nclass S: average_stats\nclass T: play,win_rate\n\nA(D(S(T(167434,0.52))))";
    const AUGMENTS: &str = "class L: data\nclass D: augments\nclass G: name,desc,popular\n\nL(D([G(\"Rare\",\"One<br>two\",0.1),G(\"Often\",\"<magicDamage>More</magicDamage> damage\",0.5),G(\"Blank\",\"Gain ? haste\",0.3)]))";
    let server = Server::start(|r| {
        let body: Value = serde_json::from_str(&r.body).unwrap_or_default();
        let fields = body["params"]["arguments"]["desired_output_fields"].to_string();
        let text = if body["params"]["name"] == "lol_list_aram_augments" {
            AUGMENTS
        } else if fields.contains("last_items") {
            ITEMS
        } else {
            RECORD
        };
        (200, reply(text))
    })
    .await;
    let opgg = Opgg::new(&server.url, None);

    let items = opgg
        .fetch(&Query::Items {
            champion: "Jinx".into(),
            position: "aram".into(),
        })
        .await;
    let Data::Items(build) = items.data else {
        panic!("{:?}", items.data)
    };
    assert_eq!(
        (build.core, build.boots),
        (vec![3085, 3032, 3031], vec![3006])
    );
    assert_eq!(
        (build.fourth, build.fifth, build.sixth),
        (vec![3036], vec![3072], vec![3153])
    );
    assert_eq!(build.games, 4415);
    assert!(server
        .seen()
        .last()
        .unwrap()
        .body
        .contains("\"game_mode\":\"aram\""));

    let record = opgg
        .fetch(&Query::AramRecord {
            champion: "Jinx".into(),
        })
        .await;
    assert_eq!(
        record.data,
        Data::Rows(vec![Row {
            champion: "Jinx".into(),
            games: 167_434,
            wins: 87_066,
        }])
    );

    let augments = opgg.fetch(&Query::Augments { champion_id: JINX }).await;
    let text = |name: &str, text: &str| Augment {
        name: name.into(),
        text: text.into(),
    };
    assert_eq!(
        augments.data,
        Data::Augments(vec![
            text("Often", "More damage"),
            text("Blank", ""),
            text("Rare", "One two"),
        ])
    );
}

fn engine() -> Engine {
    let settings = Settings {
        auto_apply: true,
        ..Settings::default()
    };
    Engine::new(
        settings,
        Arc::new(catalog()),
        Traits::builtin(),
        true,
        "EUW".into(),
    )
}

fn answer(query: &Query) -> Data {
    match query {
        Query::AramRecord { champion } => Data::Rows(vec![row(
            champion,
            50_000,
            if champion == "Caitlyn" { 55.0 } else { 49.0 },
        )]),
        Query::Build { .. } => Data::Pages(vec![build(8008, [3, 4], 40_000)]),
        Query::Augments { .. } => Data::Augments(vec![Augment {
            name: "Scoped Weapons".into(),
            text: "Range.".into(),
        }]),
        _ => Data::Missing("not found".into()),
    }
}

/// Answers every fetch, and returns the other effects.
fn serve(engine: &mut Engine, effects: Vec<Effect>, now: Duration) -> Vec<Effect> {
    let mut rest = Vec::new();
    for effect in effects {
        let Effect::Fetch(query) = effect else {
            rest.push(effect);
            continue;
        };
        let data = answer(&query);
        let more = engine.on_data(query, data, false, now);
        rest.extend(serve(engine, more, now));
    }
    rest
}

fn bench_draft() -> Draft {
    let mut d = draft(JINX, 0, &[]);
    for p in &mut d.mine {
        p.position = None;
        p.locked = false;
    }
    d.bench = vec![CAITLYN, EZREAL];
    d.phase = "FINALIZATION".into();
    d
}

fn run(mode: Mode) -> (Engine, Vec<Effect>) {
    let mut e = engine();
    e.set_game("ChampSelect", mode, at(0));
    let effects = e.on_draft(Some(bench_draft()), at(0));
    let rest = serve(&mut e, effects, at(0));
    (e, rest)
}

fn paid(effects: &[Effect]) -> bool {
    effects.iter().any(|e| {
        matches!(
            e,
            Effect::AskPick { .. } | Effect::AskRunes { .. } | Effect::AskBuild { .. }
        )
    })
}

#[test]
fn aram_shows_my_champion_the_bench_by_win_rate_and_no_lane_help() {
    let (e, effects) = run(Mode::Aram);
    let v = e.view();
    assert_eq!((v.status.as_str(), v.mode.as_str()), ("select", "aram"));
    assert_eq!(v.pick.best.unwrap().champion.id, JINX);
    let bench: Vec<u32> = v.pick.others.iter().map(|c| c.champion.id).collect();
    assert_eq!(bench, vec![CAITLYN, EZREAL]);
    assert!(v.verdict.unwrap().title.contains("Caitlyn"));
    assert!(v.support.suggestions.is_empty() && v.plan.is_empty() && v.lane.note.is_none());
    assert!(v.runes.is_some() && v.augments.is_empty() && v.notices.is_empty());
    assert!(!paid(&effects), "{effects:?}");
}

#[test]
fn aram_runes_apply_only_once_the_champion_has_settled() {
    let (mut e, effects) = run(Mode::Aram);
    let applies = |effects: &[Effect]| {
        effects
            .iter()
            .filter(|e| matches!(e, Effect::Apply { .. }))
            .count()
    };
    assert_eq!(applies(&effects), 0, "a bench swap may still come");
    assert_eq!(applies(&e.tick(at(4))), 1);
    assert_eq!(applies(&e.tick(at(5))), 0);
}

#[test]
fn mayhem_has_augments_and_spells_but_no_runes_and_never_exhaust() {
    let (mut e, effects) = run(Mode::Mayhem);
    assert!(!paid(&effects));
    assert!(!e
        .tick(at(9))
        .iter()
        .any(|x| matches!(x, Effect::Apply { .. })));
    let v = e.view();
    assert_eq!(v.mode, "mayhem");
    assert!(v.runes.is_none());
    assert_eq!(v.augments[0].name, "Scoped Weapons");
    let spells: Vec<u32> = v.spells.iter().map(|s| s.id).collect();
    assert_eq!(spells, vec![4]);
}

#[test]
fn a_game_on_the_abyss_skips_lane_advice_but_keeps_items_and_augments() {
    const ALL: Switches = Switches {
        strip: true,
        items: true,
        plan: true,
        watch_out: true,
        fed: true,
        recall: true,
        timers: true,
        jungle: true,
        review: true,
    };
    let book = ItemBook::parse(include_str!("fixtures/item.json")).unwrap();
    let mut session = Session::new(
        ALL,
        Arc::new(catalog()),
        Arc::new(book),
        Traits::builtin(),
        true,
    );
    let mut reply = game(600.0);
    reply["gameData"]["gameMode"] = json!("KIWI");
    reply["gameData"]["mapNumber"] = json!(12);
    for player in reply["allPlayers"].as_array_mut().unwrap() {
        player["position"] = json!("NONE");
    }
    session.on_feed(Some(parsed(&reply)));
    let mut waiting = session.advance();
    let mut asked = Vec::new();
    while let Some(effect) = waiting.pop() {
        if let peel_core::live::Effect::Fetch(query) = &effect {
            asked.push(query.clone());
            let data = match query {
                Query::Items { .. } => Data::Items(ItemBuild {
                    core: vec![3085, 3031],
                    boots: vec![3006],
                    games: 4000,
                    ..ItemBuild::default()
                }),
                other => answer(other),
            };
            session.on_data(query.clone(), data);
        } else {
            assert!(
                !matches!(effect, peel_core::live::Effect::AskPlan { .. }),
                "nothing paid"
            );
        }
        waiting.extend(session.advance());
    }
    assert!(asked.iter().all(
        |q| matches!(q, Query::Items { position, .. } if position == "aram")
            || matches!(q, Query::Augments { .. })
    ));
    let view = session.view().unwrap();
    assert!(view.message.is_none() && view.plan.is_none());
    assert_eq!(view.items.unwrap().steps.len(), 3);
    assert_eq!(view.augments.len(), 1);
    assert!(view
        .alerts
        .iter()
        .all(|a| !["objective", "recall", "jungle", "level", "macro"].contains(&a.kind)));
    assert!(session.reviewable().is_none());
}
