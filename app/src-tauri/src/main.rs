// Keeps a second console window from opening on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    peel_app_lib::run()
}
