mod common;
use common::*;
use peel_core::runes::{changes, order_spells, validate, RunePage};

fn data() -> Vec<peel_core::stats::BuildPage> {
    let mut other = build(8005, [4, 7], 40);
    other.page.secondary_tree = 8200;
    other.page.secondary = [8233, 8236];
    other.page.shards = [5008, 5008, 5001];
    vec![build(8008, [4, 21], 40_000), other]
}

fn check(page: RunePage, spells: [u32; 2]) -> Result<(), String> {
    validate(&page, spells, &catalog(), &data())
}

#[test]
fn a_page_from_the_data_is_valid_and_so_is_a_mix_of_pages() {
    assert_eq!(check(page(8008), [4, 21]), Ok(()));
    let mut mix = data()[1].page;
    mix.primary[0] = 8008;
    assert_eq!(check(mix, [7, 4]), Ok(()));
}

#[test]
fn anything_not_in_the_data_is_rejected() {
    assert!(check(page(8021), [4, 21]).is_err(), "keystone never listed");
    assert!(check(page(8008), [4, 6]).is_err(), "spell never listed");
    assert!(check(page(8008), [4, 4]).is_err(), "same spell twice");
    let mut p = page(8008);
    p.shards = [5005, 5008, 5013];
    assert!(check(p, [4, 21]).is_err(), "shard never listed");
}

#[test]
fn a_page_that_the_client_would_refuse_is_rejected() {
    let broken = |edit: fn(&mut RunePage)| {
        let mut p = page(8008);
        edit(&mut p);
        check(p, [4, 21]).is_err()
    };
    assert!(broken(|p| p.primary.swap(1, 2)), "rune in the wrong slot");
    assert!(broken(|p| p.secondary = [8313, 8313]), "same rune twice");
    assert!(broken(|p| p.secondary = [8313, 8352]), "two from one slot");
    assert!(broken(|p| p.secondary_tree = 8000), "same tree twice");
    assert!(
        broken(|p| p.shards = [5011, 5008, 5005]),
        "shard in the wrong row"
    );
}

#[test]
fn changed_slots_are_named() {
    assert!(changes(&page(8008), [4, 21], &page(8008), [21, 4]).is_empty());
    let mut p = page(8005);
    p.secondary = [8321, 8313];
    p.shards[2] = 5001;
    assert_eq!(
        changes(&page(8008), [4, 21], &p, [4, 7]),
        vec!["keystone", "shard3", "spells"]
    );
}

#[test]
fn flash_stays_on_the_players_key() {
    assert_eq!(order_spells([4, 21], true), [21, 4]);
    assert_eq!(order_spells([21, 4], false), [4, 21]);
    assert_eq!(order_spells([7, 21], true), [7, 21]);
}
