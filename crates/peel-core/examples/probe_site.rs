//! Reads every site's build page for a few champions as Peel does, obeying `robots.txt`.
//! `cargo run -p peel-core --example probe_site`. Prints item ids and counts only.

use peel_core::{
    opgg::{self, Opgg},
    sites::{self, Wanted, READERS},
    stats::{Data, Query},
};

/// The patch to ask about; change it with the season.
const PATCH: &str = "16.24";

#[tokio::main]
async fn main() {
    let stats = Opgg::new(opgg::URL, None).reading(&sites::public());
    for (key, champion_id, position) in [
        ("jinx", 222, "adc"),
        ("leona", 89, "support"),
        ("monkeyking", 62, "top"),
        ("nunu", 20, "jungle"),
        ("renata", 888, "support"),
        ("darius", 122, "adc"),
    ] {
        for reader in &READERS {
            let query = Query::SiteBuild {
                site: reader.name.into(),
                champion: key.into(),
                wanted: Wanted {
                    key: key.into(),
                    champion_id,
                    position: position.into(),
                    patch: PATCH.into(),
                },
            };
            let started = std::time::Instant::now();
            match stats.fetch(&query).await.data {
                Data::Site(s) => println!(
                    "{key} {}: core {:?}, options {:?}, runes from {:?} games",
                    reader.name,
                    s.core,
                    s.lists
                        .iter()
                        .map(|l| l.iter().map(|c| (c.id, c.games)).collect::<Vec<_>>())
                        .collect::<Vec<_>>(),
                    s.page.map(|p| p.games)
                ),
                other => println!("{key} {}: {other:?}", reader.name),
            }
            println!("{:.1} s", started.elapsed().as_secs_f32());
        }
    }
}
