mod common;
use common::*;
use peel_core::{
    draft::Draft,
    lane::{self, Lane},
    picks::{rank, Context, Ranked},
    settings::Groups,
    stats::{Facts, Row},
    traits::Traits,
};

fn run(groups: Groups, draft: &Draft, facts: &Facts, personal: Option<&[Row]>) -> Vec<Ranked> {
    let (catalog, traits) = (catalog(), Traits::builtin());
    let lane: Lane = lane::guess(&draft.theirs, &catalog, &traits, &Default::default());
    rank(&Context {
        catalog: &catalog,
        traits: &traits,
        groups: &groups,
        draft,
        lane,
        facts,
        personal,
    })
}

fn ids(r: &[Ranked]) -> Vec<u32> {
    r.iter().map(|r| r.champion).collect()
}

#[test]
fn nothing_left_in_the_groups_gives_nothing() {
    let mut d = draft(0, 0, &[CAITLYN]);
    d.banned = vec![JINX];
    let r = run(
        [vec![JINX], vec![CAITLYN], vec![]],
        &d,
        &Facts::default(),
        None,
    );
    assert!(r.is_empty());
}

#[test]
fn only_grouped_champions_and_never_banned_or_taken() {
    let mut d = draft(0, 0, &[CAITLYN]);
    d.banned = vec![EZREAL];
    d.mine.push(player(2, ASHE, "top", true));
    let r = run(
        [vec![JINX, EZREAL, CAITLYN, ASHE], vec![], vec![]],
        &d,
        &Facts::default(),
        None,
    );
    assert_eq!(ids(&r), vec![JINX]);
}

#[test]
fn an_ally_hovering_does_not_take_a_champion() {
    let mut d = draft(0, 0, &[]);
    d.mine[1].hover = Some(JINX);
    assert_eq!(
        ids(&run(
            [vec![JINX], vec![], vec![]],
            &d,
            &Facts::default(),
            None
        )),
        vec![JINX]
    );
}

#[test]
fn main_beats_secondary_when_close_and_order_inside_a_group_is_by_matchup() {
    let d = draft(0, 0, &[CAITLYN]);
    let mut f = Facts::default();
    matchups(&mut f, JINX, "adc", vec![row("Caitlyn", 5000, 49.0)]);
    matchups(&mut f, ASHE, "adc", vec![row("Caitlyn", 5000, 51.0)]);
    matchups(&mut f, EZREAL, "adc", vec![row("Caitlyn", 5000, 53.0)]);
    let r = run([vec![JINX, ASHE], vec![EZREAL], vec![]], &d, &f, None);
    assert_eq!(ids(&r), vec![ASHE, JINX, EZREAL]);
    assert_eq!(r[0].games, 5000);
    assert!(
        r[0].reasons.iter().any(|s| s.contains("Caitlyn")),
        "{:?}",
        r[0].reasons
    );
}

#[test]
fn a_lower_group_moves_up_on_twenty_games_and_ten_points() {
    let d = draft(0, 0, &[]);
    let groups = [vec![JINX], vec![EZREAL], vec![]];
    let clear = [row("Jinx", 20, 45.0), row("Ezreal", 20, 55.0)];
    assert_eq!(
        ids(&run(groups.clone(), &d, &Facts::default(), Some(&clear))),
        vec![EZREAL, JINX]
    );
    let few = [row("Jinx", 19, 30.0), row("Ezreal", 40, 70.0)];
    assert_eq!(
        ids(&run(groups.clone(), &d, &Facts::default(), Some(&few))),
        vec![JINX, EZREAL]
    );
    let close = [row("Jinx", 50, 50.0), row("Ezreal", 50, 58.0)];
    assert_eq!(
        ids(&run(groups, &d, &Facts::default(), Some(&close))),
        vec![JINX, EZREAL]
    );
}

#[test]
fn a_really_bad_matchup_promotes_but_thin_data_does_not() {
    let d = draft(0, 0, &[DRAVEN]);
    let groups = [vec![JINX], vec![ASHE], vec![]];
    let mut f = Facts::default();
    matchups(&mut f, JINX, "adc", vec![row("Draven", 3000, 46.0)]);
    matchups(&mut f, ASHE, "adc", vec![row("Draven", 3000, 50.0)]);
    let r = run(groups.clone(), &d, &f, None);
    assert_eq!(ids(&r), vec![ASHE, JINX]);
    assert!(
        r[0].reasons.iter().any(|s| s.contains("main")),
        "{:?}",
        r[0].reasons
    );

    let mut thin = Facts::default();
    matchups(&mut thin, JINX, "adc", vec![row("Draven", 30, 20.0)]);
    let r = run(groups, &d, &thin, None);
    assert_eq!(ids(&r), vec![JINX, ASHE]);
    assert!(r[0].thin);
}

#[test]
fn an_enemy_support_is_never_read_from_adc_numbers() {
    // "Lux" in an ADC matchup list means Lux played as an ADC.
    let d = draft(0, 0, &[LUX]);
    let mut f = Facts::default();
    matchups(&mut f, JINX, "adc", vec![row("Lux", 5000, 30.0)]);
    let r = run([vec![JINX], vec![], vec![]], &d, &f, None);
    assert_eq!(r[0].games, 0);
    assert!(
        r[0].thin && !r[0].reasons.iter().any(|s| s.contains('%')),
        "{:?}",
        r[0].reasons
    );
}

#[test]
fn range_and_escapes_count_against_poke_with_crowd_control() {
    let d = draft(0, 0, &[LUX, MORGANA]);
    // Caitlyn outranges the poke; Draven has neither range nor an escape to spare.
    let r = run(
        [vec![DRAVEN, CAITLYN], vec![], vec![]],
        &d,
        &Facts::default(),
        None,
    );
    assert_eq!(ids(&r), vec![CAITLYN, DRAVEN]);
}

#[test]
fn divers_favour_a_champion_that_can_get_away() {
    let mut d = draft(0, 0, &[ZED, YASUO]);
    d.theirs.truncate(2);
    let r = run(
        [vec![JINX, EZREAL], vec![], vec![]],
        &d,
        &Facts::default(),
        None,
    );
    assert_eq!(ids(&r), vec![EZREAL, JINX]);
}

#[test]
fn a_grouped_champion_this_patch_does_not_know_is_ignored() {
    let d = draft(0, 0, &[]);
    let r = run(
        [vec![424242, JINX], vec![], vec![]],
        &d,
        &Facts::default(),
        None,
    );
    assert_eq!(ids(&r), vec![JINX]);
}
