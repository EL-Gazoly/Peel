mod common;
use std::{sync::Arc, time::Duration};

use common::*;
use peel_core::{
    ai::{BuildAdvice, PickAdvice, RuneAdvice, RuneRequest},
    draft::Draft,
    engine::{Effect, Engine},
    live::{abilities, items::ItemBook},
    mode::Mode,
    settings::Settings,
    stats::{BuildPage, Choice, Data, ItemBuild, Query, SiteBuild, SitePage, TopBuilds},
    traits::Traits,
};

fn at(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

fn engine(has_ai: bool, auto_apply: bool) -> Engine {
    let mut settings = Settings {
        auto_apply,
        ..Settings::default()
    };
    settings.set_groups([vec![JINX, CAITLYN], vec![EZREAL], vec![]]);
    Engine::new(
        settings,
        Arc::new(catalog()),
        Traits::builtin(),
        has_ai,
        "EUW".into(),
    )
}

/// Answers every fetch the way OP.GG would, and returns the other effects.
fn serve(engine: &mut Engine, effects: Vec<Effect>, now: Duration) -> Vec<Effect> {
    let mut rest = Vec::new();
    for effect in effects {
        let Effect::Fetch(query) = effect else {
            rest.push(effect);
            continue;
        };
        let data = match &query {
            Query::Build { champion, .. } => {
                let keystone = if champion == "Caitlyn" { 8005 } else { 8008 };
                Data::Pages(vec![build(keystone, [4, 21], 40_000)])
            }
            Query::MatchupBuild { .. } => Data::Pages(vec![build(8021, [4, 7], 30)]),
            Query::Matchups { champion, .. } => Data::Rows(vec![row(
                "Draven",
                5000,
                if champion == "Jinx" { 49.0 } else { 52.0 },
            )]),
            _ => Data::Missing("not found".into()),
        };
        let more = engine.on_data(query, data, false, now);
        rest.extend(serve(engine, more, now));
    }
    rest
}

fn drive(engine: &mut Engine, draft: &Draft, now: Duration) -> Vec<Effect> {
    let effects = engine.on_draft(Some(draft.clone()), now);
    serve(engine, effects, now)
}

fn pick_version(effects: &[Effect]) -> Option<u64> {
    effects.iter().find_map(|e| match e {
        Effect::AskPick { version, .. } => Some(*version),
        _ => None,
    })
}

fn rune_version(effects: &[Effect]) -> Option<u64> {
    effects.iter().find_map(|e| match e {
        Effect::AskRunes { version, .. } => Some(*version),
        _ => None,
    })
}

fn applies(effects: &[Effect]) -> Vec<(u32, u32, [u32; 2])> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::Apply {
                champion,
                page,
                spells,
            } => Some((*champion, page.primary[0], *spells)),
            _ => None,
        })
        .collect()
}

/// I have locked `me`, everyone is in.
fn final_draft(me: u32) -> Draft {
    let mut d = draft(me, LULU, &[DRAVEN, LEONA]);
    d.mine[0].locked = true;
    d.phase = "FINALIZATION".into();
    d
}

fn best(engine: &Engine) -> u32 {
    engine.view().pick.best.unwrap().champion.id
}

#[test]
fn no_champion_select_is_waiting_and_a_dodge_clears_everything() {
    let mut e = engine(false, false);
    assert_eq!(e.view().status, "waiting");
    drive(&mut e, &draft(0, 0, &[DRAVEN]), at(0));
    assert_eq!(e.view().status, "select");
    e.on_draft(None, at(1));
    let v = e.view();
    assert!(v.status == "waiting" && v.pick.best.is_none() && v.runes.is_none());
}

#[test]
fn another_mode_stays_quiet_and_says_why() {
    let mut e = engine(true, true);
    e.set_game("ChampSelect", Mode::Other, at(0));
    assert!(drive(&mut e, &draft(0, 0, &[]), at(0)).is_empty());
    assert!(e.view().message.unwrap().contains("Summoner's Rift"));
}

#[test]
fn a_game_already_running_is_reported_without_a_champion_select() {
    let mut e = engine(false, false);
    e.set_game("InProgress", Mode::Rift, at(0));
    assert_eq!(e.view().status, "in_game");
}

#[test]
fn every_grouped_champion_gone_is_said_plainly() {
    let mut e = engine(false, false);
    let mut d = draft(0, 0, &[]);
    d.banned = vec![JINX, CAITLYN, EZREAL];
    drive(&mut e, &d, at(0));
    let v = e.view();
    assert!(v.pick.best.is_none() && v.pick.message.unwrap().contains("banned or taken"));
}

#[test]
fn the_data_answer_is_there_before_any_ai_and_ai_replaces_it() {
    let mut e = engine(true, false);
    let effects = drive(&mut e, &draft(0, 0, &[DRAVEN]), at(0));
    assert_eq!(best(&e), CAITLYN);
    assert_eq!(e.view().pick.source, "data");
    assert!(e.view().pick.thinking);
    let version = pick_version(&effects).unwrap();
    e.on_pick_advice(
        version,
        Ok(PickAdvice {
            champion: "Jinx".into(),
            reason: "Scales.".into(),
        }),
    );
    let v = e.view();
    assert_eq!(
        (best(&e), v.pick.source.as_str(), v.pick.thinking),
        (JINX, "ai", false)
    );
    assert_eq!(v.pick.best.unwrap().reasons[0], "Scales.");
}

#[test]
fn ai_is_asked_again_only_when_something_that_matters_changes() {
    let mut e = engine(true, false);
    let mut d = draft(0, 0, &[DRAVEN]);
    assert!(pick_version(&drive(&mut e, &d, at(0))).is_some());
    assert!(
        pick_version(&drive(&mut e, &d, at(1))).is_none(),
        "same draft"
    );
    d.banned = vec![ZED];
    assert!(
        pick_version(&drive(&mut e, &d, at(2))).is_none(),
        "a ban outside the groups"
    );
    d.banned = vec![ZED, EZREAL];
    assert!(pick_version(&drive(&mut e, &d, at(3))).is_some());
}

#[test]
fn a_late_or_impossible_pick_answer_is_discarded() {
    let mut e = engine(true, false);
    let mut d = draft(0, 0, &[DRAVEN]);
    let old = pick_version(&drive(&mut e, &d, at(0))).unwrap();
    d.banned = vec![JINX];
    let new = pick_version(&drive(&mut e, &d, at(1))).unwrap();
    let advice = |c: &str| {
        Ok(PickAdvice {
            champion: c.into(),
            reason: "r".into(),
        })
    };
    e.on_pick_advice(old, advice("Ezreal"));
    assert_eq!(e.view().pick.source, "data");
    for wrong in ["Jinx", "Ashe", "Nobody"] {
        e.on_pick_advice(new, advice(wrong));
        assert_eq!(
            e.view().pick.source,
            "data",
            "{wrong} is banned, ungrouped or unknown"
        );
    }
}

#[test]
fn without_a_key_nothing_is_asked_and_it_says_so() {
    let mut e = engine(false, false);
    let effects = drive(&mut e, &final_draft(JINX), at(0));
    assert!(pick_version(&effects).is_none() && rune_version(&effects).is_none());
    let v = e.view();
    assert!(
        v.notices.iter().any(|n| n.contains("key")),
        "{:?}",
        v.notices
    );
    assert!(v.runes.unwrap().frozen, "nothing to wait for");
}

#[test]
fn a_locked_pick_ends_suggestions() {
    let mut e = engine(true, false);
    let effects = drive(&mut e, &final_draft(EZREAL), at(0));
    assert!(pick_version(&effects).is_none());
    assert_eq!(e.view().pick.source, "locked");
    assert_eq!(best(&e), EZREAL);
}

#[test]
fn runes_apply_once_when_ai_answers_in_time() {
    let mut e = engine(true, true);
    let effects = drive(&mut e, &final_draft(JINX), at(0));
    assert!(applies(&effects).is_empty(), "still waiting for Claude");
    let version = rune_version(&effects).unwrap();
    let mut page = common::page(8021);
    page.primary[0] = 8021;
    let advice = RuneAdvice {
        page,
        spells: [4, 7],
        reason: "Heal for all-in.".into(),
    };
    let effects = e.on_rune_advice(version, Ok(advice), at(3));
    assert_eq!(applies(&effects), vec![(JINX, 8021, [7, 4])], "Flash on F");
    let runes = e.view().runes.unwrap();
    assert_eq!((runes.source.as_str(), runes.frozen), ("ai", true));
    assert!(runes.primary[0].changed);
    assert!(e.tick(at(20)).is_empty());
    assert!(applies(&drive(&mut e, &final_draft(JINX), at(21))).is_empty());
}

#[test]
fn at_eight_seconds_the_data_page_applies_and_a_late_answer_is_ignored() {
    let mut e = engine(true, true);
    let effects = drive(&mut e, &final_draft(JINX), at(10));
    let version = rune_version(&effects).unwrap();
    assert!(e.tick(at(17)).is_empty());
    assert_eq!(applies(&e.tick(at(18))), vec![(JINX, 8008, [21, 4])]);
    let advice = RuneAdvice {
        page: common::page(8021),
        spells: [4, 7],
        reason: "late".into(),
    };
    assert!(e.on_rune_advice(version, Ok(advice), at(19)).is_empty());
    assert_eq!(e.view().runes.unwrap().source, "data");
}

#[test]
fn a_page_with_parts_outside_the_data_is_rejected() {
    let mut e = engine(true, true);
    let effects = drive(&mut e, &final_draft(JINX), at(0));
    let version = rune_version(&effects).unwrap();
    let advice = RuneAdvice {
        page: common::page(8010),
        spells: [4, 21],
        reason: "x".into(),
    };
    let effects = e.on_rune_advice(version, Ok(advice), at(2));
    assert_eq!(
        applies(&effects),
        vec![(JINX, 8008, [21, 4])],
        "data page instead, at once"
    );
}

#[test]
fn a_trade_recomputes_and_applies_once_for_the_new_champion() {
    let mut e = engine(false, true);
    assert_eq!(applies(&drive(&mut e, &final_draft(JINX), at(0))).len(), 1);
    let effects = drive(&mut e, &final_draft(CAITLYN), at(5));
    assert_eq!(applies(&effects), vec![(CAITLYN, 8005, [21, 4])]);
    assert!(applies(&drive(&mut e, &final_draft(CAITLYN), at(6))).is_empty());
}

#[test]
fn auto_apply_off_only_applies_on_request() {
    let mut e = engine(false, false);
    assert!(applies(&drive(&mut e, &final_draft(JINX), at(0))).is_empty());
    assert!(applies(&e.tick(at(30))).is_empty());
    assert_eq!(applies(&e.apply_now()).len(), 1);
    assert!(e.view().runes.unwrap().applying);
    e.on_applied(JINX, Err("no page".into()));
    let runes = e.view().runes.unwrap();
    assert!(!runes.applied && runes.error.unwrap().contains("no page"));
    assert_eq!(applies(&e.apply_now()).len(), 1, "can retry");
    e.on_applied(JINX, Ok(()));
    assert!(e.view().runes.unwrap().applied);
}

#[test]
fn an_edited_page_is_not_overwritten_by_a_later_refresh() {
    let mut e = engine(false, true);
    drive(&mut e, &final_draft(JINX), at(0));
    e.on_applied(JINX, Ok(()));
    let mut changed = final_draft(JINX);
    changed.banned = vec![ZED];
    assert!(applies(&drive(&mut e, &changed, at(3))).is_empty());
    assert!(applies(&e.tick(at(40))).is_empty());
}

#[test]
fn the_lane_header_shows_the_support_who_is_actually_there() {
    let mut e = engine(false, false);
    drive(&mut e, &draft(0, LULU, &[DRAVEN]), at(0));
    assert_eq!(e.view().lane.my_support.unwrap().id, LULU);
    drive(&mut e, &draft(0, 0, &[DRAVEN]), at(1));
    assert!(e.view().lane.my_support.is_none());
}

#[test]
fn thin_data_is_labelled() {
    let mut e = engine(false, false);
    drive(&mut e, &draft(0, 0, &[LUX, MORGANA]), at(0));
    let v = e.view();
    assert!(v.low_data && v.pick.best.unwrap().thin);
    assert!(v.lane.guessed);
    assert!(
        v.lane.note.unwrap().contains("poke"),
        "how the lane is likely to go"
    );
}

#[test]
fn how_the_lane_will_go_follows_the_enemy_styles() {
    let note = |theirs: &[u32]| {
        let mut e = engine(false, false);
        drive(&mut e, &draft(0, 0, theirs), at(0));
        e.view().lane.note
    };
    assert!(note(&[DRAVEN, LEONA]).unwrap().contains("all-in"));
    assert!(note(&[]).is_none(), "nothing known yet");
}

#[test]
fn a_custom_game_without_positions_counts_as_adc() {
    let mut e = engine(false, false);
    let mut d = draft(0, 0, &[DRAVEN]);
    d.mine[0].position = None;
    drive(&mut e, &d, at(0));
    assert_eq!(e.view().status, "select");
}

#[test]
fn blind_pick_applies_at_the_end_although_the_enemy_is_never_seen() {
    let mut e = engine(false, true);
    let mut d = final_draft(JINX);
    d.theirs.clear();
    assert_eq!(applies(&drive(&mut e, &d, at(0))).len(), 1);
}

#[test]
fn a_hidden_support_name_falls_back_to_the_saved_one_and_says_so() {
    let mut settings = Settings {
        support_riot_id: "Duo#EUW".into(),
        ..Settings::default()
    };
    settings.set_groups([vec![JINX], vec![], vec![]]);
    let mut e = Engine::new(
        settings,
        Arc::new(catalog()),
        Traits::builtin(),
        false,
        "EUW".into(),
    );
    let effects = e.on_draft(Some(draft(0, 0, &[DRAVEN])), at(0));
    let asked = effects.iter().find_map(|e| match e {
        Effect::Fetch(q @ Query::Pool { .. }) => Some(q.clone()),
        _ => None,
    });
    let Some(Query::Pool { ref riot_id, .. }) = asked else {
        panic!("no profile lookup")
    };
    assert_eq!(riot_id, "Duo#EUW");
    e.on_data(
        asked.unwrap(),
        Data::Rows(vec![row("Lulu", 50, 55.0)]),
        false,
        at(1),
    );
    assert!(e.view().support.note.unwrap().contains("hidden"));
}

// Champion select as the approved look shows it.

/// Numbers for the new panels as well, the way OP.GG would give them.
fn serve_all(engine: &mut Engine, effects: Vec<Effect>) {
    for effect in effects {
        let more = match effect {
            Effect::Fetch(query) => {
                let data = match &query {
                    Query::Items { .. } => Data::Items(ItemBuild {
                        starter: vec![1055],
                        core: vec![6672, 3085, 3031],
                        boots: vec![3006],
                        fourth: vec![3036],
                        games: 900,
                        slots: vec![vec![Choice {
                            id: 3036,
                            games: 4000,
                            wins: 2400,
                            picked: 0.5,
                        }]],
                        ..ItemBuild::default()
                    }),
                    Query::Skills { .. } => Data::Skills(vec!["Q".into(), "W".into(), "E".into()]),
                    Query::Damage { champion } => {
                        Data::Damage(if champion == "Leona" { "AP" } else { "AD" }.into())
                    }
                    Query::Matchups { .. } => Data::Rows(vec![row("Draven", 5000, 49.0)]),
                    Query::Build { .. } => Data::Pages(vec![build(8008, [4, 21], 40_000)]),
                    _ => Data::Missing("not found".into()),
                };
                engine.on_data(query, data, false, at(0))
            }
            Effect::Abilities { champion, key } => {
                let spell = |letter: char| {
                    format!(
                        r#"{{"name":"{key} {letter}","description":"Stuns an enemy.","image":{{"full":"{key}{letter}.png"}}}}"#
                    )
                };
                let spells = ['Q', 'W', 'E', 'R'].map(spell).join(",");
                let json = format!(r#"{{"data":{{"{key}":{{"spells":[{spells}]}}}}}}"#);
                engine.on_abilities(champion, abilities::parse(&json));
                Vec::new()
            }
            _ => Vec::new(),
        };
        serve_all(engine, more);
    }
}

fn shown() -> Engine {
    let mut e = engine(false, false);
    let items = include_str!("fixtures/item.json");
    e.set_items(Arc::new(ItemBook::parse(items).unwrap()));
    let effects = e.on_draft(Some(draft(JINX, 0, &[DRAVEN, LEONA])), at(0));
    serve_all(&mut e, effects);
    e
}

#[test]
fn both_teams_are_listed_with_who_is_you_and_who_is_in_your_lane() {
    let v = shown().view();
    let team = v.team;
    assert_eq!(team.mine.len(), 2);
    assert!(team.mine[0].you && team.mine[0].role == "Bot");
    let support = &team.mine[1];
    assert!(support.support && support.champion.is_none() && support.role == "Support");
    assert_eq!(team.theirs.len(), 2);
    assert!(team.theirs.iter().all(|s| s.lane && s.role.is_empty()));
}

#[test]
fn a_card_says_how_it_does_against_their_adc_and_with_the_support() {
    let mut e = engine(false, false);
    let effects = e.on_draft(Some(draft(JINX, THRESH, &[DRAVEN, LEONA])), at(0));
    serve_all(&mut e, effects);
    let synergies = Query::Synergies {
        champion: "Jinx".into(),
        position: "adc".into(),
        partner: "support".into(),
    };
    // Too few games to rank by, but still said, with how few.
    e.on_data(
        synergies,
        Data::Rows(vec![row("Thresh", 40, 55.0)]),
        false,
        at(0),
    );
    let view = e.view();
    let cards = view.pick.best.iter().chain(&view.pick.others);
    let jinx = cards.clone().find(|c| c.champion.name == "Jinx").unwrap();
    let vs = jinx.vs.as_ref().unwrap();
    assert_eq!((vs.name.as_str(), vs.games), ("Draven", 5000));
    assert!((vs.win_rate.unwrap() - 49.0).abs() < 0.1);
    let with = jinx.with.as_ref().unwrap();
    assert_eq!((with.name.as_str(), with.games), ("Thresh", 40));
    assert!((with.win_rate.unwrap() - 55.0).abs() < 0.1);
    // Nothing known about the pair is said as such, not left out.
    let caitlyn = cards
        .clone()
        .find(|c| c.champion.name == "Caitlyn")
        .unwrap();
    let unknown = caitlyn.with.as_ref().unwrap();
    assert_eq!((unknown.win_rate, unknown.games), (None, 0));
}

#[test]
fn a_champion_outside_the_groups_still_gets_both_numbers() {
    let mut e = engine(false, false);
    // Ashe is in no group.
    let effects = e.on_draft(Some(draft(ASHE, THRESH, &[DRAVEN])), at(0));
    let asked: Vec<_> = effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Fetch(query) => Some(format!("{query:?}")),
            _ => None,
        })
        .collect();
    for kind in ["Matchups", "Synergies"] {
        assert!(
            asked
                .iter()
                .any(|q| q.starts_with(kind) && q.contains("Ashe")),
            "{asked:?}"
        );
    }
}

#[test]
fn the_verdict_and_lane_plan_come_from_the_rules_and_wait_for_their_lane() {
    let mut e = engine(false, false);
    drive(&mut e, &draft(JINX, 0, &[]), at(0));
    let v = e.view();
    assert!(v.verdict.is_none() && v.plan.is_empty());

    let v = shown().view();
    assert!(!v.verdict.unwrap().title.is_empty());
    let titles: Vec<&str> = v.plan.iter().map(|l| l.title.as_str()).collect();
    assert_eq!(titles[..3], ["Early", "Trading", "The wave"]);
    assert!(
        !titles.contains(&"Their jungler"),
        "nobody is known to jungle"
    );
}

#[test]
fn the_build_order_has_prices_and_the_order_to_max_skills() {
    let build = shown().view().build.unwrap();
    assert_eq!(build.champion.id, JINX);
    assert_eq!(build.starter[0].id, 1055);
    let order: Vec<u32> = build.order.iter().map(|i| i.id).collect();
    assert_eq!(order, [6672, 3006, 3085, 3031, 3036]);
    assert!(build.order.iter().all(|i| i.cost > 0));
    let option = &build.slots[0].options[0];
    assert_eq!((option.item.id, option.here), (3036, true));
    assert_eq!((option.win_rate, option.games), (Some(60), 4000));
    let keys: Vec<&str> = build.max_order.iter().map(|s| s.key.as_str()).collect();
    assert_eq!(keys, ["Q", "W", "E"]);
    assert_eq!(build.max_order[0].image, "ability/JinxQ");
    assert!(!build.upgrade);
}

#[test]
fn their_lane_abilities_and_damage_are_counted_from_data() {
    let v = shown().view();
    assert!(!v.watch_out.is_empty());
    assert!(v.watch_out[0].image.starts_with("ability/"));
    let split = v.damage.unwrap();
    assert_eq!((split.physical, split.magic, split.mixed), (1, 1, 0));
}

#[test]
fn every_rune_of_both_trees_is_given_so_the_page_can_be_shown_whole() {
    let runes = shown().view().runes.unwrap();
    assert_eq!(runes.primary_rows.len(), 4, "keystones first");
    assert_eq!(runes.secondary_rows.len(), 3, "no keystones");
    let ids: Vec<u32> = runes.primary_rows.iter().flatten().map(|r| r.id).collect();
    assert!(runes.primary.iter().all(|r| ids.contains(&r.id)));
}

#[test]
fn the_new_panels_do_not_hold_up_claude() {
    let mut e = engine(true, false);
    let effects = e.on_draft(Some(draft(JINX, LULU, &[DRAVEN, LEONA])), at(0));
    // Everything but skills, items and damage answers.
    let asked = serve(
        &mut e,
        effects
            .into_iter()
            .filter(|f| {
                !matches!(
                    f,
                    Effect::Fetch(
                        Query::Skills { .. } | Query::Items { .. } | Query::Damage { .. }
                    )
                )
            })
            .collect(),
        at(0),
    );
    assert!(pick_version(&asked).is_some());
}

#[test]
fn saving_a_setting_that_changes_no_question_keeps_claudes_answers() {
    let mut e = engine(true, false);
    let version = pick_version(&drive(&mut e, &draft(0, 0, &[DRAVEN]), at(0))).unwrap();
    e.on_pick_advice(
        version,
        Ok(PickAdvice {
            champion: "Jinx".into(),
            reason: "Scales.".into(),
        }),
    );
    let mut settings = e.settings().clone();
    settings.auto_apply = true;
    settings.text_scale = 125;
    let effects = e.set_settings(settings.clone(), true, at(1));
    assert!(
        pick_version(&serve(&mut e, effects, at(1))).is_none(),
        "no second paid request"
    );
    assert_eq!(e.view().pick.source, "ai");
    // A change of groups is a new question.
    settings.set_groups([vec![JINX], vec![CAITLYN], vec![EZREAL]]);
    let effects = e.set_settings(settings, true, at(2));
    assert!(pick_version(&serve(&mut e, effects, at(2))).is_some());
}

#[test]
fn claudes_rune_page_stays_after_a_save_once_it_is_final() {
    let mut e = engine(true, true);
    let version = rune_version(&drive(&mut e, &final_draft(JINX), at(0))).unwrap();
    let advice = RuneAdvice {
        page: common::page(8021),
        spells: [4, 7],
        reason: "r".into(),
    };
    e.on_rune_advice(version, Ok(advice), at(2));
    e.on_applied(JINX, Ok(()));
    let mut settings = e.settings().clone();
    settings.set_groups([vec![JINX], vec![], vec![]]);
    let effects = e.set_settings(settings, true, at(3));
    assert!(applies(&serve(&mut e, effects, at(3))).is_empty());
    let runes = e.view().runes.unwrap();
    assert_eq!((runes.source.as_str(), runes.applied), ("ai", true));
}

#[test]
fn applied_is_only_said_of_the_page_on_screen() {
    let mut e = engine(true, false);
    let version = rune_version(&drive(&mut e, &final_draft(JINX), at(0))).unwrap();
    assert_eq!(applies(&e.apply_now()).len(), 1, "before Claude answers");
    e.on_applied(JINX, Ok(()));
    assert!(e.view().runes.unwrap().applied);
    let advice = RuneAdvice {
        page: common::page(8021),
        spells: [4, 7],
        reason: "r".into(),
    };
    e.on_rune_advice(version, Ok(advice), at(2));
    let runes = e.view().runes.unwrap();
    assert_eq!((runes.source.as_str(), runes.applied), ("ai", false));
    e.apply_now();
    e.on_applied(JINX, Ok(()));
    assert!(e.view().runes.unwrap().applied);
}

/// Played less than the page of 900 games, and won more often.
fn wins_more() -> BuildPage {
    BuildPage {
        games: 400,
        wins: 240,
        ..build(8010, [4, 7], 400)
    }
}

/// Champion select against Draven and Leona with a matchup page of 900 games.
fn serve_matchup(engine: &mut Engine, effects: Vec<Effect>) -> Vec<Effect> {
    let mut rest = Vec::new();
    for effect in effects {
        let Effect::Fetch(query) = effect else {
            rest.push(effect);
            continue;
        };
        let data = match &query {
            Query::Build { .. } => Data::Pages(vec![build(8008, [4, 21], 40_000)]),
            Query::MatchupBuild { .. } => Data::Pages(vec![build(8021, [4, 7], 900), wins_more()]),
            Query::MatchupItems { .. } => Data::Choices(vec![Choice {
                id: 3085,
                games: 1000,
                wins: 560,
                picked: 0.4,
            }]),
            Query::Items { .. } => Data::Items(ItemBuild {
                starter: vec![1055],
                core: vec![6672, 3085, 3031],
                boots: vec![3006],
                fourth: vec![3036, 3072],
                fifth: vec![3072, 3026],
                sixth: vec![3026],
                games: 500,
                ..ItemBuild::default()
            }),
            Query::Matchups { .. } => Data::Rows(vec![row("Draven", 5000, 50.0)]),
            _ => Data::Missing("not found".into()),
        };
        let more = engine.on_data(query, data, false, at(0));
        rest.extend(serve_matchup(engine, more));
    }
    rest
}

fn with_items(has_ai: bool) -> (Engine, Vec<Effect>) {
    let mut e = engine(has_ai, false);
    let book = ItemBook::parse(include_str!("fixtures/item.json")).unwrap();
    e.set_items(Arc::new(book));
    let effects = e.on_draft(Some(final_draft(JINX)), at(0));
    let rest = serve_matchup(&mut e, effects);
    (e, rest)
}

#[test]
fn a_well_played_matchup_page_is_the_default() {
    let (e, _) = with_items(false);
    let runes = e.view().runes.unwrap();
    assert_eq!((runes.source.as_str(), runes.games), ("matchup", 900));
    assert!(runes.primary[0].changed);
    assert!(runes.reason.unwrap().contains("Draven"));
}

fn build_ask(effects: &[Effect]) -> Option<(u64, Vec<u32>)> {
    effects.iter().find_map(|e| match e {
        Effect::AskBuild { version, request } => Some((*version, request.items.clone())),
        _ => None,
    })
}

#[test]
fn claude_picks_the_item_order_from_the_listed_items_only() {
    let (mut e, effects) = with_items(true);
    let (version, allowed) = build_ask(&effects).expect("asked for a build");
    assert!(allowed.contains(&6672) && allowed.contains(&3033) && !allowed.contains(&1055));
    let advice = |ids: &[u32]| {
        Ok(BuildAdvice {
            items: ids.iter().map(|&id| (id, "Why.".to_owned())).collect(),
        })
    };
    // Two armour penetration items, no boots, or an unlisted item: not usable.
    for bad in [
        &[6672, 3006, 3036, 3033][..],
        &[6672, 3085, 3031],
        &[6672, 3006, 1055],
    ] {
        e.on_build_advice(version, advice(bad));
        assert!(e.chosen_build().is_none(), "{bad:?}");
    }
    e.on_build_advice(version, advice(&[3031, 3006, 6672]));
    let (champion, order) = e.chosen_build().expect("a chosen build");
    assert_eq!((champion, order.len()), (JINX, 3));
    let shown = e.view().build.unwrap();
    assert_eq!((shown.order[0].id, shown.source.as_str()), (3031, "ai"));
    assert!(shown.notes[0].contains("Why."));
}

#[test]
fn a_failed_build_request_leaves_the_rules_order_and_says_so() {
    let (mut e, effects) = with_items(true);
    let (version, _) = build_ask(&effects).unwrap();
    e.on_build_advice(version, Err("Claude took too long".into()));
    let view = e.view();
    assert!(view.notices.iter().any(|n| n.contains("too long")));
    let build = view.build.unwrap();
    assert_eq!((build.source.as_str(), build.order[0].id), ("data", 6672));
    assert!(build_ask(&e.tick(at(5))).is_none(), "paid once");
}

#[test]
fn the_background_is_the_skin_you_picked() {
    let mut e = engine(false, false);
    let session = r#"{"localPlayerCellId":0,"myTeam":[{"cellId":0,"championId":222,"selectedSkinId":222004}]}"#;
    let d = peel_core::draft::parse_session(session).unwrap();
    drive(&mut e, &d, at(0));
    assert_eq!(e.view().art.as_deref(), Some("splash/Jinx_4"));

    // The default skin, or none reported, needs nothing of its own.
    let d = peel_core::draft::parse_session(&session.replace("222004", "222000")).unwrap();
    drive(&mut e, &d, at(1));
    assert_eq!(e.view().art, None);
}

#[test]
fn claude_starts_from_the_matchup_page() {
    let (_, effects) = with_items(true);
    let context = effects
        .iter()
        .find_map(|e| match e {
            Effect::AskRunes { request, .. } => Some(request.context.clone()),
            _ => None,
        })
        .expect("asked for runes");
    assert!(
        context.contains("Page 2 is the usual one for this game"),
        "{context}"
    );
}

#[test]
fn a_build_failure_stays_said_after_the_runes_arrive() {
    let (mut e, effects) = with_items(true);
    let (version, _) = build_ask(&effects).unwrap();
    e.on_build_advice(version, Err("Claude took too long".into()));
    let advice = RuneAdvice {
        page: common::page(8021),
        spells: [4, 7],
        reason: "x".into(),
    };
    e.on_rune_advice(rune_version(&effects).unwrap(), Ok(advice), at(1));
    let notices = e.view().notices;
    assert!(
        notices.iter().any(|n| n.contains("item order")),
        "{notices:?}"
    );
}

#[test]
fn correcting_the_lane_does_not_pay_for_the_build_again() {
    let (mut e, _) = with_items(true);
    let fix = peel_core::lane::Correction {
        adc: Some(LEONA),
        support: Some(DRAVEN),
        ..Default::default()
    };
    let effects = e.set_lane(fix, at(1));
    let rest = serve_matchup(&mut e, effects);
    assert!(build_ask(&rest).is_none());
}

#[test]
fn exhaust_is_suggested_against_someone_who_dives_when_the_statistics_list_it() {
    let note = |theirs: &[u32], spells: &[[u32; 2]]| {
        let mut e = engine(false, true);
        let mut d = draft(JINX, LULU, theirs);
        d.mine[0].locked = true;
        d.phase = "FINALIZATION".into();
        drive(&mut e, &d, at(0));
        let query = Query::Build {
            champion: "Jinx".into(),
            position: "adc".into(),
        };
        let pages = spells.iter().map(|&s| build(8008, s, 40_000)).collect();
        e.on_data(query, Data::Pages(pages), false, at(1));
        let runes = e.view().runes.unwrap();
        assert!(runes
            .spells
            .iter()
            .all(|s| s.id == 4 || s.id == spells[0][0].max(spells[0][1])));
        runes.spell_note
    };
    let listed = [[4, 21], [4, 3]];
    assert!(note(&[ZED, LEONA], &listed).unwrap().contains("Zed"));
    assert_eq!(note(&[DRAVEN, LEONA], &listed), None, "nobody dives");
    assert_eq!(note(&[ZED, LEONA], &[[4, 21]]), None, "not listed");
}

#[test]
fn rune_candidates_say_what_is_played_and_what_wins_with_the_games_behind_each() {
    let (e, _) = with_items(false);
    let view = e.view();
    let runes = view.runes.unwrap();
    let shown: Vec<_> = runes
        .candidates
        .iter()
        .map(|c| (c.keystone.id, c.here, c.label.as_str()))
        .collect();
    assert_eq!(
        shown,
        [
            (8008, false, "Most played overall"),
            (8021, true, "Most played in this matchup"),
            (8010, false, "Wins this matchup most"),
        ]
    );
    assert!(runes.candidates[2].numbers.contains("60% won, 400 games"));
    assert!(runes.candidates[2].numbers.contains("against Draven"));
    let first = &view.build.unwrap().slots[0];
    assert_eq!(first.label, "First item against Draven");
    assert!(first.options.iter().any(|o| o.item.id == 3085));
}

#[test]
fn one_rune_page_is_no_choice() {
    let mut e = engine(false, true);
    drive(&mut e, &final_draft(JINX), at(0));
    let runes = e.view().runes.unwrap();
    assert!(runes.candidates.is_empty(), "30 games are not a candidate");
}

#[test]
fn the_best_players_builds_are_asked_for_once_the_pick_is_locked() {
    let asks = |effects: &[Effect]| {
        effects
            .iter()
            .any(|e| matches!(e, Effect::Fetch(Query::TopBuilds { .. })))
    };
    let mut e = engine(false, false);
    e.set_items(Arc::new(
        ItemBook::parse(include_str!("fixtures/item.json")).unwrap(),
    ));
    assert!(!asks(
        &e.on_draft(Some(draft(JINX, LULU, &[DRAVEN])), at(0))
    ));
    let effects = e.on_draft(Some(final_draft(JINX)), at(1));
    assert!(asks(&effects), "a dozen requests are worth it now");
    serve_matchup(&mut e, effects);
    let top = |games| {
        Data::Top(TopBuilds {
            games,
            wins: games / 2,
            items: vec![(1038, games), (6672, games * 3 / 4), (3031, games / 20)],
            keystones: vec![(8008, games)],
        })
    };
    let query = Query::TopBuilds {
        champion: "Jinx".into(),
        position: "adc".into(),
    };
    serve_items(&mut e);
    e.on_data(query.clone(), top(80), false, at(2));
    let shown = e.view().build.unwrap().top.unwrap();
    assert_eq!(shown.games, 80);
    let items: Vec<_> = shown.items.iter().map(|i| (i.icon.id, i.share)).collect();
    assert_eq!(items, [(6672, 75)], "finished items, not parts or rarities");
    assert_eq!(
        (shown.keystones[0].icon.id, shown.keystones[0].share),
        (8008, 100)
    );
    e.on_data(query, top(10), false, at(3));
    assert!(e.view().build.unwrap().top.is_none(), "too few games");
}

fn serve_items(e: &mut Engine) {
    let query = Query::Items {
        champion: "Jinx".into(),
        position: "adc".into(),
    };
    let build = ItemBuild {
        core: vec![6672],
        ..ItemBuild::default()
    };
    e.on_data(query, Data::Items(build), false, at(1));
}

#[test]
fn other_sites_are_asked_for_once_the_pick_is_locked_and_their_page_is_compared() {
    let mut e = engine(false, true);
    let mut early = final_draft(JINX);
    early.mine[0].locked = false;
    let site = |q: &Query| matches!(q, Query::SiteBuild { .. });
    let asked = |effects: Vec<Effect>| -> Vec<Query> {
        effects
            .into_iter()
            .filter_map(|e| match e {
                Effect::Fetch(q) if site(&q) => Some(q),
                _ => None,
            })
            .collect()
    };
    assert!(asked(e.on_draft(Some(early), at(0))).is_empty());
    let queries = asked(e.on_draft(Some(final_draft(JINX)), at(1)));
    assert_eq!(queries.len(), 2);
    let Query::SiteBuild { wanted, .. } = &queries[0] else {
        unreachable!()
    };
    assert_eq!(
        (
            wanted.key.as_str(),
            wanted.champion_id,
            wanted.patch.as_str()
        ),
        ("jinx", JINX, "16.24")
    );
    serve_items(&mut e);
    let query = Query::Build {
        champion: "Jinx".into(),
        position: "adc".into(),
    };
    e.on_data(
        query,
        Data::Pages(vec![build(8008, [4, 21], 40_000)]),
        false,
        at(2),
    );
    let page = SitePage {
        trees: [8000, 8300],
        // Sorted, as the site lists them.
        runes: vec![8009, 8017, 8021, 8313, 8321, 9103],
        shards: [5005, 5008, 5011],
        spells: [4, 21],
        games: 97_000,
        wins: 49_000,
    };
    let data = SiteBuild {
        page: Some(page),
        core: vec![6672, 3006, 3085],
        lists: vec![],
    };
    e.on_data(queries[0].clone(), Data::Site(data), false, at(3));
    let shown: Vec<_> = e
        .view()
        .runes
        .unwrap()
        .candidates
        .into_iter()
        .map(|c| (c.keystone.id, c.label))
        .collect();
    assert_eq!(
        shown,
        [
            (8008, "Most played overall".to_owned()),
            (8021, "Recommended by U.GG".to_owned()),
        ]
    );
}

fn asked_runes(effects: &[Effect]) -> Option<RuneRequest> {
    effects.iter().find_map(|e| match e {
        Effect::AskRunes { request, .. } => Some(request.clone()),
        _ => None,
    })
}

#[test]
fn claude_gets_the_candidates_with_their_numbers_and_nothing_else() {
    let (_, effects) = with_items(true);
    let runes = asked_runes(&effects).unwrap();
    let keystones: Vec<u32> = runes.pages.iter().map(|p| p.page.primary[0]).collect();
    assert_eq!(keystones, [8008, 8021, 8010]);
    assert!(runes
        .context
        .contains("Page 3, Wins this matchup most: 60% won, 400 games against Draven"));
    assert!(runes.context.contains("Leona"), "the enemy team is named");

    let build = effects
        .iter()
        .find_map(|e| match e {
            Effect::AskBuild { request, .. } => Some(request.clone()),
            _ => None,
        })
        .unwrap();
    assert!(build.context.contains("First item against Draven"));
    assert!(build.context.contains("3085 Runaan's Hurricane"));
    assert!(build.context.contains("56% won, 1,000 games"));
}

#[test]
fn claude_is_not_asked_where_there_is_nothing_to_choose() {
    let mut e = engine(true, false);
    let mut effects = e.on_draft(Some(final_draft(JINX)), at(0));
    let mut asked = false;
    while let Some(effect) = effects.pop() {
        let query = match effect {
            Effect::Fetch(query) => query,
            other => {
                asked |= matches!(other, Effect::AskRunes { .. });
                continue;
            }
        };
        let data = match query {
            Query::Build { .. } => Data::Pages(vec![build(8008, [4, 21], 40_000)]),
            _ => Data::Missing("not found".into()),
        };
        effects.extend(e.on_data(query, data, false, at(0)));
    }
    assert!(!asked, "one page with one pair of spells");
    e.tick(at(1));
    assert!(e.view().runes.unwrap().frozen, "and nothing is waited for");
}

/// Everything answered but the named sites, which come back with what else was asked.
fn without_sites(e: &mut Engine, held_back: &[&str]) -> (Vec<Query>, Vec<Effect>) {
    let mut effects = e.on_draft(Some(final_draft(JINX)), at(0));
    let (mut late, mut rest) = (Vec::new(), Vec::new());
    while let Some(effect) = effects.pop() {
        match effect {
            Effect::Fetch(Query::SiteBuild {
                site,
                champion,
                wanted,
            }) => {
                let q = Query::SiteBuild {
                    site: site.clone(),
                    champion,
                    wanted,
                };
                if held_back.contains(&site.as_str()) {
                    late.push(q);
                } else {
                    effects.extend(e.on_data(q, Data::Missing("refused".into()), false, at(0)));
                }
            }
            Effect::Fetch(q) => effects.extend(serve_matchup(e, vec![Effect::Fetch(q)])),
            other => rest.push(other),
        }
    }
    (late, rest)
}

#[test]
fn claude_waits_for_a_site_that_has_a_rune_page() {
    let mut e = engine(true, false);
    let (late, before) = without_sites(&mut e, &["U.GG"]);
    assert!(asked_runes(&before).is_none());
    let mut after = Vec::new();
    for q in late {
        after.extend(e.on_data(q, Data::Missing("refused".into()), false, at(1)));
    }
    assert!(asked_runes(&after).is_some());
}

#[test]
fn a_site_without_rune_pages_does_not_hold_up_the_runes() {
    let (_, effects) = without_sites(&mut engine(true, false), &["Skill Capped"]);
    assert!(asked_runes(&effects).is_some());
}

#[test]
fn a_slow_site_leaves_claude_time_to_answer() {
    let mut e = engine(true, false);
    let (_, before) = without_sites(&mut e, &["U.GG"]);
    assert!(asked_runes(&before).is_none());
    assert!(asked_runes(&e.tick(at(1))).is_none());
    assert!(asked_runes(&e.tick(at(2))).is_some());
}

#[test]
fn a_rune_page_the_player_picks_is_shown_and_applied_and_can_be_undone() {
    let (mut e, _) = with_items(false);
    let shown = |e: &Engine| e.view().runes.unwrap().primary[0].id;
    let before = shown(&e);

    e.choose_runes("Wins this matchup most", at(100));
    assert_eq!(shown(&e), 8010);
    assert_eq!(e.view().runes.unwrap().source, "chosen");
    let applied = e.apply_now();
    assert!(matches!(&applied[..], [Effect::Apply { page, .. }] if page.primary[0] == 8010));

    // Picking it again goes back to the page Peel would have shown.
    e.choose_runes("Wins this matchup most", at(101));
    assert_eq!(shown(&e), before);
}

// A champion who can be built as magic damage: Claude is offered both, and chooses.

const AP_CORE: [u32; 3] = [6655, 3107, 2065];

/// Jinx stands in for a champion dealing both kinds of damage, with an AP build in mid.
fn flex(has_ai: bool, own_damage: &str) -> (Engine, Vec<Effect>, Vec<Query>) {
    fn serve(
        e: &mut Engine,
        effects: Vec<Effect>,
        own: &str,
        asked: &mut Vec<Query>,
    ) -> Vec<Effect> {
        let mut rest = Vec::new();
        for effect in effects {
            let Effect::Fetch(query) = effect else {
                rest.push(effect);
                continue;
            };
            asked.push(query.clone());
            let data = match &query {
                Query::Damage { champion } if champion == "Jinx" => Data::Damage(own.into()),
                Query::Damage { .. } => Data::Damage("AD".into()),
                Query::Build { position, .. } if position == "mid" => {
                    Data::Pages(vec![build(8005, [4, 14], 9_000)])
                }
                // As on OP.GG, the lane's list has the ability power runes further down.
                Query::Build { .. } => Data::Pages(vec![
                    build(8008, [4, 21], 40_000),
                    build(8005, [4, 21], 600),
                ]),
                Query::Items { position, .. } => {
                    let core = if position == "mid" {
                        AP_CORE.to_vec()
                    } else {
                        vec![6672, 3085, 3031]
                    };
                    Data::Items(ItemBuild {
                        core,
                        boots: vec![3006],
                        games: 900,
                        ..ItemBuild::default()
                    })
                }
                Query::Skills { position, .. } => {
                    let first = if position == "mid" { "E" } else { "Q" };
                    Data::Skills(vec![first.into()])
                }
                Query::Matchups { .. } => Data::Rows(vec![row("Draven", 5000, 50.0)]),
                // What the lane's best players hold.
                Query::TopBuilds { .. } => Data::Top(TopBuilds {
                    games: 40,
                    wins: 22,
                    items: vec![(6672, 30)],
                    keystones: vec![],
                }),
                _ => Data::Missing("not found".into()),
            };
            let more = e.on_data(query, data, false, at(0));
            rest.extend(serve(e, more, own, asked));
        }
        rest
    }
    let mut e = engine(has_ai, false);
    let book = ItemBook::parse(include_str!("fixtures/item.json")).unwrap();
    e.set_items(Arc::new(book));
    let mut asked = Vec::new();
    let effects = e.on_draft(Some(final_draft(JINX)), at(0));
    let rest = serve(&mut e, effects, own_damage, &mut asked);
    (e, rest, asked)
}

fn rune_ask(effects: &[Effect]) -> (u64, RuneRequest) {
    effects
        .iter()
        .find_map(|e| match e {
            Effect::AskRunes { version, request } => Some((*version, request.clone())),
            _ => None,
        })
        .expect("asked for runes")
}

fn choose(e: &mut Engine, request: &RuneRequest, version: u64, keystone: u32) -> Vec<Effect> {
    let chosen = request.pages.iter().find(|p| p.page.primary[0] == keystone);
    let chosen = chosen.expect("a page with that keystone");
    e.on_rune_advice(
        version,
        Ok(RuneAdvice {
            page: chosen.page,
            spells: chosen.spells,
            reason: "Your team has no magic damage.".into(),
        }),
        at(2),
    )
}

#[test]
fn claude_choosing_the_ap_page_brings_the_ap_items_and_skills() {
    let (mut e, effects, _) = flex(true, "BOTH");
    let (version, request) = rune_ask(&effects);
    assert!(request.context.contains("ability power"));
    assert!(request.context.contains("Lulu deals physical"));
    // The items are not asked for until it is known which build they are for.
    assert!(build_ask(&effects).is_none());
    assert_eq!(e.alt_build(), Some((JINX, false)));

    let effects = choose(&mut e, &request, version, 8005);
    let (_, allowed) = build_ask(&effects).expect("asked for the AP items");
    assert!(allowed.contains(&6655) && !allowed.contains(&6672));
    assert_eq!(e.alt_build(), Some((JINX, true)));
    let view = e.view().build.unwrap();
    assert_eq!(view.order[0].id, 6655);
    assert_eq!(view.max_order[0].key, "E");
    assert!(view.notes.iter().any(|n| n.contains("mid lane")));
    assert!(view.top.is_none());
    assert_eq!(e.view().runes.unwrap().games, 9_000);
}

#[test]
fn claude_keeping_the_usual_page_keeps_the_usual_items() {
    let (mut e, effects, _) = flex(true, "BOTH");
    let (version, request) = rune_ask(&effects);
    let effects = choose(&mut e, &request, version, 8008);
    let (_, allowed) = build_ask(&effects).expect("asked for items");
    assert!(allowed.contains(&6672) && !allowed.contains(&6655));
    assert_eq!(e.alt_build(), Some((JINX, false)));
    assert_eq!(e.view().build.unwrap().order[0].id, 6672);
}

#[test]
fn the_ap_build_is_only_looked_up_for_claude_and_a_champion_who_can_use_it() {
    let mid = |asked: &[Query]| {
        asked
            .iter()
            .any(|q| matches!(q, Query::Items { position, .. } if position == "mid"))
    };
    let (_, _, asked) = flex(false, "BOTH");
    assert!(!mid(&asked));
    let (e, _, asked) = flex(true, "AD");
    assert!(!mid(&asked));
    assert_eq!(e.alt_build(), Some((JINX, false)));
}

#[test]
fn the_ap_page_keeps_the_lanes_summoner_spells() {
    let (_, effects, _) = flex(true, "BOTH");
    let (_, request) = rune_ask(&effects);
    let ap = request.pages.iter().find(|p| p.page.primary[0] == 8005);
    assert_eq!(ap.expect("the AP page").spells, [4, 21]);
}

#[test]
fn a_hovered_champion_is_looked_up_but_not_taken_as_the_pick() {
    let mut e = engine(false, false);
    let mut hovering = draft(0, THRESH, &[DRAVEN]);
    hovering.mine[0].hover = Some(ASHE);
    let effects = e.on_draft(Some(hovering), at(0));
    let asked: Vec<_> = effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Fetch(query) => Some(format!("{query:?}")),
            _ => None,
        })
        .filter(|q| q.contains("Ashe"))
        .collect();
    assert_eq!(
        asked.len(),
        2,
        "its two numbers and nothing else: {asked:?}"
    );
}
