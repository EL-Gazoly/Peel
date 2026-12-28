//! The main window, the tray icon and opening at login. The window is closed rather
//! than hidden, so that nothing of it stays in memory while Peel waits.

use tauri::{
    menu::{Menu, MenuItem},
    plugin::TauriPlugin,
    tray::TrayIconBuilder,
    AppHandle, Manager, WebviewWindowBuilder, Wry,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

pub const MAIN: &str = "main";
/// Passed by the login item: wait without a window.
const BACKGROUND: &str = "--background";

pub fn in_background() -> bool {
    std::env::args().any(|a| a == BACKGROUND)
}

/// Opens the main window, or brings it back. `focus` is false when Peel shows itself,
/// so that League keeps the keyboard.
pub fn show(app: &AppHandle, focus: bool) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(MAIN) {
        window.unminimize()?;
        window.show()?;
        if focus {
            window.set_focus()?;
        }
        return Ok(());
    }
    let Some(config) = app.config().app.windows.iter().find(|w| w.label == MAIN) else {
        return Ok(());
    };
    WebviewWindowBuilder::from_config(app, config)?
        .focused(focus)
        .build()?;
    Ok(())
}

/// The way back to a Peel with no window, and the way to quit it.
pub fn tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open Peel", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Peel", true, None::<&str>)?;
    let mut tray = TrayIconBuilder::new()
        .tooltip("Peel")
        .menu(&Menu::with_items(app, &[&open, &quit])?)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => {
                if let Err(e) = show(app, true) {
                    eprintln!("window: {e}");
                }
            }
            "quit" => app.exit(0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

pub fn login_plugin() -> TauriPlugin<Wry> {
    tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![BACKGROUND]))
}

/// Adds or removes the login item. A development build is left alone.
pub fn open_at_login(app: &AppHandle, on: bool) {
    if cfg!(debug_assertions) {
        return;
    }
    let login = app.autolaunch();
    let result = if on { login.enable() } else { login.disable() };
    // Removing an entry that was never made is not worth a word.
    if let Err(e) = result {
        if on {
            eprintln!("login item: {e}");
        }
    }
}
