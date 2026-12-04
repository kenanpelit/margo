//! Server-side `wlr_output_management_v1` implementation.
//!
//! Adapted from niri's [`protocols/output_management.rs`], simplified for
//! margo: we don't track per-client config persistence.
//! What we support:
//!
//!   * Topology discovery — clients (kanshi, wlr-randr, swayrr,
//!     way-displays, …) see one [`ZwlrOutputHeadV1`] per connected
//!     output, with the full mode list and the current scale /
//!     transform / position, followed by `done()` on the
//!     [`ZwlrOutputManagerV1`].
//!   * Apply requests — a [`ZwlrOutputConfigurationV1`] of per-head
//!     changes: enable / disable (never the last enabled output),
//!     `scale`, `transform`, `position`, and `set_mode` with one of the
//!     head's advertised modes, and `set_adaptive_sync` on a head whose
//!     connector can do VRR (`state::vrr`). Custom modes, adaptive sync
//!     on one that can't, and mode changes on a backend that can't do
//!     them (winit, headless), fail the configuration.
//!   * Test requests — the same checks as apply
//!     ([`OutputManagementHandler::test_output_pending`]) without
//!     changing anything. A head that is (or goes) off is fine as long as
//!     one output stays on.
//!
//! Enable/disable, scale, transform and position are applied while the
//! `apply` request is dispatched. Mode changes are queued for the udev
//! backend, so the reply of a configuration that sets a mode waits for
//! the backend to have tried each one (see [`mode_reply`]).

#![allow(clippy::too_many_arguments)]

mod mode_reply;

use std::collections::HashMap;

use smithay::output::Output;
use smithay::reexports::wayland_protocols_wlr::output_management::v1::server::{
    zwlr_output_configuration_head_v1::{self, ZwlrOutputConfigurationHeadV1},
    zwlr_output_configuration_v1::{self, ZwlrOutputConfigurationV1},
    zwlr_output_head_v1::{self, AdaptiveSyncState, ZwlrOutputHeadV1},
    zwlr_output_manager_v1::{self, ZwlrOutputManagerV1},
    zwlr_output_mode_v1::{self, ZwlrOutputModeV1},
};
use smithay::reexports::wayland_server::backend::ClientId;
use smithay::reexports::wayland_server::protocol::wl_output::Transform as WlTransform;
use smithay::reexports::wayland_server::{
    Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource, WEnum,
};

pub use mode_reply::{ModeReply, ModeReplyPart};

/// Bumped on output topology change so clients know to invalidate
/// their cached configuration tokens.
const VERSION: u32 = 4;

/// Snapshot of a single output, used to:
///   1. Send the right `head` events to a newly-bound manager.
///   2. Diff against future updates so we only send `done()` if
///      something actually changed.
#[derive(Clone, Debug, PartialEq)]
pub struct OutputSnapshot {
    pub name: String,
    pub description: String,
    pub make: String,
    pub model: String,
    pub serial_number: String,
    pub physical_size: (i32, i32),
    pub pos: (i32, i32),
    pub scale: f64,
    pub transform: WlTransform,
    pub modes: Vec<ModeSnapshot>,
    pub current_mode: Option<usize>,
    pub preferred_mode: Option<usize>,
    pub enabled: bool,
    /// VRR on / off, `None` when the connector can't do it (no
    /// `adaptive_sync` event is sent then).
    pub adaptive_sync: Option<bool>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModeSnapshot {
    pub width: i32,
    pub height: i32,
    pub refresh: i32, // mHz
}

#[derive(Debug, Default)]
struct ClientData {
    heads: HashMap<String, (ZwlrOutputHeadV1, Vec<(ZwlrOutputModeV1, ModeSnapshot)>)>,
    configs: HashMap<ZwlrOutputConfigurationV1, ConfigurationState>,
    manager: Option<ZwlrOutputManagerV1>,
}

#[derive(Debug)]
enum ConfigurationState {
    /// Client is still building this configuration: each head it
    /// references gets stashed here as it's introduced via
    /// `enable_head` / `disable_head`. Atomic apply happens on
    /// `apply` or `test`.
    Ongoing(HashMap<String, PendingHeadConfig>),
    /// `apply` / `test` has fired and the client must not modify
    /// the configuration further.
    Finished,
}

#[derive(Debug, Default, Clone)]
pub struct PendingHeadConfig {
    enabled: bool,
    scale: Option<f64>,
    transform: Option<WlTransform>,
    position: Option<(i32, i32)>,
    /// `(width, height, refresh_mhz)` of the advertised mode the
    /// client picked with `set_mode`; queued for the backend at apply.
    mode: Option<(i32, i32, i32)>,
    /// `set_adaptive_sync`: VRR on / off for this head.
    adaptive_sync: Option<bool>,
    /// A request carried a value margo refuses (see [`valid_scale`],
    /// [`valid_position`]); the whole configuration then fails.
    invalid: bool,
}

/// Smallest / largest output scale a client may set.
pub const SCALE_RANGE: std::ops::RangeInclusive<f64> = 0.25..=10.0;
/// Largest |x| / |y| a client may move an output to (logical px). Far
/// beyond any real layout, and small enough that `x + width` and the
/// pointer clamp can't overflow i32.
pub const MAX_POSITION: i32 = 1 << 20;

/// Whether `scale` is a usable output scale: finite and in [`SCALE_RANGE`].
/// 0, NaN or inf used to reach `Output::change_current_state` and every
/// size computed from it.
pub fn valid_scale(scale: f64) -> bool {
    scale.is_finite() && SCALE_RANGE.contains(&scale)
}

/// Whether `(x, y)` is a usable output position (|x|, |y| ≤ [`MAX_POSITION`]).
pub fn valid_position(x: i32, y: i32) -> bool {
    (-MAX_POSITION..=MAX_POSITION).contains(&x) && (-MAX_POSITION..=MAX_POSITION).contains(&y)
}

pub enum OutputConfigurationHeadState {
    /// Head was disabled (or its head ref dropped) — the
    /// configuration's outcome has already been decided.
    Cancelled,
    /// Per-head configuration object, still building. Holds the
    /// output name and a back-pointer to its parent so
    /// `set_scale` / `set_transform` / `set_position` /
    /// `set_mode` can reach into the parent's pending state.
    Ok(String, ZwlrOutputConfigurationV1),
}

pub struct OutputManagementManagerGlobalData {
    filter: Box<dyn for<'c> Fn(&'c Client) -> bool + Send + Sync>,
}

pub trait OutputManagementHandler {
    fn output_management_state(&mut self) -> &mut OutputManagementManagerState;

    /// Called when a client `apply`s a configuration we accepted.
    /// Returns `true` if the compositor put the synchronous settings
    /// (enable/disable, scale, transform, position) into effect,
    /// `false` to make the configuration fail. A mode change can't be
    /// applied here: the handler queues it with a [`ModeReply::part`] of
    /// `reply`, and the client hears `succeeded` / `failed` only once
    /// every part has reported.
    fn apply_output_pending(
        &mut self,
        pending: HashMap<String, PendingHeadConfig>,
        reply: &ModeReply,
    ) -> bool;

    /// Called on `test`: whether `apply_output_pending` would accept this
    /// configuration (known outputs, a supported mode change, at least
    /// one output on afterwards). Must not change anything. Per-head
    /// values margo refuses outright (bad scale, custom mode, …) were
    /// already checked by the caller.
    fn test_output_pending(&mut self, pending: &HashMap<String, PendingHeadConfig>) -> bool;

    /// Whether the backend can apply a mode change (udev can; winit and
    /// headless can't). Configurations that set a mode fail without it.
    fn supports_mode_changes(&self) -> bool;
}

pub struct OutputManagementManagerState {
    display: DisplayHandle,
    serial: u32,
    clients: HashMap<ClientId, ClientData>,
    current: HashMap<String, OutputSnapshot>,
}

impl OutputManagementManagerState {
    pub fn new<D, F>(display: &DisplayHandle, filter: F) -> Self
    where
        D: GlobalDispatch<ZwlrOutputManagerV1, OutputManagementManagerGlobalData>,
        D: Dispatch<ZwlrOutputManagerV1, ()>,
        D: Dispatch<ZwlrOutputHeadV1, String>,
        D: Dispatch<ZwlrOutputModeV1, ()>,
        D: Dispatch<ZwlrOutputConfigurationV1, u32>,
        D: Dispatch<ZwlrOutputConfigurationHeadV1, OutputConfigurationHeadState>,
        D: OutputManagementHandler,
        D: 'static,
        F: for<'c> Fn(&'c Client) -> bool + Send + Sync + 'static,
    {
        display.create_global::<D, ZwlrOutputManagerV1, _>(
            VERSION,
            OutputManagementManagerGlobalData {
                filter: Box::new(filter),
            },
        );
        Self {
            display: display.clone(),
            serial: 0,
            clients: HashMap::new(),
            current: HashMap::new(),
        }
    }

    /// How many clients have state here (bound managers).
    #[cfg(test)]
    pub fn bound_clients(&self) -> usize {
        self.clients.len()
    }

    /// Refresh the compositor-side view of all outputs and notify
    /// every bound manager about the change. Call this whenever
    /// scale/position/transform/mode list changes, or when an
    /// output is added/removed.
    pub fn snapshot_changed(&mut self, new: HashMap<String, OutputSnapshot>) {
        if new == self.current {
            return;
        }
        self.serial = self.serial.wrapping_add(1);
        self.current = new;
        // Send the full new state to every connected client. For
        // simplicity we don't try to compute minimal diffs (niri
        // does); we simply fire fresh head/mode/done events, which
        // clients are required to handle as a state replacement.
        let serial = self.serial;
        let display = self.display.clone();
        // Belt and braces next to `destroyed`: never publish to a dead
        // manager.
        self.clients
            .retain(|_, data| data.manager.as_ref().is_some_and(|m| m.is_alive()));
        for (_client_id, data) in self.clients.iter_mut() {
            // A configuration still being built refers to the old
            // topology: cancel it, so it can't be applied against the new
            // one (the client re-reads the heads and starts over).
            for (cfg, cfg_state) in data.configs.iter_mut() {
                if matches!(cfg_state, ConfigurationState::Ongoing(_)) {
                    cfg.cancelled();
                    *cfg_state = ConfigurationState::Finished;
                }
            }
            // Tear down the old heads that no longer exist or
            // changed identity. Simpler: finish them all and
            // republish, the protocol allows that.
            for (_name, (head, modes)) in data.heads.drain() {
                for (mode, _) in modes {
                    mode.finished();
                }
                head.finished();
            }
            if let Some(manager) = &data.manager {
                if let Some(client) = manager.client() {
                    for snap in self.current.values() {
                        publish_head(&display, &client, manager, snap, &mut data.heads);
                    }
                    manager.done(serial);
                }
            }
        }
    }
}

/// Send one `head` (and its modes) to the manager.
fn publish_head(
    display: &DisplayHandle,
    client: &Client,
    manager: &ZwlrOutputManagerV1,
    snap: &OutputSnapshot,
    heads: &mut HashMap<String, (ZwlrOutputHeadV1, Vec<(ZwlrOutputModeV1, ModeSnapshot)>)>,
) {
    let Ok(head) = client.create_resource::<ZwlrOutputHeadV1, _, crate::state::MargoState>(
        display,
        manager.version(),
        snap.name.clone(),
    ) else {
        return;
    };
    manager.head(&head);
    head.name(snap.name.clone());
    head.description(snap.description.clone());
    if head.version() >= zwlr_output_head_v1::EVT_MAKE_SINCE {
        head.make(snap.make.clone());
        head.model(snap.model.clone());
        head.serial_number(snap.serial_number.clone());
    }
    head.physical_size(snap.physical_size.0, snap.physical_size.1);
    head.position(snap.pos.0, snap.pos.1);
    head.scale(snap.scale);
    head.transform(snap.transform);
    head.enabled(if snap.enabled { 1 } else { 0 });
    if let Some(on) = snap.adaptive_sync
        && head.version() >= zwlr_output_head_v1::EVT_ADAPTIVE_SYNC_SINCE
    {
        head.adaptive_sync(if on {
            AdaptiveSyncState::Enabled
        } else {
            AdaptiveSyncState::Disabled
        });
    }

    let mut modes_out = Vec::with_capacity(snap.modes.len());
    for (i, m) in snap.modes.iter().enumerate() {
        let Ok(mode) = client.create_resource::<ZwlrOutputModeV1, _, crate::state::MargoState>(
            display,
            head.version(),
            (),
        ) else {
            continue;
        };
        head.mode(&mode);
        mode.size(m.width, m.height);
        mode.refresh(m.refresh);
        if Some(i) == snap.preferred_mode {
            mode.preferred();
        }
        if Some(i) == snap.current_mode {
            head.current_mode(&mode);
        }
        modes_out.push((mode, m.clone()));
    }

    heads.insert(snap.name.clone(), (head, modes_out));
}

// ── Manager dispatch ─────────────────────────────────────────────────────────

impl<D> GlobalDispatch<ZwlrOutputManagerV1, OutputManagementManagerGlobalData, D>
    for OutputManagementManagerState
where
    D: GlobalDispatch<ZwlrOutputManagerV1, OutputManagementManagerGlobalData>,
    D: Dispatch<ZwlrOutputManagerV1, ()>,
    D: Dispatch<ZwlrOutputHeadV1, String>,
    D: Dispatch<ZwlrOutputModeV1, ()>,
    D: Dispatch<ZwlrOutputConfigurationV1, u32>,
    D: Dispatch<ZwlrOutputConfigurationHeadV1, OutputConfigurationHeadState>,
    D: OutputManagementHandler + 'static,
{
    fn bind(
        state: &mut D,
        _handle: &DisplayHandle,
        client: &Client,
        new: New<ZwlrOutputManagerV1>,
        _global_data: &OutputManagementManagerGlobalData,
        data_init: &mut DataInit<'_, D>,
    ) {
        let manager = data_init.init(new, ());
        let mgr_state = state.output_management_state();
        let display = mgr_state.display.clone();
        let serial = mgr_state.serial;
        let snaps: Vec<OutputSnapshot> = mgr_state.current.values().cloned().collect();
        let entry = mgr_state.clients.entry(client.id()).or_default();
        for snap in &snaps {
            publish_head(&display, client, &manager, snap, &mut entry.heads);
        }
        manager.done(serial);
        entry.manager = Some(manager);
    }

    fn can_view(client: Client, global_data: &OutputManagementManagerGlobalData) -> bool {
        (global_data.filter)(&client)
    }
}

impl<D> Dispatch<ZwlrOutputManagerV1, (), D> for OutputManagementManagerState
where
    D: Dispatch<ZwlrOutputManagerV1, ()>,
    D: Dispatch<ZwlrOutputConfigurationV1, u32>,
    D: Dispatch<ZwlrOutputConfigurationHeadV1, OutputConfigurationHeadState>,
    D: OutputManagementHandler + 'static,
{
    fn request(
        state: &mut D,
        _client: &Client,
        manager: &ZwlrOutputManagerV1,
        request: zwlr_output_manager_v1::Request,
        _data: &(),
        _display: &DisplayHandle,
        data_init: &mut DataInit<'_, D>,
    ) {
        match request {
            zwlr_output_manager_v1::Request::CreateConfiguration { id, serial } => {
                let cfg = data_init.init(id, serial);
                // A client dying mid-request leaves no handle — skip rather
                // than unwrap-panic the compositor (matches the `Stop` arm
                // below).
                let Some(client) = manager.client() else {
                    return;
                };
                if serial != state.output_management_state().serial {
                    // Stale token — cancel immediately. Client will
                    // re-fetch state and try again.
                    cfg.cancelled();
                    if let Some(c) = state
                        .output_management_state()
                        .clients
                        .get_mut(&client.id())
                    {
                        c.configs.insert(cfg, ConfigurationState::Finished);
                    }
                    return;
                }
                if let Some(c) = state
                    .output_management_state()
                    .clients
                    .get_mut(&client.id())
                {
                    c.configs
                        .insert(cfg, ConfigurationState::Ongoing(HashMap::new()));
                }
            }
            zwlr_output_manager_v1::Request::Stop => {
                manager.finished();
                if let Some(client) = manager.client() {
                    state.output_management_state().clients.remove(&client.id());
                }
            }
            _ => {}
        }
    }

    /// The manager went away without `stop` (the client exited, as
    /// wlr-randr does): drop its heads, modes and configurations. Matched
    /// by the manager object: on disconnect the `ClientId` handed in here
    /// no longer equals the one the entry was stored under.
    fn destroyed(state: &mut D, _client: ClientId, manager: &ZwlrOutputManagerV1, _data: &()) {
        state
            .output_management_state()
            .clients
            .retain(|_, c| c.manager.as_ref().is_some_and(|m| m != manager));
    }
}

// ── Head dispatch (read-only — clients can't send requests on heads) ─────────

impl<D> Dispatch<ZwlrOutputHeadV1, String, D> for OutputManagementManagerState
where
    D: Dispatch<ZwlrOutputHeadV1, String>,
{
    fn request(
        _state: &mut D,
        _client: &Client,
        head: &ZwlrOutputHeadV1,
        request: zwlr_output_head_v1::Request,
        _name: &String,
        _display: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        if let zwlr_output_head_v1::Request::Release = request {
            head.finished();
        }
    }
}

impl<D> Dispatch<ZwlrOutputModeV1, (), D> for OutputManagementManagerState
where
    D: Dispatch<ZwlrOutputModeV1, ()>,
{
    fn request(
        _state: &mut D,
        _client: &Client,
        mode: &ZwlrOutputModeV1,
        request: zwlr_output_mode_v1::Request,
        _data: &(),
        _display: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        if let zwlr_output_mode_v1::Request::Release = request {
            mode.finished();
        }
    }
}

// ── Configuration dispatch ───────────────────────────────────────────────────

impl<D> Dispatch<ZwlrOutputConfigurationV1, u32, D> for OutputManagementManagerState
where
    D: Dispatch<ZwlrOutputConfigurationV1, u32>,
    D: Dispatch<ZwlrOutputConfigurationHeadV1, OutputConfigurationHeadState>,
    D: OutputManagementHandler + 'static,
{
    fn request(
        state: &mut D,
        _client: &Client,
        cfg: &ZwlrOutputConfigurationV1,
        request: zwlr_output_configuration_v1::Request,
        _serial: &u32,
        _display: &DisplayHandle,
        data_init: &mut DataInit<'_, D>,
    ) {
        let client_id = match cfg.client() {
            Some(c) => c.id(),
            None => return,
        };
        let mgr_state = state.output_management_state();
        let client_data = match mgr_state.clients.get_mut(&client_id) {
            Some(c) => c,
            None => return,
        };

        match request {
            zwlr_output_configuration_v1::Request::EnableHead { id, head } => {
                let name = match head.data::<String>() {
                    Some(n) => n.clone(),
                    None => return,
                };
                // Two protocol-level reasons to refuse this head and
                // cancel the whole configuration:
                //   1. The configuration was already submitted via
                //      `apply` / `test` (state == Finished) — adding
                //      heads to a sealed config is a misuse error.
                //   2. The same output has already been added to
                //      this configuration (`enable_head` or
                //      `disable_head` referencing it). The protocol
                //      requires us to mark the config doomed.
                let already_present = matches!(
                    client_data.configs.get(cfg),
                    Some(ConfigurationState::Ongoing(map)) if map.contains_key(&name)
                );
                let finished = matches!(
                    client_data.configs.get(cfg),
                    Some(ConfigurationState::Finished)
                );
                if finished || already_present {
                    data_init.init(id, OutputConfigurationHeadState::Cancelled);
                    cfg.cancelled();
                    client_data
                        .configs
                        .insert(cfg.clone(), ConfigurationState::Finished);
                    return;
                }
                data_init.init(
                    id,
                    OutputConfigurationHeadState::Ok(name.clone(), cfg.clone()),
                );
                if let Some(ConfigurationState::Ongoing(map)) = client_data.configs.get_mut(cfg) {
                    map.insert(
                        name,
                        PendingHeadConfig {
                            enabled: true,
                            ..Default::default()
                        },
                    );
                }
            }
            zwlr_output_configuration_v1::Request::DisableHead { head } => {
                let name = match head.data::<String>() {
                    Some(n) => n.clone(),
                    None => return,
                };
                // Same protocol gate as EnableHead. We don't
                // construct a head resource for `disable_head` (the
                // request doesn't pass a `new_id`), so cancellation
                // here means firing `cancelled()` on the parent
                // configuration and recording it as Finished.
                let already_present = matches!(
                    client_data.configs.get(cfg),
                    Some(ConfigurationState::Ongoing(map)) if map.contains_key(&name)
                );
                let finished = matches!(
                    client_data.configs.get(cfg),
                    Some(ConfigurationState::Finished)
                );
                if finished || already_present {
                    cfg.cancelled();
                    client_data
                        .configs
                        .insert(cfg.clone(), ConfigurationState::Finished);
                    return;
                }
                if let Some(ConfigurationState::Ongoing(map)) = client_data.configs.get_mut(cfg) {
                    map.insert(
                        name,
                        PendingHeadConfig {
                            enabled: false,
                            ..Default::default()
                        },
                    );
                }
            }
            zwlr_output_configuration_v1::Request::Apply => {
                let pending = match client_data.configs.remove(cfg) {
                    Some(ConfigurationState::Ongoing(p)) => p,
                    _ => return,
                };
                client_data
                    .configs
                    .insert(cfg.clone(), ConfigurationState::Finished);
                if pending.values().any(|p| p.invalid) {
                    cfg.failed();
                    return;
                }
                // Sent once the synchronous settings are applied and
                // every queued mode change has been tried by the
                // backend — right away for a configuration without one.
                let reply_cfg = cfg.clone();
                let reply = ModeReply::new(move |ok| {
                    // The client destroyed the configuration while a
                    // mode change was pending: nobody to tell.
                    if !reply_cfg.is_alive() {
                        return;
                    }
                    if ok {
                        reply_cfg.succeeded();
                    } else {
                        reply_cfg.failed();
                    }
                });
                let ok = state.apply_output_pending(pending, &reply);
                reply.seal(ok);
            }
            zwlr_output_configuration_v1::Request::Test => {
                // The checks `apply` makes, without applying: off heads
                // are fine (wlr-randr lists every head it read as off with
                // `disable_head`), as long as one output stays on.
                let pending = match client_data.configs.remove(cfg) {
                    Some(ConfigurationState::Ongoing(p)) => p,
                    _ => return,
                };
                client_data
                    .configs
                    .insert(cfg.clone(), ConfigurationState::Finished);
                let ok =
                    !pending.values().any(|p| p.invalid) && state.test_output_pending(&pending);
                if ok {
                    cfg.succeeded();
                } else {
                    cfg.failed();
                }
            }
            zwlr_output_configuration_v1::Request::Destroy => {
                client_data.configs.remove(cfg);
            }
            _ => {}
        }
    }
}

impl<D> Dispatch<ZwlrOutputConfigurationHeadV1, OutputConfigurationHeadState, D>
    for OutputManagementManagerState
where
    D: Dispatch<ZwlrOutputConfigurationHeadV1, OutputConfigurationHeadState>,
    D: OutputManagementHandler + 'static,
{
    fn request(
        state: &mut D,
        _client: &Client,
        _resource: &ZwlrOutputConfigurationHeadV1,
        request: zwlr_output_configuration_head_v1::Request,
        data: &OutputConfigurationHeadState,
        _display: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        let (name, cfg) = match data {
            OutputConfigurationHeadState::Ok(n, c) => (n, c),
            OutputConfigurationHeadState::Cancelled => return,
        };
        let client_id = match cfg.client() {
            Some(c) => c.id(),
            None => return,
        };
        let mgr_state = state.output_management_state();
        let vrr_capable = mgr_state
            .current
            .get(name)
            .is_some_and(|s| s.adaptive_sync.is_some());
        let client_data = match mgr_state.clients.get_mut(&client_id) {
            Some(c) => c,
            None => return,
        };
        // `set_mode` names one of the mode objects this head advertised
        // to this client in the current topology; anything else (another
        // head's mode, or one finished by a re-publish) isn't found.
        let picked_mode = match &request {
            zwlr_output_configuration_head_v1::Request::SetMode { mode } => client_data
                .heads
                .get(name)
                .and_then(|(_, modes)| modes.iter().find(|(m, _)| m == mode))
                .map(|(_, s)| (s.width, s.height, s.refresh)),
            _ => None,
        };
        let pending = match client_data.configs.get_mut(cfg) {
            Some(ConfigurationState::Ongoing(map)) => match map.get_mut(name) {
                Some(p) => p,
                None => return,
            },
            _ => return,
        };

        match request {
            zwlr_output_configuration_head_v1::Request::SetScale { scale } => {
                if valid_scale(scale) {
                    pending.scale = Some(scale);
                } else {
                    tracing::warn!(scale, "output_management: rejecting invalid scale");
                    pending.invalid = true;
                }
            }
            zwlr_output_configuration_head_v1::Request::SetTransform {
                transform: WEnum::Value(t),
            } => {
                pending.transform = Some(t);
            }
            zwlr_output_configuration_head_v1::Request::SetPosition { x, y } => {
                if valid_position(x, y) {
                    pending.position = Some((x, y));
                } else {
                    tracing::warn!(x, y, "output_management: rejecting out-of-range position");
                    pending.invalid = true;
                }
            }
            zwlr_output_configuration_head_v1::Request::SetMode { .. } => match picked_mode {
                Some(mode) => pending.mode = Some(mode),
                None => {
                    tracing::warn!(
                        output = %name,
                        "output_management: rejecting a mode this head doesn't advertise"
                    );
                    pending.invalid = true;
                }
            },
            zwlr_output_configuration_head_v1::Request::SetAdaptiveSync {
                state: WEnum::Value(AdaptiveSyncState::Disabled),
            } => {
                pending.adaptive_sync = Some(false);
            }
            zwlr_output_configuration_head_v1::Request::SetAdaptiveSync {
                state: WEnum::Value(AdaptiveSyncState::Enabled),
            } if vrr_capable => {
                pending.adaptive_sync = Some(true);
            }
            zwlr_output_configuration_head_v1::Request::SetAdaptiveSync { .. } => {
                // This connector can't do VRR: answering `succeeded` would
                // claim it is on.
                tracing::warn!(output = %name, "output_management: rejecting adaptive sync (no VRR on this output)");
                pending.invalid = true;
            }
            zwlr_output_configuration_head_v1::Request::SetCustomMode { .. } => {
                // Only advertised modes can be applied (the udev path
                // matches against the connector's mode list).
                tracing::warn!(output = %name, "output_management: rejecting custom mode");
                pending.invalid = true;
            }
            _ => {}
        }
    }
}

// ── Pending-head accessors used by the apply handler ─────────────────────────

impl PendingHeadConfig {
    pub fn enabled(&self) -> bool {
        self.enabled
    }
    pub fn scale(&self) -> Option<f64> {
        self.scale
    }
    pub fn transform(&self) -> Option<WlTransform> {
        self.transform
    }
    pub fn position(&self) -> Option<(i32, i32)> {
        self.position
    }
    /// Returns the requested `(width, height, refresh_mhz)` if a
    /// mode change was set on this head, else `None`. The handler
    /// reads this once at apply time; `requests_mode_change` was
    /// the previous predicate-only accessor before mode changes
    /// were actually wired through.
    pub fn adaptive_sync(&self) -> Option<bool> {
        self.adaptive_sync
    }

    pub fn mode(&self) -> Option<(i32, i32, i32)> {
        self.mode
    }

    /// An enabled head carrying the given changes, as a client's
    /// `zwlr_output_configuration_head_v1` requests would build it —
    /// lets tests drive the real apply handler.
    #[cfg(test)]
    pub(crate) fn for_test(
        scale: Option<f64>,
        transform: Option<WlTransform>,
        position: Option<(i32, i32)>,
    ) -> Self {
        Self {
            enabled: true,
            scale,
            transform,
            position,
            ..Self::default()
        }
    }
}

// ── Helper: build snapshot from a smithay Output ─────────────────────────────

pub fn snapshot_from_output(
    output: &Output,
    enabled: bool,
    pos: (i32, i32),
    adaptive_sync: Option<bool>,
) -> OutputSnapshot {
    let phys = output.physical_properties();
    let modes = output.modes();
    let current_mode = output.current_mode();
    let preferred_mode = output.preferred_mode();
    let modes_snap: Vec<ModeSnapshot> = modes
        .iter()
        .map(|m| ModeSnapshot {
            width: m.size.w,
            height: m.size.h,
            refresh: m.refresh,
        })
        .collect();
    let current_idx = current_mode.and_then(|cm| {
        modes
            .iter()
            .position(|m| m.size == cm.size && m.refresh == cm.refresh)
    });
    let preferred_idx = preferred_mode.and_then(|pm| {
        modes
            .iter()
            .position(|m| m.size == pm.size && m.refresh == pm.refresh)
    });
    OutputSnapshot {
        name: output.name(),
        description: output.description(),
        make: phys.make.clone(),
        model: phys.model.clone(),
        serial_number: phys.serial_number.clone(),
        physical_size: (phys.size.w, phys.size.h),
        pos,
        scale: output.current_scale().fractional_scale(),
        transform: output.current_transform().into(),
        modes: modes_snap,
        current_mode: current_idx,
        preferred_mode: preferred_idx,
        enabled,
        adaptive_sync,
    }
}

// ── delegate macro ───────────────────────────────────────────────────────────

#[macro_export]
macro_rules! delegate_output_management {
    ($ty:ty) => {
        smithay::reexports::wayland_server::delegate_global_dispatch!(
            $ty: [
                smithay::reexports::wayland_protocols_wlr::output_management::v1::server::zwlr_output_manager_v1::ZwlrOutputManagerV1: $crate::protocols::output_management::OutputManagementManagerGlobalData
            ] => $crate::protocols::output_management::OutputManagementManagerState
        );
        smithay::reexports::wayland_server::delegate_dispatch!(
            $ty: [
                smithay::reexports::wayland_protocols_wlr::output_management::v1::server::zwlr_output_manager_v1::ZwlrOutputManagerV1: ()
            ] => $crate::protocols::output_management::OutputManagementManagerState
        );
        smithay::reexports::wayland_server::delegate_dispatch!(
            $ty: [
                smithay::reexports::wayland_protocols_wlr::output_management::v1::server::zwlr_output_head_v1::ZwlrOutputHeadV1: String
            ] => $crate::protocols::output_management::OutputManagementManagerState
        );
        smithay::reexports::wayland_server::delegate_dispatch!(
            $ty: [
                smithay::reexports::wayland_protocols_wlr::output_management::v1::server::zwlr_output_mode_v1::ZwlrOutputModeV1: ()
            ] => $crate::protocols::output_management::OutputManagementManagerState
        );
        smithay::reexports::wayland_server::delegate_dispatch!(
            $ty: [
                smithay::reexports::wayland_protocols_wlr::output_management::v1::server::zwlr_output_configuration_v1::ZwlrOutputConfigurationV1: u32
            ] => $crate::protocols::output_management::OutputManagementManagerState
        );
        smithay::reexports::wayland_server::delegate_dispatch!(
            $ty: [
                smithay::reexports::wayland_protocols_wlr::output_management::v1::server::zwlr_output_configuration_head_v1::ZwlrOutputConfigurationHeadV1: $crate::protocols::output_management::OutputConfigurationHeadState
            ] => $crate::protocols::output_management::OutputManagementManagerState
        );
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_finite_sane_scales_are_accepted() {
        for ok in [0.25, 1.0, 1.5, 2.0, 10.0] {
            assert!(valid_scale(ok), "{ok}");
        }
        for bad in [
            0.0,
            -1.0,
            0.1,
            10.5,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ] {
            assert!(!valid_scale(bad), "{bad}");
        }
    }

    #[test]
    fn positions_are_bounded() {
        assert!(valid_position(0, 0));
        assert!(valid_position(-MAX_POSITION, MAX_POSITION));
        assert!(!valid_position(i32::MAX, 0));
        assert!(!valid_position(0, i32::MIN));
        assert!(!valid_position(MAX_POSITION + 1, 0));
    }
}
