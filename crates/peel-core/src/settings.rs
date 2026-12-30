//! The player's choices, kept as JSON. Keys are never stored here.

use std::{collections::HashMap, io, path::Path};

use serde::{Deserialize, Serialize};

/// Main, secondary and third.
pub type Groups = [Vec<u32>; 3];

/// One switch for each group of live features. All off until the player says so
/// (see `docs/superpowers/results/riot-policy.md`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Switches {
    /// The strip over the game. It only shows what the others work out.
    pub strip: bool,
    pub items: bool,
    pub plan: bool,
    pub watch_out: bool,
    pub fed: bool,
    pub recall: bool,
    pub timers: bool,
    pub jungle: bool,
    /// Review each game afterwards, and say the goal it sets while playing.
    pub review: bool,
}

impl Switches {
    /// Whether anything needs the game to be read at all.
    pub fn any(&self) -> bool {
        self.review || self.advises()
    }

    /// Whether anything is shown during a game.
    pub fn advises(&self) -> bool {
        self.items
            || self.plan
            || self.watch_out
            || self.fed
            || self.recall
            || self.timers
            || self.jungle
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub role: String,
    /// Champion groups for each role.
    pub role_groups: HashMap<String, Groups>,
    pub support_riot_id: String,
    /// Champions the support plays, used when their profile cannot be read.
    pub support_pool: Vec<u32>,
    /// The same two for the ADC the player supports.
    pub adc_riot_id: String,
    pub adc_pool: Vec<u32>,
    pub screen_inches: f32,
    /// 0.75 to 2.
    pub strip_scale: f32,
    /// Percent: 100 to 150.
    pub text_scale: u16,
    pub animations: bool,
    pub auto_apply: bool,
    pub flash_on_f: bool,
    pub ai_model: String,
    /// The rune page the player let Peel overwrite.
    pub overwrite_page: Option<u64>,
    pub live: Switches,
    /// Where the player dragged the strip, in logical pixels.
    pub strip_at: Option<(f64, f64)>,
    /// Wait in the background from login and show at champion select.
    pub open_with_league: bool,
    /// Where the player said League is. Empty: find it automatically.
    pub league_folder: String,
    /// Group moves the player said no to, as (up, down).
    pub declined: Vec<(u32, u32)>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            role: "adc".into(),
            role_groups: HashMap::new(),
            support_riot_id: String::new(),
            support_pool: Vec::new(),
            adc_riot_id: String::new(),
            adc_pool: Vec::new(),
            screen_inches: 34.0,
            strip_scale: 1.0,
            text_scale: 100,
            animations: true,
            auto_apply: false,
            flash_on_f: true,
            ai_model: "claude-sonnet-5-6".into(),
            overwrite_page: None,
            live: Switches::default(),
            strip_at: None,
            open_with_league: true,
            league_folder: String::new(),
            declined: Vec::new(),
        }
    }
}

impl Settings {
    /// The usual role's groups.
    pub fn groups(&self) -> Groups {
        self.groups_for(&self.role)
    }

    pub fn groups_for(&self, role: &str) -> Groups {
        self.role_groups.get(role).cloned().unwrap_or_default()
    }

    /// The saved name and champions of the player in the other half of the bot lane.
    pub fn partner(&self, role: &str) -> (&str, &[u32]) {
        if role == "support" {
            (&self.adc_riot_id, &self.adc_pool)
        } else {
            (&self.support_riot_id, &self.support_pool)
        }
    }

    pub fn set_groups(&mut self, groups: Groups) {
        self.role_groups.insert(self.role.clone(), groups);
        self.tidy();
    }

    /// Drops repeats (the highest group wins) and pulls numbers into range.
    pub fn tidy(&mut self) {
        for groups in self.role_groups.values_mut() {
            let mut seen = Vec::new();
            for group in groups.iter_mut() {
                group.retain(|id| {
                    let new = !seen.contains(id);
                    seen.push(*id);
                    new
                });
            }
        }
        self.text_scale = self.text_scale.clamp(100, 150);
        self.strip_scale = self.strip_scale.clamp(0.75, 2.0);
        if !(10.0..=100.0).contains(&self.screen_inches) {
            self.screen_inches = 34.0;
        }
    }

    /// A missing file is a first run. An unreadable one is set aside and reported.
    pub fn load(path: &Path) -> (Settings, Option<String>) {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return (Settings::default(), None),
            Err(e) => {
                let notice = format!("Settings could not be read ({e}); using defaults.");
                return (Settings::default(), Some(notice));
            }
        };
        match serde_json::from_str::<Settings>(&text) {
            Ok(mut settings) => {
                settings.tidy();
                (settings, None)
            }
            Err(_) => {
                let broken = path.with_extension("json.broken");
                let kept = std::fs::rename(path, &broken).is_ok();
                let notice = if kept {
                    "Settings were damaged; using defaults. The old file is settings.json.broken."
                } else {
                    "Settings were damaged; using defaults."
                };
                (Settings::default(), Some(notice.to_owned()))
            }
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        crate::write_atomic(path, serde_json::to_string_pretty(self)?.as_bytes())
    }
}

/// The strip is 4.5 inches wide on the real screen, snapped to the 8-point grid.
pub fn strip_width(screen_width: f64, screen_height: f64, inches: f32, scale: f32) -> f64 {
    let inches = if inches > 0.0 {
        f64::from(inches)
    } else {
        34.0
    };
    let density = screen_width.hypot(screen_height) / inches;
    (4.5 * density * f64::from(scale) / 8.0).round() * 8.0
}
