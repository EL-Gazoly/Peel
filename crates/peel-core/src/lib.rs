pub mod catalog;
pub mod draft;
pub mod lane;
pub mod lcu;
pub mod lockfile;
pub mod runes;
pub mod stats;
pub mod traits;

/// "Kai'Sa", "KAISA" and "kaisa" are the same champion.
pub fn name_key(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}
