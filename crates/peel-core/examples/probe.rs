//! Runs the real data layer (Data Dragon and OP.GG, both free) through one made-up
//! champion select, to check that today's replies still parse.
//! `cargo run -p peel-core --example probe`. It never calls Claude or League.

use std::{sync::Arc, time::Duration};

use peel_core::{
    ddragon,
    draft::{Draft, Player},
    engine::{Effect, Engine},
    opgg::{self, Opgg},
    settings::Settings,
    stats::{Data, Query},
    traits::Traits,
};

#[tokio::main]
async fn main() {
    let dir = std::env::temp_dir().join("peel-probe");
    let cache = ddragon::sync(ddragon::URL, &dir.join("assets"))
        .await
        .expect("Data Dragon");
    let catalog = Arc::new(cache.catalog().expect("catalog"));
    let size = |p: &std::path::Path| -> u64 {
        std::fs::read_dir(p)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.metadata().map_or(0, |m| m.len()))
            .sum()
    };
    let images: u64 = ["champion", "spell", "item", "rune", "shard"]
        .iter()
        .map(|k| size(&cache.dir.join("img").join(k)))
        .sum();
    println!("patch {}, images {} KB", cache.patch, images / 1024);

    // Names that are spelled differently by the two sources are the likely failures.
    let stats = Opgg::new(opgg::URL, None);
    let mut failures = 0;
    for name in [
        "Wukong",
        "Nunu & Willump",
        "Dr. Mundo",
        "K'Sante",
        "Renata Glasc",
        "Kai'Sa",
        "Bel'Veth",
    ] {
        let query = Query::Build {
            champion: name.into(),
            position: "adc".into(),
        };
        if let Data::Missing(why) = stats.fetch(&query).await.data {
            println!("build for {name}: {why}");
            failures += 1;
        }
    }

    let id = |name: &str| catalog.by_name(name).expect(name).id;
    let player = |cell: i64, name: &str, position: &str, locked: bool| Player {
        cell_id: cell,
        champion_id: Some(id(name)),
        position: Some(position.to_owned()).filter(|p| !p.is_empty()),
        locked,
        hover: None,
        puuid: None,
    };
    let mut settings = Settings {
        support_pool: vec![id("Lulu"), id("Nautilus"), id("Thresh")],
        ..Settings::default()
    };
    settings.set_groups([
        vec![id("Jinx"), id("Kai'Sa")],
        vec![id("Ashe"), id("Miss Fortune")],
        vec![id("Ezreal")],
    ]);
    let draft = Draft {
        skin: 0,
        bench: vec![],
        my_cell: 0,
        mine: vec![player(0, "Jinx", "bottom", true)],
        theirs: vec![player(5, "Caitlyn", "", true), player(6, "Lux", "", true)],
        banned: vec![],
        phase: "BAN_PICK".into(),
    };
    let mut engine = Engine::new(
        settings,
        catalog.clone(),
        Traits::builtin(),
        false,
        "EUW".into(),
    );
    let now = Duration::ZERO;
    let mut pending = engine.on_draft(Some(draft), now);
    while let Some(effect) = pending.pop() {
        if let Effect::Fetch(query) = effect {
            let fetched = stats.fetch(&query).await;
            if let Data::Missing(why) = &fetched.data {
                println!("{query:?}: {why}");
                failures += 1;
            }
            pending.extend(engine.on_data(query, fetched.data, fetched.stale, now));
        }
    }
    let view = engine.view();
    println!("{}", serde_json::to_string_pretty(&view).expect("view"));
    println!("lookups that failed: {failures}");
}
