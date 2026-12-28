//! Serves cached pictures to the screens as `peelimg://localhost/champion%2FJinx`.

use std::sync::Mutex;

use peel_core::ddragon::Cache;
use tauri::http::{Response, StatusCode};

#[derive(Default)]
pub struct Images(pub Mutex<Option<Cache>>);

/// "champion%2FJinx" -> ("champion", "Jinx"). Anything else is refused.
pub fn parse(path: &str) -> Option<(String, String)> {
    let path = path
        .trim_start_matches('/')
        .replace("%2F", "/")
        .replace("%2f", "/");
    let (kind, name) = path.split_once('/')?;
    let plain = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric());
    (plain(kind) && plain(name)).then(|| (kind.to_owned(), name.to_owned()))
}

pub fn respond(images: &Images, path: &str) -> Response<Vec<u8>> {
    let bytes = parse(path).and_then(|(kind, name)| {
        let cache = images.0.lock().ok()?.clone()?;
        std::fs::read(cache.image(&kind, &name)?).ok()
    });
    let (status, body) = match bytes {
        Some(bytes) => (StatusCode::OK, bytes),
        None => (StatusCode::NOT_FOUND, Vec::new()),
    };
    Response::builder()
        .status(status)
        .header("content-type", "image/webp")
        .body(body)
        .unwrap_or_default()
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
        ] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }
}
