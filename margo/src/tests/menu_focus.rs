//! An open menu holds the keyboard with a grab that refuses every other focus.
//! It closes when the focus leaves its window, and only then.

use super::client::ClientId;
use super::fixture::Fixture;
use crate::state::FocusTarget;

/// A window with an open menu, and the index of another window.
fn window_with_menu(fx: &mut Fixture) -> (ClientId, usize) {
    fx.add_keyboard();
    fx.add_output("DP-1", (1920, 1080));
    let other = fx.add_client();
    let (_toplevel, surface) = fx.client(other).create_toplevel();
    surface.commit();
    fx.client(other).flush();
    fx.roundtrip(other);
    let other_idx = fx.server.state.focused_client_idx().unwrap();

    let id = fx.add_client();
    let (xdg_surface, _toplevel, surface) = fx.client(id).create_window();
    surface.commit();
    fx.client(id).flush();
    fx.roundtrip(id);
    fx.client(id).open_menu(&xdg_surface);
    fx.roundtrip(id);
    assert!(menu_has_keyboard(fx), "the menu takes the keyboard");
    (id, other_idx)
}

fn menu_has_keyboard(fx: &Fixture) -> bool {
    let keyboard = fx.server.state.seat.get_keyboard().unwrap();
    matches!(keyboard.current_focus(), Some(FocusTarget::Popup(_)))
}

fn focus(fx: &mut Fixture, idx: usize) {
    let window = fx.server.state.clients[idx].window.clone();
    fx.server
        .state
        .focus_surface(Some(FocusTarget::Window(window)));
}

#[test]
fn focusing_another_window_closes_the_menu_and_moves_the_keyboard() {
    let mut fx = Fixture::new();
    let (id, other) = window_with_menu(&mut fx);
    focus(&mut fx, other);
    fx.roundtrip(id);
    assert_eq!(fx.server.state.focused_client_idx(), Some(other));
    assert_eq!(fx.client(id).state.popups_done, 1);
}

#[test]
fn a_switch_to_an_empty_tag_closes_the_menu() {
    let mut fx = Fixture::new();
    let (id, _other) = window_with_menu(&mut fx);
    fx.server.state.view_tag(1 << 4);
    fx.roundtrip(id);
    assert!(!menu_has_keyboard(&fx));
    assert_eq!(fx.client(id).state.popups_done, 1);
}

#[test]
fn a_refresh_nobody_asked_for_leaves_the_menu_open() {
    let mut fx = Fixture::new();
    let (id, other) = window_with_menu(&mut fx);
    let own = fx.server.state.monitors[0].selected.unwrap();
    for selected in [own, other] {
        fx.server.state.monitors[0].selected = Some(selected);
        fx.server.state.refresh_keyboard_focus();
        fx.roundtrip(id);
        assert!(menu_has_keyboard(&fx));
        assert_eq!(fx.client(id).state.popups_done, 0);
    }
}
