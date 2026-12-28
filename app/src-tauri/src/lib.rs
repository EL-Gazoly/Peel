mod images;
mod keys;
mod strip;

use images::Images;
use peel_core::{
    ddragon, lane::Correction, lockfile::default_lockfile_path, opgg, runner, settings::Settings,
};
use runner::{Command, Config, LeagueSource, Snapshot};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tokio::sync::{mpsc, watch};

struct Engine {
    commands: mpsc::Sender<Command>,
    latest: watch::Receiver<Snapshot>,
}

impl Engine {
    async fn send(&self, command: Command) -> Result<(), String> {
        self.commands
            .send(command)
            .await
            .map_err(|_| "Peel's engine has stopped; restart the app.".into())
    }
}

#[tauri::command]
fn get_snapshot(engine: State<'_, Engine>) -> Snapshot {
    engine.latest.borrow().clone()
}

#[tauri::command]
async fn save_settings(engine: State<'_, Engine>, settings: Settings) -> Result<(), String> {
    engine.send(Command::SaveSettings(Box::new(settings))).await
}

#[tauri::command]
async fn set_key(engine: State<'_, Engine>, key: String) -> Result<(), String> {
    let key = key.trim().to_owned();
    if key.is_empty() {
        return Err("The key is empty.".into());
    }
    keys::write(&key).map_err(|e| format!("The keychain refused the key: {e}"))?;
    engine.send(Command::SetKey(Some(key))).await
}

#[tauri::command]
async fn delete_key(engine: State<'_, Engine>) -> Result<(), String> {
    keys::delete()?;
    engine.send(Command::SetKey(None)).await
}

#[tauri::command]
async fn apply_now(engine: State<'_, Engine>) -> Result<(), String> {
    engine.send(Command::ApplyNow).await
}

#[tauri::command]
async fn choose_page(engine: State<'_, Engine>, id: u64) -> Result<(), String> {
    engine.send(Command::ChoosePage(id)).await
}

#[tauri::command]
async fn set_lane(
    engine: State<'_, Engine>,
    adc: Option<u32>,
    support: Option<u32>,
) -> Result<(), String> {
    engine
        .send(Command::SetLane(Correction { adc, support }))
        .await
}

// Async so that window creation does not deadlock on Windows.
#[tauri::command]
async fn show_strip(app: AppHandle, engine: State<'_, Engine>) -> Result<(), String> {
    let settings = engine.latest.borrow().settings.clone();
    strip::open_strip(&app, &settings).map_err(|e| e.to_string())
}

#[tauri::command]
async fn hide_strip(app: AppHandle) -> Result<(), String> {
    strip::close_strip(&app).map_err(|e| e.to_string())
}

fn start(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let config = Config {
        data_dir: app.path().app_data_dir()?,
        opgg_url: opgg::URL.into(),
        ddragon_url: ddragon::URL.into(),
        anthropic_url: None,
        league: LeagueSource::Lockfile(default_lockfile_path()),
    };
    let (commands, inbox) = mpsc::channel(16);
    let (publish, latest) = watch::channel(Snapshot::default());
    tauri::async_runtime::spawn(runner::run(config, keys::read(), inbox, publish));

    let mut changes = latest.clone();
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        while changes.changed().await.is_ok() {
            let snapshot = changes.borrow_and_update().clone();
            if let Ok(mut images) = handle.state::<Images>().0.lock() {
                images.clone_from(&snapshot.assets);
            }
            let _ = handle.emit("snapshot", snapshot);
        }
    });
    app.manage(Engine { commands, latest });
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .manage(Images::default())
        .register_uri_scheme_protocol("peelimg", |context, request| {
            images::respond(
                &context.app_handle().state::<Images>(),
                request.uri().path(),
            )
        })
        .setup(|app| start(app.handle()))
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            save_settings,
            set_key,
            delete_key,
            apply_now,
            choose_page,
            set_lane,
            show_strip,
            hide_strip
        ])
        .on_window_event(|window, event| {
            // Closing the main window quits, rather than leaving a stray strip.
            if window.label() == "main" && matches!(event, WindowEvent::Destroyed) {
                window.app_handle().exit(0);
            }
        })
        .run(tauri::generate_context!())
        .expect("could not start Peel");
}
