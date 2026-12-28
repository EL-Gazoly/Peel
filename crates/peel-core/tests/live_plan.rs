use peel_core::{
    live::{
        abilities::{parse, watch_out, Ability},
        plan::{lines, Lane},
    },
    traits::Traits,
};

fn ability(key: &str, name: &str, text: &str) -> serde_json::Value {
    serde_json::json!({"name": name, "description": text, "id": key})
}

fn champion(spells: [&str; 4]) -> Vec<Ability> {
    let spells: Vec<_> = spells
        .iter()
        .enumerate()
        .map(|(i, t)| ability("x", &format!("Spell {i}"), t))
        .collect();
    let json = serde_json::json!({"data": {"X": {"spells": spells}}});
    parse(&json.to_string())
}

#[test]
fn abilities_are_read_without_markup() {
    let a = champion([
        "Hits <b>hard</b>. Then more.",
        "Dashes.",
        "Slows.",
        "Stuns.",
    ]);
    assert_eq!(a.len(), 4);
    assert_eq!((a[0].key, a[0].text.as_str()), ('Q', "Hits hard."));
    assert_eq!(a[3].key, 'R');
    assert!(parse("not json").is_empty());
}

#[test]
fn at_most_three_abilities_and_crowd_control_first() {
    let lux = champion([
        "Roots two enemies.",
        "Shields allies.",
        "Slows an area.",
        "Fires a beam.",
    ]);
    let cait = champion([
        "Shoots a bolt.",
        "Sets a trap that roots.",
        "Dashes back and slows.",
        "Snipes.",
    ]);
    let zed = champion([
        "Throws blades.",
        "Dashes to a shadow.",
        "Slows nearby.",
        "Dashes to mark a target.",
    ]);
    let shown = watch_out(&[("Lux", &lux), ("Caitlyn", &cait), ("Zed", &zed)]);
    let names: Vec<(&str, char)> = shown.iter().map(|w| (w.champion.as_str(), w.key)).collect();
    assert_eq!(names, [("Lux", 'Q'), ("Caitlyn", 'W'), ("Zed", 'R')]);
}

#[test]
fn harmless_abilities_are_not_listed() {
    let soft = champion(["Heals.", "Shields.", "Speeds up.", "Farms."]);
    assert!(watch_out(&[("Soraka", &soft)]).is_empty());
}

#[test]
fn the_plan_names_posture_trades_wave_spikes_and_jungler() {
    let traits = Traits::builtin();
    let lane = Lane {
        adc: "Caitlyn",
        support: Some("Thresh"),
        enemy_adc: Some("Draven"),
        enemy_support: Some("Leona"),
        enemy_jungler: Some("Amumu"),
        win_rate: Some(46.5),
    };
    let text = lines(&lane, &traits).join("\n");
    assert!(text.contains("Play safe"), "{text}");
    assert!(text.contains("46%") || text.contains("47%"), "{text}");
    assert!(text.contains("wave"), "{text}");
    assert!(
        text.contains("Level 2") || text.contains("level 2"),
        "{text}"
    );
    assert!(text.contains("Amumu"), "{text}");
}

#[test]
fn unknown_champions_do_not_break_the_plan() {
    let lane = Lane {
        adc: "Brandnew",
        support: None,
        enemy_adc: Some("Newcomer"),
        enemy_support: None,
        enemy_jungler: None,
        win_rate: None,
    };
    let lines = lines(&lane, &Traits::builtin());
    assert!(lines.len() >= 3);
    assert!(lines.iter().any(|l| l.contains("jungler")));
}

#[test]
fn the_shown_sentence_is_the_one_that_takes_control_away() {
    // Real Data Dragon wording (16.24.1), shortened.
    let a = champion([
        "Fires a beam. Enemies in the center are stunned.",
        "Throws out a lantern that shields allies. Allies can click it to dash to Thresh.",
        "Fires a net to slow her target. The recoil knocks Caitlyn back.",
        "Releases a sphere of light that binds two enemy units.",
    ]);
    assert_eq!(a[0].text, "Enemies in the center are stunned.");
    let shown = watch_out(&[("X", &a)]);
    let keys: Vec<char> = shown.iter().map(|w| w.key).collect();
    assert_eq!(keys, ['R', 'Q']);
}

#[test]
fn two_of_one_champion_are_warned_about_once() {
    let lux = parse(
        r#"{"data":{"Lux":{"spells":[{"name":"Light Binding","description":"Roots an enemy."}]}}}"#,
    );
    let shown = watch_out(&[("Lux", &lux), ("Lux", &lux)]);
    assert_eq!(shown.len(), 1);
}
