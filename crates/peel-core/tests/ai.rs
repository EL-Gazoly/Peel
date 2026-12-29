mod common;
#[path = "common/server.rs"]
mod server;

use std::time::Duration;

use common::*;
use peel_core::ai::{Advisor, BuildRequest, PickRequest, RuneRequest};
use serde_json::{json, Value};
use server::Server;

fn message(stop: &str, text: &str) -> Vec<u8> {
    json!({"id":"msg_1","type":"message","role":"assistant","model":"claude-sonnet-5-6",
        "content":[{"type":"text","text":text}],"stop_reason":stop,"stop_sequence":null,
        "usage":{"input_tokens":1,"output_tokens":1}})
    .to_string()
    .into_bytes()
}

async fn answering(status: u16, body: Vec<u8>) -> Server {
    Server::start(move |_| (status, body.clone())).await
}

fn advisor(server: &Server, model: &str) -> Advisor {
    Advisor::new(
        "sk-test-key",
        model,
        Some(&server.url),
        Duration::from_secs(2),
    )
    .unwrap()
}

fn pick_request() -> PickRequest {
    PickRequest {
        champions: vec!["Jinx".into(), "Ashe".into()],
        context: "Draft so far".into(),
    }
}

#[tokio::test]
async fn a_pick_is_asked_with_a_schema_of_the_allowed_champions() {
    let server = answering(
        200,
        message("end_turn", r#"{"champion":"Ashe","reason":"Range."}"#),
    )
    .await;
    let advice = advisor(&server, "claude-sonnet-5-6")
        .pick(&pick_request())
        .await
        .unwrap();
    assert_eq!(
        (advice.champion.as_str(), advice.reason.as_str()),
        ("Ashe", "Range.")
    );

    let sent = &server.seen()[0];
    assert!(sent.path.starts_with("/v1/messages"), "{}", sent.path);
    assert!(sent.headers.contains("authorization: bearer sk-test-key"));
    assert!(!sent.body.contains("sk-test-key"));
    let body: Value = serde_json::from_str(&sent.body).unwrap();
    assert_eq!(body["model"], "claude-sonnet-5-6");
    assert_eq!(body["output_config"]["effort"], "low");
    assert_eq!(
        body["output_config"]["format"]["schema"]["properties"]["champion"]["enum"],
        json!(["Jinx", "Ashe"])
    );
    assert_eq!(
        body["fallbacks"], "default",
        "a refusal is retried on the server"
    );
}

#[tokio::test]
async fn haiku_has_no_server_fallback_to_ask_for() {
    let server = answering(
        200,
        message("end_turn", r#"{"champion":"Ashe","reason":"Range."}"#),
    )
    .await;
    advisor(&server, "claude-haiku-5-5")
        .pick(&pick_request())
        .await
        .unwrap();
    let body: Value = serde_json::from_str(&server.seen()[0].body).unwrap();
    assert!(body.get("fallbacks").is_none());
}

#[tokio::test]
async fn a_rune_page_is_chosen_whole_by_its_number() {
    let request = RuneRequest {
        context: "Jinx into Caitlyn".into(),
        pages: vec![build(8008, [4, 21], 100), build(8021, [4, 7], 900)],
        spells: vec![4, 7, 21],
    };
    let ask = |answer: &'static str| {
        let request = request.clone();
        async move {
            let server = answering(200, message("end_turn", answer)).await;
            let advice = advisor(&server, "claude-sonnet-5-6").runes(&request).await;
            let body: Value = serde_json::from_str(&server.seen()[0].body).unwrap();
            (advice, body)
        }
    };
    let (advice, body) = ask(r#"{"page":2,"spells":[4,21],"reason":"Trades."}"#).await;
    let advice = advice.unwrap();
    assert_eq!((advice.page, advice.spells), (page(8021), [4, 21]));
    let schema = &body["output_config"]["format"]["schema"]["properties"];
    assert_eq!(schema["page"]["enum"], json!([1, 2]));
    assert_eq!(schema["spells"]["items"]["enum"], json!([4, 7, 21]));
    for wrong in [
        r#"{"page":0,"spells":[4,21],"reason":""}"#,
        r#"{"page":3,"spells":[4,21],"reason":""}"#,
    ] {
        assert!(ask(wrong).await.0.is_err());
    }
}

#[tokio::test]
async fn anything_but_a_finished_answer_is_an_error() {
    let good = r#"{"champion":"Ashe","reason":"x"}"#;
    for (status, body) in [
        (200, message("refusal", good)),
        (200, message("max_tokens", "{\"champion\":\"As")),
        (200, message("schema_enforcement_failed", good)),
        (200, message("end_turn", "I would pick Ashe.")),
        (401, br#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#.to_vec()),
    ] {
        let server = answering(status, body).await;
        let result = advisor(&server, "claude-sonnet-5-6").pick(&pick_request()).await;
        assert!(result.is_err(), "{status}");
        assert!(!result.unwrap_err().contains("sk-test-key"));
        assert_eq!(server.seen().len(), 1, "no retries: there is no time for them");
    }
}

#[tokio::test]
async fn a_slow_answer_times_out() {
    let server = Server::start(|_| (0, vec![])).await;
    let advisor = Advisor::new(
        "k",
        "claude-sonnet-5-6",
        Some(&server.url),
        Duration::from_millis(200),
    )
    .unwrap();
    let error = advisor.pick(&pick_request()).await.unwrap_err();
    assert!(error.contains("too long"), "{error}");
}

#[tokio::test]
async fn a_game_plan_comes_back_as_a_few_lines() {
    let lines: Vec<String> = (1..9).map(|i| format!("Line {i}")).collect();
    let server = answering(
        200,
        message("end_turn", &json!({"lines": lines}).to_string()),
    )
    .await;
    let plan = advisor(&server, "claude-sonnet-5-6")
        .plan("Jinx and Thresh against Caitlyn and Lux")
        .await
        .unwrap();
    assert_eq!(plan.len(), 5);
    assert_eq!(plan[0], "Line 1");
}

#[tokio::test]
async fn a_plan_line_said_twice_is_listed_once() {
    let body = json!({"lines": ["Ward.", "Freeze.", "Ward."]}).to_string();
    let server = answering(200, message("end_turn", &body)).await;
    let plan = advisor(&server, "claude-sonnet-5-6")
        .plan("x")
        .await
        .unwrap();
    assert_eq!(plan, ["Ward.", "Freeze."]);
}

#[tokio::test]
async fn a_build_is_asked_from_the_allowed_items() {
    let answer = r#"{"items":[{"id":3006,"reason":""},{"id":6672,"reason":"Early."}]}"#;
    let server = answering(200, message("end_turn", answer)).await;
    let request = BuildRequest {
        context: "Draft".into(),
        items: vec![3006, 6672],
    };
    let advice = advisor(&server, "claude-haiku-5-5")
        .build(&request)
        .await
        .unwrap();
    assert_eq!(advice.items[1], (6672, "Early.".to_owned()));
    let body: Value = serde_json::from_str(&server.seen()[0].body).unwrap();
    assert_eq!(
        body["output_config"]["format"]["schema"]["properties"]["items"]["items"]["properties"]
            ["id"]["enum"],
        json!([3006, 6672])
    );
}

#[tokio::test]
async fn a_rejected_key_says_what_to_do() {
    let body = br#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#;
    let server = answering(401, body.to_vec()).await;
    let why = advisor(&server, "claude-haiku-5-5")
        .pick(&pick_request())
        .await
        .unwrap_err();
    assert!(why.contains("Paste a new one in Settings"), "{why}");
}
