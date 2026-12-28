//! The group helper: move an ADC up or down, only if the player agrees.
mod common;

use common::*;
use peel_core::{
    helper::{apply, suggest, Choice, Suggestion},
    settings::Settings,
    stats::Row,
};

fn settings(main: &[u32], second: &[u32], third: &[u32]) -> Settings {
    let mut s = Settings::default();
    s.set_groups([main.to_vec(), second.to_vec(), third.to_vec()]);
    s
}

fn ask(s: &Settings, pool: &[Row]) -> Option<Suggestion> {
    suggest(&s.groups(), &catalog(), pool, &s.declined)
}

#[test]
fn twenty_games_on_both_and_ten_points_are_needed() {
    let s = settings(&[JINX], &[KAISA], &[]);
    let found = ask(&s, &[row("Jinx", 20, 45.0), row("Kai'Sa", 20, 55.0)]).unwrap();
    assert_eq!((found.up, found.down), (KAISA, JINX));
    assert_eq!((found.up_games, found.down_games), (20, 20));
    assert!(ask(&s, &[row("Jinx", 19, 45.0), row("Kai'Sa", 40, 60.0)]).is_none());
    assert!(ask(&s, &[row("Jinx", 40, 45.0), row("Kai'Sa", 19, 60.0)]).is_none());
    assert!(ask(&s, &[row("Jinx", 100, 46.0), row("Kai'Sa", 100, 55.0)]).is_none());
    // A better main is no reason to move anyone.
    assert!(ask(&s, &[row("Jinx", 40, 60.0), row("Kai'Sa", 40, 40.0)]).is_none());
}

#[test]
fn compares_neighbouring_groups_and_offers_the_widest_gap() {
    let s = settings(&[JINX], &[KAISA], &[EZREAL]);
    let pool = [
        row("Jinx", 50, 50.0),
        row("Kai'Sa", 50, 45.0),
        row("Ezreal", 50, 66.0),
    ];
    let found = ask(&s, &pool).unwrap();
    assert_eq!((found.up, found.down), (EZREAL, KAISA));
}

#[test]
fn moves_only_when_the_player_agrees_and_remembers_a_no() {
    let pool = [row("Jinx", 30, 45.0), row("Kai'Sa", 30, 58.0)];
    let mut up = settings(&[JINX], &[KAISA], &[]);
    let found = ask(&up, &pool).unwrap();
    apply(&mut up, &found, Choice::Up);
    assert_eq!(up.groups(), [vec![JINX, KAISA], vec![], vec![]]);

    let mut down = settings(&[JINX], &[KAISA], &[]);
    apply(&mut down, &found, Choice::Down);
    assert_eq!(down.groups(), [vec![], vec![KAISA, JINX], vec![]]);

    let mut keep = settings(&[JINX], &[KAISA], &[]);
    apply(&mut keep, &found, Choice::Keep);
    assert_eq!(keep.groups(), [vec![JINX], vec![KAISA], vec![]]);
    assert!(ask(&keep, &pool).is_none());
}
