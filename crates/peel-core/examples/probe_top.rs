//! Asks OP.GG (free) what the best players of a few champions build, in every position.
//! `cargo run -p peel-core --example probe_top`. Prints counts only: Peel keeps no names.

use peel_core::{
    opgg::{self, Opgg},
    stats::{Data, Query},
};

#[tokio::main]
async fn main() {
    let opgg = Opgg::new(opgg::URL, None);
    for (champion, position) in [("Jinx", "adc"), ("Leona", "support"), ("Lee Sin", "jungle")] {
        let query = Query::TopBuilds {
            champion: champion.into(),
            position: position.into(),
        };
        let started = std::time::Instant::now();
        match opgg.fetch(&query).await.data {
            Data::Top(t) => println!(
                "{champion}: {} games, {} won, items {:?}, keystones {:?}",
                t.games,
                t.wins,
                &t.items[..t.items.len().min(6)],
                t.keystones
            ),
            other => println!("{champion}: {other:?}"),
        }
        println!("{:.1} s", started.elapsed().as_secs_f32());
    }
}
