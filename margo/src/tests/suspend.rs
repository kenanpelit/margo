//! Windows out of sight: the xdg_toplevel `suspended` state (niri
//! 98bb15a9) and `force_send_frame_callbacks` (niri 478daa84).

use std::time::{Duration, Instant};

use super::client::ClientId;
use super::fixture::Fixture;

/// `xdg_toplevel.state.suspended` on the wire.
const SUSPENDED: u32 = 9;

fn window(fx: &mut Fixture) -> ClientId {
    fx.add_keyboard();
    fx.add_output("DP-1", (1920, 1080));
    fx.server.state.config.animations = false;
    let id = fx.add_client();
    let (_toplevel, surface) = fx.client(id).create_toplevel();
    surface.commit();
    fx.client(id).flush();
    fx.roundtrip(id);
    id
}

fn last_states(fx: &mut Fixture, id: ClientId) -> Vec<u32> {
    fx.roundtrip(id);
    fx.client(id)
        .state
        .toplevels
        .values()
        .next()
        .and_then(|t| t.configures.last())
        .map(|c| c.states.clone())
        .unwrap_or_default()
}

#[test]
fn a_window_hidden_for_three_seconds_is_suspended_and_wakes_when_shown() {
    let mut fx = Fixture::new();
    let id = window(&mut fx);
    let home = fx.server.state.monitors[0].current_tagset();
    let t0 = Instant::now();

    fx.server.state.suspend_hidden_clients(t0);
    assert!(
        fx.server.state.clients[0].hidden_since.is_none(),
        "shown: not hidden"
    );

    fx.server.state.view_tag(home << 1);
    fx.server.state.suspend_hidden_clients(t0);
    fx.server
        .state
        .suspend_hidden_clients(t0 + Duration::from_secs(2));
    assert!(
        !fx.server.state.clients[0].suspended,
        "two seconds out of sight is not enough"
    );
    assert!(!last_states(&mut fx, id).contains(&SUSPENDED));

    fx.server
        .state
        .suspend_hidden_clients(t0 + Duration::from_secs(3));
    assert!(fx.server.state.clients[0].suspended);
    assert!(
        last_states(&mut fx, id).contains(&SUSPENDED),
        "the client is told"
    );

    fx.server.state.view_tag(home);
    let output = fx.server.state.monitors[0].output.clone();
    fx.server.state.wake_shown_clients(&output);
    assert!(!fx.server.state.clients[0].suspended);
    assert!(
        !last_states(&mut fx, id).contains(&SUSPENDED),
        "shown again: not suspended"
    );
}

#[test]
fn a_window_with_offscreen_fps_keeps_running() {
    let mut fx = Fixture::new();
    window(&mut fx);
    fx.server.state.clients[0].offscreen_fps = Some(30);
    let home = fx.server.state.monitors[0].current_tagset();
    fx.server.state.view_tag(home << 1);
    let t0 = Instant::now();
    fx.server.state.suspend_hidden_clients(t0);
    fx.server
        .state
        .suspend_hidden_clients(t0 + Duration::from_secs(10));
    assert!(!fx.server.state.clients[0].suspended);
}

#[test]
fn force_send_frame_callbacks_reaches_a_hidden_window() {
    let mut fx = Fixture::new();
    fx.add_keyboard();
    fx.add_output("DP-1", (1920, 1080));
    fx.server.state.config.animations = false;
    fx.server.state.config.warmup_hidden_ms = 0;
    let (id, surface) = super::repaint::map_window(&mut fx);
    let home = fx.server.state.monitors[0].current_tagset();
    fx.server.state.view_tag(home << 1);
    let done = fx.client(id).request_frame(&surface);
    surface.commit();
    fx.client(id).flush();
    fx.roundtrip(id);
    assert!(
        !done.load(std::sync::atomic::Ordering::SeqCst),
        "hidden: no frame yet"
    );
    crate::dispatch::dispatch_action(
        &mut fx.server.state,
        "force_send_frame_callbacks",
        &margo_config::Arg::default(),
    );
    for _ in 0..10 {
        if done.load(std::sync::atomic::Ordering::SeqCst) {
            break;
        }
        fx.dispatch();
    }
    assert!(
        done.load(std::sync::atomic::Ordering::SeqCst),
        "the forced frame callback arrived"
    );
}
