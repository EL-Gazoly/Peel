//! The game's own Live Client Data feed (`/liveclientdata/allgamedata`).

use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct Game {
    /// Seconds on the game clock.
    pub time: f64,
    pub map: u32,
    /// "CLASSIC", "PRACTICETOOL", "SWIFTPLAY" and so on.
    pub mode: String,
    pub me: Me,
    pub players: Vec<Player>,
    pub events: Vec<Event>,
}

/// What only the player's own client knows about them.
#[derive(Debug, Clone, PartialEq)]
pub struct Me {
    /// Which of `players` is the player.
    pub index: usize,
    pub gold: f32,
    pub health: f32,
    pub max_health: f32,
    /// Zero for champions that do not use mana.
    pub mana: f32,
    pub max_mana: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    /// Data Dragon's id, the same in every language.
    pub key: String,
    pub champion: String,
    /// "ORDER" or "CHAOS".
    pub team: String,
    /// "top", "jungle", "middle", "bottom", "utility", when the game labels it.
    pub position: Option<String>,
    pub dead: bool,
    pub respawn: f32,
    pub level: u32,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub creeps: u32,
    pub items: Vec<Item>,
    /// Every name the events may call this player by.
    pub names: Vec<String>,
    pub smite: bool,
    /// The number of the skin worn; 0 is the default.
    pub skin: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: u32,
    pub slot: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub name: String,
    pub time: f64,
    pub killer: String,
    /// For a champion kill; empty otherwise.
    pub victim: String,
    pub assisters: Vec<String>,
    /// "Fire", "Elder" and so on, for dragons.
    pub dragon: String,
    /// "Win" or "Lose", on the event that ends the game.
    pub result: String,
}

impl Game {
    pub fn mine(&self) -> &Player {
        &self.players[self.me.index]
    }

    pub fn allies(&self) -> impl Iterator<Item = &Player> {
        let team = self.mine().team.clone();
        self.players.iter().filter(move |p| p.team == team)
    }

    pub fn enemies(&self) -> impl Iterator<Item = &Player> {
        let team = self.mine().team.clone();
        self.players.iter().filter(move |p| p.team != team)
    }

    pub fn by_name(&self, name: &str) -> Option<&Player> {
        self.players
            .iter()
            .find(|p| p.names.iter().any(|n| n == name))
    }
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_owned()
}

fn number(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}

fn whole(v: &Value) -> u32 {
    v.as_f64().map_or(0, |n| n.max(0.0) as u32)
}

fn names(v: &Value) -> Vec<String> {
    ["riotId", "riotIdGameName", "summonerName"]
        .iter()
        .filter_map(|k| v[*k].as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

fn player(v: &Value) -> Player {
    let key = v["rawChampionName"]
        .as_str()
        .and_then(|raw| raw.rsplit('_').next())
        .unwrap_or_default()
        .to_owned();
    let spells = &v["summonerSpells"];
    let smite = ["summonerSpellOne", "summonerSpellTwo"]
        .iter()
        .any(|s| text(&spells[*s]["rawDisplayName"]).contains("Smite"));
    Player {
        skin: whole(&v["skinID"]),
        key,
        champion: text(&v["championName"]),
        team: text(&v["team"]),
        position: Some(text(&v["position"]).to_lowercase()).filter(|p| !p.is_empty()),
        dead: v["isDead"].as_bool().unwrap_or(false),
        respawn: number(&v["respawnTimer"]),
        level: whole(&v["level"]),
        kills: whole(&v["scores"]["kills"]),
        deaths: whole(&v["scores"]["deaths"]),
        assists: whole(&v["scores"]["assists"]),
        creeps: whole(&v["scores"]["creepScore"]),
        items: v["items"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|i| {
                Some(Item {
                    id: whole(&i["itemID"]),
                    slot: whole(&i["slot"]),
                })
                .filter(|i| i.id > 0)
            })
            .collect(),
        names: names(v),
        smite,
    }
}

/// `None` while the game is loading, when spectating, or if the reply is not a game.
pub fn parse(json: &str) -> Option<Game> {
    let v: Value = serde_json::from_str(json).ok()?;
    let active = &v["activePlayer"];
    let mine = names(active);
    let players: Vec<Player> = v["allPlayers"].as_array()?.iter().map(player).collect();
    let index = players
        .iter()
        .position(|p| p.names.iter().any(|n| mine.contains(n)))?;
    let stats = &active["championStats"];
    let mana = stats["resourceType"].as_str() == Some("MANA");
    Some(Game {
        time: v["gameData"]["gameTime"].as_f64()?,
        map: whole(&v["gameData"]["mapNumber"]),
        mode: text(&v["gameData"]["gameMode"]),
        me: Me {
            index,
            gold: number(&active["currentGold"]),
            health: number(&stats["currentHealth"]),
            max_health: number(&stats["maxHealth"]),
            mana: if mana {
                number(&stats["resourceValue"])
            } else {
                0.0
            },
            max_mana: if mana {
                number(&stats["resourceMax"])
            } else {
                0.0
            },
        },
        players,
        events: v["events"]["Events"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|e| Event {
                name: text(&e["EventName"]),
                time: e["EventTime"].as_f64().unwrap_or(0.0),
                killer: text(&e["KillerName"]),
                victim: text(&e["VictimName"]),
                assisters: e["Assisters"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(text)
                    .collect(),
                dragon: text(&e["DragonType"]),
                result: text(&e["Result"]),
            })
            .collect(),
    })
}
