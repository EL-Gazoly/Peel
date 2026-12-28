//! Runs the engine: watches the League client, fetches what the engine asks for,
//! and publishes what the screens should show.

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

use tokio::{
    sync::{mpsc, watch},
    time::sleep,
};

use crate::{
    ai::{self, Advisor, PickAdvice, RuneAdvice},
    client::{ApplyError, League, PageInfo},
    ddragon::{self, Cache},
    engine::{Effect, Engine},
    lane::Correction,
    lcu,
    live::{self, abilities, abilities::Ability, feed, Session},
    lockfile::parse_lockfile,
    opgg::Opgg,
    role::ADC,
    settings::Settings,
    stats::{Data, Query},
    traits::Traits,
    view::{Champ, View},
};

#[derive(Debug, Clone)]
pub enum LeagueSource {
    Lockfile(PathBuf),
    /// For tests.
    Fixed {
        url: String,
        password: String,
    },
}

#[derive(Debug, Clone)]
pub struct Config {
    /// Settings, champion data and statistics live here.
    pub data_dir: PathBuf,
    pub opgg_url: String,
    pub ddragon_url: String,
    pub anthropic_url: Option<String>,
    pub league: LeagueSource,
    /// The game's Live Client Data feed (`lcu::LIVE_URL`).
    pub live_url: String,
}

#[derive(Debug)]
pub enum Command {
    SaveSettings(Box<Settings>),
    /// The key itself is kept in the system keychain by the app.
    SetKey(Option<String>),
    ApplyNow,
    ChoosePage(u64),
    SetLane(Correction),
}

/// Everything the windows need. Never holds a key.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Snapshot {
    pub view: View,
    pub settings: Settings,
    pub champions: Vec<Champ>,
    /// Rune pages the player may let Peel overwrite.
    pub pages_needed: Vec<PageInfo>,
    pub has_key: bool,
    pub client_found: bool,
    /// Where the images are.
    #[serde(skip)]
    pub assets: Option<Cache>,
}

enum Done {
    Assets(Result<Cache, String>),
    Data(u64, Query, Data, bool),
    Pick(u64, Result<PickAdvice, String>),
    Runes(u64, Result<RuneAdvice, String>),
    Applied(u32, Result<(), ApplyError>),
    LiveData(u64, Query, Data),
    Abilities(u64, u32, Vec<Ability>),
    Plan(u64, Result<Vec<String>, String>),
}

struct Runner {
    config: Config,
    settings: Settings,
    notice: Option<String>,
    key: Option<String>,
    engine: Option<Engine>,
    champions: Vec<Champ>,
    assets: Option<Cache>,
    stats: Opgg,
    league: Option<League>,
    pages_needed: Vec<PageInfo>,
    /// Lookups from an earlier champion select are dropped.
    round: u64,
    drafting: bool,
    me: Option<String>,
    region: Option<String>,
    names: HashMap<String, Option<String>>,
    started: Instant,
    session: Option<Session>,
    /// Lookups from an earlier game are dropped.
    match_round: u64,
    fix: Correction,
    in_game: bool,
    /// Looks in a row that the feed did not answer, with the client closed.
    misses: u8,
    feed: reqwest::Client,
    done: mpsc::UnboundedSender<Done>,
}

pub async fn run(
    config: Config,
    key: Option<String>,
    mut commands: mpsc::Receiver<Command>,
    out: watch::Sender<Snapshot>,
) {
    let (done, mut finished) = mpsc::unbounded_channel();
    let (settings, notice) = Settings::load(&config.data_dir.join("settings.json"));
    let mut runner = Runner {
        stats: Opgg::new(&config.opgg_url, Some(config.data_dir.join("stats"))),
        config,
        settings,
        notice,
        key: key.filter(|k| !k.is_empty()),
        engine: None,
        champions: Vec::new(),
        assets: None,
        league: None,
        pages_needed: Vec::new(),
        round: 0,
        drafting: false,
        me: None,
        region: None,
        names: HashMap::new(),
        started: Instant::now(),
        session: None,
        match_round: 0,
        fix: Correction::default(),
        in_game: false,
        misses: 0,
        feed: lcu::loopback_client().expect("the TLS backend is built in"),
        done,
    };
    runner.sync_assets(Duration::ZERO);
    let mut wait = Duration::ZERO;
    let mut published = String::new();
    loop {
        tokio::select! {
            () = sleep(wait) => {
                wait = runner.poll().await;
            }
            Some(message) = finished.recv() => runner.finish(message),
            command = commands.recv() => match command {
                Some(command) => runner.obey(command),
                None => return,
            },
        }
        let snapshot = runner.snapshot();
        // Only real changes wake the windows.
        let shown = serde_json::to_string(&snapshot).unwrap_or_default()
            + &snapshot
                .assets
                .as_ref()
                .map_or(String::new(), |a| a.patch.clone());
        if shown != published {
            published = shown;
            if out.send(snapshot).is_err() {
                return;
            }
        }
    }
}

impl Runner {
    fn now(&self) -> Duration {
        self.started.elapsed()
    }

    fn sync_assets(&self, delay: Duration) {
        let (url, dir, done) = (
            self.config.ddragon_url.clone(),
            self.config.data_dir.join("assets"),
            self.done.clone(),
        );
        tokio::spawn(async move {
            sleep(delay).await;
            let _ = done.send(Done::Assets(ddragon::sync(&url, &dir).await));
        });
    }

    fn connect(&self) -> Option<League> {
        match &self.config.league {
            LeagueSource::Fixed { url, password } => Some(League::at(url, password)),
            LeagueSource::Lockfile(path) => {
                let text = std::fs::read_to_string(path).ok()?;
                League::new(&parse_lockfile(&text)?).ok()
            }
        }
    }

    /// Looks at the League client, and says when to look again.
    async fn poll(&mut self) -> Duration {
        const ABSENT: Duration = Duration::from_secs(3);
        const IDLE: Duration = Duration::from_secs(1);
        const DRAFTING: Duration = Duration::from_millis(500);

        let found = match self.connect() {
            Some(league) => league.game().await.ok().map(|game| (league, game)),
            None => None,
        };
        let Some((league, (phase, map))) = found else {
            self.lose_client();
            // Some players close the client during a game.
            if self.read_game().await {
                self.misses = 0;
                return IDLE;
            }
            // One unanswered look should not throw the game away.
            self.misses = self.misses.saturating_add(1);
            if self.in_game && self.misses < 3 {
                return IDLE;
            }
            self.end_match();
            return ABSENT;
        };
        if self.league.is_none() || self.me.is_none() {
            self.me = league.me().await;
            self.region = league.region().await;
        }
        let draft = if phase == "ChampSelect" {
            match league.draft().await {
                Ok(draft) => draft,
                // One unreadable answer should not wipe the screen.
                Err(_) => return DRAFTING,
            }
        } else {
            None
        };
        let partner = match draft.as_ref().and_then(|d| {
            d.mine
                .iter()
                .find(|p| p.position.as_deref() == Some(ADC.partner_position))?
                .puuid
                .clone()
        }) {
            Some(puuid) => {
                if !self.names.contains_key(&puuid) {
                    let name = league.riot_id(&puuid).await;
                    self.names.insert(puuid.clone(), name);
                }
                self.names[&puuid].clone()
            }
            None => None,
        };
        self.league = Some(league);

        if draft.is_none() && self.drafting {
            self.end_round();
        }
        if draft.is_some() && !self.drafting {
            self.end_match();
        }
        self.drafting = draft.is_some();
        if let (Some(session), Some(draft)) = (&mut self.session, &draft) {
            session.on_draft(draft, &self.fix);
            let effects = session.advance();
            self.perform_live(effects);
        }
        let now = self.now();
        let drafting = self.drafting;
        if let Some(engine) = &mut self.engine {
            let mut effects = engine.set_game(&phase, map, now);
            effects.extend(engine.set_players(self.me.clone(), partner, self.region.clone(), now));
            effects.extend(engine.on_draft(draft, now));
            self.perform(effects);
        }
        match phase.as_str() {
            "ChampSelect" => {}
            "GameStart" | "InProgress" | "Reconnect" => {
                self.in_game = true;
                self.read_game().await;
            }
            _ => self.end_match(),
        }
        if drafting {
            DRAFTING
        } else {
            IDLE
        }
    }

    /// Reads the game's feed, if a live switch asks for it. True if it answered.
    async fn read_game(&mut self) -> bool {
        if !self.settings.live.any() || self.session.is_none() {
            return false;
        }
        let game = lcu::fetch_game(&self.feed, &self.config.live_url)
            .await
            .and_then(|json| feed::parse(&json));
        let Some(game) = game else {
            return false;
        };
        self.in_game = true;
        if let Some(session) = &mut self.session {
            session.on_feed(Some(game));
            let effects = session.advance();
            self.perform_live(effects);
        }
        true
    }

    /// Game over, lobby dodged, or a new champion select.
    fn end_match(&mut self) {
        self.in_game = false;
        self.match_round += 1;
        self.fix = Correction::default();
        if let Some(session) = &mut self.session {
            session.clear();
        }
    }

    fn perform_live(&mut self, effects: Vec<live::Effect>) {
        for effect in effects {
            let (done, round) = (self.done.clone(), self.match_round);
            match effect {
                live::Effect::Fetch(query) => {
                    let stats = self.stats.clone();
                    tokio::spawn(async move {
                        let fetched = stats.fetch(&query).await;
                        let _ = done.send(Done::LiveData(round, query, fetched.data));
                    });
                }
                live::Effect::Abilities { champion, key } => {
                    let (url, cache) = (self.config.ddragon_url.clone(), self.assets.clone());
                    tokio::spawn(async move {
                        let Some(cache) = cache else { return };
                        let json = ddragon::champion_json(&url, &cache, &key).await;
                        let found = json.map_or_else(Vec::new, |j| abilities::parse(&j));
                        let _ = done.send(Done::Abilities(round, champion, found));
                    });
                }
                live::Effect::AskPlan { version, context } => {
                    let advisor = self.advisor();
                    tokio::spawn(async move {
                        let answer = match advisor {
                            Some(a) => a.plan(&context).await,
                            None => Err("Claude is not set up".into()),
                        };
                        let _ = done.send(Done::Plan(version, answer));
                    });
                }
            }
        }
    }

    fn end_round(&mut self) {
        self.round += 1;
        self.pages_needed.clear();
        self.names.clear();
    }

    fn lose_client(&mut self) {
        self.league = None;
        self.me = None;
        if self.drafting {
            self.drafting = false;
            self.end_round();
        }
        let now = self.now();
        if let Some(engine) = &mut self.engine {
            engine.set_game("None", None, now);
            engine.on_draft(None, now);
        }
    }

    fn advisor(&self) -> Option<Advisor> {
        Advisor::new(
            self.key.as_deref()?,
            &self.settings.ai_model,
            self.config.anthropic_url.as_deref(),
            ai::TIMEOUT,
        )
        .ok()
    }

    fn perform(&mut self, effects: Vec<Effect>) {
        for effect in effects {
            let done = self.done.clone();
            match effect {
                Effect::Fetch(query) => {
                    let (stats, round) = (self.stats.clone(), self.round);
                    tokio::spawn(async move {
                        let fetched = stats.fetch(&query).await;
                        let _ = done.send(Done::Data(round, query, fetched.data, fetched.stale));
                    });
                }
                Effect::AskPick { version, request } => {
                    let advisor = self.advisor();
                    tokio::spawn(async move {
                        let answer = match advisor {
                            Some(a) => a.pick(&request).await,
                            None => Err("Claude is not set up".into()),
                        };
                        let _ = done.send(Done::Pick(version, answer));
                    });
                }
                Effect::AskRunes { version, request } => {
                    let advisor = self.advisor();
                    tokio::spawn(async move {
                        let answer = match advisor {
                            Some(a) => a.runes(&request).await,
                            None => Err("Claude is not set up".into()),
                        };
                        let _ = done.send(Done::Runes(version, answer));
                    });
                }
                Effect::Apply {
                    champion,
                    page,
                    spells,
                } => {
                    let league = self.league.clone();
                    let name = self
                        .champions
                        .iter()
                        .find(|c| c.id == champion)
                        .map_or_else(String::new, |c| c.name.clone());
                    let overwrite = self.settings.overwrite_page;
                    tokio::spawn(async move {
                        let result = match league {
                            None => Err(ApplyError::Failed("League is not running".into())),
                            Some(league) => {
                                // Spells do not depend on there being a rune page.
                                let spells = league.set_spells(spells).await;
                                let runes = league.apply_runes(&name, &page, overwrite).await;
                                runes.and(spells.map_err(ApplyError::from))
                            }
                        };
                        let _ = done.send(Done::Applied(champion, result));
                    });
                }
            }
        }
    }

    fn finish(&mut self, message: Done) {
        let now = self.now();
        match message {
            Done::LiveData(round, query, data) => {
                if let (true, Some(session)) = (round == self.match_round, &mut self.session) {
                    session.on_data(query, data);
                    let effects = session.advance();
                    self.perform_live(effects);
                }
            }
            Done::Abilities(round, champion, found) => {
                if let (true, Some(session)) = (round == self.match_round, &mut self.session) {
                    session.on_abilities(champion, found);
                }
            }
            Done::Plan(version, answer) => {
                if let Some(session) = &mut self.session {
                    session.on_plan_advice(version, answer);
                }
            }
            Done::Assets(Ok(cache)) => self.start_engine(cache),
            Done::Assets(Err(why)) => {
                self.notice = Some(format!(
                    "Champion data could not be downloaded ({why}). Trying again."
                ));
                self.sync_assets(Duration::from_secs(30));
            }
            Done::Data(round, query, data, stale) => {
                if let (true, Some(engine)) = (round == self.round, &mut self.engine) {
                    let effects = engine.on_data(query, data, stale, now);
                    self.perform(effects);
                }
            }
            Done::Pick(version, answer) => {
                if let Some(engine) = &mut self.engine {
                    engine.on_pick_advice(version, answer);
                }
            }
            Done::Runes(version, answer) => {
                if let Some(engine) = &mut self.engine {
                    let effects = engine.on_rune_advice(version, answer, now);
                    self.perform(effects);
                }
            }
            Done::Applied(champion, result) => {
                let result = match result {
                    Ok(()) => {
                        self.pages_needed.clear();
                        Ok(())
                    }
                    Err(ApplyError::NeedsPage(pages)) => {
                        self.pages_needed = pages;
                        Err("All rune pages are in use. Choose one for Peel.".into())
                    }
                    Err(ApplyError::Failed(why)) => Err(why),
                };
                if let Some(engine) = &mut self.engine {
                    engine.on_applied(champion, result);
                }
            }
        }
    }

    fn start_engine(&mut self, cache: Cache) {
        let catalog = match cache.catalog() {
            Ok(catalog) => Arc::new(catalog),
            Err(why) => {
                self.notice = Some(format!("Champion data could not be read ({why})."));
                return;
            }
        };
        let mut traits = Traits::builtin();
        // The player's own rows, if they keep any.
        if let Ok(extra) = std::fs::read_to_string(self.config.data_dir.join("traits.csv")) {
            traits.add(&extra);
        }
        self.champions = catalog
            .champions()
            .iter()
            .map(|c| Champ {
                id: c.id,
                name: c.name.clone(),
                image: format!("champion/{}", c.key),
            })
            .collect();
        let book = cache.items().unwrap_or_default();
        self.session = Some(Session::new(
            self.settings.live,
            catalog.clone(),
            Arc::new(book),
            traits.clone(),
            self.key.is_some(),
        ));
        self.assets = Some(cache);
        self.engine = Some(Engine::new(
            self.settings.clone(),
            catalog,
            traits,
            self.key.is_some(),
            self.region.clone().unwrap_or_else(|| "EUW".into()),
        ));
    }

    fn obey(&mut self, command: Command) {
        let now = self.now();
        match command {
            Command::SaveSettings(mut settings) => {
                settings.tidy();
                // The screens do not edit this one.
                settings.overwrite_page = settings.overwrite_page.or(self.settings.overwrite_page);
                // Nor this one: it is set by dragging the strip.
                settings.strip_at = settings.strip_at.or(self.settings.strip_at);
                self.settings = *settings;
                self.save();
                self.tell_engine(now);
            }
            Command::SetKey(key) => {
                self.key = key.filter(|k| !k.is_empty());
                self.tell_engine(now);
            }
            Command::ApplyNow => {
                if let Some(engine) = &mut self.engine {
                    let effects = engine.apply_now();
                    self.perform(effects);
                }
            }
            Command::ChoosePage(id) => {
                self.settings.overwrite_page = Some(id);
                self.save();
                self.pages_needed.clear();
                self.obey(Command::ApplyNow);
            }
            Command::SetLane(fix) => {
                self.fix = fix;
                if let Some(engine) = &mut self.engine {
                    let effects = engine.set_lane(fix, now);
                    self.perform(effects);
                }
            }
        }
    }

    fn save(&mut self) {
        let path = self.config.data_dir.join("settings.json");
        self.notice = self
            .settings
            .save(&path)
            .err()
            .map(|e| format!("Settings could not be saved ({e})."));
    }

    fn tell_engine(&mut self, now: Duration) {
        if let Some(session) = &mut self.session {
            session.set_switches(self.settings.live, self.key.is_some());
            let effects = session.advance();
            self.perform_live(effects);
        }
        if let Some(engine) = &mut self.engine {
            let effects = engine.set_settings(self.settings.clone(), self.key.is_some(), now);
            self.perform(effects);
        }
    }

    fn snapshot(&self) -> Snapshot {
        let mut view = match &self.engine {
            Some(engine) => engine.view(),
            None => View {
                status: "waiting".into(),
                message: Some("Getting champion data.".into()),
                ..View::default()
            },
        };
        if self.in_game {
            view.status = "in_game".into();
            view.message = None;
            view.live = self.session.as_ref().and_then(Session::view);
        } else if self.league.is_none() && self.engine.is_some() {
            view.message = Some("Waiting for League to start.".into());
        }
        view.notices.extend(self.notice.clone());
        Snapshot {
            view,
            settings: self.settings.clone(),
            champions: self.champions.clone(),
            pages_needed: self.pages_needed.clone(),
            has_key: self.key.is_some(),
            client_found: self.league.is_some(),
            assets: self.assets.clone(),
        }
    }
}
