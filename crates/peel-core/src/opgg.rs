//! Statistics from OP.GG's MCP server: JSON-RPC over HTTPS, cached on disk.

use std::{
    collections::HashMap,
    hash::{Hash, Hasher},
    path::PathBuf,
    time::{Duration, SystemTime},
};

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::{
    runes::RunePage,
    stats::{BuildPage, Data, ItemBuild, Query, Row},
};

pub const URL: &str = "https://mcp-api.op.gg/mcp";

/// "Kai'Sa" -> "KAISA", "Nunu & Willump" -> "NUNU_WILLUMP".
pub fn champion_key(name: &str) -> String {
    name.replace(['\'', '.'], "")
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("_")
        .to_uppercase()
}

/// Most tools reply in a compact form: `class Name: field,field` headers, then one
/// expression such as `Name("a",[1,2],Other(3))`.
pub fn parse_compact(text: &str) -> Option<Value> {
    let (header, body) = text.split_once("\n\n")?;
    let classes: HashMap<&str, Vec<&str>> = header
        .lines()
        .filter_map(|l| l.strip_prefix("class ")?.split_once(": "))
        .map(|(name, fields)| (name, fields.split(',').collect()))
        .collect();
    let mut rest = body.trim();
    let value = expression(&mut rest, &classes, 0)?;
    rest.is_empty().then_some(value)
}

fn expression(rest: &mut &str, classes: &HashMap<&str, Vec<&str>>, depth: u8) -> Option<Value> {
    if depth > 16 {
        return None;
    }
    *rest = rest.trim_start();
    if let Some(after) = rest.strip_prefix('[') {
        *rest = after;
        return list(rest, ']', classes, depth).map(Value::Array);
    }
    let name_end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(rest.len());
    if rest[name_end..].starts_with('(') && name_end > 0 {
        let fields = classes.get(&rest[..name_end])?;
        *rest = &rest[name_end + 1..];
        let values = list(rest, ')', classes, depth)?;
        let object: Map<String, Value> = fields.iter().map(|f| f.to_string()).zip(values).collect();
        return Some(Value::Object(object));
    }
    // A JSON literal: a string, or a bare number, true, false or null.
    let end = if let Some(quoted) = rest.strip_prefix('"') {
        let mut escaped = false;
        let close = quoted.char_indices().find(|&(_, c)| {
            let ends = c == '"' && !escaped;
            escaped = c == '\\' && !escaped;
            ends
        })?;
        close.0 + 2
    } else {
        rest.find([',', ')', ']']).unwrap_or(rest.len())
    };
    let value = serde_json::from_str(rest[..end].trim()).ok()?;
    *rest = &rest[end..];
    Some(value)
}

fn list(
    rest: &mut &str,
    close: char,
    classes: &HashMap<&str, Vec<&str>>,
    depth: u8,
) -> Option<Vec<Value>> {
    let mut values = Vec::new();
    loop {
        *rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix(close) {
            *rest = after;
            return Some(values);
        }
        values.push(expression(rest, classes, depth + 1)?);
        *rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix(',') {
            *rest = after;
        }
    }
}

/// The reply text of a tool call, from plain JSON or an event stream.
fn reply_text(body: &str) -> Result<String, String> {
    let json = body
        .lines()
        .find_map(|l| l.strip_prefix("data: "))
        .unwrap_or(body);
    let v: Value = serde_json::from_str(json).map_err(|_| "unreadable reply".to_owned())?;
    if let Some(message) = v["error"]["message"].as_str() {
        return Err(message.to_owned());
    }
    let text = v["result"]["content"][0]["text"].as_str().unwrap_or("");
    if v["result"]["isError"].as_bool() == Some(true) {
        return Err(text.to_owned());
    }
    Ok(text.to_owned())
}

fn tool_call(query: &Query) -> Option<(&'static str, Value)> {
    Some(match query {
        Query::Matchups {
            champion,
            position,
            opponent,
        }
        | Query::MatchupBuild {
            champion,
            opponent,
            position,
        } => (
            "lol_get_lane_matchup_guide",
            json!({"position": position, "my_champion": champion_key(champion),
                   "opponent_champion": champion_key(opponent)}),
        ),
        Query::Synergies {
            champion,
            position,
            partner,
        } => (
            "lol_get_champion_synergies",
            json!({"champion": champion_key(champion), "my_position": position,
                   "synergy_position": partner,
                   "desired_output_fields": ["data.synergies[].{synergy_champion_name,play,win}"]}),
        ),
        Query::Build { champion, position } => (
            "lol_get_champion_analysis",
            json!({"game_mode": "ranked", "champion": champion_key(champion), "position": position,
                   "desired_output_fields": [
                       "data.runes.{primary_page_id,primary_rune_ids[],secondary_page_id,secondary_rune_ids[],stat_mod_ids[],play,win}",
                       "data.summoner_spells.{ids[],play,win}"]}),
        ),
        Query::Items { champion, position } => (
            "lol_get_champion_analysis",
            json!({"game_mode": "ranked", "champion": champion_key(champion), "position": position,
                   "desired_output_fields": [
                       "data.starter_items.{ids[],play,win}",
                       "data.boots.{ids[],play,win}",
                       "data.core_items.{ids[],play,win}",
                       "data.fourth_items[].{ids[],play,win}",
                       "data.fifth_items[].{ids[],play,win}",
                       "data.sixth_items[].{ids[],play,win}"]}),
        ),
        Query::Skills { champion, position } => (
            "lol_get_champion_analysis",
            json!({"game_mode": "ranked", "champion": champion_key(champion), "position": position,
                   "desired_output_fields": ["data.skill_masteries.{ids[],play,win}"]}),
        ),
        // The type is the champion's own, so any position answers.
        Query::Damage { champion } => (
            "lol_get_champion_analysis",
            json!({"game_mode": "ranked", "champion": champion_key(champion), "position": "mid",
                   "desired_output_fields": ["data.damage_type"]}),
        ),
        Query::Pool { riot_id, region } => {
            let (name, tag) = riot_id.rsplit_once('#')?;
            (
                "lol_get_summoner_profile",
                json!({"game_name": name.trim(), "tag_line": tag.trim(), "region": region,
                       "desired_output_fields": ["data.summoner.most_champions.champion_stats[].{champion_name,play,win}"]}),
            )
        }
    })
}

fn number(v: &Value) -> Option<u32> {
    v.as_u64().and_then(|n| u32::try_from(n).ok())
}

fn numbers<const N: usize>(v: &Value) -> Option<[u32; N]> {
    let list: Vec<u32> = v.as_array()?.iter().map(number).collect::<Option<_>>()?;
    list.try_into().ok()
}

fn rows(list: &Value, name: &str) -> Option<Vec<Row>> {
    Some(
        list.as_array()?
            .iter()
            .filter_map(|r| {
                Some(Row {
                    champion: r[name].as_str()?.to_owned(),
                    games: number(&r["play"]).filter(|&n| n > 0)?,
                    wins: number(&r["win"])?,
                })
            })
            .collect(),
    )
}

fn ids(v: &Value) -> Vec<u32> {
    v["ids"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(number)
        .collect()
}

/// The first item of each listed choice.
fn choices(v: &Value) -> Vec<u32> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| ids(c).first().copied())
        .collect()
}

fn items(data: &Value) -> Option<ItemBuild> {
    let core = ids(&data["core_items"]);
    (!core.is_empty()).then(|| ItemBuild {
        starter: ids(&data["starter_items"]),
        boots: ids(&data["boots"]),
        fourth: choices(&data["fourth_items"]),
        fifth: choices(&data["fifth_items"]),
        sixth: choices(&data["sixth_items"]),
        games: number(&data["core_items"]["play"]).unwrap_or(0),
        core,
    })
}

fn page(runes: &Value, spells: &Value) -> Option<BuildPage> {
    Some(BuildPage {
        page: RunePage {
            primary_tree: number(&runes["primary_page_id"])?,
            primary: numbers(&runes["primary_rune_ids"])?,
            secondary_tree: number(&runes["secondary_page_id"])?,
            secondary: numbers(&runes["secondary_rune_ids"])?,
            shards: numbers(&runes["stat_mod_ids"])?,
        },
        spells: numbers(&spells["ids"])?,
        games: number(&runes["play"])?,
        wins: number(&runes["win"])?,
    })
}

fn interpret(query: &Query, text: &str) -> Option<Data> {
    let value = match query {
        Query::Matchups { .. } | Query::MatchupBuild { .. } => serde_json::from_str(text).ok()?,
        _ => parse_compact(text)?,
    };
    let data = &value["data"];
    Some(match query {
        Query::Matchups { .. } => Data::Rows(rows(&data["counters"], "champion_name")?),
        Query::Synergies { .. } => Data::Rows(rows(&data["synergies"], "synergy_champion_name")?),
        Query::Pool { .. } => Data::Rows(rows(
            &data["summoner"]["most_champions"]["champion_stats"],
            "champion_name",
        )?),
        Query::Items { .. } => Data::Items(items(data)?),
        Query::Skills { .. } => {
            let order: Vec<String> = data["skill_masteries"]["ids"]
                .as_array()?
                .iter()
                .filter_map(|k| k.as_str().filter(|k| ["Q", "W", "E"].contains(k)))
                .map(str::to_owned)
                .collect();
            (!order.is_empty()).then_some(Data::Skills(order))?
        }
        Query::Damage { .. } => {
            let kind = data["damage_type"].as_str()?;
            ["AD", "AP", "BOTH"]
                .contains(&kind)
                .then(|| Data::Damage(kind.to_owned()))?
        }
        Query::Build { .. } => Data::Pages(vec![page(&data["runes"], &data["summoner_spells"])?]),
        Query::MatchupBuild { .. } => {
            // Runes and spells are listed separately; pair them so that every one of each appears.
            let runes = data["runes"].as_array()?;
            let spells = data["summoner_spells"].as_array()?;
            let longest = runes.len().max(spells.len());
            Data::Pages(
                (0..longest)
                    .filter_map(|i| {
                        page(
                            runes.get(i).or(runes.last())?,
                            spells.get(i).or(spells.last())?,
                        )
                    })
                    .collect(),
            )
        }
    })
}

#[derive(Serialize, Deserialize)]
struct Cached {
    at: u64,
    query: Query,
    data: Data,
}

pub struct Fetched {
    pub data: Data,
    /// From the cache because OP.GG could not be reached.
    pub stale: bool,
}

#[derive(Clone)]
pub struct Opgg {
    url: String,
    http: reqwest::Client,
    cache: Option<PathBuf>,
    max_age: Duration,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl Opgg {
    pub fn new(url: &str, cache: Option<PathBuf>) -> Self {
        Opgg {
            url: url.to_owned(),
            http: crate::https_client(Duration::from_secs(8)),
            cache,
            max_age: Duration::from_secs(12 * 60 * 60),
        }
    }

    pub fn max_age(mut self, age: Duration) -> Self {
        self.max_age = age;
        self
    }

    fn cache_file(&self, query: &Query) -> Option<PathBuf> {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        query.hash(&mut hasher);
        Some(
            self.cache
                .as_ref()?
                .join(format!("{:016x}.json", hasher.finish())),
        )
    }

    pub async fn fetch(&self, query: &Query) -> Fetched {
        let file = self.cache_file(query);
        let cached: Option<Cached> = file
            .as_ref()
            .and_then(|f| std::fs::read(f).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .filter(|c: &Cached| c.query == *query);
        let fresh = cached
            .as_ref()
            .is_some_and(|c| now().saturating_sub(c.at) < self.max_age.as_secs());
        if let (true, Some(c)) = (fresh, &cached) {
            return Fetched {
                data: c.data.clone(),
                stale: false,
            };
        }
        match self.ask(query).await {
            Ok(data) => {
                if let Some(file) = file {
                    let entry = Cached {
                        at: now(),
                        query: query.clone(),
                        data: data.clone(),
                    };
                    if let Ok(bytes) = serde_json::to_vec(&entry) {
                        // A cache that cannot be written only costs a repeat call.
                        let _ = crate::write_atomic(&file, &bytes);
                    }
                }
                Fetched { data, stale: false }
            }
            Err(why) => match cached {
                Some(c) => Fetched {
                    data: c.data,
                    stale: true,
                },
                None => Fetched {
                    data: Data::Missing(why),
                    stale: false,
                },
            },
        }
    }

    async fn ask(&self, query: &Query) -> Result<Data, String> {
        let (name, arguments) = tool_call(query).ok_or("the Riot ID needs a #tag")?;
        let body = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
                          "params": {"name": name, "arguments": arguments}});
        let response = self
            .http
            .post(&self.url)
            .header("content-type", "application/json")
            .header("accept", "application/json, text/event-stream")
            .body(body.to_string())
            .send()
            .await
            .map_err(|_| "OP.GG could not be reached".to_owned())?;
        if !response.status().is_success() {
            return Err(format!("OP.GG answered {}", response.status().as_u16()));
        }
        let body = response
            .text()
            .await
            .map_err(|_| "OP.GG's reply was cut off".to_owned())?;
        interpret(query, &reply_text(&body)?)
            .ok_or_else(|| "OP.GG has no usable data for this".into())
    }
}
