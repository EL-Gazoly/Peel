mod images;
mod keys;
mod strip;
mod window;

use images::Images;
use peel_core::{
    ddragon, helper::Choice, lane::Correction, lcu, lockfile::league_folder_of, lookup, opgg,
    presence, runner, settings::Settings,
};
use runner::{Command, Config, LeagueSource, Snapshot};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WebviewWindow, WindowEvent};
use tauri_plugin_dialog::DialogExt;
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

/// Asks the player where League is. `None` if they closed the box.
// Async, so that waiting for the box does not stop the window.
#[tauri::command]
async fn pick_league(window: WebviewWindow) -> Result<Option<String>, String> {
    let Some(file) = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Find LeagueClient.exe")
        .add_filter("League client", &["exe"])
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let file = file.into_path().map_err(|e| e.to_string())?;
    let folder = league_folder_of(&file).ok_or(
        "That is not League. Pick LeagueClient.exe in the League of Legends folder, not the Riot Client.",
    )?;
    Ok(Some(folder))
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
async fn choose_runes(engine: State<'_, Engine>, label: String) -> Result<(), String> {
    engine.send(Command::ChooseRunes(label)).await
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
    solo: Option<u32>,
) -> Result<(), String> {
    engine
        .send(Command::SetLane(Correction { adc, support, solo }))
        .await
}

#[tauri::command]
async fn look_up(
    engine: State<'_, Engine>,
    request: Option<lookup::Request>,
) -> Result<(), String> {
    engine.send(Command::Lookup(request)).await
}

#[tauri::command]
async fn explain(engine: State<'_, Engine>) -> Result<(), String> {
    engine.send(Command::Explain).await
}

#[tauri::command]
async fn answer_helper(
    engine: State<'_, Engine>,
    up: u32,
    down: u32,
    choice: Choice,
) -> Result<(), String> {
    engine.send(Command::Helper { up, down, choice }).await
}

// Async so that window creation does not deadlock on Windows.
#[tauri::command]
async fn show_strip(app: AppHandle, engine: State<'_, Engine>, moving: bool) -> Result<(), String> {
    let settings = engine.latest.borrow().settings.clone();
    let mode = if moving {
        strip::Mode::Move
    } else {
        strip::Mode::Test
    };
    strip::open_strip(&app, &settings, mode).map_err(|e| e.to_string())
}

/// Keeps the strip where it was dragged, and puts it back to work.
#[tauri::command]
async fn lock_strip(app: AppHandle, engine: State<'_, Engine>) -> Result<(), String> {
    let mut settings = engine.latest.borrow().settings.clone();
    let Some(at) = strip::current_position(&app) else {
        return Err("The strip is not open.".into());
    };
    settings.strip_at = Some(at);
    let in_game = strip_wanted(&engine.latest.borrow());
    if in_game {
        strip::open_strip(&app, &settings, strip::Mode::Game).map_err(|e| e.to_string())?;
    } else {
        strip::close_strip(&app).map_err(|e| e.to_string())?;
    }
    engine.send(Command::SaveSettings(Box::new(settings))).await
}

#[tauri::command]
async fn hide_strip(app: AppHandle) -> Result<(), String> {
    strip::close_strip(&app).map_err(|e| e.to_string())
}

/// The strip exists only during a game, and only with its switch and a live one on.
fn strip_wanted(snapshot: &Snapshot) -> bool {
    let live = snapshot.settings.live;
    snapshot.view.status == "in_game" && live.strip && live.advises()
}

fn start(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let config = Config {
        data_dir: app.path().app_data_dir()?,
        opgg_url: opgg::URL.into(),
        sites: peel_core::sites::public(),
        ddragon_url: ddragon::URL.into(),
        anthropic_url: None,
        league: LeagueSource::Installed,
        live_url: lcu::LIVE_URL.into(),
    };
    let (commands, inbox) = mpsc::channel(16);
    let (publish, latest) = watch::channel(Snapshot::default());
    tauri::async_runtime::spawn(runner::run(config, keys::read(), inbox, publish));

    let mut changes = latest.clone();
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut strip_open = false;
        let mut status = String::new();
        let mut opens_with_league = None;
        while changes.changed().await.is_ok() {
            let snapshot = changes.borrow_and_update().clone();
            // Only on a change, so a strip opened by hand is left alone.
            let wanted = strip_wanted(&snapshot);
            if wanted != strip_open {
                strip_open = wanted;
                let result = if wanted {
                    strip::open_strip(&handle, &snapshot.settings, strip::Mode::Game)
                } else {
                    strip::close_strip(&handle)
                };
                if let Err(e) = result {
                    eprintln!("strip: {e}");
                }
            }
            let on = snapshot.settings.open_with_league;
            if opens_with_league != Some(on) {
                opens_with_league = Some(on);
                window::open_at_login(&handle, on);
            }
            if presence::shows_window(&status, &snapshot.view.status, on) {
                if let Err(e) = window::show(&handle, false) {
                    eprintln!("window: {e}");
                }
            }
            status.clone_from(&snapshot.view.status);
            if let Ok(mut images) = handle.state::<Images>().0.lock() {
                images.clone_from(&snapshot.assets);
            }
            let _ = handle.emit("snapshot", snapshot);
        }
    });
    app.manage(Engine { commands, latest });
    Ok(())
}

/// Whether Peel stays when its window is closed.
fn stays(app: &AppHandle) -> bool {
    app.try_state::<Engine>()
        .is_some_and(|e| !presence::closing_quits(e.latest.borrow().settings.open_with_league))
}

pub fn run() {
    let app = tauri::Builder::default()
        // First, so that a second launch only brings the window forward.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            let _ = window::show(app, true);
        }))
        .plugin(window::login_plugin())
        .plugin(tauri_plugin_dialog::init())
        // The window opens where it was left; the strip keeps its own place.
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_denylist(&["strip"])
                .build(),
        )
        .manage(Images::default())
        .register_asynchronous_uri_scheme_protocol("peelimg", |context, request, responder| {
            let images = context.app_handle().state::<Images>();
            let cache = images.0.lock().ok().and_then(|c| c.clone());
            tauri::async_runtime::spawn(async move {
                responder.respond(images::respond(cache, request.uri().path()).await);
            });
        })
        .setup(|app| {
            start(app.handle())?;
            window::tray(app.handle())?;
            if !window::in_background() {
                window::show(app.handle(), true)?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            images::skin_hues,
            save_settings,
            pick_league,
            set_key,
            delete_key,
            apply_now,
            choose_runes,
            choose_page,
            set_lane,
            look_up,
            explain,
            answer_helper,
            show_strip,
            lock_strip,
            hide_strip
        ])
        .on_window_event(|window, event| {
            // With "open with League" off, closing the main window quits, rather than
            // leaving a stray strip.
            if window.label() == window::MAIN
                && matches!(event, WindowEvent::Destroyed)
                && !stays(window.app_handle())
            {
                window.app_handle().exit(0);
            }
        })
        .build(tauri::generate_context!())
        .expect("could not start Peel");
    app.run(|app, event| match event {
        // Closing the last window must not end a Peel that waits for League.
        RunEvent::ExitRequested {
            code: None, api, ..
        } if stays(app) => api.prevent_exit(),
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => {
            let _ = window::show(app, true);
        }
        _ => {}
    });
}
