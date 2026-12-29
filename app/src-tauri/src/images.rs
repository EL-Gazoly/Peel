//! Serves cached pictures to the screens as `peelimg://localhost/champion%2FJinx`.

use std::sync::Mutex;

use peel_core::{
    ddragon::{self, Cache},
    palette,
};
use tauri::{
    http::{Response, StatusCode},
    State,
};

#[derive(Default)]
pub struct Images(pub Mutex<Option<Cache>>);

/// "champion%2FJinx" -> ("champion", "Jinx"). Anything else is refused.
pub fn parse(path: &str) -> Option<(String, String)> {
    let path = path
        .trim_start_matches('/')
        .replace("%2F", "/")
        .replace("%2f", "/");
    let (kind, name) = path.split_once('/')?;
    (ddragon::plain(kind) && ddragon::plain(name)).then(|| (kind.to_owned(), name.to_owned()))
}

/// The two hues of a splash art, such as "splash/Jinx_4", or nothing if it has no colour.
#[tauri::command]
pub async fn skin_hues(images: State<'_, Images>, picture: String) -> Result<Option<[u16; 2]>, ()> {
    let cache = images.0.lock().ok().and_then(|c| c.clone());
    let (Some(cache), Some((kind, name))) = (cache, parse(&picture)) else {
        return Ok(None);
    };
    if kind != "splash" {
        return Ok(None);
    }
    let Some(path) = ddragon::picture(ddragon::URL, &cache, &kind, &name).await else {
        return Ok(None);
    };
    let read = tauri::async_runtime::spawn_blocking(move || {
        std::fs::read(path).ok().and_then(|b| palette::of_webp(&b))
    });
    Ok(read.await.ok().flatten())
}

/// The picture, from the cache; splash art and ability icons are fetched first if need be.
pub async fn respond(cache: Option<Cache>, path: &str) -> Response<Vec<u8>> {
    let mut bytes = None;
    let mut large = false;
    if let (Some(cache), Some((kind, name))) = (cache, parse(path)) {
        large = kind == "splash";
        if let Some(found) = ddragon::picture(ddragon::URL, &cache, &kind, &name).await {
            bytes = std::fs::read(found).ok();
        }
    }
    let (status, body) = match bytes {
        Some(bytes) => (StatusCode::OK, bytes),
        None => (StatusCode::NOT_FOUND, Vec::new()),
    };
    let mut response = Response::builder()
        .status(status)
        .header("content-type", "image/webp");
    // Only the splash art on screen is worth its memory.
    if large {
        response = response.header("cache-control", "no-store");
    }
    response.body(body).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_names_are_served() {
        assert_eq!(
            parse("/champion%2FJinx"),
            Some(("champion".into(), "Jinx".into()))
        );
        assert_eq!(parse("/rune/8008"), Some(("rune".into(), "8008".into())));
        for bad in [
            "/..%2Fsecret",
            "/champion%2F..%2F..%2Fkey",
            "/champion%2FJinx.webp",
            "/champion",
            "/%2Fetc",
            "/splash%2F..",
        ] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }
}
