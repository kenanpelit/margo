//! The `csd:` window-rule condition (Hyprland d5e6dea2e): rules for windows
//! that draw their own decorations, or for those that don't.

use super::fixture::Fixture;

const RULES: &str = "windowrule = isnoborder:1, csd:1\nwindowrule = isnoshadow:1, csd:0\n";

fn setup() -> Fixture {
    let config = margo_config::parse_config_str(RULES, None).unwrap();
    let mut fx = Fixture::with_config(config);
    fx.add_keyboard();
    fx.add_output("DP-1", (1920, 1080));
    fx.server.state.config.animations = false;
    fx
}

#[test]
fn a_window_without_a_decoration_object_draws_its_own() {
    let mut fx = setup();
    let id = fx.add_client();
    let (_toplevel, surface) = fx.client(id).create_toplevel();
    surface.commit();
    fx.client(id).flush();
    fx.roundtrip(id);
    let state = &fx.server.state;
    let c = &state.clients[0];
    assert!(state.client_draws_decorations(c));
    assert!(c.no_border, "csd:1 matched");
    assert!(!c.no_shadow, "csd:0 did not");
}

#[test]
fn a_server_side_decorated_window_does_not() {
    let mut fx = setup();
    let id = fx.add_client();
    let (toplevel, surface) = fx.client(id).create_toplevel();
    let _decoration = fx.client(id).create_decoration(&toplevel);
    surface.commit();
    fx.client(id).flush();
    fx.roundtrip(id);
    fx.roundtrip(id);
    let state = &fx.server.state;
    let c = &state.clients[0];
    assert!(!state.client_draws_decorations(c));
    assert!(!c.no_border, "csd:1 did not match");
    assert!(c.no_shadow, "csd:0 matched");
}

#[test]
fn a_csd_rule_needs_the_window_known() {
    let fx = setup();
    let rules = fx.server.state.matching_window_rules("app", "title", None);
    assert!(
        rules.is_empty(),
        "with the decoration state unknown, csd rules don't match: {rules:?}"
    );
    assert_eq!(
        fx.server
            .state
            .matching_window_rules("app", "title", Some(true))
            .len(),
        1
    );
}
