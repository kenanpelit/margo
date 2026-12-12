//! Window rules that set a window's size state at map time:
//! `isfullscreen` and `is_maximized` (mango 2473fbec).

use super::fixture::Fixture;
use crate::state::FullscreenMode;

fn map_with_rules(rules: &str, app_id: &str) -> (Fixture, usize) {
    let config = margo_config::parse_config_str(rules, None).unwrap();
    let mut fx = Fixture::with_config(config);
    fx.add_keyboard();
    fx.add_output("DP-1", (1920, 1080));
    fx.server.state.config.animations = false;
    let id = fx.add_client();
    let (toplevel, surface) = fx.client(id).create_toplevel();
    toplevel.set_app_id(app_id.into());
    surface.commit();
    fx.client(id).flush();
    fx.roundtrip(id);
    let idx = fx
        .server
        .state
        .clients
        .iter()
        .position(|c| c.app_id == app_id)
        .expect("mapped");
    (fx, idx)
}

#[test]
fn isfullscreen_rule_fills_the_work_area() {
    let (fx, idx) = map_with_rules("windowrule = isfullscreen:1, appid:^game$\n", "game");
    let state = &fx.server.state;
    let c = &state.clients[idx];
    assert_eq!(c.fullscreen_mode, FullscreenMode::WorkArea);
    assert!(c.is_fullscreen);
    let wa = state.monitors[c.monitor].work_area;
    assert_eq!((c.geom.width, c.geom.height), (wa.width, wa.height));
}

#[test]
fn is_maximized_rule_opens_the_window_maximized() {
    let (fx, idx) = map_with_rules("windowrule = is_maximized:1, appid:^calc$\n", "calc");
    let state = &fx.server.state;
    let c = &state.clients[idx];
    assert_eq!(
        c.fullscreen_mode,
        FullscreenMode::WorkArea,
        "maximized fills the work area"
    );
    let wa = state.monitors[c.monitor].work_area;
    assert_eq!((c.geom.width, c.geom.height), (wa.width, wa.height));
}
