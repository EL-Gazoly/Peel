use std::path::PathBuf;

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

/// Default install location, overridable with `PEEL_LOCKFILE`.
pub fn default_lockfile_path() -> PathBuf {
    if let Some(path) = std::env::var_os("PEEL_LOCKFILE") {
        return path.into();
    }
    if cfg!(windows) {
        r"C:\Riot Games\League of Legends\lockfile".into()
    } else {
        "/Applications/League of Legends.app/Contents/LoL/lockfile".into()
    }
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
    fn env_overrides_lockfile_path() {
        std::env::set_var("PEEL_LOCKFILE", "/tmp/x/lockfile");
        assert_eq!(default_lockfile_path(), PathBuf::from("/tmp/x/lockfile"));
        std::env::remove_var("PEEL_LOCKFILE");
        assert!(default_lockfile_path().ends_with("lockfile"));
    }
}
