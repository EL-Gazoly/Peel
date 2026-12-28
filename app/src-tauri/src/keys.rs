//! The Anthropic key lives in the system keychain (macOS Keychain, Windows Credential
//! Manager) and nowhere else.

use keyring::{Entry, Error};

fn entry() -> Result<Entry, String> {
    Entry::new("com.elgazoly.peel", "anthropic-api-key").map_err(|e| e.to_string())
}

pub fn read() -> Option<String> {
    entry().ok()?.get_password().ok()
}

pub fn write(key: &str) -> Result<(), String> {
    entry()?.set_password(key).map_err(|e| e.to_string())
}

pub fn delete() -> Result<(), String> {
    match entry()?.delete_credential() {
        Ok(()) | Err(Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}
