use std::path::{Path, PathBuf};

/// What is needed to call the League client's local interface.
pub struct ClientAuth {
    pub port: u16,
    pub password: String,
}

/// The lockfile is one line: `name:pid:port:password:protocol`.
pub fn parse_lockfile(text: &str) -> Option<ClientAuth> {
    let parts: Vec<&str> = text.trim().split(':').collect();
    let [_, _, port, password, _] = parts[..] else {
        return None;
    };
    if password.is_empty() {
        return None;
    }
    Some(ClientAuth {
        port: port.parse().ok()?,
        password: password.to_owned(),
    })
}

/// The install folder in Riot's `product_settings.yaml` for League.
fn install_folder(settings: &str) -> Option<PathBuf> {
    let value = settings
        .lines()
        .find_map(|l| l.strip_prefix("product_install_full_path:"))?;
    let value = value.trim().trim_matches(['"', '\'']);
    (!value.is_empty()).then(|| value.into())
}

/// Where Riot records that it installed League, on any drive.
fn riot_install_folder() -> Option<PathBuf> {
    let data = std::env::var_os("PROGRAMDATA")?;
    let file = PathBuf::from(data).join(
        r"Riot Games\Metadata\league_of_legends.live\league_of_legends.live.product_settings.yaml",
    );
    install_folder(&std::fs::read_to_string(file).ok()?)
}

/// The installed League's lockfile, overridable with `PEEL_LOCKFILE`.
pub fn default_lockfile_path() -> PathBuf {
    if let Some(path) = std::env::var_os("PEEL_LOCKFILE") {
        return path.into();
    }
    if cfg!(windows) {
        riot_install_folder()
            .unwrap_or_else(|| r"C:\Riot Games\League of Legends".into())
            .join("lockfile")
    } else {
        "/Applications/League of Legends.app/Contents/LoL/lockfile".into()
    }
}

/// The lockfile in the folder the player chose, or else the one found automatically.
pub fn lockfile_path(chosen: &str) -> PathBuf {
    if chosen.is_empty() {
        default_lockfile_path()
    } else {
        Path::new(chosen).join("lockfile")
    }
}

/// League's folder, from a program the player picked in it. The lockfile is not
/// asked for: it exists only while the client runs.
pub fn league_folder_of(file: &Path) -> Option<String> {
    let name = file.file_name()?.to_str()?;
    ["LeagueClient.exe", "LeagueClientUx.exe"]
        .iter()
        .any(|program| name.eq_ignore_ascii_case(program))
        .then(|| file.parent()?.to_str().map(str::to_owned))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lockfile() {
        let a = parse_lockfile("LeagueClient:1234:50123:s3cret:https").unwrap();
        assert_eq!((a.port, a.password.as_str()), (50123, "s3cret"));
    }

    #[test]
    fn tolerates_trailing_newline() {
        assert!(parse_lockfile("LeagueClient:1:2:pw:https\n").is_some());
    }

    #[test]
    fn rejects_partial_lockfile() {
        assert!(parse_lockfile("").is_none());
        assert!(parse_lockfile("LeagueClient:1234").is_none());
        assert!(parse_lockfile("LeagueClient:1:notaport:pw:https").is_none());
        assert!(parse_lockfile("LeagueClient:1:2::https").is_none());
    }

    #[test]
    fn reads_install_folder_from_riot_metadata() {
        let text = "auto_patching_enabled_by_player: false\nproduct_install_full_path: \"D:/Riot Games/League of Legends\"\nproduct_install_root: \"D:/Riot Games\"\n";
        assert_eq!(
            install_folder(text),
            Some(PathBuf::from("D:/Riot Games/League of Legends"))
        );
        assert_eq!(install_folder(""), None);
        assert_eq!(install_folder("product_install_full_path: \"\"\r\n"), None);
    }

    #[test]
    fn a_chosen_folder_beats_the_automatic_one() {
        assert_eq!(
            lockfile_path("/games/League"),
            PathBuf::from("/games/League/lockfile")
        );
        assert!(lockfile_path("").ends_with("lockfile"));
    }

    #[test]
    fn only_league_programs_name_its_folder() {
        for name in ["LeagueClient.exe", "leagueclientux.EXE"] {
            let file = Path::new("/games/League").join(name);
            assert_eq!(league_folder_of(&file).as_deref(), Some("/games/League"));
        }
        assert_eq!(
            league_folder_of(Path::new("/g/RiotClientServices.exe")),
            None
        );
    }

    #[test]
    fn env_overrides_lockfile_path() {
        std::env::set_var("PEEL_LOCKFILE", "/tmp/x/lockfile");
        assert_eq!(default_lockfile_path(), PathBuf::from("/tmp/x/lockfile"));
        std::env::remove_var("PEEL_LOCKFILE");
        assert!(default_lockfile_path().ends_with("lockfile"));
    }
}
