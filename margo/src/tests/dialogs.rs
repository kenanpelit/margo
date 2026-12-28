//! A dialog stays above the window it belongs to, whatever their places in
//! `clients`.

use super::fixture::Fixture;

/// A floating window with a floating dialog, which `new_is_master`
/// puts before it in `clients`. Returns their indices.
fn window_with_dialog(fx: &mut Fixture) -> (usize, usize) {
    fx.add_keyboard();
    fx.add_output("DP-1", (1920, 1080));
    fx.server.state.config.new_is_master = true;
    let id = fx.add_client();
    let (window, surface) = fx.client(id).create_toplevel();
    surface.commit();
    fx.client(id).flush();
    fx.roundtrip(id);
    let (dialog, surface) = fx.client(id).create_toplevel();
    dialog.set_parent(Some(&window));
    surface.commit();
    fx.client(id).flush();
    fx.roundtrip(id);
    for client in &mut fx.server.state.clients {
        client.is_floating = true;
    }
    (1, 0)
}

fn above(fx: &Fixture, upper: usize, lower: usize) -> bool {
    let state = &fx.server.state;
    let place = |idx: usize| {
        let window = &state.clients[idx].window;
        state.space.elements().position(|w| w == window).unwrap()
    };
    place(upper) > place(lower)
}

#[test]
fn a_dialog_stays_above_its_focused_window() {
    let mut fx = Fixture::new();
    let (window, dialog) = window_with_dialog(&mut fx);
    fx.server.state.enforce_z_order();
    assert!(above(&fx, dialog, window));
}

#[test]
fn a_dialog_stays_above_its_overlay_window() {
    let mut fx = Fixture::new();
    let (window, dialog) = window_with_dialog(&mut fx);
    fx.server.state.clients[window].is_overlay = true;
    fx.server.state.enforce_z_order();
    assert!(above(&fx, dialog, window));
}

#[test]
fn a_dialog_stays_above_its_window_while_that_is_dragged() {
    let mut fx = Fixture::new();
    let (window, dialog) = window_with_dialog(&mut fx);
    fx.server.state.clients[window].interactive_grab = true;
    fx.server.state.enforce_z_order();
    assert!(above(&fx, dialog, window));
}
