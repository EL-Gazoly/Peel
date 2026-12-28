mod common;
use common::*;
use peel_core::settings::{strip_width, Settings};

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("peel-settings-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("settings.json")
}

#[test]
fn missing_file_gives_defaults_without_a_notice() {
    let (s, notice) = Settings::load(&temp("missing"));
    assert_eq!(s, Settings::default());
    assert_eq!(
        (s.role.as_str(), s.text_scale, s.screen_inches),
        ("adc", 100, 34.0)
    );
    assert!(s.animations && !s.auto_apply && notice.is_none());
}

#[test]
fn round_trip() {
    let path = temp("round");
    let mut s = Settings::default();
    s.set_groups([vec![JINX], vec![EZREAL], vec![]]);
    s.auto_apply = true;
    s.support_riot_id = "Duo#EUW".into();
    s.save(&path).unwrap();
    assert_eq!(Settings::load(&path).0, s);
    assert_eq!(s.groups()[0], vec![JINX]);
}

#[test]
fn a_corrupt_file_is_kept_and_reported() {
    let path = temp("corrupt");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "{not json").unwrap();
    let (s, notice) = Settings::load(&path);
    assert_eq!(s, Settings::default());
    assert!(notice.unwrap().contains("settings.json.broken"));
    assert_eq!(
        std::fs::read_to_string(path.with_extension("json.broken")).unwrap(),
        "{not json"
    );
}

#[test]
fn a_champion_stays_only_in_the_highest_group() {
    let mut s = Settings::default();
    s.set_groups([vec![JINX, JINX], vec![JINX, EZREAL], vec![EZREAL, ASHE]]);
    assert_eq!(s.groups(), [vec![JINX], vec![EZREAL], vec![ASHE]]);
}

#[test]
fn out_of_range_values_are_pulled_back() {
    let path = temp("range");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        &path,
        r#"{"text_scale":900,"screen_inches":0,"strip_scale":99}"#,
    )
    .unwrap();
    let s = Settings::load(&path).0;
    assert_eq!(
        (s.text_scale, s.screen_inches, s.strip_scale),
        (150, 34.0, 2.0)
    );
}

#[test]
fn strip_is_four_and_a_half_inches_on_the_grid() {
    // 2560x1440 at 34 inches is 86.4 points per inch.
    assert_eq!(strip_width(2560.0, 1440.0, 34.0, 1.0), 392.0);
    assert_eq!(strip_width(2560.0, 1440.0, 34.0, 1.5), 584.0);
    assert_eq!(
        strip_width(2560.0, 1440.0, 0.0, 1.0),
        392.0,
        "a bad size falls back to 34"
    );
}

#[test]
fn live_switches_are_off_by_default() {
    let settings = Settings::default();
    assert_eq!(settings.live, peel_core::settings::Switches::default());
    assert!(!settings.live.any() && !settings.live.strip);
}

#[test]
fn a_settings_file_from_before_the_live_features_still_loads() {
    let path = temp("old-settings");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, r#"{"support_riot_id":"A#1","live":{"recall":true}}"#).unwrap();
    let (settings, notice) = Settings::load(&path);
    assert!(notice.is_none());
    assert!(settings.live.recall && !settings.live.items && settings.live.any());
}
