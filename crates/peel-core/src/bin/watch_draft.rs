//! Prints champion select as it changes. `--record <file>` also saves the raw JSON
//! (which holds player names and ids: never commit it as is).

use std::{path::PathBuf, time::Instant};

use peel_core::{
    draft::parse_session,
    lcu::{fetch_session, loopback_client},
    lockfile::{default_lockfile_path, parse_lockfile},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let record: Option<PathBuf> = match (args.next().as_deref(), args.next()) {
        (Some("--record"), Some(path)) => Some(path.into()),
        (None, _) => None,
        _ => return Err("usage: watch_draft [--record <file>]".into()),
    };
    if let Some(dir) = record.as_ref().and_then(|p| p.parent()) {
        std::fs::create_dir_all(dir)?;
    }

    let client = loopback_client()?;
    let start = Instant::now();
    let mut last = String::new();
    loop {
        // Read the lockfile every time: the client can be restarted.
        let auth = std::fs::read_to_string(default_lockfile_path())
            .ok()
            .and_then(|text| parse_lockfile(&text));
        let (line, raw) = match auth {
            None => ("League client is not running".to_owned(), None),
            Some(auth) => match fetch_session(&client, &auth).await {
                Ok(None) => ("not in champion select".to_owned(), None),
                Ok(Some(body)) => match parse_session(&body) {
                    Ok(draft) => (format!("{draft:?}"), Some(body)),
                    Err(e) => (format!("unexpected data: {e}"), Some(body)),
                },
                Err(e) => (e.to_string(), None),
            },
        };
        if line != last {
            println!("{:>8} ms  {line}", start.elapsed().as_millis());
            if let (Some(path), Some(raw)) = (&record, raw) {
                std::fs::write(path, raw)?;
            }
            last = line;
        }
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }
}
