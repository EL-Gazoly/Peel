mod strip;

use tauri::{AppHandle, WindowEvent};

// Async so that window creation does not deadlock on Windows.
#[tauri::command]
async fn show_strip(app: AppHandle) -> Result<(), String> {
    strip::open_strip(&app).map_err(|e| e.to_string())
}

#[tauri::command]
async fn hide_strip(app: AppHandle) -> Result<(), String> {
    strip::close_strip(&app).map_err(|e| e.to_string())
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![show_strip, hide_strip])
        .on_window_event(|window, event| {
            // Closing the main window quits, rather than leaving a stray strip.
            if window.label() == "main" && matches!(event, WindowEvent::Destroyed) {
                tauri::Manager::app_handle(window).exit(0);
            }
        })
        .run(tauri::generate_context!())
        .expect("could not start Peel");
}
