mod common;
use common::*;
use peel_core::{lane, traits::Traits};

#[test]
fn catalog_reads_champions_trees_and_spells() {
    let c = catalog();
    assert_eq!(c.patch, "16.24.1");
    let jinx = c.champion(JINX).unwrap();
    assert_eq!((jinx.name.as_str(), jinx.range), ("Jinx", 525));
    assert_eq!(c.by_name("kaisa").unwrap().id, KAISA);
    assert_eq!(c.runes.len(), 3);
    assert_eq!(c.spell(4).unwrap().name, "Flash");
    assert!(c.champion(424242).is_none());
}

#[test]
fn every_trait_row_parses_and_unknown_is_none() {
    let t = Traits::builtin();
    assert!(t.len() > 160, "{}", t.len());
    assert!(t.get("Jinx").unwrap().adc);
    assert!(t.get("Kai'Sa").unwrap().magic == 1);
    assert!(t.get("Leona").unwrap().support);
    assert!(t.get("Newcomer").is_none());
}

#[test]
fn unlabelled_enemy_bot_lane_is_guessed_and_marked() {
    let d = draft(0, 0, &[DARIUS, CAITLYN, LEONA]);
    let l = lane::guess(
        &d.theirs,
        &catalog(),
        &Traits::builtin(),
        &Default::default(),
    );
    assert_eq!(
        (l.adc, l.support, l.guessed),
        (Some(CAITLYN), Some(LEONA), true)
    );
}

#[test]
fn the_player_can_correct_the_guess() {
    let d = draft(0, 0, &[CAITLYN, LEONA, LUX]);
    let fix = lane::Correction {
        adc: None,
        support: Some(LUX),
        ..Default::default()
    };
    let l = lane::guess(&d.theirs, &catalog(), &Traits::builtin(), &fix);
    assert_eq!((l.adc, l.support), (Some(CAITLYN), Some(LUX)));
}

#[test]
fn labelled_positions_are_not_guesses() {
    let mut d = draft(0, 0, &[CAITLYN, LEONA]);
    d.theirs[0].position = Some("bottom".into());
    d.theirs[1].position = Some("utility".into());
    let l = lane::guess(
        &d.theirs,
        &catalog(),
        &Traits::builtin(),
        &Default::default(),
    );
    assert!(!l.guessed);
}

#[test]
fn unknown_champions_do_not_break_the_guess() {
    let d = draft(0, 0, &[NEWCOMER, 424242]);
    let l = lane::guess(
        &d.theirs,
        &catalog(),
        &Traits::builtin(),
        &Default::default(),
    );
    assert_eq!((l.adc, l.support), (None, None));
}
