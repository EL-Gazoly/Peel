//! When the window comes and goes, with "open with League" on or off.

/// Show the window as champion select starts.
pub fn shows_window(was: &str, now: &str, on: bool) -> bool {
    on && now == "select" && was != "select"
}

/// Closing the window ends Peel only when it is not meant to wait for League.
pub fn closing_quits(on: bool) -> bool {
    !on
}
