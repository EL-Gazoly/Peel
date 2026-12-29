//! Riot Data Dragon: downloaded once per patch, images stored as WebP.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use tokio::{sync::Semaphore, task::JoinSet};

use crate::{catalog::Catalog, runes::SHARDS, write_atomic};

pub const URL: &str = "https://ddragon.leagueoflegends.com";

const DATA: [&str; 4] = ["champion", "runesReforged", "summoner", "item"];

#[derive(Debug, Clone)]
pub struct Cache {
    pub patch: String,
    pub dir: PathBuf,
}

impl Cache {
    /// The cached picture, if there is one. Names are letters and digits only.
    pub fn image(&self, kind: &str, name: &str) -> Option<PathBuf> {
        if !plain(kind) || !plain(name) {
            return None;
        }
        let path = self.dir.join("img").join(kind).join(format!("{name}.webp"));
        path.is_file().then_some(path)
    }

    pub fn items(&self) -> Option<crate::live::items::ItemBook> {
        let json = std::fs::read_to_string(self.dir.join("item.json")).ok()?;
        crate::live::items::ItemBook::parse(&json).ok()
    }

    pub fn catalog(&self) -> Result<Catalog, String> {
        let read = |name: &str| {
            std::fs::read_to_string(self.dir.join(format!("{name}.json")))
                .map_err(|e| e.to_string())
        };
        Catalog::parse(
            &self.patch,
            &read("champion")?,
            &read("runesReforged")?,
            &read("summoner")?,
        )
        .map_err(|e| e.to_string())
    }
}

/// Letters, digits and underscores: nothing that could leave the folder.
pub fn plain(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// A picture not downloaded with the patch, fetched the first time it is shown:
/// a champion's splash art ("splash", Data Dragon's id) or an ability's icon
/// ("ability", the file's name). Anything already cached is served as it is.
pub async fn picture(base: &str, cache: &Cache, kind: &str, name: &str) -> Option<PathBuf> {
    if let Some(path) = cache.image(kind, name) {
        return Some(path);
    }
    if !plain(name) {
        return None;
    }
    // The backdrop and both windows' colours ask for new art at once: one of them fetches it.
    static FETCHING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _turn = match kind {
        "splash" => Some(FETCHING.lock().await),
        _ => None,
    };
    if let Some(path) = cache.image(kind, name) {
        return Some(path);
    }
    let (url, size) = match kind {
        // As large as Data Dragon has it: it fills the window.
        // "Jinx" is the default art, "Jinx_4" a skin's. No champion's id has an underscore.
        "splash" => {
            let art = match name.split_once('_') {
                Some((key, skin)) => format!("{key}_{}", painted(base, cache, key, skin).await),
                None => format!("{name}_0"),
            };
            (format!("{base}/cdn/img/champion/splash/{art}.jpg"), 1215)
        }
        "ability" => (
            format!("{base}/cdn/{}/img/spell/{name}.png", cache.patch),
            64,
        ),
        _ => return None,
    };
    let http = crate::https_client(Duration::from_secs(15));
    let bytes = get(&http, url).await.ok()??;
    let path = cache
        .dir
        .join("img")
        .join(kind)
        .join(format!("{name}.webp"));
    // The splash art fills the window, where compression shows.
    let quality = if kind == "splash" { 95.0 } else { 85.0 };
    // Converting a large picture is work for a thread of its own.
    let small = tokio::task::spawn_blocking(move || webp_of(&bytes, size, quality))
        .await
        .ok()?
        .ok()?;
    write_atomic(&path, &small).ok()?;
    Some(path)
}

/// The skin whose art stands for this one: a chroma has none of its own.
async fn painted(base: &str, cache: &Cache, key: &str, skin: &str) -> String {
    let parent = async {
        let json = champion_json(base, cache, key).await?;
        let data: serde_json::Value = serde_json::from_str(&json).ok()?;
        let skins = data["data"][key]["skins"].as_array()?;
        let number = skin.parse().ok();
        let found = skins.iter().find(|s| s["num"].as_u64() == number)?;
        Some(found["parentSkin"].as_u64()?.to_string())
    };
    parent.await.unwrap_or_else(|| skin.to_owned())
}

/// One champion's ability texts, fetched the first time they are needed.
/// `key` is Data Dragon's own id: letters and digits only.
pub async fn champion_json(base: &str, cache: &Cache, key: &str) -> Option<String> {
    if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    let path = cache.dir.join("champion").join(format!("{key}.json"));
    if let Ok(text) = std::fs::read_to_string(&path) {
        return Some(text);
    }
    let http = crate::https_client(Duration::from_secs(15));
    let url = format!("{base}/cdn/{}/data/en_US/champion/{key}.json", cache.patch);
    let bytes = get(&http, url).await.ok()??;
    let text = String::from_utf8(bytes).ok()?;
    let _ = write_atomic(&path, text.as_bytes());
    Some(text)
}

/// The cache already on disk.
pub fn load(dir: &Path) -> Option<Cache> {
    let patch = std::fs::read_to_string(dir.join("current")).ok()?;
    let patch = patch.trim().to_owned();
    let version_dir = dir.join(&patch);
    version_dir.is_dir().then_some(Cache {
        patch,
        dir: version_dir,
    })
}

/// Brings the cache up to the latest patch. Any failure keeps the previous one.
pub async fn sync(base: &str, dir: &Path) -> Result<Cache, String> {
    let existing = load(dir);
    match update(base, dir, existing.as_ref()).await {
        Ok(cache) => Ok(cache),
        Err(why) => existing.ok_or(why),
    }
}

async fn update(base: &str, dir: &Path, existing: Option<&Cache>) -> Result<Cache, String> {
    let http = crate::https_client(Duration::from_secs(30));
    let versions = get(&http, format!("{base}/api/versions.json"))
        .await?
        .ok_or("no version list")?;
    let versions: Vec<String> = serde_json::from_slice(&versions).map_err(|e| e.to_string())?;
    let patch = versions.first().ok_or("the version list is empty")?.clone();
    // The version becomes a folder name.
    if !patch.chars().all(|c| c.is_ascii_digit() || c == '.') || patch.starts_with('.') {
        return Err("unexpected version".into());
    }
    if let Some(cache) = existing.filter(|c| c.patch == patch && c.dir.join(ABYSS).exists()) {
        return Ok(cache.clone());
    }
    let staging = dir.join(format!("{patch}.tmp"));
    let target = dir.join(&patch);
    let _ = std::fs::remove_dir_all(&staging);
    let result = download(&http, base, &patch, &staging).await;
    if let Err(why) = result {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(why);
    }
    let _ = std::fs::remove_dir_all(&target);
    std::fs::rename(&staging, &target).map_err(|e| e.to_string())?;
    write_atomic(&dir.join("current"), patch.as_bytes()).map_err(|e| e.to_string())?;
    if let Some(old) = existing.filter(|c| c.patch != patch) {
        let _ = std::fs::remove_dir_all(&old.dir);
    }
    Ok(Cache { patch, dir: target })
}

/// `None` for a file that does not exist there.
async fn get(http: &reqwest::Client, url: String) -> Result<Option<Vec<u8>>, String> {
    let response = http.get(&url).send().await.map_err(|e| e.to_string())?;
    match response.status().as_u16() {
        200 => Ok(Some(
            response.bytes().await.map_err(|e| e.to_string())?.to_vec(),
        )),
        403 | 404 => Ok(None),
        status => Err(format!("{url} answered {status}")),
    }
}

/// Marks a cache that holds the Howling Abyss items; one without is fetched again.
const ABYSS: &str = "abyss";

/// An image to fetch: folder, name to save under, address and stored size.
type Picture = (&'static str, String, String, u32);

async fn download(
    http: &reqwest::Client,
    base: &str,
    patch: &str,
    staging: &Path,
) -> Result<(), String> {
    let mut files = Vec::new();
    for name in DATA {
        let bytes = get(http, format!("{base}/cdn/{patch}/data/en_US/{name}.json"))
            .await?
            .ok_or_else(|| format!("{name}.json is missing"))?;
        write_atomic(&staging.join(format!("{name}.json")), &bytes).map_err(|e| e.to_string())?;
        files.push(serde_json::from_slice::<serde_json::Value>(&bytes).map_err(|e| e.to_string())?);
    }
    let gate = Arc::new(Semaphore::new(8));
    let mut jobs = JoinSet::new();
    for (kind, name, url, size) in pictures(base, patch, &files) {
        let (http, gate) = (http.clone(), gate.clone());
        let path = staging.join("img").join(kind).join(format!("{name}.webp"));
        jobs.spawn(async move {
            let _turn = gate.acquire_owned().await.map_err(|e| e.to_string())?;
            let Some(png) = get(&http, url).await? else {
                return Ok(());
            };
            write_atomic(&path, &webp_of(&png, size, 85.0)?).map_err(|e| e.to_string())
        });
    }
    while let Some(job) = jobs.join_next().await {
        job.map_err(|e| e.to_string())??;
    }
    write_atomic(&staging.join(ABYSS), b"").map_err(|e| e.to_string())
}

fn pictures(base: &str, patch: &str, files: &[serde_json::Value]) -> Vec<Picture> {
    let [champions, runes, spells, items] = files else {
        return Vec::new();
    };
    let cdn = format!("{base}/cdn/{patch}/img");
    let entries = |v: &serde_json::Value| {
        v["data"]
            .as_object()
            .map(|m| m.clone().into_iter().collect::<Vec<_>>())
            .unwrap_or_default()
    };
    let text = |v: &serde_json::Value| v.as_str().map(str::to_owned);
    let mut all = Vec::new();
    for (key, c) in entries(champions) {
        if let Some(file) = text(&c["image"]["full"]) {
            all.push(("champion", key, format!("{cdn}/champion/{file}"), 96));
        }
    }
    for (_, s) in entries(spells) {
        if let (Some(id), Some(file)) = (text(&s["key"]), text(&s["image"]["full"])) {
            all.push(("spell", id, format!("{cdn}/spell/{file}"), 64));
        }
    }
    for (id, item) in entries(items) {
        if ["11", "12"]
            .iter()
            .any(|map| item["maps"][map].as_bool() == Some(true))
        {
            if let Some(file) = text(&item["image"]["full"]) {
                all.push(("item", id, format!("{cdn}/item/{file}"), 64));
            }
        }
    }
    let mut rune = |v: &serde_json::Value| {
        if let (Some(id), Some(icon)) = (v["id"].as_u64(), text(&v["icon"])) {
            all.push(("rune", id.to_string(), format!("{base}/cdn/img/{icon}"), 64));
        }
    };
    for tree in runes.as_array().into_iter().flatten() {
        rune(tree);
        for slot in tree["slots"].as_array().into_iter().flatten() {
            for r in slot["runes"].as_array().into_iter().flatten() {
                rune(r);
            }
        }
    }
    for shard in SHARDS {
        let url = format!("{base}/cdn/img/perk-images/StatMods/{}.png", shard.icon);
        all.push(("shard", shard.id.to_string(), url, 48));
    }
    all
}

/// Resized to the width shown (never enlarged), as WebP.
fn webp_of(png: &[u8], size: u32, quality: f32) -> Result<Vec<u8>, String> {
    let image = image::load_from_memory(png).map_err(|e| e.to_string())?;
    let size = size.min(image.width()).max(1);
    let small = image
        .resize(size, u32::MAX, image::imageops::FilterType::Lanczos3)
        .to_rgba8();
    let (w, h) = small.dimensions();
    Ok(webp::Encoder::from_rgba(&small, w, h)
        .encode(quality)
        .to_vec())
}
