//! Compositor state the shell's bar indicators read from `watch state`.
//! Each field must be in the snapshot and a change must push a frame
//! (mark the state dirty).

use margo_config::{Arg, Config};

use super::fixture::Fixture;
use crate::dispatch::dispatch_action;
use crate::layout::LayoutId;

/// Map one xdg toplevel with `app_id` on a fresh client connection.
fn map_window(fx: &mut Fixture, app_id: &str) -> u64 {
    let peer = fx.add_client();
    let (toplevel, surface) = fx.client(peer).create_toplevel();
    toplevel.set_app_id(app_id.into());
    surface.commit();
    fx.client(peer).flush();
    fx.roundtrip(peer);
    fx.server
        .state
        .clients
        .iter()
        .find(|c| c.app_id == app_id)
        .expect("mapped client")
        .id
}

fn arg_v(v: &str) -> Arg {
    Arg {
        v: Some(v.to_string()),
        ..Arg::default()
    }
}

fn arg_i(i: i32) -> Arg {
    Arg {
        i,
        ..Arg::default()
    }
}

fn snapshot_client(fx: &Fixture, id: u64) -> serde_json::Value {
    fx.server.state.build_state_snapshot()["clients"]
        .as_array()
        .expect("clients")
        .iter()
        .find(|c| c["id"] == id)
        .cloned()
        .expect("client in snapshot")
}

#[test]
fn keymode_is_published_and_a_change_pushes_a_frame() {
    // `setkeymode` only enters a mode the config declares binds for.
    let config = margo_config::parse_config_str(
        "keymode = resize\nbind = none,Escape,setkeymode,default\n",
        None,
    )
    .expect("test config parses");
    let mut fx = Fixture::with_config(config);
    fx.add_output("DP-1", (1920, 1080));
    assert_eq!(
        fx.server.state.build_state_snapshot()["keymode"],
        "default",
        "a fresh session starts in the default keymode"
    );

    fx.server.state.state_dirty.set(false);
    dispatch_action(&mut fx.server.state, "setkeymode", &arg_v("resize"));
    assert!(
        fx.server.state.state_dirty.get(),
        "a keymode change pushes a frame"
    );
    assert_eq!(fx.server.state.build_state_snapshot()["keymode"], "resize");

    fx.server.state.state_dirty.set(false);
    dispatch_action(&mut fx.server.state, "setkeymode", &arg_v("resize"));
    assert!(
        !fx.server.state.state_dirty.get(),
        "re-entering the same keymode is not a change"
    );
}

#[test]
fn scroller_viewport_lists_every_column_relative_to_the_work_area() {
    let mut fx = Fixture::new();
    fx.add_output("DP-1", (1920, 1080));
    fx.add_keyboard();
    let curtag = fx.server.state.monitors[0].pertag.curtag;
    fx.server.state.monitors[0].pertag.ltidxs[curtag] = LayoutId::Scroller;
    let ids = [
        map_window(&mut fx, "alpha"),
        map_window(&mut fx, "beta"),
        map_window(&mut fx, "gamma"),
    ];
    fx.server.state.arrange_monitor(0);

    let snap = fx.server.state.build_state_snapshot();
    let scroller = &snap["outputs"][0]["scroller"];
    let work_w = fx.server.state.monitors[0].work_area.width;
    assert_eq!(scroller["viewport_width"], work_w);
    let cols = scroller["columns"].as_array().expect("columns");
    assert_eq!(cols.len(), 3, "one column per tiled window");
    let col_ids: Vec<u64> = cols.iter().map(|c| c["id"].as_u64().unwrap()).collect();
    assert_eq!(col_ids, ids, "columns in strip order");
    let xs: Vec<i64> = cols.iter().map(|c| c["x"].as_i64().unwrap()).collect();
    assert!(
        xs.windows(2).all(|w| w[0] < w[1]),
        "strip runs left to right: {xs:?}"
    );
    // Three default-proportion columns never fit one 1080p viewport, so at
    // least one column reaches past an edge.
    let off = cols.iter().any(|c| {
        let x = c["x"].as_i64().unwrap();
        let w = c["width"].as_i64().unwrap();
        x < 0 || x + w > i64::from(work_w)
    });
    assert!(off, "some column is outside the viewport: {cols:?}");
    assert_eq!(
        cols.iter().filter(|c| c["focused"] == true).count(),
        1,
        "exactly one focused column"
    );

    // Not the scroller layout -> no viewport object.
    fx.server.state.monitors[0].pertag.ltidxs[curtag] = LayoutId::Tile;
    fx.server.state.arrange_monitor(0);
    assert!(fx.server.state.build_state_snapshot()["outputs"][0]["scroller"].is_null());
}

#[test]
fn scratchpad_state_is_published_and_toggled_by_id() {
    let mut fx = Fixture::new();
    fx.add_output("DP-1", (1920, 1080));
    fx.add_keyboard();
    let plain = map_window(&mut fx, "plain");
    let pad = map_window(&mut fx, "dropterm");

    let c = snapshot_client(&fx, plain);
    assert_eq!(c["scratchpad"], false);
    assert_eq!(c["scratchpad_shown"], false);
    assert_eq!(c["named_scratchpad"], false);

    dispatch_action(
        &mut fx.server.state,
        "toggle_named_scratchpad",
        &arg_v("^dropterm$"),
    );
    let c = snapshot_client(&fx, pad);
    assert_eq!(c["scratchpad"], true);
    assert_eq!(c["named_scratchpad"], true);
    assert_eq!(c["scratchpad_shown"], true, "the first toggle reveals it");

    fx.server.state.state_dirty.set(false);
    dispatch_action(
        &mut fx.server.state,
        "togglescratchpadid",
        &arg_i(pad as i32),
    );
    assert!(fx.server.state.state_dirty.get(), "a toggle pushes a frame");
    assert_eq!(snapshot_client(&fx, pad)["scratchpad_shown"], false);
    dispatch_action(
        &mut fx.server.state,
        "togglescratchpadid",
        &arg_i(pad as i32),
    );
    assert_eq!(snapshot_client(&fx, pad)["scratchpad_shown"], true);

    // A window that is not a scratchpad is never promoted by the id toggle.
    dispatch_action(
        &mut fx.server.state,
        "togglescratchpadid",
        &arg_i(plain as i32),
    );
    let c = snapshot_client(&fx, plain);
    assert_eq!(c["scratchpad"], false);
    assert_eq!(c["minimized"], false);
}

#[test]
fn wayland_clients_are_not_reported_as_xwayland() {
    let mut fx = Fixture::new();
    fx.add_output("DP-1", (1920, 1080));
    let id = map_window(&mut fx, "kitty");
    assert_eq!(snapshot_client(&fx, id)["xwayland"], false);
}

#[test]
fn resetmfact_restores_the_configured_split_on_the_named_monitor() {
    let config = Config {
        default_mfact: 0.6,
        ..Config::default()
    };
    let mut fx = Fixture::with_config(config);
    fx.add_output("DP-1", (1920, 1080));
    fx.add_output("DP-2", (1920, 1080));
    fx.add_keyboard();
    let focused = fx.server.state.focused_monitor();
    let other = 1 - focused;
    for m in [focused, other] {
        let tag = fx.server.state.monitors[m].pertag.curtag;
        fx.server.state.monitors[m].pertag.mfacts[tag] = 0.8;
    }

    // No monitor argument -> the focused monitor.
    dispatch_action(&mut fx.server.state, "resetmfact", &Arg::default());
    let mfact = |fx: &Fixture, m: usize| fx.server.state.monitors[m].current_mfact();
    assert!((mfact(&fx, focused) - 0.6).abs() < 1e-6);
    assert!(
        (mfact(&fx, other) - 0.8).abs() < 1e-6,
        "other monitor untouched"
    );

    // A monitor name targets that monitor (the bar's own output).
    let name = fx.server.state.monitors[other].name.clone();
    dispatch_action(&mut fx.server.state, "resetmfact", &arg_v(&name));
    assert!((mfact(&fx, other) - 0.6).abs() < 1e-6);
}

#[test]
fn resetmfact_prefers_the_tag_rule_mfact() {
    let mut fx = Fixture::new();
    fx.add_output("DP-1", (1920, 1080));
    let tag = fx.server.state.monitors[0].pertag.curtag;
    fx.server
        .state
        .config
        .tag_rules
        .push(margo_config::TagRule {
            id: tag as i32,
            mfact: 0.7,
            ..Default::default()
        });
    fx.server.state.monitors[0].pertag.mfacts[tag] = 0.3;
    dispatch_action(&mut fx.server.state, "resetmfact", &Arg::default());
    assert!((fx.server.state.monitors[0].current_mfact() - 0.7).abs() < 1e-6);
}

#[test]
fn resetmfact_with_an_unknown_monitor_changes_nothing() {
    // The bar's layout menu names a monitor that was just unplugged (or a
    // typo): the split of the monitor you work on must not be reset.
    let config = Config {
        default_mfact: 0.6,
        ..Config::default()
    };
    let mut fx = Fixture::with_config(config);
    fx.add_output("DP-1", (1920, 1080));
    fx.add_keyboard();
    let tag = fx.server.state.monitors[0].pertag.curtag;
    fx.server.state.monitors[0].pertag.mfacts[tag] = 0.8;
    dispatch_action(&mut fx.server.state, "resetmfact", &arg_v("HDMI-A-9"));
    assert!((fx.server.state.monitors[0].current_mfact() - 0.8).abs() < 1e-6);
}

/// `toggle_touchpad` (niri 4e3661b3) flips the touchpad's off-state over
/// `disable_trackpad`, publishes it for the shell's toast, and `on` / `off`
/// set it outright.
#[test]
fn the_touchpad_toggle_is_published() {
    let mut fx = Fixture::with_config(Config::default());
    fx.add_output("DP-1", (1920, 1080));
    let state = &mut fx.server.state;
    let disabled = |state: &crate::state::MargoState| {
        state.build_state_snapshot()["touchpad"]["disabled"]
            .as_bool()
            .expect("touchpad.disabled")
    };
    assert!(!disabled(state));
    state.state_dirty.set(false);
    dispatch_action(state, "toggle_touchpad", &Arg::default());
    assert!(disabled(state));
    assert!(state.state_dirty.get(), "a toggle pushes a frame");
    dispatch_action(state, "touchpad", &arg_v("off"));
    assert!(disabled(state), "off stays off");
    dispatch_action(state, "toggletouchpad", &arg_v("on"));
    assert!(!disabled(state));
}

/// The power key press that wakes the machine must not run its bind
/// (niri 04e36733): ignored while asleep and for 3 s after waking.
#[test]
fn power_key_binds_are_ignored_around_a_resume() {
    let mut fx = Fixture::with_config(Config::default());
    let state = &mut fx.server.state;
    assert!(!state.power_key_ignored());
    state.prepare_for_sleep(true);
    assert!(state.power_key_ignored(), "asleep");
    state.prepare_for_sleep(false);
    assert!(state.power_key_ignored(), "just woke up");
    state.input_keyboard.power_key_ignored = Some(Some(
        std::time::Instant::now() - std::time::Duration::from_millis(1),
    ));
    assert!(!state.power_key_ignored(), "3 s later the key works again");
}

/// `togglefullscreen on|off` set the state instead of flipping it (niri
/// 9955d921); no arg (or an unknown one) still toggles.
#[test]
fn fullscreen_on_and_off_set_the_state() {
    let mut fx = Fixture::new();
    fx.add_output("DP-1", (1920, 1080));
    fx.add_keyboard();
    map_window(&mut fx, "mpv");
    let state = &mut fx.server.state;
    let fs = |state: &crate::state::MargoState| state.clients[0].fullscreen_mode;
    use crate::state::FullscreenMode::{Exclusive, Off, WorkArea};
    dispatch_action(state, "togglefullscreen", &arg_v("on"));
    assert_eq!(fs(state), WorkArea);
    dispatch_action(state, "togglefullscreen", &arg_v("on"));
    assert_eq!(fs(state), WorkArea, "on stays on");
    dispatch_action(state, "togglefullscreen_exclusive", &arg_v("on"));
    assert_eq!(fs(state), Exclusive, "on switches the kind");
    dispatch_action(state, "togglefullscreen", &arg_v("off"));
    assert_eq!(fs(state), Off);
    dispatch_action(state, "togglefullscreen", &Arg::default());
    assert_eq!(fs(state), WorkArea, "no arg toggles");
    dispatch_action(state, "togglefullscreen", &arg_v("1"));
    assert_eq!(fs(state), Off, "an unknown arg toggles too");
}
