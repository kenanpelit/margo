//! `display_profiles.*` — remembered monitor layouts per set of connected
//! outputs (Settings → Monitors → Display profiles).

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct DisplayProfilesConfig {
    /// When the set of connected outputs changes (hotplug, dock, login),
    /// re-apply the layout saved for that exact set, if there is one.
    #[serde(default = "default_true")]
    pub auto_restore: bool,
    /// When a monitor mshell has never seen before is plugged in and the
    /// new set has no saved layout, give it its native resolution at the
    /// highest refresh rate and a scale from its pixel density.
    pub auto_configure_new: bool,
}

impl Default for DisplayProfilesConfig {
    fn default() -> Self {
        Self {
            auto_restore: true,
            auto_configure_new: false,
        }
    }
}
