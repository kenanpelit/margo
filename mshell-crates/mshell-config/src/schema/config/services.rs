//! `service_toggles.*` — the systemd units pinned to the CPU dashboard's
//! Services tab (start / stop / restart with a live state dot).

use super::*;

/// One pinned unit.
#[derive(
    Debug, Clone, PartialEq, Eq, Default, Deserialize, Serialize, Store, Patch, JsonSchema,
)]
#[serde(default)]
pub struct PinnedUnit {
    /// Unit name, e.g. `sshd.service` (a bare name means `.service`).
    /// Validated before every systemctl call: `[A-Za-z0-9@_.:-]`, no
    /// `..`, no leading `-`.
    pub unit: String,
    /// A `systemctl --user` unit (no authorization) instead of a system
    /// unit (start/stop/restart through pkexec).
    pub user: bool,
}

#[derive(
    Debug, Clone, PartialEq, Eq, Default, Deserialize, Serialize, Store, Patch, JsonSchema,
)]
#[serde(default)]
pub struct ServiceTogglesConfig {
    /// Units listed in the Services tab, in this order.
    pub units: Vec<PinnedUnit>,
}
