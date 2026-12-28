//! The League client's local interface. Loopback only.

use std::time::Duration;

use crate::{
    draft::{parse_session, Draft},
    lockfile::ClientAuth,
};

#[derive(Debug, thiserror::Error)]
pub enum LcuError {
    #[error("the League client is not running")]
    NotRunning,
    #[error("the League client answered {0}")]
    Status(u16),
    #[error("could not reach the League client: {0}")]
    Http(#[from] reqwest::Error),
    #[error("unexpected champion select data: {0}")]
    Parse(#[from] serde_json::Error),
}

/// The client certificate is self-signed, so verification is relaxed here.
/// This client must only ever be used for 127.0.0.1.
pub fn loopback_client() -> Result<reqwest::Client, LcuError> {
    Ok(reqwest::Client::builder()
        .tls_danger_accept_invalid_certs(true)
        .no_proxy()
        // Windows takes about 2 s to refuse a closed loopback port. A shorter
        // connect timeout still counts as a connection error, so a stale
        // lockfile reads as "not running" there too.
        .connect_timeout(Duration::from_millis(500))
        .timeout(Duration::from_secs(2))
        .build()?)
}

/// Raw champion select JSON, or `None` when not in champion select.
pub async fn fetch_session(
    client: &reqwest::Client,
    auth: &ClientAuth,
) -> Result<Option<String>, LcuError> {
    let url = format!(
        "https://127.0.0.1:{}/lol-champ-select/v1/session",
        auth.port
    );
    let response = client
        .get(url)
        .basic_auth("riot", Some(&auth.password))
        .send()
        .await
        // A refused connection means a stale lockfile.
        .map_err(|e| {
            if e.is_connect() {
                LcuError::NotRunning
            } else {
                LcuError::Http(e)
            }
        })?;
    match response.status().as_u16() {
        404 => Ok(None),
        200 => Ok(Some(response.text().await?)),
        status => Err(LcuError::Status(status)),
    }
}

pub fn interpret(status: u16, body: &str) -> Result<Option<Draft>, LcuError> {
    match status {
        404 => Ok(None),
        200 => Ok(Some(parse_session(body)?)),
        status => Err(LcuError::Status(status)),
    }
}

pub async fn fetch_draft(auth: &ClientAuth) -> Result<Option<Draft>, LcuError> {
    match fetch_session(&loopback_client()?, auth).await? {
        Some(body) => interpret(200, &body),
        None => Ok(None),
    }
}

/// Where the running game answers.
pub const LIVE_URL: &str = "https://127.0.0.1:2999";

/// The Live Client Data reply, or `None` when no game is answering.
pub async fn fetch_game(client: &reqwest::Client, base: &str) -> Option<String> {
    let response = client
        .get(format!("{base}/liveclientdata/allgamedata"))
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    response.text().await.ok()
}
