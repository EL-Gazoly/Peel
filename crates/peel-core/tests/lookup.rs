//! The lookup box: any champion and bot-lane matchup, data first.
mod common;

use std::sync::Arc;

use common::*;
use peel_core::{
    live::items::ItemBook,
    lookup::{Effect, Lookup, Request},
    stats::{Data, ItemBuild, Query},
    traits::Traits,
};

fn lookup(has_ai: bool) -> Lookup {
    let book = ItemBook::parse(include_str!("fixtures/item.json")).unwrap();
    Lookup::new(
        Arc::new(catalog()),
        Arc::new(book),
        Traits::builtin(),
        has_ai,
    )
}

fn ask(champion: u32, enemy_adc: Option<u32>, enemy_support: Option<u32>) -> Request {
    Request {
        champion,
        enemy_adc,
        enemy_support,
    }
}

fn answer(query: &Query) -> Data {
    match query {
        Query::Matchups { .. } => Data::Rows(vec![
            row("Caitlyn", 5000, 47.0),
            row("Ezreal", 3000, 55.0),
            row("Draven", 2000, 44.0),
            row("Ashe", 12, 90.0),
        ]),
        Query::Build { .. } => Data::Pages(vec![build(8008, [4, 7], 40000)]),
        Query::Items { .. } => Data::Items(ItemBuild {
            core: vec![6672, 3085, 3031],
            boots: vec![3006],
            games: 9000,
            ..ItemBuild::default()
        }),
        _ => Data::Missing("not asked for".into()),
    }
}

fn serve(lookup: &mut Lookup, effects: Vec<Effect>) {
    for effect in effects {
        if let Effect::Fetch { version, query } = effect {
            let data = answer(&query);
            lookup.on_data(version, query, data);
        }
    }
}

#[test]
fn shows_the_matchup_the_build_and_the_games_behind_them() {
    let mut l = lookup(false);
    let effects = l.start(ask(JINX, Some(CAITLYN), None));
    assert_eq!(effects.len(), 3, "matchups, runes, items");
    assert!(l.view().unwrap().loading);
    serve(&mut l, effects);
    let view = l.view().unwrap();
    assert!(!view.loading);
    assert_eq!(view.champion.name, "Jinx");
    assert_eq!(view.patch, "16.24.1");
    let matchup = view.matchup.unwrap();
    assert_eq!((matchup.games, matchup.win_rate.round()), (5000, 47.0));
    // Best and worst leave out matchups with too few games.
    assert_eq!(view.best[0].champion.name, "Ezreal");
    assert_eq!(view.worst[0].champion.name, "Draven");
    assert!(view.best.iter().all(|o| o.champion.name != "Ashe"));
    assert_eq!((view.runes.len(), view.spells.len()), (9, 2));
    assert_eq!((view.rune_games, view.item_games), (40000, 9000));
    assert_eq!(view.items.len(), 4);
    assert!(view.advice[0].contains("Play safe"));
}

#[test]
fn says_when_there_are_no_numbers_for_a_matchup() {
    let mut l = lookup(false);
    let effects = l.start(ask(JINX, Some(ASHE), Some(LEONA)));
    serve(&mut l, effects);
    let view = l.view().unwrap();
    assert!(view.matchup.is_none());
    let notes = view.notes.join(" ");
    assert!(notes.contains("Too few games against Ashe"), "{notes}");
    assert!(notes.contains("no numbers against a support"), "{notes}");
}

#[test]
fn a_support_is_looked_up_as_a_support() {
    let mut l = lookup(false);
    let effects = l.start(ask(LEONA, Some(CAITLYN), Some(LUX)));
    assert!(effects.iter().all(|e| matches!(
        e,
        Effect::Fetch { query: Query::Matchups { position, .. }
            | Query::Build { position, .. } | Query::Items { position, .. }, .. }
            if position == "support"
    )));
    assert_eq!(l.view().unwrap().position, "support");
}

#[test]
fn failed_lookups_end_the_wait_and_are_said() {
    let mut l = lookup(false);
    for effect in l.start(ask(JINX, None, None)) {
        if let Effect::Fetch { version, query } = effect {
            l.on_data(version, query, Data::Missing("offline".into()));
        }
    }
    let view = l.view().unwrap();
    assert!(!view.loading);
    assert!(view.notes.iter().any(|n| n.contains("OP.GG")));
}

#[test]
fn claude_is_asked_only_on_the_button_and_once() {
    let mut l = lookup(true);
    let effects = l.start(ask(JINX, Some(CAITLYN), Some(LUX)));
    assert!(effects.iter().all(|e| matches!(e, Effect::Fetch { .. })));
    serve(&mut l, effects);
    assert!(l.view().unwrap().can_explain);
    let asked = l.explain();
    let [Effect::Explain { version, context }] = asked.as_slice() else {
        panic!("{asked:?}");
    };
    assert!(context.contains("Jinx") && context.contains("Caitlyn") && context.contains("Lux"));
    assert!(context.contains("47%"), "{context}");
    assert!(l.explain().is_empty(), "already asking");
    l.on_explanation(*version, Ok(vec!["Stay back.".into()]));
    let view = l.view().unwrap();
    assert_eq!(view.explanation, ["Stay back."]);
    assert!(l.explain().is_empty(), "already answered");
}

#[test]
fn a_failed_explanation_can_be_asked_again() {
    let mut l = lookup(true);
    let effects = l.start(ask(JINX, None, None));
    serve(&mut l, effects);
    let [Effect::Explain { version, .. }] = l.explain()[..] else {
        panic!()
    };
    l.on_explanation(version, Err("Claude took too long".into()));
    assert_eq!(
        l.view().unwrap().error.as_deref(),
        Some("Claude took too long")
    );
    assert_eq!(l.explain().len(), 1);
}

#[test]
fn without_a_key_there_is_no_explain() {
    let mut l = lookup(false);
    let effects = l.start(ask(JINX, None, None));
    serve(&mut l, effects);
    assert!(!l.view().unwrap().can_explain);
    assert!(l.explain().is_empty());
}

#[test]
fn answers_to_an_earlier_lookup_are_dropped() {
    let mut l = lookup(true);
    let first = l.start(ask(JINX, Some(CAITLYN), None));
    let [Effect::Explain { version, .. }] = l.explain()[..] else {
        panic!()
    };
    l.start(ask(KAISA, None, None));
    serve(&mut l, first);
    l.on_explanation(version, Ok(vec!["old".into()]));
    let view = l.view().unwrap();
    assert!(view.loading && view.explanation.is_empty());
}

#[test]
fn an_unknown_champion_or_a_closed_lookup_shows_nothing() {
    let mut l = lookup(false);
    assert!(l.start(ask(12345, None, None)).is_empty());
    assert!(l.view().is_none());
    l.start(ask(JINX, None, None));
    l.close();
    assert!(l.view().is_none());
}

#[test]
fn numbers_from_an_earlier_visit_are_labelled() {
    let mut l = lookup(false);
    let effects = l.start(ask(JINX, None, None));
    let Effect::Fetch { version, .. } = effects[0] else {
        panic!()
    };
    serve(&mut l, effects);
    l.on_stale(version - 1);
    assert!(l.view().unwrap().notes.is_empty(), "an earlier lookup's");
    l.on_stale(version);
    assert!(l.view().unwrap().notes[0].contains("earlier visit"));
    l.start(ask(JINX, None, None));
    assert!(l.view().unwrap().notes.is_empty());
}
