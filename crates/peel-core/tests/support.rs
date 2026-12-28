mod common;
use common::*;
use peel_core::{
    draft::Draft,
    lane,
    stats::{Facts, Row},
    support::{suggest, Advice, Context},
    traits::Traits,
};

fn run(draft: &Draft, facts: &Facts, pool: Option<&[Row]>, saved: &[u32]) -> Advice {
    let (catalog, traits) = (catalog(), Traits::builtin());
    suggest(&Context {
        catalog: &catalog,
        traits: &traits,
        draft,
        lane: lane::guess(&draft.theirs, &catalog, &traits, &Default::default()),
        facts,
        pool,
        saved,
        mains: &[JINX],
    })
}

fn ids(a: &Advice) -> Vec<u32> {
    a.suggestions.iter().map(|s| s.champion).collect()
}

#[test]
fn only_support_champions_they_play_and_that_are_free() {
    let mut d = draft(0, 0, &[THRESH]);
    d.banned = vec![MORGANA];
    // Zed is in the profile but is not a support.
    let pool = [
        row("Lulu", 40, 55.0),
        row("Zed", 90, 60.0),
        row("Thresh", 80, 55.0),
        row("Morgana", 50, 55.0),
    ];
    let a = run(&d, &Facts::default(), Some(&pool), &[LEONA]);
    assert_eq!(ids(&a), vec![LULU]);
    assert!(a.from_profile);
    // The profile counts every role, so the card must not read as support games.
    assert_eq!(
        a.suggestions[0].reasons[0],
        "Comfort, all roles: 40 games, 55% won."
    );
}

#[test]
fn the_saved_list_is_used_without_a_profile() {
    let a = run(&draft(0, 0, &[]), &Facts::default(), None, &[LEONA, LULU]);
    assert_eq!(a.suggestions.len(), 2);
    assert!(!a.from_profile);
}

#[test]
fn a_locked_support_ends_suggestions() {
    let a = run(&draft(0, LEONA, &[]), &Facts::default(), None, &[LULU]);
    assert!(a.suggestions.is_empty() && a.message.unwrap().contains("locked"));
}

#[test]
fn no_pool_says_so() {
    let a = run(&draft(0, 0, &[]), &Facts::default(), None, &[]);
    assert!(a.suggestions.is_empty() && a.message.unwrap().contains("Settings"));
}

#[test]
fn matchup_numbers_and_pairing_order_them() {
    let d = draft(0, 0, &[NAUTILUS]);
    let mut f = Facts::default();
    matchups(&mut f, LEONA, "support", vec![row("Nautilus", 4000, 46.0)]);
    matchups(&mut f, LULU, "support", vec![row("Nautilus", 4000, 52.0)]);
    synergies(&mut f, LULU, "adc", vec![row("Jinx", 8000, 54.0)]);
    let a = run(&d, &f, None, &[LEONA, LULU]);
    assert_eq!(ids(&a), vec![LULU, LEONA]);
    assert!(a.suggestions[0].reasons.iter().any(|r| r.contains("Jinx")));
    assert_eq!(
        (a.suggestions[0].games, a.suggestions[0].thin),
        (4000, false)
    );
}

#[test]
fn without_numbers_it_is_marked_as_reasoning() {
    let a = run(&draft(0, 0, &[NAUTILUS]), &Facts::default(), None, &[LULU]);
    assert!(a.suggestions[0].thin);
}
