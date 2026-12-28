//! Checks the live features against today's real Data Dragon and OP.GG (both
//! free): builds for several ADCs and watch-out abilities for bot lane threats.
//! `cargo run -p peel-core --example probe_live`. It never calls Claude or League.

use peel_core::{
    ddragon,
    live::{abilities, order},
    opgg::{self, Opgg},
    stats::{Data, Query},
};

#[tokio::main]
async fn main() {
    let dir = std::env::temp_dir().join("peel-probe");
    let cache = ddragon::sync(ddragon::URL, &dir.join("assets"))
        .await
        .expect("Data Dragon");
    let catalog = cache.catalog().expect("catalog");
    let book = cache.items().expect("items");
    let stats = Opgg::new(opgg::URL, None);
    let name = |id: u32| book.get(id).map_or(format!("?{id}"), |i| i.name.clone());

    for champion in [
        "Jinx",
        "Kai'Sa",
        "Miss Fortune",
        "Ezreal",
        "Ashe",
        "Caitlyn",
    ] {
        let query = Query::Items {
            champion: champion.into(),
            position: "adc".into(),
        };
        match stats.fetch(&query).await.data {
            Data::Items(build) => {
                let plan = order::plan(
                    &book,
                    &build,
                    &[],
                    0.0,
                    &order::Threats::default(),
                    false,
                    &[],
                );
                let steps: Vec<String> = plan.steps.iter().map(|s| name(s.id)).collect();
                println!("{champion}: {}", steps.join(" > "));
            }
            other => println!("{champion}: {other:?}"),
        }
    }

    for champion in [
        "Leona", "Lux", "Nautilus", "Thresh", "Caitlyn", "Draven", "Amumu", "Zed",
    ] {
        let key = &catalog.by_name(champion).expect(champion).key;
        let found = match ddragon::champion_json(ddragon::URL, &cache, key).await {
            Some(json) => abilities::parse(&json),
            None => Vec::new(),
        };
        for w in abilities::watch_out(&[(champion, &found)]) {
            println!("watch {champion} {}: {} - {}", w.key, w.ability, w.text);
        }
    }
}
