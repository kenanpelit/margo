//! API keys, in the keyring of the desktop and never in a file.

use crate::engines::Engine;

const SERVICE: &str = "mdikte";

fn entry(engine: Engine) -> Option<keyring::Entry> {
    keyring::Entry::new(SERVICE, engine.id()).ok()
}

/// The key for a service, empty when there is none.
pub fn get(engine: Engine) -> String {
    entry(engine)
        .and_then(|entry| entry.get_password().ok())
        .unwrap_or_default()
}

/// Store a key, or delete it when `key` is empty.
pub fn set(engine: Engine, key: &str) -> Result<(), String> {
    let entry = entry(engine).ok_or("there is no keyring")?;
    let done = if key.trim().is_empty() {
        match entry.delete_credential() {
            Err(keyring::Error::NoEntry) => Ok(()),
            done => done,
        }
    } else {
        entry.set_password(key.trim())
    };
    done.map_err(|why| why.to_string())
}
