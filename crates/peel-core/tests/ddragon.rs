#[path = "common/server.rs"]
mod server;

use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

use peel_core::ddragon::{load, picture, sync};
use server::{temp_dir, Server};

fn png() -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(120, 120, image::Rgba([10, 20, 30, 255]))
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

/// `version` picks the patch; `broken` is a path part that answers 500.
async fn fake(version: Arc<AtomicUsize>, broken: &'static str) -> Server {
    Server::start(move |r| {
        let patch = format!("16.{}.1", version.load(Ordering::SeqCst));
        if !broken.is_empty() && r.path.contains(broken) {
            return (500, vec![]);
        }
        let body = if r.path == "/api/versions.json" {
            format!("[\"{patch}\",\"1.0.0\"]").into_bytes()
        } else if r.path.ends_with("champion.json") {
            include_bytes!("fixtures/champion.json").to_vec()
        } else if r.path.ends_with("runesReforged.json") {
            include_bytes!("fixtures/runes.json").to_vec()
        } else if r.path.ends_with("summoner.json") {
            include_bytes!("fixtures/summoner.json").to_vec()
        } else if r.path.ends_with("item.json") {
            br#"{"data":{"1001":{"maps":{"11":true},"image":{"full":"1001.png"}},"3000":{"maps":{"11":false,"12":true},"image":{"full":"3000.png"}},"2000":{"maps":{"11":false},"image":{"full":"2000.png"}}}}"#.to_vec()
        } else if r.path.contains("Newcomer") {
            return (404, vec![]);
        } else {
            png()
        };
        (200, body)
    })
    .await
}

#[tokio::test]
async fn first_run_downloads_webp_and_the_same_patch_downloads_nothing() {
    let server = fake(Arc::new(AtomicUsize::new(24)), "").await;
    let dir = temp_dir("dd-first");
    let cache = sync(&server.url, &dir).await.unwrap();
    assert_eq!(cache.patch, "16.24.1");
    let image = std::fs::read(cache.image("champion", "Jinx").unwrap()).unwrap();
    assert_eq!(&image[8..12], b"WEBP");
    for (kind, name) in [
        ("spell", "4"),
        ("rune", "8008"),
        ("rune", "8000"),
        ("shard", "5008"),
        ("item", "1001"),
        ("item", "3000"),
    ] {
        assert!(cache.image(kind, name).is_some(), "{kind}/{name}");
    }
    assert!(
        cache.image("item", "2000").is_none(),
        "not on Summoner's Rift"
    );
    assert!(
        cache.image("champion", "Newcomer").is_none(),
        "a missing image is not fatal"
    );
    assert_eq!(cache.catalog().unwrap().champion(222).unwrap().name, "Jinx");

    let before = server.seen().len();
    sync(&server.url, &dir).await.unwrap();
    assert_eq!(server.seen().len(), before + 1, "only the version check");
}

#[tokio::test]
async fn a_new_patch_replaces_the_old_cache() {
    let version = Arc::new(AtomicUsize::new(23));
    let server = fake(version.clone(), "").await;
    let dir = temp_dir("dd-patch");
    sync(&server.url, &dir).await.unwrap();
    version.store(24, Ordering::SeqCst);
    assert_eq!(sync(&server.url, &dir).await.unwrap().patch, "16.24.1");
    assert!(!dir.join("16.23.1").exists());
}

#[tokio::test]
async fn a_failed_download_keeps_the_old_cache() {
    let version = Arc::new(AtomicUsize::new(23));
    let dir = temp_dir("dd-fail");
    let good = fake(version.clone(), "").await;
    sync(&good.url, &dir).await.unwrap();
    version.store(24, Ordering::SeqCst);
    let bad = fake(version, "Caitlyn").await;
    assert_eq!(sync(&bad.url, &dir).await.unwrap().patch, "16.23.1");
    assert!(!dir.join("16.24.1").exists() && !dir.join("16.24.1.tmp").exists());
}

#[tokio::test]
async fn offline_uses_the_cache_and_without_one_is_an_error() {
    let server = fake(Arc::new(AtomicUsize::new(24)), "").await;
    let dir = temp_dir("dd-offline");
    assert!(load(&dir).is_none());
    assert!(sync("http://127.0.0.1:1", &dir).await.is_err());
    sync(&server.url, &dir).await.unwrap();
    assert_eq!(
        sync("http://127.0.0.1:1", &dir).await.unwrap().patch,
        "16.24.1"
    );
}

fn jpeg() -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(1215, 717, image::Rgb([10, 20, 30]))
        .write_to(&mut bytes, image::ImageFormat::Jpeg)
        .unwrap();
    bytes.into_inner()
}

#[tokio::test]
async fn splash_art_and_ability_icons_are_fetched_once_when_asked_for() {
    let server = Server::start(|r| match r.path.as_str() {
        "/cdn/img/champion/splash/Kaisa_0.jpg" => (200, jpeg()),
        "/cdn/16.24.1/img/spell/KaisaQ.png" => (200, png()),
        _ => (404, vec![]),
    })
    .await;
    let cache = peel_core::ddragon::Cache {
        patch: "16.24.1".into(),
        dir: temp_dir("dd-splash"),
    };
    for (kind, name) in [("splash", "Kaisa"), ("ability", "KaisaQ")] {
        let path = picture(&server.url, &cache, kind, name).await.unwrap();
        assert_eq!(&std::fs::read(&path).unwrap()[8..12], b"WEBP");
    }
    let before = server.seen().len();
    assert!(picture(&server.url, &cache, "splash", "Kaisa")
        .await
        .is_some());
    assert_eq!(server.seen().len(), before, "kept on disk");
    assert!(picture(&server.url, &cache, "splash", "Nobody")
        .await
        .is_none());
    for (kind, name) in [("splash", "../x"), ("champion", "Kaisa"), ("other", "a")] {
        assert!(
            picture(&server.url, &cache, kind, name).await.is_none(),
            "{kind}/{name}"
        );
    }
}

#[tokio::test]
async fn a_skin_has_its_own_splash_art() {
    let server = Server::start(|r| match r.path.as_str() {
        "/cdn/img/champion/splash/Kaisa_14.jpg" => (200, jpeg()),
        _ => (404, vec![]),
    })
    .await;
    let cache = peel_core::ddragon::Cache {
        patch: "16.24.1".into(),
        dir: temp_dir("dd-skin"),
    };
    assert!(picture(&server.url, &cache, "splash", "Kaisa_14")
        .await
        .is_some());
}

#[tokio::test]
async fn a_chroma_shows_the_art_of_the_skin_it_colours() {
    let server = Server::start(|r| match r.path.as_str() {
        "/cdn/16.24.1/data/en_US/champion/Kaisa.json" => (
            200,
            br#"{"data":{"Kaisa":{"skins":[{"num":40},{"num":45,"parentSkin":40}]}}}"#.to_vec(),
        ),
        "/cdn/img/champion/splash/Kaisa_40.jpg" => (200, jpeg()),
        _ => (403, vec![]),
    })
    .await;
    let cache = peel_core::ddragon::Cache {
        patch: "16.24.1".into(),
        dir: temp_dir("dd-chroma"),
    };
    assert!(picture(&server.url, &cache, "splash", "Kaisa_45")
        .await
        .is_some());
}

#[tokio::test]
async fn a_cache_from_before_the_abyss_items_is_fetched_again() {
    let server = fake(Arc::new(AtomicUsize::new(24)), "").await;
    let dir = temp_dir("dd-old");
    let cache = sync(&server.url, &dir).await.unwrap();
    std::fs::remove_file(cache.dir.join("abyss")).unwrap();
    std::fs::remove_file(cache.image("item", "3000").unwrap()).unwrap();
    let cache = sync(&server.url, &dir).await.unwrap();
    assert!(cache.image("item", "3000").is_some());
}

/// The backdrop, the window's colours and the strip's all ask at the same moment.
#[tokio::test]
async fn splash_art_asked_for_at_once_is_fetched_once() {
    let server = Server::start(|_| (200, png())).await;
    let cache = peel_core::ddragon::Cache {
        patch: "16.24.1".into(),
        dir: temp_dir("dd-at-once"),
    };
    let ask = || picture(&server.url, &cache, "splash", "Jinx");
    let (a, b, c) = tokio::join!(ask(), ask(), ask());
    assert!(a.is_some() && b.is_some() && c.is_some());
    assert_eq!(server.seen().len(), 1);
}
