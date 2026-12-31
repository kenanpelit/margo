//! Top-level integration test fixture (W1.6).
//!
//! Drives a [`super::server::Server`] (real `MargoState`) and zero
//! or more [`super::client::Client`]s connected over `UnixStream`
//! pairs. Tests use the helper API:
//!
//! ```ignore
//! let mut fx = Fixture::new();
//! let id = fx.add_client();
//! fx.roundtrip(id);
//! assert!(fx.client(id).global_names().contains(&"wl_compositor".into()));
//! ```
//!
//! # Why this isn't a unit test
//!
//! Unit-testing the protocol handlers in isolation tells you they
//! compile. Driving them through a real Wayland connection — where
//! `wl_registry.bind`, `wl_display.sync`, and the server-side
//! dispatch order all matter — tells you they *work together*. niri
//! ships ~5,280 snapshot fixtures *and* a fixture harness like this
//! because the two catch different classes of bug. Margo had only
//! the snapshot half until W1.6.
//!
//! # Synchronisation model
//!
//! A naive `dispatch()` once isn't enough: client requests are read
//! into the server, but server responses (configure events,
//! global-bind acks) sit in the server's send buffer until
//! `flush_clients()`. The client then has to dispatch its own
//! events to observe them. `roundtrip(id)` does this: it sends a
//! `wl_display.sync`, then loops `server.dispatch()` +
//! `client.dispatch_pending()` until the sync `done` event arrives
//! on the client.

use std::os::unix::net::UnixStream;
use std::sync::Arc;

use margo_config::Config;
use smithay::output::{Mode as OutputMode, Output, PhysicalProperties, Subpixel};

use super::client::{Client, ClientId};
use super::server::Server;
use crate::layout::{LayoutId, Pertag, Rect};
use crate::state::{MargoClientData, MargoMonitor};

pub struct Fixture {
    pub server: Server,
    pub clients: Vec<Client>,
}

impl Fixture {
    pub fn new() -> Self {
        Self::with_config(Config::default())
    }

    pub fn with_config(config: Config) -> Self {
        Self {
            server: Server::new(config),
            clients: Vec::new(),
        }
    }

    pub fn dispatch(&mut self) {
        self.server.dispatch();
        for client in &mut self.clients {
            client.read_and_dispatch();
        }
    }

    /// Convenience: `add_output_full(name, size, gamma_size: 0)`.
    pub fn add_output(&mut self, name: &str, size: (i32, i32)) {
        self.add_output_full(name, size, 0);
    }

    /// Synthesize a headless `Output` and the matching
    /// `MargoMonitor` slot. Skips the DRM / GBM / GammaProps
    /// plumbing that the udev backend builds in `setup_connector`
    /// — tests can probe layout / layer-shell / output-placement
    /// logic without a real GPU.
    ///
    /// `(width, height)` is the mode size; scale is 1.0 and the
    /// transform normal, so it is also the logical size. Tests that
    /// need a scaled or rotated output apply it through
    /// `apply_output_pending` (see `tests/logical_output_area.rs`),
    /// which keeps `monitor_area` logical. Outputs
    /// land left-to-right based on the cumulative width already in
    /// `state.space`, mirroring the udev backend's default layout.
    /// `gamma_size` of 0 disables gamma control on this output;
    /// pass a non-zero value (typical real DRM output: 256 / 1024)
    /// when testing the gamma-control handler — the headless
    /// harness can't run a real DRM atomic, but margo's protocol
    /// surface only checks the size to decide whether to advertise
    /// the per-output capability.
    pub fn add_output_full(&mut self, name: &str, size: (i32, i32), gamma_size: u32) {
        let state = &mut self.server.state;
        let (w, h) = size;
        let output = Output::new(
            name.to_string(),
            PhysicalProperties {
                size: (w, h).into(),
                subpixel: Subpixel::Unknown,
                make: "test".into(),
                model: "test".into(),
                serial_number: name.to_string(),
            },
        );
        let mode = OutputMode {
            size: (w, h).into(),
            refresh: 60_000,
        };
        state.advertise_output(&output);
        // Place the new output to the right of every existing one,
        // same as the udev path's fallback positioning.
        let position_x: i32 = state
            .space
            .outputs()
            .filter_map(|o| state.space.output_geometry(o).map(|g| g.size.w))
            .sum();
        output.change_current_state(
            Some(mode),
            Some(smithay::utils::Transform::Normal),
            Some(smithay::output::Scale::Fractional(1.0)),
            Some((position_x, 0).into()),
        );
        output.set_preferred(mode);
        state.space.map_output(&output, (position_x, 0));

        let monitor_area = Rect {
            x: position_x,
            y: 0,
            width: w,
            height: h,
        };
        let pertag = Pertag::new(LayoutId::Tile, 0.55, 1);
        state.monitors.push(MargoMonitor {
            name: name.to_string(),
            output,
            monitor_area,
            work_area: monitor_area,
            seltags: 0,
            tagset: [1, 1],
            gappih: state.config.gappih as i32,
            gappiv: state.config.gappiv as i32,
            gappoh: state.config.gappoh as i32,
            gappov: state.config.gappov as i32,
            pertag,
            selected: None,
            prev_selected: None,
            is_overview: false,
            overview_backup_tagset: 1,
            minimap_visible: false,
            enabled: true,
            gamma_size,
            focus_history: std::collections::VecDeque::new(),
            visible_clients: 0,
            visible_tiled: 0,
            vrr_override: None,
            vrr_capable: false,
            vrr_active: false,
        });
        let mon_idx = state.monitors.len() - 1;
        state.apply_tag_rules_to_monitor(mon_idx);
    }

    /// Attach a keyboard to the seat with a default XKB layout.
    ///
    /// `MargoState::new` deliberately doesn't add a keyboard — the
    /// real one is built in `main.rs` from the parsed `Config`'s
    /// xkb settings. Most protocol tests don't need it, but any
    /// test that exercises *keyboard focus* (`focused_client_idx`,
    /// `tag_mon`, focus-restore after unmap) does: without a
    /// keyboard, `seat.get_keyboard()` is `None` and those paths
    /// early-return as no-ops, so the test would pass vacuously.
    /// Call this once before mapping the windows under test.
    pub fn add_keyboard(&mut self) {
        self.server
            .state
            .seat
            .add_keyboard(
                smithay::input::keyboard::XkbConfig::default(),
                // repeat delay / rate — irrelevant headless, just
                // non-degenerate values matching main.rs's range.
                200,
                25,
            )
            .expect("test add_keyboard");
    }

    /// Add a new wayland-client-side `Client` connected to the
    /// running `Server` over a fresh `UnixStream` pair. Returns the
    /// stable [`ClientId`] used by other helpers.
    pub fn add_client(&mut self) -> ClientId {
        self.add_client_with_data(MargoClientData::default())
    }

    /// Like [`Self::add_client`], for a sandboxed client: what a client
    /// connecting through a `wp_security_context_v1` listener gets.
    pub fn add_restricted_client(&mut self) -> ClientId {
        self.add_client_with_data(MargoClientData {
            restricted: true,
            ..Default::default()
        })
    }

    fn add_client_with_data(&mut self, data: MargoClientData) -> ClientId {
        let (server_side, client_side) = UnixStream::pair().expect("UnixStream::pair");
        // Server registers our peer as a regular Wayland client —
        // `MargoClientData::default()` matches what main.rs hands
        // freshly-connected clients from the listening socket.
        self.server
            .state
            .display_handle
            .insert_client(server_side, Arc::new(data))
            .expect("insert_client");
        self.add_connected_client(client_side)
    }

    /// The client at the other end of a socket the server already knows,
    /// or one it finds waiting on a listening socket.
    pub fn add_connected_client(&mut self, client_side: UnixStream) -> ClientId {
        // Client::new emits `get_registry` and flushes; the round-
        // trip below interleaves server + client dispatch until the
        // global advertisement bursts have been consumed.
        let client = Client::new(client_side);
        let id = client.id;
        self.clients.push(client);
        self.roundtrip(id);
        id
    }

    pub fn client(&mut self, id: ClientId) -> &mut Client {
        self.clients
            .iter_mut()
            .find(|c| c.id == id)
            .expect("client by id")
    }

    /// Simulate the client process dying without a clean protocol
    /// shutdown (SIGKILL, crash) rather than a graceful disconnect:
    /// drop its `UnixStream` (closing the socket out from under the
    /// server, no `wl_display.sync`/destroy requests sent) and run
    /// one server dispatch so `dispatch_clients` notices the closed
    /// fd and tears down every resource that client owned.
    pub fn kill_client(&mut self, id: ClientId) {
        self.clients.retain(|c| c.id != id);
        self.server.dispatch();
    }

    /// Round-trip via `wl_display.sync` — drive the loop until the
    /// callback fires on the client. Cap iterations to avoid
    /// hanging a broken test forever.
    pub fn roundtrip(&mut self, id: ClientId) {
        let sync = self.client(id).send_sync();
        self.spin_until_sync_done(&sync.done);
    }

    fn spin_until_sync_done(&mut self, done: &Arc<std::sync::atomic::AtomicBool>) {
        // 200 turns at zero-timeout each is a generous upper bound
        // for any test that doesn't need a real timer to fire.
        // Hitting it means the round-trip got wedged — an assertion
        // beats a hang.
        for _ in 0..200 {
            if done.load(std::sync::atomic::Ordering::Relaxed) {
                return;
            }
            self.dispatch();
        }
        panic!("roundtrip timed out after 200 dispatch turns");
    }
}

impl Default for Fixture {
    fn default() -> Self {
        Self::new()
    }
}
