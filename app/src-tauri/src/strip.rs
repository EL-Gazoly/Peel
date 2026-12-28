//! The click-through strip drawn over the game.

use peel_core::settings::{strip_width, Settings};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const LABEL: &str = "strip";

/// Narrower than this, the longest line does not fit.
const MIN_WIDTH: f64 = 520.0;
pub const HEIGHT: f64 = 88.0;
const GRID: f64 = 8.0;

/// Top-left corner, in logical pixels: centred, with the bottom edge just above
/// League's ability bar.
pub fn position(screen_width: f64, screen_height: f64, width: f64) -> (f64, f64) {
    let x = (screen_width - width) / 2.0;
    let y = screen_height * 0.78 - HEIGHT;
    let snap = |v: f64| (v / GRID).floor().max(0.0) * GRID;
    (snap(x), snap(y))
}

pub fn open_strip(app: &AppHandle, settings: &Settings) -> tauri::Result<()> {
    if app.get_webview_window(LABEL).is_some() {
        return Ok(());
    }
    let mut builder =
        WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html#strip".into()))
            .title("Peel strip")
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .resizable(false)
            .always_on_top(true)
            .visible_on_all_workspaces(true)
            .skip_taskbar(true)
            .focusable(false)
            .focused(false);
    let mut width = MIN_WIDTH;
    // Stage 3 adds the choice of screen; for now the primary one.
    if let Some(monitor) = app.primary_monitor()? {
        let scale = monitor.scale_factor();
        let size = monitor.size().to_logical::<f64>(scale);
        let origin = monitor.position().to_logical::<f64>(scale);
        width = strip_width(
            size.width,
            size.height,
            settings.screen_inches,
            settings.strip_scale,
        )
        .max(MIN_WIDTH);
        let (x, y) = position(size.width, size.height, width);
        builder = builder.position(origin.x + x, origin.y + y);
    }
    let window = builder.inner_size(width, HEIGHT).build()?;
    // A strip that takes clicks is worse than no strip, so give up if this fails.
    if let Err(e) = window.set_ignore_cursor_events(true) {
        window.destroy()?;
        return Err(e);
    }
    float_over_full_screen(&window)
}

pub fn close_strip(app: &AppHandle) -> tauri::Result<()> {
    match app.get_webview_window(LABEL) {
        Some(window) => window.destroy(),
        None => Ok(()),
    }
}

/// macOS keeps ordinary top-most windows out of full-screen spaces.
#[cfg(target_os = "macos")]
fn float_over_full_screen(window: &WebviewWindow) -> tauri::Result<()> {
    use objc2_app_kit::{NSScreenSaverWindowLevel, NSWindow, NSWindowCollectionBehavior};

    let target = window.clone();
    window.run_on_main_thread(move || {
        if let Ok(ns_window) = target.ns_window() {
            // SAFETY: Tauri hands out its live NSWindow, used here on the main thread.
            let ns_window = unsafe { &*ns_window.cast::<NSWindow>() };
            ns_window.setCollectionBehavior(
                NSWindowCollectionBehavior::CanJoinAllSpaces
                    | NSWindowCollectionBehavior::FullScreenAuxiliary
                    | NSWindowCollectionBehavior::Stationary,
            );
            ns_window.setLevel(NSScreenSaverWindowLevel);
        }
    })
}

#[cfg(not(target_os = "macos"))]
fn float_over_full_screen(_window: &WebviewWindow) -> tauri::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centred_and_above_the_ability_bar() {
        let (x, y) = position(2560.0, 1440.0, 520.0);
        assert!(((2560.0 - 520.0) / 2.0 - x).abs() < 8.0);
        assert!((0.0..8.0).contains(&(1440.0 * 0.78 - y - HEIGHT)));
    }

    #[test]
    fn sits_on_the_8_point_grid() {
        let (x, y) = position(1366.0, 768.0, 520.0);
        assert_eq!((x % 8.0, y % 8.0), (0.0, 0.0));
    }

    #[test]
    fn stays_on_a_tiny_screen() {
        assert_eq!(position(300.0, 80.0, 520.0), (0.0, 0.0));
    }
}
