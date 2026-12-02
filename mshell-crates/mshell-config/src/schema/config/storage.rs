//! `storage.*` — the Storage menu / pill and the low-space warning.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct StorageConfig {
    /// Notify once when free space on a watched mount drops below the
    /// threshold (checked every 10 minutes; re-armed when space recovers).
    #[serde(default = "default_true")]
    pub low_space_warning: bool,
    /// Mount points the low-space warning watches.
    #[serde(default = "default_watch_mounts")]
    pub watch_mounts: Vec<String>,
    /// Warn below this much free space, in percent (0 = off).
    #[serde(default = "default_low_space_percent")]
    pub low_space_percent: u32,
    /// Warn below this much free space, in GiB (0 = off).
    pub low_space_gb: u32,
    /// The mount whose free space the Storage pill shows.
    #[serde(default = "default_bar_mount")]
    pub bar_mount: String,
    /// The pill turns amber below this much free space (percent); it turns
    /// red below `low_space_percent`.
    #[serde(default = "default_bar_warn_percent")]
    pub bar_warn_percent: u32,
    /// "System journal" cleanup vacuums down to this many MiB.
    #[serde(default = "default_journal_vacuum_mb")]
    pub journal_vacuum_mb: u32,
}

fn default_watch_mounts() -> Vec<String> {
    vec!["/".to_string()]
}
fn default_low_space_percent() -> u32 {
    10
}
fn default_bar_mount() -> String {
    "/".to_string()
}
fn default_bar_warn_percent() -> u32 {
    20
}
fn default_journal_vacuum_mb() -> u32 {
    200
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            low_space_warning: true,
            watch_mounts: default_watch_mounts(),
            low_space_percent: default_low_space_percent(),
            low_space_gb: 0,
            bar_mount: default_bar_mount(),
            bar_warn_percent: default_bar_warn_percent(),
            journal_vacuum_mb: default_journal_vacuum_mb(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_keys_take_the_defaults() {
        let c: StorageConfig = yaml_serde::from_str("low_space_gb: 5\n").unwrap();
        assert_eq!(c.low_space_gb, 5);
        assert!(c.low_space_warning);
        assert_eq!(c.watch_mounts, ["/"]);
        assert_eq!(c.low_space_percent, 10);
        assert_eq!(c.journal_vacuum_mb, 200);
    }
}
