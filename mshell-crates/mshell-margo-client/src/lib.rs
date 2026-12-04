//! Margo compositor client for MShell — replaces `wayle-hyprland`.
//!
//! The OkShell tree was written against `wayle-hyprland 0.2`, which
//! exposes a reactive view of Hyprland's IPC: a [`MargoService`]
//! handle with `workspaces` / `clients` / `monitors` properties
//! (each a reactive container with `.get()` snapshot + `.watch()`
//! stream), a `dispatch()` method that ships raw Hyprland command
//! strings, an `eval()` method for queries, and an `events()` async
//! stream of typed variants. The four `hyprland_*.rs` bar widgets
//! and two helper modules in `mshell-utils` / `mshell-services`
//! consume that surface.
//!
//! This crate mirrors the upstream API **field-for-field**, with the
//! same type names (`MargoService`, `MargoEvent`, `Workspace`,
//! `WorkspaceInfo`, `WorkspaceId`, `Client`, `Address`, `MonitorId`)
//! and the same field layout, so each widget compiles after a single
//! `use wayle_hyprland::*` → `use mshell_margo_client::*` edit. The
//! backend is intentionally stubbed in this Phase 2b commit:
//!
//!   * [`MargoService::new`] returns a service with empty
//!     reactive properties.
//!   * `dispatch()` / `eval()` / `events()` are no-ops.
//!   * Bar widgets render their empty state without crashing.
//!
//! The surface is fed by a `watch state` subscription on margo's IPC
//! socket (see `sync.rs`), with margo's tag bitmask
//! folded into the `WorkspaceId` axis (9 tags → IDs 1..=9, signed
//! to leave room for the negative IDs Hyprland uses for special
//! workspaces — margo emits none, so values stay positive).

use std::fmt;
use std::pin::Pin;
use std::sync::{Arc, RwLock};

use anyhow::Result;
use futures::{Stream, StreamExt};

pub mod ctl;
pub mod indicators;
pub mod minimap;
pub mod state_json;
mod sync;

/// Re-export so callers that want to peek at the raw snapshot
/// (debug tooling, integration tests) can do so without a
/// second JSON round-trip.
pub use state_json::{RawConfigDiagnostic, RawLockKeys, StateJson, read as read_state_json};
pub use sync::sync_degraded;

// ── Reactive property ────────────────────────────────────────────────────────

/// Reactive container — mirrors `wayle_core::Reactive<T>`.
///
/// Supports the two access patterns the widgets use:
///   * `.get()`  — snapshot read, clones the current value.
///   * `.watch()` — `Stream<Item = T>` that yields on every change.
///
/// Internally an `Arc<RwLock<T>>` plus a tokio broadcast channel
/// (created lazily; absent until the first `.watch()` call).
/// Reactive<T> is intentionally `Clone` so a single backend can
/// hand the same reactive cell to multiple widget subscribers.
#[derive(Debug)]
pub struct Reactive<T: Clone + Send + Sync + 'static> {
    inner: Arc<PropertyInner<T>>,
}

#[derive(Debug)]
struct PropertyInner<T: Clone + Send + Sync + 'static> {
    value: RwLock<T>,
    /// Lazily-created channel. `None` until somebody subscribes.
    /// `set()` writes to this channel if it exists.
    sender: RwLock<Option<tokio::sync::broadcast::Sender<T>>>,
}

impl<T: Clone + Send + Sync + 'static> Reactive<T> {
    pub fn new(v: T) -> Self {
        Self {
            inner: Arc::new(PropertyInner {
                value: RwLock::new(v),
                sender: RwLock::new(None),
            }),
        }
    }

    /// Snapshot read — clones the inner value.
    pub fn get(&self) -> T {
        self.inner
            .value
            .read()
            .expect("Reactive<T> RwLock poisoned")
            .clone()
    }

    /// In-place write — used by the (future) margo backend to
    /// publish updates. Notifies any active subscribers.
    pub fn set(&self, v: T) {
        *self
            .inner
            .value
            .write()
            .expect("Reactive<T> RwLock poisoned") = v.clone();
        if let Some(tx) = self.inner.sender.read().unwrap().as_ref() {
            let _ = tx.send(v);
        }
    }

    /// Subscribe — returns a `Stream<Item = T>` that **immediately
    /// yields the current value** to the new subscriber, then yields
    /// the new value on every subsequent `set()`. Lossy on slow
    /// consumers (broadcast `Lagged` errors are silently dropped).
    ///
    /// The "current value first" semantics is critical for widgets
    /// that subscribe *after* the initial `set()` has fired. Margo's
    /// workspaces vec, for example, only gets `set()` once per
    /// session (tag_count = 9, fixed); without snapshot-on-subscribe,
    /// any widget that spawns after the sync poll's first apply would
    /// never see a notification and would render empty until some
    /// later membership change — which doesn't happen — so the user
    /// would see an empty tag row until they opened a window
    /// (the first window mapping eventually flips workspace `windows`
    /// counts, but only via per-tag Reactive sets, not the outer
    /// `workspaces` vec). Snapshot-on-subscribe makes that race
    /// disappear: the widget's own subscription is the trigger that
    /// fills it in.
    pub fn watch(&self) -> Pin<Box<dyn Stream<Item = T> + Send>> {
        // Subscribe FIRST, then snapshot. This way the only race
        // window is between subscribe and snapshot — and in that
        // window any concurrent `set()` will both update the value
        // (so our snapshot is current or newer) AND broadcast (so
        // we get it through the live stream). Worst case: the
        // subscriber sees the same value twice in a row (snapshot
        // + live), which is harmless — every downstream consumer
        // re-snapshots on receipt and just re-renders the same
        // state. If we did snapshot-then-subscribe, a `set()` in
        // the window would slip through both gates: we'd yield the
        // pre-set snapshot, and the broadcast would fire before
        // our subscribe captured it, so the new value would be
        // lost until the next `set()` — which for the workspaces
        // vec is "never".
        let mut sender_slot = self.inner.sender.write().unwrap();
        let sender = sender_slot.get_or_insert_with(|| {
            let (tx, _) = tokio::sync::broadcast::channel(64);
            tx
        });
        let rx = sender.subscribe();
        drop(sender_slot);
        let current = self
            .inner
            .value
            .read()
            .expect("Reactive<T> RwLock poisoned")
            .clone();
        let initial = futures::stream::once(async move { current });
        let live =
            tokio_stream::wrappers::BroadcastStream::new(rx).filter_map(|r| async move { r.ok() });
        Box::pin(initial.chain(live))
    }
}

impl<T: Clone + Send + Sync + 'static> Clone for Reactive<T> {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

// ── Primitive type aliases ───────────────────────────────────────────────────

/// Output identifier. Hyprland uses `i64` here; margo's connector
/// names (`DP-3`, `eDP-1`, …) are hashed to `i64` slots by the
/// future backend so the existing widget code stays valid.
pub type MonitorId = i64;

/// Workspace identifier. Hyprland uses `i64` so it can encode
/// special workspaces with negative values. Margo's tag IDs are
/// 1..=9 → these map straight through.
pub type WorkspaceId = i64;

/// Process identifier — `i32` per upstream.
pub type ProcessId = i32;

/// Focus-history slot identifier — `i32` per upstream.
pub type FocusHistoryId = i32;

// ── Address (newtype string) ─────────────────────────────────────────────────

/// Window address. Mirrors `wayle_hyprland::Address` exactly —
/// a newtype around `String` with the `0x` prefix stripped on
/// construction so two addresses with / without the prefix
/// compare equal.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Address(String);

impl Address {
    pub fn new(address: String) -> Self {
        let normalized = address.strip_prefix("0x").unwrap_or(&address).to_string();
        Self(normalized)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_inner(self) -> String {
        self.0
    }

    /// The stable margo client `id` this address carries — a plain decimal
    /// `u64` (see [`sync::client_address`]). Race-free focus target for
    /// `mctl dispatch focuswindowid <id>`: unlike the old slot-index form, the
    /// id can't alias a different window if the client list shifted between the
    /// shell snapshotting and the dispatch landing. `None` for a legacy
    /// hex-synthesized address (a compositor predating the `id` snapshot field).
    pub fn margo_id(&self) -> Option<u64> {
        self.0.parse::<u64>().ok()
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for Address {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl From<String> for Address {
    fn from(s: String) -> Self {
        Self::new(s)
    }
}

// ── WorkspaceInfo ────────────────────────────────────────────────────────────

/// Snapshot returned by `monitor.active_workspace.get()`.
#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct WorkspaceInfo {
    pub id: WorkspaceId,
    pub name: String,
}

// ── Geometry helpers ─────────────────────────────────────────────────────────

/// Window position. Upstream calls this `ClientLocation`; we use
/// a more obvious name and keep the upstream alias.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

/// Upstream alias.
pub type ClientLocation = Position;

/// Window dimensions. Upstream calls this `ClientSize`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Dimensions {
    pub width: i32,
    pub height: i32,
}

/// Upstream alias.
pub type ClientSize = Dimensions;

/// Cursor position in global layout coordinates. Upstream type
/// kept verbatim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorPosition {
    pub x: i32,
    pub y: i32,
}

// ── Fullscreen mode ──────────────────────────────────────────────────────────

/// Mirrors `wayle_hyprland::FullscreenMode`. Only the
/// `None` / `Maximize` / `Fullscreen` variants are referenced
/// from the widgets we care about; the rest are kept for
/// upstream-merge cleanliness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FullscreenMode {
    #[default]
    None,
    Maximize,
    Fullscreen,
    MaximizeWithDecorations,
}

// ── Workspace ────────────────────────────────────────────────────────────────

/// A workspace with reactive state. Field set matches
/// `wayle_hyprland::Workspace` so widgets that read
/// `.id` / `.name` / `.monitor` / `.monitor_id` / `.windows`
/// all type-check.
#[derive(Debug, Clone)]
pub struct Workspace {
    pub id: Reactive<WorkspaceId>,
    pub name: Reactive<String>,
    pub monitor: Reactive<String>,
    pub monitor_id: Reactive<Option<MonitorId>>,
    pub windows: Reactive<u16>,
    pub fullscreen: Reactive<bool>,
    pub last_window: Reactive<Option<Address>>,
    pub last_window_title: Reactive<String>,
    pub persistent: Reactive<bool>,
    pub tiled_layout: Reactive<String>,
    /// A visible (not minimized) window on the tag asks for attention.
    pub urgent: Reactive<bool>,
    /// The tag's windows as a proportional map (MargoTags `minimap`).
    pub minimap: Reactive<crate::minimap::TagMinimap>,
}

impl PartialEq for Workspace {
    fn eq(&self, other: &Self) -> bool {
        self.id.get() == other.id.get()
    }
}

// ── Monitor ──────────────────────────────────────────────────────────────────

/// An output. Field set matches `wayle_hyprland::Monitor`.
#[derive(Debug, Clone)]
pub struct Monitor {
    pub id: Reactive<MonitorId>,
    pub name: Reactive<String>,
    pub description: Reactive<String>,
    pub make: Reactive<String>,
    pub model: Reactive<String>,
    pub serial: Reactive<String>,
    /// Mode size in physical pixels (like Hyprland's monitor
    /// `width`/`height`).
    pub width: Reactive<u32>,
    pub height: Reactive<u32>,
    /// Size in layout coordinates — the space `x`/`y` (and window
    /// geometry) are in. Differs from `width`/`height` on scaled or
    /// rotated outputs.
    pub logical_width: Reactive<u32>,
    pub logical_height: Reactive<u32>,
    pub refresh_rate: Reactive<f32>,
    pub x: Reactive<i32>,
    pub y: Reactive<i32>,
    pub active_workspace: Reactive<WorkspaceInfo>,
    pub special_workspace: Reactive<WorkspaceInfo>,
    pub scale: Reactive<f32>,
    pub focused: Reactive<bool>,
    pub dpms_status: Reactive<bool>,
    pub vrr: Reactive<bool>,
}

// ── Client ───────────────────────────────────────────────────────────────────

/// A toplevel window. Field set matches `wayle_hyprland::Client`.
#[derive(Debug, Clone)]
pub struct Client {
    pub address: Reactive<Address>,
    pub mapped: Reactive<bool>,
    pub hidden: Reactive<bool>,
    pub at: Reactive<ClientLocation>,
    pub size: Reactive<ClientSize>,
    pub workspace: Reactive<WorkspaceInfo>,
    pub floating: Reactive<bool>,
    pub monitor: Reactive<MonitorId>,
    pub class: Reactive<String>,
    pub title: Reactive<String>,
    pub initial_class: Reactive<String>,
    pub initial_title: Reactive<String>,
    pub pid: Reactive<ProcessId>,
    pub xwayland: Reactive<bool>,
    pub pinned: Reactive<bool>,
    pub fullscreen: Reactive<FullscreenMode>,
    pub fullscreen_client: Reactive<FullscreenMode>,
    pub over_fullscreen: Reactive<bool>,
    pub grouped: Reactive<Vec<Address>>,
    pub tags: Reactive<Vec<String>>,
    pub swallowing: Reactive<Option<Address>>,
    pub focus_history_id: Reactive<FocusHistoryId>,
    pub inhibiting_idle: Reactive<bool>,
    pub xdg_tag: Reactive<Option<String>>,
    pub xdg_description: Reactive<Option<String>>,
    pub stable_id: Reactive<String>,
}

impl PartialEq for Client {
    fn eq(&self, other: &Self) -> bool {
        self.address.get() == other.address.get()
    }
}

// ── Event stream ─────────────────────────────────────────────────────────────

/// Compositor events. The names mirror Hyprland's event taxonomy
/// (the `*V2` suffix is part of Hyprland's protocol versioning;
/// kept as-is so existing widget `match` arms compile).
#[derive(Debug, Clone)]
pub enum MargoEvent {
    // Workspace lifecycle / focus — all named-field struct variants
    // matching upstream wayle-hyprland 0.2 exactly.
    WorkspaceV2 {
        id: WorkspaceId,
        name: String,
    },
    CreateWorkspaceV2 {
        id: WorkspaceId,
        name: String,
    },
    DestroyWorkspaceV2 {
        id: WorkspaceId,
        name: String,
    },
    MoveWorkspaceV2 {
        id: WorkspaceId,
        name: String,
        monitor: String,
    },
    RenameWorkspace {
        id: WorkspaceId,
        name: String,
    },
    ActiveSpecialV2 {
        id: WorkspaceId,
        name: String,
        monitor: String,
    },

    // Client / focus.
    ActiveWindowV2 {
        address: Address,
    },
    OpenWindow {
        address: Address,
        workspace_name: String,
        class: String,
        title: String,
    },
    CloseWindow {
        address: Address,
    },
    MoveWindowV2 {
        address: Address,
        workspace_id: WorkspaceId,
        workspace_name: String,
    },

    // Monitor hotplug.
    MonitorAddedV2 {
        id: MonitorId,
        name: String,
        description: String,
    },
    MonitorRemovedV2 {
        id: MonitorId,
        name: String,
    },

    /// Catch-all for upstream variants we haven't mirrored.
    #[doc(hidden)]
    Other(String),
}

// ── Service ──────────────────────────────────────────────────────────────────

/// A tiling layout as the focused output reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveLayout {
    /// Canonical index into `state.layouts` (what `mctl layout <N>` takes).
    pub idx: usize,
    /// Layout id, e.g. `"tile"`, `"scroller"`.
    pub name: String,
}

/// The compositor handle the rest of mshell talks to. Created
/// once at startup via [`MargoService::new`] and stashed in
/// a `OnceLock` over in `mshell-services`.
pub struct MargoService {
    pub workspaces: Reactive<Vec<Arc<Workspace>>>,
    pub clients: Reactive<Vec<Arc<Client>>>,
    pub monitors: Reactive<Vec<Arc<Monitor>>>,
    /// The globally focused client, resolved from `state.json`'s
    /// `focused_idx`. `None` when nothing is focused (empty
    /// desktop). This is the authoritative focus signal — the
    /// per-`Client` `focus_history_id` is per-monitor and matched
    /// by app-id, so it can't identify the single focused window.
    pub focused_client: Reactive<Option<Arc<Client>>>,
    /// Human-readable name of the active xkb keyboard layout, mirrored
    /// from state.json's `keyboard_layout` field. Empty until the
    /// compositor has observed a key event. The keyboard-layout bar
    /// pill reads this.
    pub keyboard_layout: Reactive<String>,
    /// Whether the session is locked, mirrored from the state document's
    /// `session_locked` field: `Some(true)` from the compositor's lock
    /// confirmation to unlock. `None` until the first snapshot or when the
    /// running margo predates the field.
    pub session_locked: Reactive<Option<bool>>,
    /// Caps / Num / Scroll lock state, mirrored from the state document's
    /// `lock_keys`. `None` until the first snapshot or when the running
    /// margo predates the field (consumers then fall back to sysfs).
    pub lock_keys: Reactive<Option<RawLockKeys>>,
    /// Active keymode, mirrored from the state document's `keymode`
    /// (`"default"` outside any `setkeymode` mode). `None` until the first
    /// snapshot or when the running margo predates the field. The keymode
    /// pill and the keymode toast read this.
    pub keymode: Reactive<Option<String>>,
    /// The built-in keyboard toggle's state. `None` until the first
    /// snapshot or on a margo without it. The Control Center's Internal
    /// Keyboard tile and its toast read this.
    pub internal_keyboard: Reactive<Option<crate::state_json::RawInternalKeyboard>>,
    /// The touchpad toggle's state (`toggle_touchpad`). `None` until the
    /// first snapshot or on a margo without it; its toast reads this.
    pub touchpad: Reactive<Option<crate::state_json::RawTouchpad>>,
    /// The focused output's scroller strip (columns + viewport), `None`
    /// outside the scroller layout or on a margo that predates the field.
    /// The scroller ribbon pill reads this.
    pub scroller: Reactive<Option<crate::state_json::RawScroller>>,
    /// Every scratchpad window (shown or tucked away), in chip order. Empty
    /// when there are none or the running margo predates the fields. The
    /// scratchpad chips pill reads this.
    pub scratchpads: Reactive<Vec<crate::indicators::ScratchpadChip>>,
    /// The minimized windows, most recently minimized first. Empty when
    /// none (or on a margo without minimize). The Scratchpads pill lists
    /// them as restore chips.
    pub minimized: Reactive<Vec<crate::indicators::MinimizedChip>>,
    /// The windows on the focused output's active tag (visible ones, in
    /// client order). The tag row's optional app icons read this.
    pub active_tag_windows: Reactive<Vec<crate::indicators::TagWindow>>,
    /// Which tags hold visible windows / an urgent one, as bit masks (bit
    /// `n - 1` = tag `n`), change-only: the MargoTags display modes.
    pub tag_masks: Reactive<crate::indicators::TagMasks>,
    /// The focused output's tiling layout. `None` until the first
    /// snapshot, or while the output's `layout_idx` is past the
    /// layouts list (transient during a config reload). The layout
    /// pill and menu watch this instead of polling `get state`.
    pub active_layout: Reactive<Option<ActiveLayout>>,
    /// Diagnostics from the most recent config parse/reload, mirrored
    /// from state.json's `config_errors` field. Empty when the config
    /// is clean. Includes `W004` (duplicate keybind) warnings, which
    /// is what lets the shell react to a keybind conflict introduced
    /// by `mctl reload` — not just one present at shell startup.
    pub config_errors: Reactive<Vec<RawConfigDiagnostic>>,
    /// Names of the outputs an exclusive-fullscreen client currently
    /// covers (margo renders no layer surfaces there, so the bar is not
    /// visible). Bar widgets with animations pause on these outputs.
    pub fullscreen_outputs: Reactive<Vec<String>>,
    /// Diff-driven typed-event channel for the OkShell widget
    /// pattern (`hyprland.events()` consumers). `sync::apply`
    /// computes the diff between two state.json snapshots and
    /// pushes synthetic Hyprland-shaped events here so the
    /// margo_dock / margo_tags / margo_layout watchers light up
    /// the same way they do on Hyprland (where wayle-hyprland
    /// surfaces real IPC events). Without this channel the
    /// widgets sit on `events.next().await` forever — the bar
    /// renders empty on first paint and only "fills in" when
    /// the user toggles another widget through Settings (which
    /// indirectly forces a fresh subscription). 64-slot buffer
    /// matches the upstream lossy semantics.
    pub(crate) event_tx: tokio::sync::broadcast::Sender<MargoEvent>,
}

impl MargoService {
    /// Connect to the running margo compositor.
    ///
    /// Spawns a background tokio task that polls
    /// `$XDG_RUNTIME_DIR/margo/state.json` every 250 ms, projects
    /// the snapshot onto the service's reactive properties, and
    /// notifies subscribers. The task holds only a `Weak` reference
    /// to the service, so it exits cleanly when the last `Arc<Self>`
    /// drops.
    pub async fn new() -> Result<Arc<Self>> {
        let (event_tx, _) = tokio::sync::broadcast::channel(64);
        let service = Arc::new(Self {
            workspaces: Reactive::new(Vec::new()),
            clients: Reactive::new(Vec::new()),
            monitors: Reactive::new(Vec::new()),
            focused_client: Reactive::new(None),
            keyboard_layout: Reactive::new(String::new()),
            session_locked: Reactive::new(None),
            lock_keys: Reactive::new(None),
            keymode: Reactive::new(None),
            internal_keyboard: Reactive::new(None),
            touchpad: Reactive::new(None),
            scroller: Reactive::new(None),
            scratchpads: Reactive::new(Vec::new()),
            minimized: Reactive::new(Vec::new()),
            active_tag_windows: Reactive::new(Vec::new()),
            tag_masks: Reactive::new(Default::default()),
            active_layout: Reactive::new(None),
            config_errors: Reactive::new(Vec::new()),
            fullscreen_outputs: Reactive::new(Vec::new()),
            event_tx,
        });
        // Prime once over the socket (`get state`) so widgets see
        // populated state on the very first paint, not on the first
        // watch frame.
        if let Some(snapshot) = sync::fetch_state_once().await {
            sync::apply_snapshot(&service, &snapshot);
            tracing::info!(
                outputs = snapshot.outputs.len(),
                clients = snapshot.clients.len(),
                "mshell-margo-client: initial state snapshot loaded over IPC socket"
            );
        } else {
            tracing::warn!(
                "mshell-margo-client: margo IPC socket not reachable on startup; bar fills on the first watch frame"
            );
        }
        sync::spawn(&service);
        Ok(service)
    }

    /// Run a compositor command. The upstream API takes raw
    /// Hyprland command strings; we translate the well-known
    /// patterns to `mctl dispatch` invocations and log everything
    /// else as a non-fatal warning.
    ///
    /// Currently handled patterns:
    ///   * `"workspace N"`        → view tag N (1..=9)
    ///   * `"workspace r-1/r+1"`  → tagtoleft / tagtoright
    ///   * `"hl.dsp.focus({ workspace = \"r-1\" })"` (the form
    ///                              mshell-utils emits)
    ///   * Any string starting with `"dispatch "` is shipped to
    ///     `mctl dispatch` verbatim.
    pub async fn dispatch(&self, cmd: &str) -> Result<()> {
        let trimmed = cmd.trim();
        tracing::debug!(cmd = %trimmed, "mshell-margo-client: dispatch");

        // Common upstream shapes → mctl translation.
        let mctl_args: Option<Vec<String>> = if let Some(rest) = trimmed.strip_prefix("workspace ")
        {
            Some(translate_workspace(rest.trim()))
        } else if trimmed.contains("hl.dsp.focus") && trimmed.contains("workspace") {
            // Pattern: `hl.dsp.focus({ workspace = "r-1" })` or
            // `… workspace = "5" …`. Extract the quoted token.
            extract_quoted(trimmed).map(|t| translate_workspace(&t))
        } else {
            trimmed
                .strip_prefix("dispatch ")
                .map(|rest| rest.split_whitespace().map(String::from).collect())
        };

        let Some(args) = mctl_args else {
            tracing::warn!(cmd = %trimmed, "dispatch: unrecognised command, ignoring");
            return Ok(());
        };
        if args.is_empty() {
            return Ok(());
        }

        // Write the `dispatch …` frame straight to margo's IPC socket
        // (the same one `state_json::read` / the `watch state`
        // subscription use) instead of forking an `mctl` process per
        // dispatch from this large-RSS, many-thread shell. The blocking
        // round-trip runs on the blocking pool so it never stalls an
        // async worker; errors are logged, not surfaced (matches the old
        // fire-and-forget behaviour).
        let req = {
            let mut s = String::from("dispatch");
            for a in &args {
                if a.is_empty() {
                    continue;
                }
                s.push(' ');
                s.push_str(a);
            }
            s
        };
        match tokio::task::spawn_blocking(move || state_json::send_dispatch(&req)).await {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => {
                tracing::warn!(error = %e, args = ?args, "dispatch socket write failed");
                Ok(())
            }
            Err(e) => {
                tracing::warn!(error = %e, args = ?args, "dispatch task join failed");
                Ok(())
            }
        }
    }

    /// Snapshot the focused workspace. Served from the reactive store
    /// mirror of margo's `watch state` stream, falling back to a one-shot
    /// socket read before the first push has populated it. (The old
    /// `state.json` file was removed 2026-06-01; the live source is now
    /// the IPC socket.)
    ///
    /// Resolves the active monitor via [`active_monitor_name`]
    /// (which prefers the focused client's monitor over the
    /// top-level `active_output` field) and then looks up the
    /// workspace whose `active_tag_mask` is currently set on that
    /// output.
    pub async fn active_workspace(&self) -> Option<Arc<Workspace>> {
        let name = self.active_monitor_name().await?;
        // Fast path: the focused monitor's active workspace id is mirrored
        // in the store (`Monitor.active_workspace`) — avoid the blocking
        // socket read + full-state parse the fallback does.
        if let Some(ws_id) = self
            .monitors
            .get()
            .iter()
            .find(|m| m.name.get() == name)
            .map(|m| m.active_workspace.get().id)
            && let Some(w) = self
                .workspaces
                .get()
                .into_iter()
                .find(|w| w.id.get() == ws_id && w.monitor.get() == name)
        {
            return Some(w);
        }
        // Cold fallback: read the socket synchronously.
        let ws_id = {
            let state = state_json::read()?;
            let out = state.outputs.iter().find(|o| o.name == name)?;
            state_json::lowest_tag(out.active_tag_mask) as i64
        };
        self.workspaces
            .get()
            .into_iter()
            .find(|w| w.id.get() == ws_id && w.monitor.get() == name)
    }

    /// Best-guess "where is the user looking right now" monitor
    /// connector name. Used by the IPC layer to decide which
    /// per-monitor Frame should host a newly-toggled menu.
    ///
    /// Trusts margo's `active_output` field. margo computes it
    /// last-writer-wins between two input signals (its
    /// `ActiveOutputSource`): a keyboard keybind on the focused
    /// monitor makes it follow keyboard focus; the cursor crossing
    /// into a monitor makes it follow the pointer. Menu-open keybinds
    /// (`spawn mshellctl menu …`) are neutral, so this resolves to
    /// "the monitor the user most recently acted on".
    ///
    /// We do the resolution compositor-side rather than re-deriving it
    /// here: an earlier read-side "prefer the focused client" workaround
    /// fought the compositor (cursor on an empty monitor would still
    /// open menus on the previous monitor). Trust the compositor's
    /// signal; only fall back locally when it's somehow empty.
    pub async fn active_monitor_name(&self) -> Option<String> {
        // Fast path: the focused output is already mirrored into the
        // reactive store by the `watch state` subscription
        // (`Monitor.focused` ← margo's per-output `active`, i.e. its
        // recency-based `active_output`). Resolving it is a zero-I/O store
        // read. This runs on the GTK main thread on every menu open; the
        // old unconditional `state_json::read()` did a blocking socket
        // round-trip (250 ms worst case when margo's loop is busy
        // post-suspend) each time.
        if let Some(name) = self
            .monitors
            .get()
            .iter()
            .find(|m| m.focused.get())
            .map(|m| m.name.get())
        {
            return Some(name);
        }
        // Cold fallback: before the first state push has populated the
        // store, read the socket synchronously (same as before).
        let state = state_json::read()?;
        if !state.active_output.is_empty() {
            return Some(state.active_output);
        }
        // Margo hasn't yet written a non-empty active_output —
        // fall back to the focused client's monitor as a
        // best-effort guess (matches the old startup-race behavior).
        state
            .clients
            .iter()
            .find(|c| c.focused)
            .map(|c| c.monitor.clone())
    }

    /// Snapshot the focused client.
    pub async fn active_window(&self) -> Option<Arc<Client>> {
        // Fast path: the focused client is mirrored into the store by the
        // `watch state` subscription (`sync.rs` sets `focused_client` with
        // a change-guard) — a zero-I/O read, like `active_monitor_name`.
        // The old unconditional `state_json::read()` did a blocking socket
        // round-trip + full-state parse on every call; dock items poll this
        // per item on each refresh.
        if let Some(c) = self.focused_client.get() {
            return Some(c);
        }
        // Cold fallback: before the first state push has populated the
        // store, read the socket synchronously (same as before).
        let address = {
            let state = state_json::read()?;
            let c = state.clients.iter().find(|c| c.focused)?;
            // Mirror sync::client_address — keep both formulas
            // in lockstep (sync.rs comment marks the source-of-truth).
            Address::new(format!("{:04x}{:08x}", c.monitor_idx as u16, c.idx as u32))
        };
        self.clients
            .get()
            .into_iter()
            .find(|c| c.address.get() == address)
    }

    /// Event stream — subscribes to the diff-driven typed events
    /// `sync::apply` emits whenever state.json change produces a
    /// workspace add/remove/move, a client open/close/focus, or a
    /// monitor hotplug. This is the channel OkShell-style widgets
    /// (`spawn_main_watcher` → `let mut events = hyprland.events();`
    /// → `match event { MargoEvent::WorkspaceV2 => … }`) expect.
    /// Lossy: a slow consumer that misses 64+ events gets `Lagged`,
    /// which we silently drop and resume from the next live event —
    /// matches the upstream `wayle_hyprland::events` semantics.
    pub fn events(&self) -> Pin<Box<dyn Stream<Item = MargoEvent> + Send>> {
        let rx = self.event_tx.subscribe();
        Box::pin(
            tokio_stream::wrappers::BroadcastStream::new(rx).filter_map(|r| async move { r.ok() }),
        )
    }
}

/// Translate the workspace argument from a Hyprland dispatch
/// string (`"5"`, `"r-1"`, `"r+1"`) to a mctl dispatch action +
/// args. Returns the args as a string vec so the caller can
/// forward them to `mctl dispatch …`.
fn translate_workspace(arg: &str) -> Vec<String> {
    let arg = arg.trim();
    if arg == "r-1" || arg == "e-1" {
        vec!["viewtoleft".to_string()]
    } else if arg == "r+1" || arg == "e+1" {
        vec!["viewtoright".to_string()]
    } else if let Ok(n) = arg.parse::<u32>() {
        if (1..=9).contains(&n) {
            // mctl dispatch view <bitmask>
            let mask = 1u32 << (n - 1);
            vec!["view".to_string(), mask.to_string()]
        } else {
            tracing::warn!(arg, "workspace number out of margo's 1..=9 range");
            vec![]
        }
    } else {
        tracing::warn!(arg, "workspace arg not recognised");
        vec![]
    }
}

/// Pull the first double-quoted token out of a string.
fn extract_quoted(s: &str) -> Option<String> {
    let start = s.find('"')? + 1;
    let rest = &s[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}
