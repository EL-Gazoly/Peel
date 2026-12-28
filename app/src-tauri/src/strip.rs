//! The click-through strip drawn over the game.

use peel_core::settings::{strip_width, Settings};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const LABEL: &str = "strip";

/// Narrower than this, the longest line does not fit.
const MIN_WIDTH: f64 = 520.0;
pub const HEIGHT: f64 = 88.0;
const GRID: f64 = 8.0;

/// Top-left corner, in logical pixels: centred, in the gap under League's recall
/// bar and over its ability bar.
pub fn position(screen_width: f64, screen_height: f64, width: f64) -> (f64, f64) {
    let x = (screen_width - width) / 2.0;
    let y = screen_height * 0.845 - HEIGHT;
    let snap = |v: f64| (v / GRID).floor().max(0.0) * GRID;
    (snap(x), snap(y))
}

/// What the strip window is for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    /// Over a game: click-through, showing only what matters.
    Game,
    /// Sample lines, click-through: to check it shows over the game.
    Test,
    /// Sample lines, to drag into place.
    Move,
}

impl Mode {
    fn address(self) -> &'static str {
        match self {
            Mode::Game => "index.html#strip",
            Mode::Test => "index.html#strip-test",
            Mode::Move => "index.html#strip-move",
        }
    }
}

/// Where the strip is now, in logical pixels.
pub fn current_position(app: &AppHandle) -> Option<(f64, f64)> {
    let window = app.get_webview_window(LABEL)?;
    let scale = window.scale_factor().ok()?;
    let at = window.outer_position().ok()?.to_logical::<f64>(scale);
    Some((at.x, at.y))
}

/// A saved place is only used while some screen still covers it.
fn on_a_screen(app: &AppHandle, (x, y): (f64, f64)) -> bool {
    app.available_monitors()
        .unwrap_or_default()
        .iter()
        .any(|monitor| {
            let scale = monitor.scale_factor();
            let at = monitor.position().to_logical::<f64>(scale);
            let size = monitor.size().to_logical::<f64>(scale);
            (at.x..at.x + size.width - GRID).contains(&x)
                && (at.y..at.y + size.height - GRID).contains(&y)
        })
}

/// Opens the strip, replacing any strip already open.
pub fn open_strip(app: &AppHandle, settings: &Settings, mode: Mode) -> tauri::Result<()> {
    close_strip(app)?;
    let mut builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App(mode.address().into()))
        .title("Peel strip")
        .decorations(false)
        .transparent(true)
        .shadow(false)
        // Linux draws a window that cannot be resized at least 200 high; there the
        // two size limits below hold it instead. The strip has no edges to drag.
        .resizable(cfg!(target_os = "linux"))
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        .focusable(mode == Mode::Move)
        .focused(false);
    let mut width = MIN_WIDTH;
    // The primary screen, unless the player has dragged it elsewhere.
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
        let (x, y) = settings
            .strip_at
            .filter(|&at| on_a_screen(app, at))
            .unwrap_or((origin.x + x, origin.y + y));
        builder = builder.position(x, y);
    }
    // Both limits, so that Linux cannot resize it.
    let window = builder
        .inner_size(width, HEIGHT)
        .min_inner_size(width, HEIGHT)
        .max_inner_size(width, HEIGHT)
        .build()?;
    // A strip that takes clicks is worse than no strip, so give up if this fails.
    if let Err(e) = window.set_ignore_cursor_events(mode != Mode::Move) {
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

/// League's borderless window sits at the screen saver level (1000); at the same level
/// it covers the strip.
#[cfg(target_os = "macos")]
const LEVEL: isize = objc2_app_kit::NSScreenSaverWindowLevel + 1;

/// macOS keeps ordinary top-most windows out of full-screen spaces.
#[cfg(target_os = "macos")]
fn float_over_full_screen(window: &WebviewWindow) -> tauri::Result<()> {
    use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};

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
            ns_window.setLevel(LEVEL);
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
    fn centred_between_the_recall_bar_and_the_abilities() {
        let (x, y) = position(3440.0, 1440.0, 520.0);
        assert!(((3440.0 - 520.0) / 2.0 - x).abs() < 8.0);
        // Measured on a 1440 high game: the recall bar and its count end at 1105,
        // the icons over the ability bar start at 1225.
        assert!(y >= 1110.0 && y + HEIGHT <= 1220.0, "{y}");
    }

    #[test]
    fn sits_on_the_8_point_grid() {
        let (x, y) = position(1366.0, 768.0, 520.0);
        assert_eq!((x % 8.0, y % 8.0), (0.0, 0.0));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn floats_above_the_borderless_game() {
        const { assert!(LEVEL > 1000) };
    }

    #[test]
    fn stays_on_a_tiny_screen() {
        assert_eq!(position(300.0, 80.0, 520.0), (0.0, 0.0));
    }
}
