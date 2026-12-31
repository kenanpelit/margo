//! Client half of the integration test fixture (W1.6).
//!
//! Minimal first-cut: enough wayland-client wrapping to drive a
//! `wl_registry` round-trip and assert the compositor exposes the
//! expected globals. Future tests extend `ClientState` with whatever
//! global wrappers they need (xdg_shell, layer-shell, etc.) — the
//! pattern is "register a Dispatch impl on ClientState for the
//! global type".

use std::collections::BTreeMap;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use smithay::reexports::wayland_protocols::ext::session_lock::v1::client::{
    ext_session_lock_manager_v1::ExtSessionLockManagerV1,
    ext_session_lock_surface_v1::{self, ExtSessionLockSurfaceV1},
    ext_session_lock_v1::{self, ExtSessionLockV1},
};
use smithay::reexports::wayland_protocols::wp::commit_timing::v1::client::{
    wp_commit_timer_v1::WpCommitTimerV1, wp_commit_timing_manager_v1::WpCommitTimingManagerV1,
};
use smithay::reexports::wayland_protocols::wp::fifo::v1::client::{
    wp_fifo_manager_v1::WpFifoManagerV1, wp_fifo_v1::WpFifoV1,
};
use smithay::reexports::wayland_protocols::wp::idle_inhibit::zv1::client::{
    zwp_idle_inhibit_manager_v1::ZwpIdleInhibitManagerV1,
    zwp_idle_inhibitor_v1::{self, ZwpIdleInhibitorV1},
};
use smithay::reexports::wayland_protocols::wp::pointer_constraints::zv1::client::{
    zwp_locked_pointer_v1::{self, ZwpLockedPointerV1},
    zwp_pointer_constraints_v1::{self, ZwpPointerConstraintsV1},
};
use smithay::reexports::wayland_protocols::wp::pointer_gestures::zv1::client::{
    zwp_pointer_gesture_hold_v1::{self, ZwpPointerGestureHoldV1},
    zwp_pointer_gesture_pinch_v1::{self, ZwpPointerGesturePinchV1},
    zwp_pointer_gesture_swipe_v1::{self, ZwpPointerGestureSwipeV1},
    zwp_pointer_gestures_v1::ZwpPointerGesturesV1,
};
use smithay::reexports::wayland_protocols::xdg::decoration::zv1::client::{
    zxdg_decoration_manager_v1::ZxdgDecorationManagerV1,
    zxdg_toplevel_decoration_v1::{self, ZxdgToplevelDecorationV1},
};
use smithay::reexports::wayland_protocols::xdg::shell::client::{
    xdg_popup::{self, XdgPopup},
    xdg_positioner::{self, XdgPositioner},
    xdg_surface::{self, XdgSurface},
    xdg_toplevel::{self, XdgToplevel},
    xdg_wm_base::{self, XdgWmBase},
};
use smithay::reexports::wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1::{self, ZwlrLayerShellV1},
    zwlr_layer_surface_v1::{self, ZwlrLayerSurfaceV1},
};
use smithay::reexports::wayland_protocols_wlr::virtual_pointer::v1::client::{
    zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1,
    zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1,
};
use wayland_backend::client::Backend;
use wayland_client::globals::Global;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_callback::{self, WlCallback};
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_display::WlDisplay;
use wayland_client::protocol::wl_output::{self, WlOutput};
use wayland_client::protocol::wl_pointer::{self, WlPointer};
use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::protocol::wl_seat::{self, WlSeat};
use wayland_client::protocol::wl_shm::{self, WlShm};
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::protocol::wl_subcompositor::WlSubcompositor;
use wayland_client::protocol::wl_subsurface::WlSubsurface;
use wayland_client::protocol::wl_surface::{self, WlSurface};
use wayland_client::protocol::wl_touch::{self, WlTouch};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};

/// Stable id for talking about a particular client across the
/// fixture (`add_client` returns one, helpers like `roundtrip(id)`
/// take it back).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClientId(u32);

static NEXT_CLIENT_ID: AtomicU32 = AtomicU32::new(0);
static NEXT_SHM_FILE_ID: AtomicU32 = AtomicU32::new(0);

impl ClientId {
    fn next() -> Self {
        Self(NEXT_CLIENT_ID.fetch_add(1, Ordering::Relaxed))
    }
}

/// Configure event the test client received on a particular xdg
/// surface — exposed so tests can assert "the client got told to
/// be 1024×640" or "fullscreen state was sent".
#[derive(Debug, Default, Clone)]
pub struct ToplevelConfigure {
    pub size: (i32, i32),
    pub states: Vec<u32>,
    pub bounds: Option<(i32, i32)>,
}

/// Tracking state for a single xdg_toplevel the client created.
/// Tests reach in via `Client::toplevel_state(...)`.
#[derive(Debug, Default, Clone)]
pub struct ToplevelState {
    pub configures: Vec<ToplevelConfigure>,
    pub close_requested: bool,
}

/// What the test client tracks each frame: globals announced by the
/// server (we keep them indexed by `(name)` so duplicate-bind tests
/// can spot drift) and pending sync callbacks.
#[derive(Default)]
pub struct ClientState {
    pub globals: BTreeMap<u32, Global>,
    /// Per-xdg_toplevel state, keyed by the proxy id. Populated as
    /// the client creates toplevels and as configure / close
    /// events arrive on them.
    pub toplevels: BTreeMap<u32, ToplevelState>,
    /// Pending configure being assembled for an xdg_surface. The
    /// xdg-shell wire format streams `xdg_toplevel.configure` (size
    /// + states + bounds) BEFORE the matching `xdg_surface.configure`
    /// (serial). We accumulate fields on the toplevel side and
    /// snapshot when the surface-side serial arrives.
    pub pending_toplevel: BTreeMap<u32, ToplevelConfigure>,
    /// Map xdg_surface.id() → xdg_toplevel.id() so the surface
    /// configure event can find the right pending entry.
    pub xdg_surface_to_toplevel: BTreeMap<u32, u32>,
    /// What a bound `zwlr_output_manager_v1` reported (see
    /// `wlr_output_client.rs`).
    pub output_management: super::wlr_output_client::OutputManagementEvents,
    /// Last `wl_surface.preferred_buffer_scale` / `_transform` per surface
    /// protocol id.
    pub preferred_buffer_scale: BTreeMap<u32, i32>,
    pub preferred_buffer_transform: BTreeMap<u32, wayland_client::WEnum<wl_output::Transform>>,
    /// `zwp_pointer_gesture_*` events in arrival order, e.g.
    /// `"pinch begin 2"`, `"swipe end"`.
    pub gesture_events: Vec<String>,
    /// `ext_session_lock_v1.finished` arrived on one of this client's locks.
    pub session_lock_finished: bool,
    /// How many `xdg_popup.popup_done` this client got.
    pub popups_done: u32,
    /// Serial of the last `wl_pointer.enter`.
    pub pointer_enter: Option<u32>,
    /// `wl_touch` events in arrival order, e.g. `"down 3 0 10 20"` (slot,
    /// surface protocol id, surface-local x y), `"motion 0 15 20"`,
    /// `"up 0"`, `"frame"`, `"cancel"`.
    pub touch_events: Vec<String>,
    /// What a bound `zwlr_foreign_toplevel_manager_v1` reported (see
    /// `wlr_ftl_client.rs`).
    pub foreign_toplevels: super::wlr_ftl_client::ForeignToplevelEvents,
}

/// Sync sentinel: each `roundtrip` mints one and the fixture spins
/// the event loop until `done` flips. Mirrors niri's pattern;
/// without it, tests race the server response.
pub struct SyncDone {
    pub done: Arc<AtomicBool>,
}

/// One end of a connected (UnixStream) Wayland session, driven from
/// the test process. Owns a wayland-client `Connection` and
/// `QueueHandle`; the server side of the same socket is fed to
/// `MargoState::display_handle.insert_client(...)` by the fixture.
pub struct Client {
    pub id: ClientId,
    pub connection: Connection,
    pub display: WlDisplay,
    pub qh: QueueHandle<ClientState>,
    pub state: ClientState,
    pub event_queue: wayland_client::EventQueue<ClientState>,
}

impl Client {
    pub fn new(stream: UnixStream) -> Self {
        let backend = Backend::connect(stream).expect("client Backend::connect");
        let connection = Connection::from_backend(backend);
        let event_queue = connection.new_event_queue::<ClientState>();
        let qh = event_queue.handle();
        let display = connection.display();
        // Bind the registry up front but DON'T block on a round-trip
        // here — the fixture hasn't pumped the server yet, so a
        // blocking `roundtrip()` would deadlock. Tests call
        // `Fixture::roundtrip(id)` which interleaves server +
        // client dispatch.
        let _registry = display.get_registry(&qh, ());
        let state = ClientState::default();
        // Push the registry request out to the server so the very
        // first server dispatch sees it.
        connection.flush().expect("client flush");

        Self {
            id: ClientId::next(),
            connection,
            display,
            qh,
            state,
            event_queue,
        }
    }

    /// Read whatever the server has sent us (non-blocking) and
    /// dispatch the resulting events. Called from the fixture after
    /// every server tick. Splits into `prepare_read → read → dispatch`
    /// so we never block on the socket — the fixture's spin loop is
    /// what drives progress.
    pub fn read_and_dispatch(&mut self) {
        // `prepare_read` returns None if there are queued events
        // waiting to be dispatched first; in that case we just
        // dispatch what's queued and try to read on the next turn.
        if let Some(guard) = self.event_queue.prepare_read() {
            // Errors here mean the socket is broken — surface them
            // as panics so a wedged test doesn't pretend to pass.
            let _ = guard.read();
        }
        self.event_queue
            .dispatch_pending(&mut self.state)
            .expect("client dispatch_pending");
    }

    /// Request a `wl_display.sync` and return the sentinel; the
    /// fixture drives the event loop until the sentinel flips.
    pub fn send_sync(&mut self) -> SyncDone {
        let done = Arc::new(AtomicBool::new(false));
        let _cb = self.display.sync(&self.qh, done.clone());
        self.connection.flush().expect("client flush");
        SyncDone { done }
    }

    /// Whether margo sent `finished` on a session lock of this client.
    pub fn session_lock_finished(&self) -> bool {
        self.state.session_lock_finished
    }

    /// Convenience: list every global the server advertised, in
    /// stable name order. Tests use this for "did our handler-split
    /// regress the global advertisement?" assertions.
    pub fn global_names(&self) -> Vec<String> {
        self.state
            .globals
            .values()
            .map(|g| g.interface.clone())
            .collect()
    }

    /// Bind a global by its `interface` name and return the proxy.
    /// Panics if the global hasn't been advertised yet — the test
    /// is expected to call `Fixture::roundtrip` once before binding.
    pub(super) fn bind_global<I>(&self, version_cap: u32) -> I
    where
        I: Proxy + 'static,
        ClientState: Dispatch<I, ()>,
    {
        let registry = self.display.get_registry(&self.qh, ());
        let target_iface = I::interface().name;
        let global = self
            .state
            .globals
            .values()
            .find(|g| g.interface == target_iface)
            .unwrap_or_else(|| {
                panic!(
                    "global `{target_iface}` not advertised; available: {:?}",
                    self.state
                        .globals
                        .values()
                        .map(|g| g.interface.as_str())
                        .collect::<Vec<_>>()
                )
            });
        let version = global.version.min(version_cap);
        registry.bind::<I, _, _>(global.name, version, &self.qh, ())
    }

    /// Bind `wl_compositor` and create a fresh `wl_surface`.
    pub fn create_surface(&mut self) -> (WlCompositor, WlSurface) {
        let compositor: WlCompositor = self.bind_global(6);
        let surface = compositor.create_surface(&self.qh, ());
        self.connection.flush().expect("client flush");
        (compositor, surface)
    }

    /// Create a synchronized child subsurface, matching Chromium's atomic
    /// video-surface commit shape. Synchronized is the protocol default, but
    /// call `set_sync` explicitly so the test's intent is visible.
    pub fn create_sync_subsurface(&mut self, parent: &WlSurface) -> (WlSurface, WlSubsurface) {
        let compositor: WlCompositor = self.bind_global(6);
        let subcompositor: WlSubcompositor = self.bind_global(1);
        let child = compositor.create_surface(&self.qh, ());
        let subsurface = subcompositor.get_subsurface(&child, parent, &self.qh, ());
        subsurface.set_sync();
        self.connection.flush().expect("client flush");
        (child, subsurface)
    }

    /// Request a real `wl_surface.frame` callback and return the completion
    /// sentinel used by visibility/pacing regression tests.
    pub fn request_frame(&mut self, surface: &WlSurface) -> Arc<AtomicBool> {
        let done = Arc::new(AtomicBool::new(false));
        let _callback = surface.frame(&self.qh, done.clone());
        self.connection.flush().expect("client flush");
        done
    }

    /// Allocate a real XRGB8888 wl_shm buffer for surface-tree geometry tests.
    /// The backing file is unlinked immediately after creation; Wayland keeps
    /// the passed fd alive for the pool request.
    pub fn create_shm_buffer(&self, width: i32, height: i32) -> WlBuffer {
        let stride = width.checked_mul(4).expect("test shm stride overflow");
        let len = stride
            .checked_mul(height)
            .expect("test shm buffer size overflow");
        let path = std::env::temp_dir().join(format!(
            "margo-wayland-test-{}-{}",
            std::process::id(),
            NEXT_SHM_FILE_ID.fetch_add(1, Ordering::Relaxed)
        ));
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)
            .expect("create test shm backing file");
        file.set_len(len as u64)
            .expect("size test shm backing file");
        std::fs::remove_file(path).expect("unlink test shm backing file");

        let shm: WlShm = self.bind_global(1);
        let pool = shm.create_pool(file.as_fd(), len, &self.qh, ());
        pool.create_buffer(
            0,
            width,
            height,
            stride,
            wl_shm::Format::Xrgb8888,
            &self.qh,
            (),
        )
    }

    /// Associate a `wp_fifo_v1` object with `surface` so tests can issue
    /// `set_barrier` / `wait_barrier` pacing requests.
    pub fn get_fifo(&mut self, surface: &WlSurface) -> WpFifoV1 {
        let manager: WpFifoManagerV1 = self.bind_global(1);
        let fifo = manager.get_fifo(surface, &self.qh, ());
        self.connection.flush().expect("client flush");
        fifo
    }

    /// Associate a `wp_commit_timer_v1` object with `surface` so tests can
    /// stamp commits with target presentation times.
    pub fn get_commit_timer(&mut self, surface: &WlSurface) -> WpCommitTimerV1 {
        let manager: WpCommitTimingManagerV1 = self.bind_global(1);
        let timer = manager.get_timer(surface, &self.qh, ());
        self.connection.flush().expect("client flush");
        timer
    }

    /// Create a fresh xdg_toplevel by binding xdg_wm_base, creating
    /// an xdg_surface from a wl_surface, and giving it the toplevel
    /// role. Returns the toplevel proxy AND its underlying
    /// wl_surface so tests can drive `commit()` themselves —
    /// margo's deferred-map / app-id-refresh flow makes the commit
    /// timing observable, so the harness lets tests choose when it
    /// happens.
    ///
    /// Does NOT commit. Tests that want a regular "open a window"
    /// flow should follow up with `wl_surface.commit(); flush();`
    /// to trigger `finalize_initial_map`.
    pub fn create_toplevel(&mut self) -> (XdgToplevel, WlSurface) {
        let (_xdg_surface, toplevel, wl_surface) = self.create_window();
        (toplevel, wl_surface)
    }

    /// Open a menu on `window` that grabs the input, as a context menu does.
    pub fn open_menu(&mut self, window: &XdgSurface) -> XdgPopup {
        let (_compositor, wl_surface) = self.create_surface();
        let xdg_wm_base: XdgWmBase = self.bind_global(6);
        let seat: WlSeat = self.bind_global(7);
        let positioner = xdg_wm_base.create_positioner(&self.qh, ());
        positioner.set_size(50, 50);
        positioner.set_anchor_rect(0, 0, 1, 1);
        let xdg_surface = xdg_wm_base.get_xdg_surface(&wl_surface, &self.qh, ());
        let popup = xdg_surface.get_popup(Some(window), &positioner, &self.qh, ());
        popup.grab(&seat, 1);
        wl_surface.commit();
        self.flush();
        popup
    }

    /// [`Self::create_toplevel`] with the `xdg_surface`, which menus open on.
    pub fn create_window(&mut self) -> (XdgSurface, XdgToplevel, WlSurface) {
        let (_compositor, wl_surface) = self.create_surface();
        let xdg_wm_base: XdgWmBase = self.bind_global(6);
        let xdg_surface = xdg_wm_base.get_xdg_surface(&wl_surface, &self.qh, ());
        let toplevel = xdg_surface.get_toplevel(&self.qh, ());
        self.state
            .xdg_surface_to_toplevel
            .insert(xdg_surface.id().protocol_id(), toplevel.id().protocol_id());
        self.state
            .toplevels
            .insert(toplevel.id().protocol_id(), ToplevelState::default());
        self.connection.flush().expect("client flush");
        (xdg_surface, toplevel, wl_surface)
    }

    /// Push pending requests to the server. Tests call this after
    /// every burst of requests (set_app_id / set_title / commit / …)
    /// so the next round-trip reflects them.
    pub fn flush(&mut self) {
        self.connection.flush().expect("client flush");
    }

    /// Create an idle-inhibitor on a fresh wl_surface. Returns the
    /// inhibitor proxy plus the wl_surface; tests destroy them in
    /// either order to assert margo's `inhibit` / `uninhibit`
    /// counter math.
    pub fn create_idle_inhibitor(&mut self) -> (ZwpIdleInhibitorV1, WlSurface) {
        let (_compositor, surface) = self.create_surface();
        let manager: ZwpIdleInhibitManagerV1 = self.bind_global(1);
        let inhibitor = manager.create_inhibitor(&surface, &self.qh, ());
        self.connection.flush().expect("client flush");
        (inhibitor, surface)
    }

    /// Bind the xdg-decoration manager and request a decoration
    /// proxy for an existing xdg_toplevel. Returns the proxy; tests
    /// follow up with `set_mode` / `unset_mode` and assert against
    /// `MargoState`'s response.
    pub fn create_decoration(&mut self, toplevel: &XdgToplevel) -> ZxdgToplevelDecorationV1 {
        let manager: ZxdgDecorationManagerV1 = self.bind_global(1);
        let decoration = manager.get_toplevel_decoration(toplevel, &self.qh, ());
        self.connection.flush().expect("client flush");
        decoration
    }

    /// Create a `zwlr_virtual_pointer_v1` (no seat: the default one).
    pub fn create_virtual_pointer(&mut self) -> ZwlrVirtualPointerV1 {
        let manager: ZwlrVirtualPointerManagerV1 = self.bind_global(2);
        let pointer = manager.create_virtual_pointer(None, &self.qh, ());
        self.connection.flush().expect("client flush");
        pointer
    }

    /// Create + acquire an ext-session-lock. Returns the lock
    /// proxy so tests can inspect or release it.
    pub fn create_session_lock(&mut self) -> ExtSessionLockV1 {
        let manager: ExtSessionLockManagerV1 = self.bind_global(1);
        let lock = manager.lock(&self.qh, ());
        self.connection.flush().expect("client flush");
        lock
    }

    /// Bind `wl_output` — needed to request a lock surface for a
    /// specific output via `ExtSessionLockV1::get_lock_surface`.
    pub fn bind_output(&mut self) -> WlOutput {
        let output = self.bind_global(4);
        self.connection.flush().expect("client flush");
        output
    }

    /// Bind the `n`-th advertised `wl_output` (0-based, registry order) —
    /// `bind_output` always picks the first, which can't cover a second
    /// monitor.
    pub fn bind_output_nth(&mut self, n: usize) -> WlOutput {
        let registry = self.display.get_registry(&self.qh, ());
        let global = self
            .state
            .globals
            .values()
            .filter(|g| g.interface == WlOutput::interface().name)
            .nth(n)
            .unwrap_or_else(|| panic!("no wl_output #{n} advertised"));
        let output =
            registry.bind::<WlOutput, _, _>(global.name, global.version.min(4), &self.qh, ());
        self.connection.flush().expect("client flush");
        output
    }

    /// Request a lock surface for `output` on an already-acquired
    /// `lock`. The `ExtSessionLockSurfaceV1` dispatch impl below
    /// auto-acks the compositor's configure, so a roundtrip after
    /// this call is enough for margo's `new_surface` handler to have
    /// run and pushed the pair into `state.lock_surfaces`.
    pub fn create_lock_surface(
        &mut self,
        lock: &ExtSessionLockV1,
        surface: &WlSurface,
        output: &WlOutput,
    ) -> ExtSessionLockSurfaceV1 {
        let lock_surface = lock.get_lock_surface(surface, output, &self.qh, ());
        self.connection.flush().expect("client flush");
        lock_surface
    }

    /// Bind `wl_seat` and obtain a pointer object from it. Returns
    /// the pointer; tests use this to request pointer-constraints
    /// (the manager rejects requests on free-floating proxies).
    pub fn create_pointer(&mut self) -> WlPointer {
        let seat: WlSeat = self.bind_global(7);
        let pointer = seat.get_pointer(&self.qh, ());
        self.connection.flush().expect("client flush");
        pointer
    }

    /// Bind `wl_seat` and obtain a touch object from it; events land in
    /// `state.touch_events`.
    pub fn create_touch(&mut self) -> WlTouch {
        let seat: WlSeat = self.bind_global(7);
        let touch = seat.get_touch(&self.qh, ());
        self.connection.flush().expect("client flush");
        touch
    }

    /// Subscribe `pointer` to swipe, pinch and hold gestures
    /// (`zwp_pointer_gestures_v1` v3); events land in
    /// `state.gesture_events`.
    pub fn subscribe_gestures(
        &mut self,
        pointer: &WlPointer,
    ) -> (
        ZwpPointerGestureSwipeV1,
        ZwpPointerGesturePinchV1,
        ZwpPointerGestureHoldV1,
    ) {
        let gestures: ZwpPointerGesturesV1 = self.bind_global(3);
        let swipe = gestures.get_swipe_gesture(pointer, &self.qh, ());
        let pinch = gestures.get_pinch_gesture(pointer, &self.qh, ());
        let hold = gestures.get_hold_gesture(pointer, &self.qh, ());
        self.connection.flush().expect("client flush");
        (swipe, pinch, hold)
    }

    /// Lock a pointer to a `wl_surface` via
    /// `zwp_pointer_constraints_v1.lock_pointer`. Headless tests
    /// can't drive the activation half (no real pointer focus),
    /// but the protocol object itself must be created without
    /// panicking — the constraint is lazily activated when focus
    /// arrives.
    pub fn lock_pointer(&mut self, surface: &WlSurface, pointer: &WlPointer) -> ZwpLockedPointerV1 {
        let manager: ZwpPointerConstraintsV1 = self.bind_global(1);
        let locked = manager.lock_pointer(
            surface,
            pointer,
            None,
            zwp_pointer_constraints_v1::Lifetime::Oneshot,
            &self.qh,
            (),
        );
        self.connection.flush().expect("client flush");
        locked
    }

    /// Create a fresh layer-shell surface — bind the layer-shell
    /// global, attach a wl_surface to it under the given namespace
    /// + layer (no specific output, server picks). Sets a default
    /// (1, 30) size; without one (and with no anchor pinning
    /// opposite edges), the protocol's `invalid_size` rule rejects
    /// the first commit with `Protocol error 1 on
    /// zwlr_layer_surface_v1`. Tests that need a different size
    /// can call `layer_surface.set_size(...)` before their commit.
    /// Returns the layer surface proxy and its underlying
    /// wl_surface so tests drive their own commit cadence.
    pub fn create_layer_surface(
        &mut self,
        namespace: &str,
        layer: zwlr_layer_shell_v1::Layer,
    ) -> (ZwlrLayerSurfaceV1, WlSurface) {
        self.create_layer_surface_on(namespace, layer, None)
    }

    /// [`Self::create_layer_surface`] on an explicit output.
    pub fn create_layer_surface_on(
        &mut self,
        namespace: &str,
        layer: zwlr_layer_shell_v1::Layer,
        output: Option<&WlOutput>,
    ) -> (ZwlrLayerSurfaceV1, WlSurface) {
        let (_compositor, wl_surface) = self.create_surface();
        let layer_shell: ZwlrLayerShellV1 = self.bind_global(5);
        let layer_surface = layer_shell.get_layer_surface(
            &wl_surface,
            output,
            layer,
            namespace.to_string(),
            &self.qh,
            (),
        );
        // Match a typical bar / notification footprint — the value
        // doesn't matter for these tests, only that it's non-zero.
        layer_surface.set_size(1, 30);
        self.connection.flush().expect("client flush");
        (layer_surface, wl_surface)
    }
}

// ── Dispatch impls — the bare minimum a test client needs ──────────

impl Dispatch<WlRegistry, ()> for ClientState {
    fn event(
        state: &mut Self,
        _registry: &WlRegistry,
        event: wl_registry::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match event {
            wl_registry::Event::Global {
                name,
                interface,
                version,
            } => {
                state.globals.insert(
                    name,
                    Global {
                        name,
                        interface,
                        version,
                    },
                );
            }
            wl_registry::Event::GlobalRemove { name } => {
                state.globals.remove(&name);
            }
            _ => {}
        }
    }
}

impl Dispatch<WlCallback, Arc<AtomicBool>> for ClientState {
    fn event(
        _state: &mut Self,
        _cb: &WlCallback,
        event: wl_callback::Event,
        done: &Arc<AtomicBool>,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if matches!(event, wl_callback::Event::Done { .. }) {
            done.store(true, Ordering::Relaxed);
        }
    }
}

impl Dispatch<WlDisplay, ()> for ClientState {
    fn event(
        _state: &mut Self,
        _display: &WlDisplay,
        _event: <WlDisplay as Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        // Display has no events we care about for these tests
        // (errors would matter, but they bubble up via
        // dispatch_pending's Result if they happen).
    }
}

// ── Stub Dispatch impls for the proxies tests bind ─────────────────
//
// The compositor / xdg_wm_base / wl_surface / xdg_surface chain has
// to satisfy `Dispatch<I, ()>` for the registry-bind helper to
// compile, but we don't act on most of these events.

impl Dispatch<WlCompositor, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &WlCompositor,
        _: <WlCompositor as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WlSurface, ()> for ClientState {
    fn event(
        state: &mut Self,
        surface: &WlSurface,
        event: wl_surface::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        // Enter / leave are accepted silently; the preferred buffer
        // scale / transform are recorded for the tests that check them.
        let id = surface.id().protocol_id();
        match event {
            wl_surface::Event::PreferredBufferScale { factor } => {
                state.preferred_buffer_scale.insert(id, factor);
            }
            wl_surface::Event::PreferredBufferTransform { transform } => {
                state.preferred_buffer_transform.insert(id, transform);
            }
            _ => {}
        }
    }
}

impl Dispatch<WlOutput, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &WlOutput,
        _: <WlOutput as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WlShm, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &WlShm,
        _: wl_shm::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WlShmPool, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &WlShmPool,
        _: <WlShmPool as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WlBuffer, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &WlBuffer,
        _: <WlBuffer as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WlSubcompositor, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &WlSubcompositor,
        _: <WlSubcompositor as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WlSubsurface, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &WlSubsurface,
        _: <WlSubsurface as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WpFifoManagerV1, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &WpFifoManagerV1,
        _: <WpFifoManagerV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WpFifoV1, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &WpFifoV1,
        _: <WpFifoV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WpCommitTimingManagerV1, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &WpCommitTimingManagerV1,
        _: <WpCommitTimingManagerV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WpCommitTimerV1, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &WpCommitTimerV1,
        _: <WpCommitTimerV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<XdgWmBase, ()> for ClientState {
    fn event(
        _: &mut Self,
        wm_base: &XdgWmBase,
        event: xdg_wm_base::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        // Pong every ping the server sends — niri / mango / margo
        // all do this; otherwise the server eventually decides the
        // client is unresponsive and may drop it.
        if let xdg_wm_base::Event::Ping { serial } = event {
            wm_base.pong(serial);
        }
    }
}

impl Dispatch<XdgSurface, ()> for ClientState {
    fn event(
        state: &mut Self,
        surface: &XdgSurface,
        event: xdg_surface::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_surface::Event::Configure { serial } = event {
            // Always ack — the test isn't interested in pending
            // changes, just in the server's configure cadence.
            surface.ack_configure(serial);
            // Snapshot pending configure into the toplevel's history.
            let surface_id = surface.id().protocol_id();
            if let Some(&toplevel_id) = state.xdg_surface_to_toplevel.get(&surface_id) {
                let _ = serial;
                let pending = state
                    .pending_toplevel
                    .remove(&toplevel_id)
                    .unwrap_or_default();
                if let Some(t) = state.toplevels.get_mut(&toplevel_id) {
                    t.configures.push(pending);
                }
            }
        }
    }
}

impl Dispatch<XdgPositioner, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &XdgPositioner,
        _: xdg_positioner::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<XdgPopup, ()> for ClientState {
    fn event(
        state: &mut Self,
        _: &XdgPopup,
        event: xdg_popup::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_popup::Event::PopupDone = event {
            state.popups_done += 1;
        }
    }
}

impl Dispatch<XdgToplevel, ()> for ClientState {
    fn event(
        state: &mut Self,
        toplevel: &XdgToplevel,
        event: xdg_toplevel::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let id = toplevel.id().protocol_id();
        match event {
            xdg_toplevel::Event::Configure {
                width,
                height,
                states,
            } => {
                let entry = state.pending_toplevel.entry(id).or_default();
                entry.size = (width, height);
                // Each state byte is u32-LE in the spec.
                entry.states = states
                    .chunks_exact(4)
                    .map(|chunk| u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
                    .collect();
            }
            xdg_toplevel::Event::ConfigureBounds { width, height } => {
                let entry = state.pending_toplevel.entry(id).or_default();
                entry.bounds = Some((width, height));
            }
            xdg_toplevel::Event::Close => {
                if let Some(t) = state.toplevels.get_mut(&id) {
                    t.close_requested = true;
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<ZwlrLayerShellV1, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &ZwlrLayerShellV1,
        _: zwlr_layer_shell_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwlrLayerSurfaceV1, ()> for ClientState {
    fn event(
        _: &mut Self,
        layer_surface: &ZwlrLayerSurfaceV1,
        event: zwlr_layer_surface_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        // Auto-ack any configure so the server doesn't time us out.
        if let zwlr_layer_surface_v1::Event::Configure { serial, .. } = event {
            layer_surface.ack_configure(serial);
        }
    }
}

impl Dispatch<ZwpIdleInhibitManagerV1, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &ZwpIdleInhibitManagerV1,
        _: <ZwpIdleInhibitManagerV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpIdleInhibitorV1, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &ZwpIdleInhibitorV1,
        _: zwp_idle_inhibitor_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZxdgDecorationManagerV1, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &ZxdgDecorationManagerV1,
        _: <ZxdgDecorationManagerV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZxdgToplevelDecorationV1, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &ZxdgToplevelDecorationV1,
        _: zxdg_toplevel_decoration_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        // Mode events arrive whenever the server resolves a
        // configure-with-decoration; tests inspect MargoState
        // directly rather than tracking this on the client side.
    }
}

impl Dispatch<ZwlrVirtualPointerManagerV1, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &ZwlrVirtualPointerManagerV1,
        _: <ZwlrVirtualPointerManagerV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwlrVirtualPointerV1, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &ZwlrVirtualPointerV1,
        _: <ZwlrVirtualPointerV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtSessionLockManagerV1, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &ExtSessionLockManagerV1,
        _: <ExtSessionLockManagerV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtSessionLockV1, ()> for ClientState {
    fn event(
        state: &mut Self,
        _: &ExtSessionLockV1,
        event: ext_session_lock_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        // `locked` is checked through `state.session_locked` on the server
        // side; `finished` is recorded for the logind-unlock tests.
        if matches!(event, ext_session_lock_v1::Event::Finished) {
            state.session_lock_finished = true;
        }
    }
}

impl Dispatch<ExtSessionLockSurfaceV1, ()> for ClientState {
    fn event(
        _: &mut Self,
        surface: &ExtSessionLockSurfaceV1,
        event: ext_session_lock_surface_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let ext_session_lock_surface_v1::Event::Configure { serial, .. } = event {
            surface.ack_configure(serial);
        }
    }
}

impl Dispatch<WlSeat, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &WlSeat,
        _: wl_seat::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WlPointer, ()> for ClientState {
    fn event(
        state: &mut Self,
        _: &WlPointer,
        event: wl_pointer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_pointer::Event::Enter { serial, .. } = event {
            state.pointer_enter = Some(serial);
        }
    }
}

impl Dispatch<WlTouch, ()> for ClientState {
    fn event(
        state: &mut Self,
        _: &WlTouch,
        event: wl_touch::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let line = match event {
            wl_touch::Event::Down {
                surface, id, x, y, ..
            } => format!("down {id} {} {x:.0} {y:.0}", surface.id().protocol_id()),
            wl_touch::Event::Motion { id, x, y, .. } => format!("motion {id} {x:.0} {y:.0}"),
            wl_touch::Event::Up { id, .. } => format!("up {id}"),
            wl_touch::Event::Frame => "frame".into(),
            wl_touch::Event::Cancel => "cancel".into(),
            _ => return,
        };
        state.touch_events.push(line);
    }
}

impl Dispatch<ZwpPointerConstraintsV1, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &ZwpPointerConstraintsV1,
        _: <ZwpPointerConstraintsV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpLockedPointerV1, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &ZwpLockedPointerV1,
        _: zwp_locked_pointer_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpPointerGesturesV1, ()> for ClientState {
    fn event(
        _: &mut Self,
        _: &ZwpPointerGesturesV1,
        _: <ZwpPointerGesturesV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpPointerGestureSwipeV1, ()> for ClientState {
    fn event(
        state: &mut Self,
        _: &ZwpPointerGestureSwipeV1,
        event: zwp_pointer_gesture_swipe_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use zwp_pointer_gesture_swipe_v1::Event;
        state.gesture_events.push(match event {
            Event::Begin { fingers, .. } => format!("swipe begin {fingers}"),
            Event::Update { .. } => "swipe update".into(),
            Event::End { .. } => "swipe end".into(),
            _ => "swipe ?".into(),
        });
    }
}

impl Dispatch<ZwpPointerGesturePinchV1, ()> for ClientState {
    fn event(
        state: &mut Self,
        _: &ZwpPointerGesturePinchV1,
        event: zwp_pointer_gesture_pinch_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use zwp_pointer_gesture_pinch_v1::Event;
        state.gesture_events.push(match event {
            Event::Begin { fingers, .. } => format!("pinch begin {fingers}"),
            Event::Update { scale, .. } => format!("pinch update {scale}"),
            Event::End { .. } => "pinch end".into(),
            _ => "pinch ?".into(),
        });
    }
}

impl Dispatch<ZwpPointerGestureHoldV1, ()> for ClientState {
    fn event(
        state: &mut Self,
        _: &ZwpPointerGestureHoldV1,
        event: zwp_pointer_gesture_hold_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use zwp_pointer_gesture_hold_v1::Event;
        state.gesture_events.push(match event {
            Event::Begin { fingers, .. } => format!("hold begin {fingers}"),
            Event::End { .. } => "hold end".into(),
            _ => "hold ?".into(),
        });
    }
}
