//! Champion select as the app sees it, parsed from `/lol-champ-select/v1/session`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Player {
    pub cell_id: i64,
    /// `None` until the champion is visible.
    pub champion_id: Option<u32>,
    /// `None` when the client does not label the role (usually the enemy team).
    pub position: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Draft {
    pub my_cell: i64,
    pub mine: Vec<Player>,
    pub theirs: Vec<Player>,
    pub banned: Vec<u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Session {
    local_player_cell_id: i64,
    #[serde(default)]
    my_team: Vec<Member>,
    #[serde(default)]
    their_team: Vec<Member>,
    #[serde(default)]
    bans: Bans,
    #[serde(default)]
    actions: Vec<Vec<Action>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Member {
    cell_id: i64,
    #[serde(default)]
    champion_id: i64,
    #[serde(default)]
    assigned_position: String,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Bans {
    #[serde(default)]
    my_team_bans: Vec<i64>,
    #[serde(default)]
    their_team_bans: Vec<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Action {
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    completed: bool,
    #[serde(default)]
    champion_id: i64,
}

/// The client uses 0 (and sometimes negative numbers) for "no champion".
fn champion(id: i64) -> Option<u32> {
    u32::try_from(id).ok().filter(|&id| id > 0)
}

fn player(m: Member) -> Player {
    Player {
        cell_id: m.cell_id,
        champion_id: champion(m.champion_id),
        position: Some(m.assigned_position).filter(|p| !p.is_empty()),
    }
}

pub fn parse_session(json: &str) -> Result<Draft, serde_json::Error> {
    let s: Session = serde_json::from_str(json)?;
    // Ban lists are not always filled; completed ban actions are the second source.
    let from_actions = s
        .actions
        .iter()
        .flatten()
        .filter(|a| a.kind == "ban" && a.completed)
        .map(|a| a.champion_id);
    let mut banned = Vec::new();
    for id in s
        .bans
        .my_team_bans
        .iter()
        .chain(&s.bans.their_team_bans)
        .copied()
        .chain(from_actions)
        .filter_map(champion)
    {
        if !banned.contains(&id) {
            banned.push(id);
        }
    }
    Ok(Draft {
        my_cell: s.local_player_cell_id,
        mine: s.my_team.into_iter().map(player).collect(),
        theirs: s.their_team.into_iter().map(player).collect(),
        banned,
    })
}
