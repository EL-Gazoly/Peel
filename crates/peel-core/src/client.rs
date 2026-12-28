//! What Peel reads from and writes to the League client. Loopback only.

use reqwest::Method;
use serde::Serialize;
use serde_json::{json, Value};

use crate::mode::Mode;
use crate::{
    draft::{parse_session, Draft},
    lcu::{loopback_client, LcuError},
    lockfile::ClientAuth,
    runes::RunePage,
};

/// Rune pages Peel made are recognised by this.
const OWN_PAGE: &str = "Peel";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PageInfo {
    pub id: u64,
    pub name: String,
}

#[derive(Debug)]
pub enum ApplyError {
    /// No free slot: the player must say which page may be overwritten.
    NeedsPage(Vec<PageInfo>),
    Failed(String),
}

impl From<LcuError> for ApplyError {
    fn from(e: LcuError) -> Self {
        ApplyError::Failed(e.to_string())
    }
}

#[derive(Clone)]
pub struct League {
    http: reqwest::Client,
    base: String,
    password: String,
}

impl League {
    pub fn new(auth: &ClientAuth) -> Result<Self, LcuError> {
        Ok(Self::with(
            loopback_client()?,
            &format!("https://127.0.0.1:{}", auth.port),
            &auth.password,
        ))
    }

    /// For tests against a local stand-in.
    pub fn at(base: &str, password: &str) -> Self {
        Self::with(
            crate::https_client(std::time::Duration::from_secs(2)),
            base,
            password,
        )
    }

    fn with(http: reqwest::Client, base: &str, password: &str) -> Self {
        League {
            http,
            base: base.to_owned(),
            password: password.to_owned(),
        }
    }

    /// The status and body of one call.
    async fn call(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<(u16, String), LcuError> {
        let mut request = self
            .http
            .request(method, format!("{}{path}", self.base))
            .basic_auth("riot", Some(&self.password));
        if let Some(body) = body {
            request = request
                .header("content-type", "application/json")
                .body(body.to_string());
        }
        let response = request.send().await.map_err(|e| {
            if e.is_connect() {
                LcuError::NotRunning
            } else {
                LcuError::Http(e)
            }
        })?;
        let status = response.status().as_u16();
        Ok((status, response.text().await?))
    }

    /// `None` for 404: the thing is not there right now.
    async fn get(&self, path: &str) -> Result<Option<Value>, LcuError> {
        match self.call(Method::GET, path, None).await? {
            (200, body) => Ok(Some(serde_json::from_str(&body)?)),
            (404, _) => Ok(None),
            (status, _) => Err(LcuError::Status(status)),
        }
    }

    async fn send(&self, method: Method, path: &str, body: Value) -> Result<String, LcuError> {
        match self.call(method, path, Some(body)).await? {
            (200..=299, body) => Ok(body),
            (status, _) => Err(LcuError::Status(status)),
        }
    }

    /// The client's phase and the kind of game of the lobby or game.
    pub async fn game(&self) -> Result<(String, Mode), LcuError> {
        let Some(session) = self.get("/lol-gameflow/v1/session").await? else {
            return Ok(("None".into(), Mode::default()));
        };
        Ok((
            session["phase"].as_str().unwrap_or("None").to_owned(),
            Mode::of(
                session["map"]["id"]
                    .as_u64()
                    .and_then(|id| u32::try_from(id).ok())
                    .filter(|&id| id > 0),
                session["gameData"]["queue"]["gameMode"]
                    .as_str()
                    // Empty until the client has filled the queue in.
                    .filter(|mode| !mode.is_empty())
                    .or(session["map"]["gameMode"].as_str())
                    .unwrap_or_default(),
            ),
        ))
    }

    pub async fn draft(&self) -> Result<Option<Draft>, LcuError> {
        match self
            .call(Method::GET, "/lol-champ-select/v1/session", None)
            .await?
        {
            (200, body) => Ok(Some(parse_session(&body)?)),
            (404, _) => Ok(None),
            (status, _) => Err(LcuError::Status(status)),
        }
    }

    /// The signed-in player as `name#tag`.
    pub async fn me(&self) -> Option<String> {
        riot_id_of(self.get("/lol-summoner/v1/current-summoner").await.ok()??)
    }

    pub async fn region(&self) -> Option<String> {
        let locale = self.get("/riotclient/region-locale").await.ok()??;
        Some(locale["region"].as_str()?.to_owned()).filter(|r| !r.is_empty())
    }

    /// Another player's `name#tag`, unless champion select hides it.
    pub async fn riot_id(&self, puuid: &str) -> Option<String> {
        if !puuid
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return None;
        }
        let path = format!("/lol-summoner/v2/summoners/puuid/{puuid}");
        riot_id_of(self.get(&path).await.ok()??)
    }

    /// Writes the page to Peel's own rune page and selects it.
    pub async fn apply_runes(
        &self,
        champion: &str,
        page: &RunePage,
        overwrite: Option<u64>,
    ) -> Result<(), ApplyError> {
        let pages = self.get("/lol-perks/v1/pages").await?.unwrap_or_default();
        let editable: Vec<PageInfo> = pages
            .as_array()
            .into_iter()
            .flatten()
            .filter(|p| p["isDeletable"].as_bool() == Some(true))
            .filter_map(|p| {
                Some(PageInfo {
                    id: p["id"].as_u64()?,
                    name: p["name"].as_str().unwrap_or_default().to_owned(),
                })
            })
            .collect();
        let perks: Vec<u32> = page
            .primary
            .iter()
            .chain(&page.secondary)
            .chain(&page.shards)
            .copied()
            .collect();
        let body = json!({
            "name": format!("{OWN_PAGE}: {champion}"),
            "primaryStyleId": page.primary_tree,
            "subStyleId": page.secondary_tree,
            "selectedPerkIds": perks,
            "current": true,
        });
        let own = editable.iter().find(|p| p.name.starts_with(OWN_PAGE));
        let target = match own {
            Some(own) => Some(own.id),
            None => {
                let owned = self
                    .get("/lol-perks/v1/inventory")
                    .await?
                    .and_then(|i| i["ownedPageCount"].as_u64())
                    .unwrap_or(0);
                if (editable.len() as u64) < owned {
                    None
                } else {
                    match overwrite.filter(|id| editable.iter().any(|p| p.id == *id)) {
                        Some(id) => Some(id),
                        None => return Err(ApplyError::NeedsPage(editable)),
                    }
                }
            }
        };
        let id = match target {
            Some(id) => {
                self.send(Method::PUT, &format!("/lol-perks/v1/pages/{id}"), body)
                    .await?;
                id
            }
            None => {
                let made = self.send(Method::POST, "/lol-perks/v1/pages", body).await?;
                serde_json::from_str::<Value>(&made)
                    .ok()
                    .and_then(|v| v["id"].as_u64())
                    .ok_or_else(|| ApplyError::Failed("the client made no page".into()))?
            }
        };
        self.send(Method::PUT, "/lol-perks/v1/currentpage", json!(id))
            .await?;
        Ok(())
    }

    /// `[D, F]`.
    pub async fn set_spells(&self, spells: [u32; 2]) -> Result<(), LcuError> {
        self.send(
            Method::PATCH,
            "/lol-champ-select/v1/session/my-selection",
            json!({"spell1Id": spells[0], "spell2Id": spells[1]}),
        )
        .await?;
        Ok(())
    }
}

fn riot_id_of(summoner: Value) -> Option<String> {
    let name = summoner["gameName"].as_str().filter(|s| !s.is_empty())?;
    let tag = summoner["tagLine"].as_str().filter(|s| !s.is_empty())?;
    Some(format!("{name}#{tag}"))
}
