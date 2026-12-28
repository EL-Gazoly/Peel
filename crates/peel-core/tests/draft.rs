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
