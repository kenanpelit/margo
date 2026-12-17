//! The window rule `shortcuts_inhibit:1` (Hyprland `a2eb48601`): margo's own
//! binds are off while such a window has focus, as if it held a
//! keyboard-shortcuts inhibitor, for apps that never ask for one.

use super::fixture::Fixture;

fn focused_window(rules: &str) -> Fixture {
    let config = margo_config::parse_config_str(rules, None).unwrap();
    let mut fx = Fixture::with_config(config);
    fx.add_keyboard();
    fx.add_output("DP-1", (1920, 1080));
    fx.server.state.config.animations = false;
    let id = fx.add_client();
    let (_toplevel, surface) = fx.client(id).create_toplevel();
    surface.commit();
    fx.client(id).flush();
    fx.roundtrip(id);
    let w = fx.server.state.clients[0].window.clone();
    fx.server
        .state
        .focus_surface(Some(crate::state::FocusTarget::Window(w)));
    fx
}

#[test]
fn a_window_with_the_rule_turns_the_binds_off_while_focused() {
    let mut fx = focused_window("windowrule = shortcuts_inhibit:1, csd:1\n");
    assert!(fx.server.state.clients[0].force_shortcuts_inhibit);
    assert!(fx.server.state.shortcuts_inhibited_by_focus());

    // Focus elsewhere: the binds are back.
    fx.server.state.focus_surface(None);
    assert!(!fx.server.state.shortcuts_inhibited_by_focus());
}

#[test]
fn other_windows_keep_the_binds() {
    let fx = focused_window("windowrule = shortcuts_inhibit:0, csd:1\n");
    assert!(!fx.server.state.clients[0].force_shortcuts_inhibit);
    assert!(!fx.server.state.shortcuts_inhibited_by_focus());

    let fx = focused_window("");
    assert!(!fx.server.state.shortcuts_inhibited_by_focus());
}

#[test]
fn check_config_knows_the_key() {
    let config = margo_config::parse_config_str(
        "windowrule = shortcuts_inhibit:1, appid:^vncviewer$\n",
        None,
    )
    .unwrap();
    assert_eq!(config.window_rules[0].shortcuts_inhibit, Some(true));
}
