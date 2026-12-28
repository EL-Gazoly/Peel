//! The review after a game: the result, what was followed, one thing to improve.
#[path = "common/live.rs"]
mod live;
#[path = "common/server.rs"]
mod server;

use live::*;
use peel_core::review::{Book, Followed, Review, KEPT};
use serde_json::{json, Value};
use server::temp_dir;

const NOTHING: Followed = Followed {
    pick: None,
    runes: None,
    items: None,
};

fn played(seconds: f64, kills: u32, deaths: u32, assists: u32, creeps: u32) -> Value {
    let mut g = game(seconds);
    score(&mut g, ME, kills, deaths, assists);
    g["allPlayers"][ME]["scores"]["creepScore"] = json!(creeps);
    g
}

fn of(g: &Value, followed: Followed) -> Option<Review> {
    Review::of(&parsed(g), "adc", 222, followed, 100_000)
}

fn ended(g: &mut Value, result: &str) {
    g["events"]["Events"]
        .as_array_mut()
        .unwrap()
        .push(json!({"EventName": "GameEnd", "EventTime": 1500.0, "Result": result}));
}

#[test]
fn takes_the_result_from_the_end_of_the_game() {
    let mut g = played(1500.0, 5, 2, 7, 200);
    assert_eq!(of(&g, NOTHING).unwrap().won, None);
    ended(&mut g, "Win");
    let review = of(&g, NOTHING).unwrap();
    assert_eq!(review.won, Some(true));
    assert_eq!(
        (review.champion.as_str(), review.role.as_str()),
        ("Jinx", "adc")
    );
    assert_eq!(
        (review.minutes, review.kills, review.deaths, review.assists),
        (25, 5, 2, 7)
    );
    assert_eq!(review.started, 100_000 - 1500);
    let mut g = played(1500.0, 0, 0, 0, 200);
    ended(&mut g, "Lose");
    assert_eq!(of(&g, NOTHING).unwrap().won, Some(false));
}

#[test]
fn a_very_short_game_is_not_reviewed() {
    assert!(of(&played(299.0, 0, 0, 0, 30), NOTHING).is_none());
    assert!(of(&played(300.0, 0, 0, 0, 30), NOTHING).is_some());
}

#[test]
fn says_what_was_followed_and_only_what_is_known() {
    let followed = Followed {
        pick: Some(true),
        runes: Some(false),
        items: Some((3, 4)),
    };
    let review = of(&played(1500.0, 5, 2, 7, 200), followed).unwrap();
    let text = review.followed.join(" ");
    assert!(text.contains("Peel's suggestion"), "{text}");
    assert!(text.contains("did not apply"), "{text}");
    assert!(text.contains("3 of the first 4"), "{text}");
    assert!(of(&played(1500.0, 5, 2, 7, 200), NOTHING)
        .unwrap()
        .followed
        .is_empty());
}

#[test]
fn one_thing_to_improve_in_order_of_importance() {
    let improve = |g: &Value, followed| of(g, followed).unwrap().improve;
    // 7 deaths in 25 minutes, and poor farm too: deaths come first.
    assert!(improve(&played(1500.0, 1, 7, 1, 60), NOTHING).starts_with("Die less"));
    // 100 minions in 25 minutes is 4 a minute.
    assert!(improve(&played(1500.0, 1, 2, 1, 100), NOTHING).starts_with("Farm more"));
    let mut g = played(1500.0, 1, 2, 2, 190);
    score(&mut g, 0, 12, 0, 0);
    assert!(improve(&g, NOTHING).starts_with("Join more fights"));
    let few = Followed {
        items: Some((1, 4)),
        ..NOTHING
    };
    assert!(improve(&played(1500.0, 5, 2, 7, 190), few).contains("core items"));
    assert!(improve(&played(1500.0, 5, 2, 7, 190), NOTHING).starts_with("Nothing stands out"));
}

#[test]
fn the_same_game_seen_twice_is_saved_once() {
    let mut book = Book::default();
    book.add(of(&played(900.0, 1, 1, 1, 100), NOTHING).unwrap());
    // Seen again later, at a later clock and a later wall time.
    let later = Review::of(
        &parsed(&played(1500.0, 5, 2, 7, 200)),
        "adc",
        222,
        NOTHING,
        100_605,
    );
    book.add(later.unwrap());
    assert_eq!(book.reviews.len(), 1);
    assert_eq!(book.reviews[0].kills, 5);
    let next = Review::of(
        &parsed(&played(900.0, 0, 0, 0, 90)),
        "adc",
        222,
        NOTHING,
        104_000,
    );
    book.add(next.unwrap());
    assert_eq!(book.reviews.len(), 2);
    assert_eq!(book.reviews[0].kills, 0, "newest first");
}

#[test]
fn keeps_a_limited_number_on_disk_and_sets_a_damaged_file_aside() {
    let path = temp_dir("reviews").join("reviews.json");
    let (mut book, notice) = Book::load(&path);
    assert!(book.reviews.is_empty() && notice.is_none());
    for i in 0..KEPT as u64 + 5 {
        let review = Review::of(
            &parsed(&played(900.0, 1, 1, 1, 100)),
            "adc",
            222,
            NOTHING,
            10_000 * (i + 1),
        );
        book.add(review.unwrap());
    }
    book.save(&path).unwrap();
    assert_eq!(Book::load(&path).0.reviews.len(), KEPT);
    // No player names are kept.
    assert!(!std::fs::read_to_string(&path).unwrap().contains("Ally"));
    std::fs::write(&path, "{ not json").unwrap();
    let (book, notice) = Book::load(&path);
    assert!(book.reviews.is_empty() && notice.is_some());
    assert!(path.with_extension("json.broken").exists());
}
