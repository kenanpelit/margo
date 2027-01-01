//! The settings of the service, `mdikte.toml`, for everything in the shell that
//! shows or changes them.

use mdikte::config::{self, Config};
use mdikte::store::{Store, default_dir};

/// The settings in use; the defaults while the file cannot be read.
pub fn load() -> Config {
    Config::load(&config::path()).unwrap_or_default()
}

pub fn store() -> Store {
    Store::new(&default_dir())
}

/// Change the settings and tell the service. The file is read again for every
/// change, so that what was picked somewhere else meanwhile is not written
/// over, and one that cannot be read is left as it is.
pub fn change(write: impl FnOnce(&mut Config)) {
    let path = config::path();
    let saved = Config::load(&path).and_then(|before| {
        let mut config = before.clone();
        write(&mut config);
        if config == before {
            return Ok(());
        }
        config.save(&path)?;
        crate::link::reload();
        Ok(())
    });
    if let Err(why) = saved {
        tracing::warn!("the dictation settings were not saved: {why}");
    }
}
