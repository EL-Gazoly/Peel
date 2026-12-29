pub mod ai;
pub mod catalog;
pub mod client;
pub mod ddragon;
pub mod draft;
pub mod engine;
pub mod helper;
pub mod lane;
pub mod lcu;
pub mod live;
pub mod lockfile;
pub mod lookup;
pub mod mode;
pub mod opgg;
pub mod palette;
pub mod picks;
pub mod presence;
pub mod review;
pub mod role;
pub mod runes;
pub mod runner;
pub mod settings;
pub mod sites;
pub mod stats;
pub mod support;
pub mod traits;
pub mod view;

/// Shown with any number that could only be read from an earlier visit.
pub const STALE: &str = "OP.GG could not be reached: some numbers are from an earlier visit.";

/// "Kai'Sa", "KAISA" and "kaisa" are the same champion.
pub fn name_key(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Writes beside the target and renames, so a reader never sees half a file.
pub fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let part = path.with_extension("part");
    std::fs::write(&part, bytes)?;
    std::fs::rename(&part, path)
}

/// For the public internet services. The League client has its own (`lcu`).
pub fn https_client(timeout: std::time::Duration) -> reqwest::Client {
    https_builder(timeout)
        .build()
        .expect("the TLS backend is built in")
}

fn https_builder(timeout: std::time::Duration) -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .timeout(timeout)
        .user_agent(concat!("Peel/", env!("CARGO_PKG_VERSION")))
}
