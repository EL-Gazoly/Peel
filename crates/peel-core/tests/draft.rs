use peel_core::draft::parse_session;

const SESSION: &str = include_str!("fixtures/session.json");

#[test]
fn unpicked_and_unlabelled_are_none() {
    let d = parse_session(SESSION).unwrap();
    assert_eq!(d.theirs[0].champion_id, None);
    assert_eq!(d.theirs[0].position, None);
    assert_eq!(d.mine[0].position.as_deref(), Some("bottom"));
    assert_eq!(d.mine[0].champion_id, Some(222));
    assert_eq!(d.theirs[1].champion_id, Some(89));
    assert_eq!(d.banned, vec![157, 238]);
    assert_eq!(d.my_cell, 0);
}

#[test]
fn completed_ban_actions_count_when_ban_lists_are_empty() {
    let json = r#"{"localPlayerCellId":0,"myTeam":[],"theirTeam":[],
        "bans":{"myTeamBans":[],"theirTeamBans":[]},
        "actions":[[{"type":"ban","completed":true,"championId":99}]]}"#;
    assert_eq!(parse_session(json).unwrap().banned, vec![99]);
}

#[test]
fn enemy_team_not_visible_yet_still_parses() {
    let d = parse_session(r#"{"localPlayerCellId":2,"myTeam":[{"cellId":2}]}"#).unwrap();
    assert!(d.theirs.is_empty() && d.banned.is_empty());
    assert_eq!(d.mine[0].champion_id, None);
}

#[test]
fn locked_hover_and_phase() {
    let json = r#"{"localPlayerCellId":0,
      "timer":{"phase":"BAN_PICK"},
      "myTeam":[{"cellId":0,"championId":222,"puuid":"a"},
                {"cellId":1,"championId":0,"championPickIntent":412},
                {"cellId":2,"championId":51}],
      "theirTeam":[{"cellId":5,"championId":89},{"cellId":6,"championId":0}],
      "actions":[[{"type":"pick","completed":true,"actorCellId":2,"championId":51},
                  {"type":"pick","completed":false,"actorCellId":0,"championId":222}]]}"#;
    let d = parse_session(json).unwrap();
    assert_eq!(d.phase, "BAN_PICK");
    assert!(!d.mine[0].locked, "hovering is not locked");
    assert!(d.mine[2].locked);
    assert_eq!(d.mine[1].hover, Some(412));
    assert_eq!(d.mine[0].puuid.as_deref(), Some("a"));
    assert!(d.theirs[0].locked, "a visible enemy has locked");
    assert!(!d.theirs[1].locked);
}

#[test]
fn no_timer_is_an_empty_phase() {
    assert_eq!(
        parse_session(r#"{"localPlayerCellId":0}"#).unwrap().phase,
        ""
    );
}

#[test]
fn finished_session_without_actions_counts_as_locked() {
    let json = r#"{"localPlayerCellId":0,"timer":{"phase":"FINALIZATION"},
      "myTeam":[{"cellId":0,"championId":222}]}"#;
    assert!(parse_session(json).unwrap().mine[0].locked);
}

#[test]
fn a_hidden_ally_is_never_identified() {
    let json = r#"{"localPlayerCellId":0,"myTeam":[
        {"cellId":1,"championId":412,"puuid":"abc","nameVisibilityType":"HIDDEN"},
        {"cellId":2,"championId":89,"puuid":"def","nameVisibilityType":"VISIBLE"}]}"#;
    let draft = peel_core::draft::parse_session(json).unwrap();
    assert_eq!(draft.mine[0].puuid, None);
    assert_eq!(draft.mine[1].puuid.as_deref(), Some("def"));
}
