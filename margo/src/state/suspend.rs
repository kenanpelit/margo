//! The xdg_toplevel `suspended` state (niri 98bb15a9, 57fceb56): a window
//! out of sight for a while (another tag, a hidden scratchpad, minimized,
//! screens off or locked) is told it is suspended, so browsers and players
//! can stop drawing and decoding; it is told it is visible again as soon as
//! it is shown. The 3-second delay matches Mutter and niri, so flicking
//! through tags does not suspend anything.

use std::time::{Duration, Instant};

use smithay::desktop::WindowSurface;
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel;
use smithay::reexports::wayland_server::Resource;

use super::{MargoClient, MargoState};

/// How long a window is out of sight before it is suspended.
pub(crate) const SUSPEND_AFTER: Duration = Duration::from_secs(3);

/// The xdg_toplevel version that knows the `suspended` state.
const SUSPENDED_SINCE: u32 = 6;

/// Sets or clears the `suspended` state of a Wayland client that knows it
/// and sends the configure; whether it did.
fn set_suspended(client: &MargoClient, suspended: bool) -> bool {
    let WindowSurface::Wayland(toplevel) = client.window.underlying_surface() else {
        return false;
    };
    if toplevel.xdg_toplevel().version() < SUSPENDED_SINCE {
        return false;
    }
    toplevel.with_pending_state(|state| {
        if suspended {
            state.states.set(xdg_toplevel::State::Suspended);
        } else {
            state.states.unset(xdg_toplevel::State::Suspended);
        }
    });
    toplevel.send_pending_configure();
    true
}

impl MargoState {
    /// Whether `client` is shown on any output right now.
    fn client_shown(&self, client: &MargoClient) -> bool {
        self.monitors
            .get(client.monitor)
            .is_some_and(|monitor| self.client_renders_on_output(client, &monitor.output))
            || self
                .space
                .outputs_for_element(&client.window)
                .iter()
                .any(|output| self.client_renders_on_output(client, output))
    }

    /// Clears the `suspended` state of the windows `output` shows now; runs
    /// with every present, so a window comes back the moment it is shown.
    pub(crate) fn wake_shown_clients(&mut self, output: &smithay::output::Output) {
        if !self
            .clients
            .iter()
            .any(|c| c.suspended || c.hidden_since.is_some())
        {
            return;
        }
        let shown: Vec<usize> = (0..self.clients.len())
            .filter(|&i| {
                let c = &self.clients[i];
                (c.suspended || c.hidden_since.is_some())
                    && self.client_renders_on_output(c, output)
            })
            .collect();
        for i in shown {
            let c = &mut self.clients[i];
            c.hidden_since = None;
            if c.suspended {
                c.suspended = false;
                set_suspended(c, false);
            }
        }
    }

    /// Notes the windows out of sight and suspends those hidden for
    /// [`SUSPEND_AFTER`]; runs with the hidden-window frame-callback tick.
    /// A window with an `offscreen_fps` rule asked to keep running and is
    /// never suspended.
    pub(crate) fn suspend_hidden_clients(&mut self, now: Instant) {
        for i in 0..self.clients.len() {
            let c = &self.clients[i];
            if c.is_initial_map_pending || c.is_killing {
                continue;
            }
            let keep_running = c.offscreen_fps.is_some_and(|fps| fps > 1);
            let shown = self.client_shown(c);
            let c = &mut self.clients[i];
            if shown || keep_running {
                c.hidden_since = None;
                if c.suspended {
                    c.suspended = false;
                    set_suspended(c, false);
                }
                continue;
            }
            let since = *c.hidden_since.get_or_insert(now);
            if !c.suspended && now.saturating_duration_since(since) >= SUSPEND_AFTER {
                c.suspended = set_suspended(c, true);
            }
        }
    }
}
