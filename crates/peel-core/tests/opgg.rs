mod common;
#[path = "common/server.rs"]
mod server;

use peel_core::{
    opgg::{champion_key, parse_compact, Opgg},
    stats::{Data, Query},
};
use serde_json::{json, Value};
use server::{temp_dir, Server};

// Shapes copied from real replies, 2026-12-28.
const ANALYSIS: &str = "class LolGetChampionAnalysis: champion,data\nclass Data: summoner_spells,runes\nclass SummonerSpells: ids,ids_names,win,play,pick_rate\nclass Runes: id,primary_page_id,primary_page_name,primary_rune_ids,primary_rune_names,secondary_page_id,secondary_page_name,secondary_rune_ids,secondary_rune_names,stat_mod_ids,stat_mod_names,play,win,pick_rate\n\nLolGetChampionAnalysis(\"JINX\",Data(SummonerSpells([4,21],[4,21],1005,1987,0.68),Runes(8008,8000,\"Precision\",[8008,8009,9103,8017],[\"Lethal Tempo\",\"Presence of Mind\",\"Legend: Bloodline\",\"Cut Down\"],8300,\"Inspiration\",[8313,8321],[\"Triple Tonic\",\"Cash Back\"],[5005,5008,5011],[5005,5008,5011],42642,21657,0.35)))";
const SYNERGIES: &str = "class LolGetChampionSynergies: data\nclass Data: synergies\nclass Synergie: synergy_champion_name,play,win\n\nLolGetChampionSynergies(Data([Synergie(\"Kai'Sa\",9262,4987),Synergie(\"Nunu & Willump\",10,5)]))";
const POOL: &str = "class LolGetSummonerProfile: data\nclass Data: summoner\nclass Summoner: most_champions\nclass MostChampions: champion_stats\nclass ChampionStat: play,win,champion_name\n\nLolGetSummonerProfile(Data(Summoner(MostChampions([ChampionStat(63,31,\"Lulu\")]))))";

fn reply(text: &str) -> Vec<u8> {
    json!({"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":text}]}})
        .to_string()
        .into_bytes()
}

async fn fake() -> Server {
    Server::start(|r| {
        let body: Value = serde_json::from_str(&r.body).unwrap_or_default();
        let guide = json!({"data":{
            "counters":[{"champion_name":"Caitlyn","play":1000,"win":520}],
            "runes":[{"primary_page_id":8000,"primary_rune_ids":[8005,8009,9103,8017],
                "secondary_page_id":8200,"secondary_rune_ids":[8233,8236],"stat_mod_ids":[5008,5008,5001],"play":40,"win":22}],
            "summoner_spells":[{"ids":[4,7],"play":30,"win":15}]}});
        match body["params"]["name"].as_str() {
            Some("lol_get_champion_analysis") => (200, reply(ANALYSIS)),
            Some("lol_get_champion_synergies") => (200, reply(SYNERGIES)),
            Some("lol_get_summoner_profile") => (200, reply(POOL)),
            Some("lol_get_lane_matchup_guide") => (200, reply(&guide.to_string())),
            // The real server also answers as an event stream.
            _ => {
                let error = json!({"jsonrpc":"2.0","id":1,"error":{"code":-32603,"message":"Unknown champion provided."}});
                (200, format!("event: message\ndata: {error}\n\n").into_bytes())
            }
        }
    })
    .await
}

fn build(champion: &str) -> Query {
    Query::Build {
        champion: champion.into(),
        position: "adc".into(),
    }
}

#[test]
fn champion_names_become_opgg_keys() {
    assert_eq!(champion_key("Kai'Sa"), "KAISA");
    assert_eq!(champion_key("Nunu & Willump"), "NUNU_WILLUMP");
    assert_eq!(champion_key("Dr. Mundo"), "DR_MUNDO");
}

#[test]
fn compact_replies_parse_into_named_fields() {
    let v = parse_compact(ANALYSIS).unwrap();
    assert_eq!(v["data"]["runes"]["primary_rune_ids"][0], 8008);
    assert_eq!(
        v["data"]["runes"]["primary_rune_names"][2],
        "Legend: Bloodline"
    );
    assert_eq!(
        parse_compact(SYNERGIES).unwrap()["data"]["synergies"][1]["synergy_champion_name"],
        "Nunu & Willump"
    );
    assert!(parse_compact("Internal error").is_none());
    assert!(parse_compact("class A: x\n\nA([1,").is_none());
    assert!(parse_compact(&format!("class A: x\n\nA({}", "[".repeat(100_000))).is_none());
}

#[tokio::test]
async fn queries_become_typed_data() {
    let server = fake().await;
    let opgg = Opgg::new(&server.url, None);
    let Data::Pages(pages) = opgg.fetch(&build("Jinx")).await.data else {
        panic!()
    };
    assert_eq!(pages[0].page.primary, [8008, 8009, 9103, 8017]);
    assert_eq!(
        (pages[0].spells, pages[0].games, pages[0].wins),
        ([4, 21], 42642, 21657)
    );

    let q = Query::Synergies {
        champion: "Lulu".into(),
        position: "support".into(),
        partner: "adc".into(),
    };
    let Data::Rows(rows) = opgg.fetch(&q).await.data else {
        panic!()
    };
    assert_eq!(
        (rows[0].champion.as_str(), rows[0].games, rows[0].wins),
        ("Kai'Sa", 9262, 4987)
    );

    let q = Query::Matchups {
        champion: "Jinx".into(),
        position: "adc".into(),
        opponent: "Caitlyn".into(),
    };
    let Data::Rows(rows) = opgg.fetch(&q).await.data else {
        panic!()
    };
    assert_eq!(rows.len(), 1);

    let q = Query::MatchupBuild {
        champion: "Jinx".into(),
        opponent: "Caitlyn".into(),
        position: "adc".into(),
    };
    let Data::Pages(pages) = opgg.fetch(&q).await.data else {
        panic!()
    };
    assert_eq!(
        (pages[0].page.shards, pages[0].spells),
        ([5008, 5008, 5001], [4, 7])
    );

    let q = Query::Pool {
        riot_id: "Duo Name#EUW".into(),
        region: "EUW".into(),
    };
    let Data::Rows(rows) = opgg.fetch(&q).await.data else {
        panic!()
    };
    assert_eq!(rows[0].champion, "Lulu");
    let sent: Value = serde_json::from_str(&server.seen().last().unwrap().body).unwrap();
    assert_eq!(sent["params"]["arguments"]["game_name"], "Duo Name");
    assert_eq!(sent["params"]["arguments"]["tag_line"], "EUW");
}

#[tokio::test]
async fn builds_come_from_the_champion_wide_analysis() {
    let server = fake().await;
    Opgg::new(&server.url, None).fetch(&build("Jinx")).await;
    assert!(server.seen()[0].body.contains("lol_get_champion_analysis"));
}

#[tokio::test]
async fn errors_are_missing_data_not_zeroes() {
    let server = Server::start(|_| (200, reply("Internal error"))).await;
    let opgg = Opgg::new(&server.url, None);
    assert!(matches!(
        opgg.fetch(&build("Nope")).await.data,
        Data::Missing(_)
    ));
    let bad = Query::Pool {
        riot_id: "no tag".into(),
        region: "EUW".into(),
    };
    assert!(matches!(opgg.fetch(&bad).await.data, Data::Missing(_)));
}

#[tokio::test]
async fn the_cache_saves_calls_and_covers_an_outage() {
    let server = fake().await;
    let dir = temp_dir("opgg-cache");
    let opgg = Opgg::new(&server.url, Some(dir.clone()));
    let first = opgg.fetch(&build("Jinx")).await;
    let second = opgg.fetch(&build("Jinx")).await;
    assert_eq!(server.seen().len(), 1);
    assert_eq!((second.stale, &second.data), (false, &first.data));

    server.stop();
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    // Old enough to refresh, but the server is gone.
    let old = Opgg::new(&server.url, Some(dir)).max_age(std::time::Duration::ZERO);
    let third = old.fetch(&build("Jinx")).await;
    assert_eq!((third.stale, third.data), (true, first.data));
    assert!(matches!(
        old.fetch(&build("Ashe")).await.data,
        Data::Missing(_)
    ));
}

#[tokio::test]
async fn item_builds_keep_each_slot_and_its_other_choices() {
    // A real reply for Jinx, cut down.
    let text = "class LolGetChampionAnalysis: data\nclass Data: core_items,boots,starter_items,fifth_items,fourth_items,sixth_items\nclass CoreItems: ids,play,win,pick_rate\n\nLolGetChampionAnalysis(Data(CoreItems([2523,3085,3031],563,298),CoreItems([3006],97643,49903),CoreItems([1086,2003,2003],1805,896),[CoreItems([3085],13650,7217),CoreItems([2523],12916,6624)],[CoreItems([3036],40898,25281,0.47),CoreItems([3033],11757,6765,0.13)],[CoreItems([3026],3419,2164)]))";
    let server = Server::start(move |_| (200, reply(text))).await;
    let query = Query::Items {
        champion: "Jinx".into(),
        position: "adc".into(),
    };
    let Data::Items(build) = Opgg::new(&server.url, None).fetch(&query).await.data else {
        panic!()
    };
    assert_eq!(build.starter, [1086, 2003, 2003]);
    assert_eq!(build.core, [2523, 3085, 3031]);
    assert_eq!(build.boots, [3006]);
    assert_eq!(build.fourth, [3036, 3033]);
    assert_eq!(build.fifth, [3085, 2523]);
    assert_eq!(build.sixth, [3026]);
    assert_eq!(build.games, 563);
    // Each choice keeps the numbers behind it.
    let sizes: Vec<usize> = build.slots.iter().map(Vec::len).collect();
    assert_eq!(sizes, [2, 2, 1]);
    let first = &build.slots[0][0];
    assert_eq!((first.id, first.games, first.wins), (3036, 40_898, 25_281));
    assert!((first.picked - 0.47).abs() < 0.001);
}

#[tokio::test]
async fn skill_order_and_damage_type_are_read() {
    let server = Server::start(|r| {
        let text = if r.body.contains("skill_masteries") {
            "class LolGetChampionAnalysis: data\nclass Data: skill_masteries\nclass SkillMasteries: ids,play,win,pick_rate\n\nLolGetChampionAnalysis(Data(SkillMasteries([\"Q\",\"E\",\"W\"],3732,2185,0.87)))"
        } else {
            "class LolGetChampionAnalysis: data\nclass Data: damage_type\n\nLolGetChampionAnalysis(Data(\"AP\"))"
        };
        (200, reply(text))
    })
    .await;
    let opgg = Opgg::new(&server.url, None);
    let skills = Query::Skills {
        champion: "Kai'Sa".into(),
        position: "adc".into(),
    };
    assert_eq!(
        opgg.fetch(&skills).await.data,
        Data::Skills(vec!["Q".into(), "E".into(), "W".into()])
    );
    let damage = Query::Damage {
        champion: "Lux".into(),
    };
    assert_eq!(opgg.fetch(&damage).await.data, Data::Damage("AP".into()));
}

#[tokio::test]
async fn support_items_start_with_world_atlas_and_never_buy_the_quest_upgrades() {
    const SUPPORT: &str = "class A: data\nclass Data: starter_items,boots,last_items,fourth_items,fifth_items,sixth_items\nclass I: ids,play,win\n\nA(Data(I([2003,2003],3017,1562),I([3009],85621,45031),[I([3190],21580,11069),I([3876],12291,6473),I([3109],9000,4000)],[I([3869],11857,5878),I([3075],3231,1801)],[],[]))";
    let server = Server::start(|r| {
        assert!(r.body.contains("data.last_items"), "{}", r.body);
        (200, reply(SUPPORT))
    })
    .await;
    let opgg = Opgg::new(&server.url, None);
    let query = Query::Items {
        champion: "Thresh".into(),
        position: "support".into(),
    };
    let Data::Items(build) = opgg.fetch(&query).await.data else {
        panic!("no items");
    };
    assert_eq!(build.starter, [3865, 2003, 2003]);
    assert_eq!(build.core, [3190, 3109]);
    assert_eq!(build.fourth, [3075]);
    assert_eq!(build.slots[0].len(), 1, "no quest upgrade there either");
}

#[tokio::test]
async fn lane_shares_come_from_the_position_list() {
    const LIST: &str = "class L: data\nclass Data: positions\nclass Positions: mid\nclass Mid: champion,role_rate\n\nL(Data(Positions([Mid(\"Ahri\",0.91),Mid(\"Lux\",0.3)])))";
    let server = Server::start(|_| (200, reply(LIST))).await;
    let query = Query::LaneShares {
        position: "mid".into(),
    };
    let data = Opgg::new(&server.url, None).fetch(&query).await.data;
    assert_eq!(
        data,
        Data::Shares(vec![("Ahri".into(), 0.91), ("Lux".into(), 0.3)])
    );
}

#[tokio::test]
async fn first_items_against_one_opponent_come_from_the_guide() {
    // A real reply for Jinx against Tristana, cut down.
    let text = r#"{"data":{"single_items":[
        {"depth":2,"items":[{"ids":[3085],"play":4052,"win":2081,"pick_rate":0.71}]},
        {"depth":1,"items":[{"ids":[2523],"play":3992,"win":2010,"pick_rate":0.6571},
                            {"ids":[3032],"play":1163,"win":641,"pick_rate":0.19}]}]}}"#;
    let server = Server::start(move |r| {
        assert!(r.body.contains("lol_get_lane_matchup_guide") && r.body.contains("TRISTANA"));
        (200, reply(text))
    })
    .await;
    let query = Query::MatchupItems {
        champion: "Jinx".into(),
        opponent: "Tristana".into(),
        position: "adc".into(),
    };
    let Data::Choices(list) = Opgg::new(&server.url, None).fetch(&query).await.data else {
        panic!()
    };
    let read: Vec<_> = list.iter().map(|c| (c.id, c.games, c.wins)).collect();
    assert_eq!(read, [(2523, 3992, 2010), (3032, 1163, 641)]);
}

/// One ranked game in the shape of a real match list, with made-up people.
fn game(champion: &str, position: &str, queue: &str, items: &str, result: &str) -> String {
    format!(
        r#"Game("SOME-GAME-ID","{queue}",[Participant(Summoner("Somebody"),"{champion}","{position}",[{items}],Rune(8008),Stats("{result}"))])"#
    )
}

fn match_list(games: &[String]) -> String {
    format!(
        "class A: data\nclass Data: game_history\nclass Game: id,game_type,participants\nclass Participant: summoner,champion_name,position,items,rune,stats\nclass Summoner: game_name\nclass Rune: primary_rune_id\nclass Stats: result\n\nA(Data([{}]))",
        games.join(",")
    )
}

fn top_query() -> Query {
    Query::TopBuilds {
        champion: "Jinx".into(),
        position: "adc".into(),
    }
}

#[tokio::test]
async fn the_best_players_builds_are_counted_and_nobody_is_named() {
    let server = Server::start(|r| {
        if r.body.contains("leaderboard") {
            let text = r#"class L: leaderboard
class E: summoner
class S: game_name,tagline

L([E(S("Somebody","KR1")),E(S("Some \"One\"","KR2")),E(S("Gone","KR3"))])"#;
            return (200, reply(text));
        }
        assert!(r.body.contains("lol_list_summoner_matches"));
        if r.body.contains("Gone") {
            return (500, Vec::new());
        }
        let list: Vec<String> = [
            game("Jinx", "ADC", "SOLORANKED", "6672,3031,3031", "WIN"),
            game("Jinx", "ADC", "SOLORANKED", "6672,1038", "LOSE"),
            // Another champion, place or queue, and a remake: not counted.
            game("Ashe", "ADC", "SOLORANKED", "3085", "WIN"),
            game("Jinx", "MID", "SOLORANKED", "3085", "WIN"),
            game("Jinx", "ADC", "ARAM", "3085", "WIN"),
            game("Jinx", "ADC", "SOLORANKED", "3085", "UNKNOWN"),
        ]
        .into();
        (200, reply(&match_list(&list)))
    })
    .await;
    let dir = temp_dir("opgg-top");
    let opgg = Opgg::new(&server.url, Some(dir.clone()));
    let Data::Top(top) = opgg.fetch(&top_query()).await.data else {
        panic!()
    };
    assert_eq!((top.games, top.wins), (4, 2), "two players, two games each");
    assert_eq!(top.items, [(6672, 4), (1038, 2), (3031, 2)]);
    assert_eq!(top.keystones, [(8008, 4)]);
    assert_eq!(
        server.seen().len(),
        4,
        "one list of players, one per player"
    );
    opgg.fetch(&top_query()).await;
    assert_eq!(server.seen().len(), 4, "kept");
    for file in std::fs::read_dir(dir).unwrap() {
        let text = std::fs::read_to_string(file.unwrap().path()).unwrap();
        assert!(!text.contains("Some") && !text.contains("KR1") && !text.contains("GAME"));
    }
}

#[tokio::test]
async fn no_game_of_the_best_players_is_no_data() {
    let server = Server::start(|_| (200, reply("class L: leaderboard\n\nL([])"))).await;
    let fetched = Opgg::new(&server.url, None).fetch(&top_query()).await;
    assert!(matches!(fetched.data, Data::Missing(_)));
}
