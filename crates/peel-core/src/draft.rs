//! Champion select as the app sees it, parsed from `/lol-champ-select/v1/session`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Player {
    pub cell_id: i64,
    /// `None` until the champion is visible.
    pub champion_id: Option<u32>,
    /// `None` when the client does not label the role (usually the enemy team).
    pub position: Option<String>,
    /// The pick is final: a completed pick action, or an enemy champion that is visible.
    pub locked: bool,
    /// The champion an ally says they intend to pick.
    pub hover: Option<u32>,
    pub puuid: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Draft {
    pub my_cell: i64,
    pub mine: Vec<Player>,
    pub theirs: Vec<Player>,
    pub banned: Vec<u32>,
    /// `timer.phase`, e.g. `BAN_PICK` or `FINALIZATION`.
    pub phase: String,
    /// The number of the player's skin; 0 is the default.
    pub skin: u32,
    /// ARAM: the champions the team can swap for.
    pub bench: Vec<u32>,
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
    #[serde(default)]
    timer: Timer,
    #[serde(default)]
    bench_champions: Vec<Benched>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Benched {
    #[serde(default)]
    champion_id: i64,
}

#[derive(Deserialize, Default)]
struct Timer {
    #[serde(default)]
    phase: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Member {
    cell_id: i64,
    #[serde(default)]
    champion_id: i64,
    #[serde(default)]
    assigned_position: String,
    #[serde(default)]
    champion_pick_intent: i64,
    /// The champion's id times 1000, plus the skin's number.
    #[serde(default)]
    selected_skin_id: i64,
    #[serde(default)]
    puuid: String,
    /// "HIDDEN" where the client does not show who this is, as in ranked solo.
    #[serde(default)]
    name_visibility_type: String,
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
    #[serde(default)]
    actor_cell_id: i64,
}

/// The client uses 0 (and sometimes negative numbers) for "no champion".
fn champion(id: i64) -> Option<u32> {
    u32::try_from(id).ok().filter(|&id| id > 0)
}

fn player(m: Member, locked: bool) -> Player {
    let champion_id = champion(m.champion_id);
    let hidden = m.name_visibility_type == "HIDDEN";
    Player {
        cell_id: m.cell_id,
        champion_id,
        position: Some(m.assigned_position).filter(|p| !p.is_empty()),
        locked: locked && champion_id.is_some(),
        hover: champion(m.champion_pick_intent),
        // Peel must not identify a player the game hides.
        puuid: Some(m.puuid).filter(|p| !p.is_empty() && !hidden),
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
    let finished = s.timer.phase == "FINALIZATION";
    let picked: Vec<i64> = s
        .actions
        .iter()
        .flatten()
        .filter(|a| a.kind == "pick" && a.completed)
        .map(|a| a.actor_cell_id)
        .collect();
    let skin = s
        .my_team
        .iter()
        .find(|m| m.cell_id == s.local_player_cell_id)
        .filter(|m| m.selected_skin_id / 1000 == m.champion_id)
        .map_or(0, |m| m.selected_skin_id.rem_euclid(1000) as u32);
    Ok(Draft {
        skin,
        bench: s
            .bench_champions
            .iter()
            .filter_map(|b| champion(b.champion_id))
            .collect(),
        my_cell: s.local_player_cell_id,
        mine: s
            .my_team
            .into_iter()
            .map(|m| {
                let locked = finished || picked.contains(&m.cell_id);
                player(m, locked)
            })
            .collect(),
        theirs: s.their_team.into_iter().map(|m| player(m, true)).collect(),
        banned,
        phase: s.timer.phase,
    })
}
