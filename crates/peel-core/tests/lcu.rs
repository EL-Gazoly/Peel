use peel_core::{
    lcu::{fetch_draft, interpret, LcuError},
    lockfile::ClientAuth,
};

#[tokio::test]
async fn closed_port_is_not_running() {
    let auth = ClientAuth {
        port: 1,
        password: "x".into(),
    };
    assert!(matches!(
        fetch_draft(&auth).await,
        Err(LcuError::NotRunning)
    ));
}

#[test]
fn not_found_means_not_in_champion_select() {
    assert!(matches!(interpret(404, "{}"), Ok(None)));
}

#[test]
fn success_is_a_draft_and_other_statuses_are_errors() {
    let body = include_str!("fixtures/session.json");
    assert!(matches!(interpret(200, body), Ok(Some(_))));
    assert!(matches!(interpret(401, ""), Err(LcuError::Status(401))));
    assert!(matches!(
        interpret(200, "nonsense"),
        Err(LcuError::Parse(_))
    ));
}
