mod common;
use std::{sync::Arc, time::Duration};

use common::*;
use peel_core::{
    ai::RuneAdvice,
    draft::Draft,
    engine::{Effect, Engine},
    lane, picks,
    role::{self, Role},
    settings::Settings,
    stats::{Data, Facts, Query, Row},
    traits::Traits,
};

fn at(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

fn engine(has_ai: bool) -> Engine {
    let mut settings = Settings {
        adc_pool: vec![JINX, CAITLYN],
        adc_riot_id: "Duo#EUW".into(),
        ..Settings::default()
    };
    for (role, ids) in [
        ("adc", vec![JINX]),
        ("support", vec![LULU, THRESH]),
        ("mid", vec![MORGANA, ASHE]),
        ("jungle", vec![YASUO]),
    ] {
        settings.role = role.into();
        settings.set_groups([ids, vec![], vec![]]);
    }
    settings.role = "adc".into();
    Engine::new(
        settings,
        Arc::new(catalog()),
        Traits::builtin(),
        has_ai,
        "EUW".into(),
    )
}

/// I am cell 0 in `position`; the enemies are unlabelled, as in ranked.
fn lobby(position: &str, me: u32, theirs: &[u32]) -> Draft {
    let mut d = draft(me, 0, theirs);
    d.mine = vec![player(0, me, position, false)];
    d
}

fn drive(engine: &mut Engine, draft: &Draft) -> (Vec<Query>, Vec<Effect>) {
    let effects = engine.on_draft(Some(draft.clone()), at(0));
    serve(engine, effects)
}

fn serve(engine: &mut Engine, effects: Vec<Effect>) -> (Vec<Query>, Vec<Effect>) {
    let (mut asked, mut rest) = (Vec::new(), Vec::new());
    for effect in effects {
        let Effect::Fetch(query) = effect else {
            rest.push(effect);
            continue;
        };
        let data = match &query {
            Query::Build { .. } => Data::Pages(vec![
                build(8008, [4, 11], 40_000),
                build(8005, [4, 21], 900),
            ]),
            Query::LaneShares { .. } => {
                Data::Shares(vec![("Zed".into(), 0.9), ("Lux".into(), 0.3)])
            }
            Query::Matchups { .. } => Data::Rows(vec![row("Zed", 5000, 53.0)]),
            _ => Data::Missing("not found".into()),
        };
        asked.push(query.clone());
        let more = engine.on_data(query, data, false, at(0));
        let (a, r) = serve(engine, more);
        asked.extend(a);
        rest.extend(r);
    }
    (asked, rest)
}

fn picks(engine: &Engine) -> Vec<u32> {
    let pick = engine.view().pick;
    pick.best
        .iter()
        .chain(&pick.others)
        .map(|c| c.champion.id)
        .collect()
}

#[test]
fn the_position_names_the_role_and_without_one_the_usual_role_does() {
    assert_eq!(Role::of(Some("utility"), "adc").name, "support");
    assert_eq!(Role::of(Some("middle"), "adc").name, "mid");
    assert_eq!(Role::of(None, "jungle").name, "jungle");
    assert_eq!(Role::of(None, "nonsense").name, "adc");
    let mut e = engine(false);
    drive(&mut e, &lobby("", 0, &[]));
    assert_eq!(e.view().role, "adc");
    assert_eq!(picks(&e), [JINX]);
}

#[test]
fn support_picks_from_its_own_groups_and_is_told_what_to_ask_the_adc_for() {
    let mut e = engine(false);
    let (asked, _) = drive(&mut e, &lobby("utility", 0, &[DRAVEN, LEONA]));
    let v = e.view();
    assert_eq!((v.status.as_str(), v.role.as_str()), ("select", "support"));
    assert_eq!(picks(&e).len(), 2);
    assert!(picks(&e).contains(&LULU) && picks(&e).contains(&THRESH));
    let asked_for: Vec<u32> = v
        .support
        .suggestions
        .iter()
        .map(|c| c.champion.id)
        .collect();
    assert!(
        asked_for.contains(&JINX) && asked_for.contains(&CAITLYN),
        "{asked_for:?}"
    );
    assert!(asked
        .iter()
        .any(|q| matches!(q, Query::Pool { riot_id, .. } if riot_id == "Duo#EUW")));
    assert!(asked
        .iter()
        .any(|q| matches!(q, Query::Items { position, .. } if position == "support")));
    assert!(!asked
        .iter()
        .any(|q| matches!(q, Query::Build { position, .. } if position == "adc")));
}

#[test]
fn a_solo_lane_guesses_its_opponent_and_asks_the_team_for_what_it_lacks() {
    let mut e = engine(false);
    let mut d = lobby("middle", 0, &[LUX, ZED]);
    d.mine.push(player(1, DARIUS, "top", true));
    d.mine.push(player(2, DRAVEN, "bottom", true));
    let (asked, _) = drive(&mut e, &d);
    assert!(asked
        .iter()
        .any(|q| matches!(q, Query::LaneShares { position } if position == "mid")));
    let v = e.view();
    assert_eq!(v.lane.opponent.map(|c| c.id), Some(ZED));
    assert!(v.lane.guessed);
    assert!(v.support.suggestions.is_empty());
    assert!(v.support.message.unwrap().contains("magic damage"));
    assert_eq!(
        v.pick.best.unwrap().vs.as_ref().map(|r| r.name.as_str()),
        Some("Zed")
    );
}

#[test]
fn a_jungle_page_without_smite_is_refused() {
    let mut e = engine(true);
    let mut d = lobby("jungle", YASUO, &[ZED]);
    d.mine[0].locked = true;
    d.phase = "FINALIZATION".into();
    let (_, effects) = drive(&mut e, &d);
    let version = effects.iter().find_map(|x| match x {
        Effect::AskRunes { version, .. } => Some(*version),
        _ => None,
    });
    let advice = RuneAdvice {
        page: page(8008),
        spells: [4, 21],
        reason: String::new(),
    };
    e.on_rune_advice(version.expect("asked"), Ok(advice), at(1));
    assert!(e.view().runes.is_some_and(|r| r.source != "ai"));
}

#[test]
fn a_swap_changes_the_role_at_once() {
    let mut e = engine(false);
    drive(&mut e, &lobby("bottom", 0, &[]));
    assert_eq!(picks(&e), [JINX]);
    drive(&mut e, &lobby("utility", 0, &[]));
    assert_eq!(picks(&e).len(), 2);
}

#[test]
fn a_role_without_groups_still_gets_runes_for_the_champion_shown() {
    let mut e = engine(false);
    drive(&mut e, &lobby("top", DARIUS, &[]));
    let v = e.view();
    assert!(v.pick.best.is_none());
    assert!(v.pick.message.unwrap().contains("top"));
    assert!(v.runes.is_some());
}

#[test]
fn old_settings_files_still_load() {
    let s: Settings = serde_json::from_str(r#"{"role":"adc","support_riot_id":"a#b"}"#).unwrap();
    assert!(s.adc_pool.is_empty() && s.adc_riot_id.is_empty());
}

#[test]
fn each_kit_answers_a_diver_with_its_own_item() {
    use peel_core::{live::order::Kit, role};
    let traits = Traits::builtin();
    let kit = |r, name| Kit::of(r, traits.get(name));
    assert_eq!(kit(&role::ADC, "Jinx"), Kit::Marksman);
    assert_eq!(kit(&role::MID, "Ahri"), Kit::Mage);
    assert_eq!(kit(&role::TOP, "Darius"), Kit::Fighter);
    assert_eq!(kit(&role::SUPPORT, "Lulu"), Kit::Enchanter);
    assert_eq!(kit(&role::SUPPORT, "Leona"), Kit::Tank);
    assert_eq!(kit(&role::MID, "Nobody"), Kit::Unknown);
}

#[test]
fn personal_win_rates_outside_the_adc_say_they_count_every_role() {
    let (catalog, traits, facts) = (catalog(), Traits::builtin(), Facts::default());
    let groups = [vec![MORGANA], vec![ASHE], vec![]];
    let mine = [("Morgana", 40), ("Ashe", 70)].map(|(champion, wins)| Row {
        champion: champion.into(),
        games: 100,
        wins,
    });
    let why = |role: &'static Role| {
        let draft = lobby(role.position, 0, &[]);
        let ranked = picks::rank(&picks::Context {
            catalog: &catalog,
            traits: &traits,
            groups: &groups,
            draft: &draft,
            lane: lane::Lane {
                role,
                ..Default::default()
            },
            facts: &facts,
            personal: Some(&mine),
        });
        ranked[0].reasons[0].clone()
    };
    assert!(why(&role::MID).contains("all roles"));
    assert!(!why(&role::ADC).contains("all roles"));
}
