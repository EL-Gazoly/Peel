//! Statistics as the rest of the app sees them, wherever they come from.

use serde::{Deserialize, Serialize};

pub use crate::runes::BuildPage;
use crate::sites::{Wanted, READERS};

/// Fewer games than this are not trusted on their own.
pub const ENOUGH_GAMES: u32 = 200;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub champion: String,
    pub games: u32,
    pub wins: u32,
}

impl Row {
    /// Percent.
    pub fn win_rate(&self) -> f32 {
        if self.games == 0 {
            return 50.0;
        }
        self.wins as f32 * 100.0 / self.games as f32
    }
}

/// No win rates: Riot forbids showing them for augments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Augment {
    pub name: String,
    /// Empty where the source leaves a number out.
    pub text: String,
}

/// The most played items. The later slots list alternatives, most played first.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ItemBuild {
    pub starter: Vec<u32>,
    /// Bought in this order.
    pub core: Vec<u32>,
    pub boots: Vec<u32>,
    pub fourth: Vec<u32>,
    pub fifth: Vec<u32>,
    pub sixth: Vec<u32>,
    /// Games behind the core.
    pub games: u32,
    /// The numbers behind `fourth`, `fifth` and `sixth`, in that order.
    #[serde(default)]
    pub slots: Vec<Vec<Choice>>,
}

/// Counts over the best players' games, and nothing about who they are.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TopBuilds {
    pub games: u32,
    pub wins: u32,
    /// Item and how many games ended with it, most first.
    pub items: Vec<(u32, u32)>,
    pub keystones: Vec<(u32, u32)>,
}

/// A champion's build as another site lists it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SiteBuild {
    pub page: Option<SitePage>,
    /// With boots and a support's quest item, which other sources leave out.
    pub core: Vec<u32>,
    /// What follows the core, one list for each place. No games means picked by hand.
    pub lists: Vec<Vec<Choice>>,
}

/// Runes in no order: only the champion data knows where each one goes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SitePage {
    /// Primary, then secondary.
    pub trees: [u32; 2],
    pub runes: Vec<u32>,
    pub shards: [u32; 3],
    pub spells: [u32; 2],
    pub games: u32,
    pub wins: u32,
}

/// One item in one slot of the build.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Choice {
    pub id: u32,
    pub games: u32,
    pub wins: u32,
    /// The share of builds that have it in this slot, 0 to 1. Zero if the source leaves it out.
    pub picked: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Query {
    /// Same-lane opponents of `champion`. The named opponent only picks the guide page.
    Matchups {
        champion: String,
        position: String,
        opponent: String,
    },
    Synergies {
        champion: String,
        position: String,
        partner: String,
    },
    /// Champion-wide runes and spells.
    Build { champion: String, position: String },
    /// Runes and spells listed for one matchup: extra choices, often from few games.
    MatchupBuild {
        champion: String,
        opponent: String,
        position: String,
    },
    /// The first item bought in one matchup.
    MatchupItems {
        champion: String,
        opponent: String,
        position: String,
    },
    /// Champion-wide items.
    Items { champion: String, position: String },
    /// What the best players of a champion built in their recent ranked games.
    TopBuilds { champion: String, position: String },
    /// The build page of another site (`sites::READERS`).
    SiteBuild {
        site: String,
        champion: String,
        wanted: Wanted,
    },
    /// The order the basic abilities are maxed in.
    Skills { champion: String, position: String },
    /// Whether a champion deals physical or magic damage.
    Damage { champion: String },
    /// How often a champion wins ARAM games.
    AramRecord { champion: String },
    /// ARAM: Mayhem augments often taken on a champion.
    Augments { champion_id: u32 },
    /// The champions played in a position, and how much of their games are spent there.
    LaneShares { position: String },
    /// A player's ranked champions this season. `riot_id` is `name#tag`.
    Pool { riot_id: String, region: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Data {
    Rows(Vec<Row>),
    Pages(Vec<BuildPage>),
    Items(ItemBuild),
    /// Items for one slot, most played first.
    Choices(Vec<Choice>),
    Top(TopBuilds),
    Site(SiteBuild),
    /// "Q", "W" and "E", first maxed first.
    Skills(Vec<String>),
    /// "AD", "AP" or "BOTH".
    Damage(String),
    /// Most often taken first.
    Augments(Vec<Augment>),
    /// Champion and share of its games in the position, 0 to 1.
    Shares(Vec<(String, f32)>),
    /// Why there is nothing.
    Missing(String),
}

/// Everything fetched for the current game.
#[derive(Debug, Clone, Default)]
pub struct Facts {
    data: std::collections::HashMap<Query, Data>,
}

impl Facts {
    pub fn insert(&mut self, query: Query, data: Data) {
        self.data.insert(query, data);
    }

    pub fn has(&self, query: &Query) -> bool {
        self.data.contains_key(query)
    }

    pub fn missing(&self, query: &Query) -> Option<&str> {
        match self.data.get(query) {
            Some(Data::Missing(why)) => Some(why),
            _ => None,
        }
    }

    fn rows(&self, wanted: impl Fn(&Query) -> bool) -> Option<&[Row]> {
        self.data.iter().find_map(|(q, d)| match d {
            Data::Rows(rows) if wanted(q) => Some(rows.as_slice()),
            _ => None,
        })
    }

    pub fn matchups(&self, champion: &str, position: &str) -> Option<&[Row]> {
        self.rows(|q| {
            matches!(q, Query::Matchups { champion: c, position: p, .. } if c == champion && p == position)
        })
    }

    pub fn synergies(&self, champion: &str, partner: &str) -> Option<&[Row]> {
        self.rows(|q| {
            matches!(q, Query::Synergies { champion: c, partner: p, .. } if c == champion && p == partner)
        })
    }

    pub fn pool(&self, riot_id: &str) -> Option<&[Row]> {
        self.rows(|q| matches!(q, Query::Pool { riot_id: id, .. } if id == riot_id))
    }

    pub fn items(&self, query: &Query) -> Option<&ItemBuild> {
        match self.data.get(query) {
            Some(Data::Items(build)) => Some(build),
            _ => None,
        }
    }

    pub fn choices(&self, query: &Query) -> &[Choice] {
        match self.data.get(query) {
            Some(Data::Choices(list)) => list,
            _ => &[],
        }
    }

    pub fn top(&self, query: &Query) -> Option<&TopBuilds> {
        match self.data.get(query) {
            Some(Data::Top(top)) => Some(top),
            _ => None,
        }
    }

    /// What other sites list for a champion, in the order of `sites::READERS`.
    pub fn sites(&self, champion: &str, position: &str) -> Vec<(&'static str, &SiteBuild)> {
        let read = |name: &'static str| {
            self.data.iter().find_map(|(q, d)| match (q, d) {
                (
                    Query::SiteBuild {
                        site,
                        champion: c,
                        wanted,
                    },
                    Data::Site(build),
                ) if site == name && c == champion && wanted.position == position => {
                    Some((name, build))
                }
                _ => None,
            })
        };
        READERS.iter().filter_map(|r| read(r.name)).collect()
    }

    pub fn skills(&self, query: &Query) -> Option<&[String]> {
        match self.data.get(query) {
            Some(Data::Skills(order)) => Some(order),
            _ => None,
        }
    }

    pub fn damage(&self, champion: &str) -> Option<&str> {
        match self.data.get(&Query::Damage {
            champion: champion.to_owned(),
        }) {
            Some(Data::Damage(kind)) => Some(kind),
            _ => None,
        }
    }

    pub fn aram_record(&self, champion: &str) -> Option<&Row> {
        self.rows(|q| matches!(q, Query::AramRecord { champion: c } if c == champion))?
            .first()
    }

    pub fn augments(&self, champion_id: u32) -> &[Augment] {
        match self.data.get(&Query::Augments { champion_id }) {
            Some(Data::Augments(list)) => list,
            _ => &[],
        }
    }

    pub fn shares(&self, position: &str) -> &[(String, f32)] {
        match self.data.get(&Query::LaneShares {
            position: position.to_owned(),
        }) {
            Some(Data::Shares(list)) => list,
            _ => &[],
        }
    }

    pub fn pages(&self, query: &Query) -> Option<&[BuildPage]> {
        match self.data.get(query) {
            Some(Data::Pages(pages)) => Some(pages),
            _ => None,
        }
    }
}

/// A win rate from 0 to 1 less what luck could add to it, so that a few lucky games
/// do not beat many good ones.
pub fn cautious(wins: u32, games: u32) -> f32 {
    let games = games.max(1) as f32;
    let rate = wins as f32 / games;
    rate - (rate * (1.0 - rate) / games).sqrt()
}

/// Whole percent.
pub fn percent(wins: u32, games: u32) -> u32 {
    (wins as f32 * 100.0 / games.max(1) as f32).round() as u32
}

/// The row for a champion, whichever way the source spells the name.
pub fn find<'a>(rows: &'a [Row], champion: &str) -> Option<&'a Row> {
    let key = crate::name_key(champion);
    rows.iter().find(|r| crate::name_key(&r.champion) == key)
}
