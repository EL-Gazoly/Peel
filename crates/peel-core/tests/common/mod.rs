//! Small hand-written champion data shared by the tests.
#![allow(dead_code)]
use peel_core::{
    catalog::Catalog,
    draft::{Draft, Player},
    runes::RunePage,
    stats::{BuildPage, Row},
};

pub const JINX: u32 = 222;
pub const CAITLYN: u32 = 51;
pub const KAISA: u32 = 145;
pub const EZREAL: u32 = 81;
pub const DRAVEN: u32 = 119;
pub const ASHE: u32 = 22;
pub const LEONA: u32 = 89;
pub const LUX: u32 = 99;
pub const MORGANA: u32 = 25;
pub const LULU: u32 = 117;
pub const NAUTILUS: u32 = 111;
pub const THRESH: u32 = 412;
pub const ZED: u32 = 238;
pub const DARIUS: u32 = 122;
pub const YASUO: u32 = 157;
pub const NEWCOMER: u32 = 999;

pub fn catalog() -> Catalog {
    Catalog::parse(
        "16.24.1",
        include_str!("../fixtures/champion.json"),
        include_str!("../fixtures/runes.json"),
        include_str!("../fixtures/summoner.json"),
    )
    .unwrap()
}

pub fn player(cell: i64, champion: u32, position: &str, locked: bool) -> Player {
    Player {
        cell_id: cell,
        champion_id: (champion > 0).then_some(champion),
        position: (!position.is_empty()).then(|| position.to_owned()),
        locked: locked && champion > 0,
        hover: None,
        puuid: None,
    }
}

/// I am cell 0 (ADC), my support is cell 1. Zero means not picked yet.
pub fn draft(me: u32, support: u32, theirs: &[u32]) -> Draft {
    Draft {
        skin: 0,
        bench: vec![],
        my_cell: 0,
        mine: vec![
            player(0, me, "bottom", false),
            player(1, support, "utility", support > 0),
        ],
        theirs: theirs
            .iter()
            .enumerate()
            .map(|(i, &c)| player(5 + i as i64, c, "", true))
            .collect(),
        banned: vec![],
        phase: "BAN_PICK".into(),
    }
}

pub fn row(champion: &str, games: u32, win_rate: f32) -> Row {
    Row {
        champion: champion.into(),
        games,
        wins: (games as f32 * win_rate / 100.0).round() as u32,
    }
}

pub fn page(keystone: u32) -> RunePage {
    RunePage {
        primary_tree: 8000,
        primary: [keystone, 8009, 9103, 8017],
        secondary_tree: 8300,
        secondary: [8313, 8321],
        shards: [5005, 5008, 5011],
    }
}

pub fn build(keystone: u32, spells: [u32; 2], games: u32) -> BuildPage {
    BuildPage {
        page: page(keystone),
        spells,
        games,
        wins: games / 2,
    }
}

use peel_core::stats::{Data, Facts, Query};

pub fn name(id: u32) -> String {
    catalog().champion(id).unwrap().name.clone()
}

pub fn matchups(facts: &mut Facts, champion: u32, position: &str, rows: Vec<Row>) {
    let query = Query::Matchups {
        champion: name(champion),
        position: position.into(),
        opponent: String::new(),
    };
    facts.insert(query, Data::Rows(rows));
}

pub fn synergies(facts: &mut Facts, champion: u32, partner: &str, rows: Vec<Row>) {
    let query = Query::Synergies {
        champion: name(champion),
        position: if partner == "adc" { "support" } else { "adc" }.into(),
        partner: partner.into(),
    };
    facts.insert(query, Data::Rows(rows));
}

pub fn pool(facts: &mut Facts, riot_id: &str, rows: Vec<Row>) {
    let query = Query::Pool {
        riot_id: riot_id.into(),
        region: "EUW".into(),
    };
    facts.insert(query, Data::Rows(rows));
}
