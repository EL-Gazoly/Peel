//! Opening with League.
use peel_core::{presence, settings::Settings};

#[test]
fn shows_itself_when_champion_select_starts_and_only_then() {
    assert!(presence::shows_window("waiting", "select", true));
    assert!(presence::shows_window("", "select", true));
    assert!(
        !presence::shows_window("select", "select", true),
        "not again"
    );
    assert!(!presence::shows_window("select", "in_game", true));
    assert!(!presence::shows_window("waiting", "select", false));
}

#[test]
fn is_on_unless_switched_off_and_closing_then_only_hides() {
    assert!(Settings::default().open_with_league);
    assert!(!presence::closing_quits(true));
    assert!(presence::closing_quits(false));
}
