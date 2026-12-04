//! `zwlr_virtual_pointer_v1` input sanity.

use super::fixture::Fixture;

#[test]
fn absolute_motion_with_a_zero_extent_is_ignored() {
    // Coordinates are fractions of the extents: x / 0 put the pointer at
    // NaN / infinity, which then poisoned every hit test and clamp.
    let mut fx = Fixture::new();
    fx.add_output("DP-1", (1920, 1080));
    let id = fx.add_client();
    let pointer = fx.client(id).create_virtual_pointer();
    let before = (
        fx.server.state.input_pointer.x,
        fx.server.state.input_pointer.y,
    );

    pointer.motion_absolute(0, 10, 10, 0, 0);
    pointer.frame();
    fx.client(id).flush();
    fx.roundtrip(id);

    let (x, y) = (
        fx.server.state.input_pointer.x,
        fx.server.state.input_pointer.y,
    );
    assert!(x.is_finite() && y.is_finite(), "pointer at ({x}, {y})");
    assert_eq!((x, y), before);

    // A valid absolute motion still moves the pointer.
    pointer.motion_absolute(0, 1, 1, 2, 2);
    pointer.frame();
    fx.client(id).flush();
    fx.roundtrip(id);
    assert_ne!(
        (
            fx.server.state.input_pointer.x,
            fx.server.state.input_pointer.y
        ),
        before
    );
}

/// `swallow_focus_click` (Hyprland c9f4350e8): the press that focuses
/// another window — and its release — never reach the app; the next click
/// on the now-focused window does.
#[test]
fn the_focusing_click_is_swallowed() {
    use wayland_client::protocol::wl_pointer::ButtonState;
    const BTN_LEFT: u32 = 0x110;
    let config = margo_config::Config {
        swallow_focus_click: true,
        sloppyfocus: false,
        ..Default::default()
    };
    let mut fx = Fixture::with_config(config);
    fx.add_keyboard();
    fx.add_output("DP-1", (1920, 1080));
    let _a = super::repaint::map_window(&mut fx);
    let _b = super::repaint::map_window(&mut fx);
    let focused = fx
        .server
        .state
        .focused_client_idx()
        .expect("a focused window");
    let other = 1 - focused;
    let g = fx.server.state.clients[other].geom;
    // Inside its 64×64 buffer (the window's input region).
    let (x, y) = ((g.x + 20) as u32, (g.y + 20) as u32);

    let id = fx.add_client();
    let pointer = fx.client(id).create_virtual_pointer();
    let send = |fx: &mut Fixture, f: &dyn Fn()| {
        f();
        pointer.frame();
        fx.client(id).flush();
        fx.roundtrip(id);
    };
    send(&mut fx, &|| pointer.motion_absolute(0, x, y, 1920, 1080));
    // A press delivered to a client starts smithay's implicit click grab
    // until the release; a swallowed one doesn't.
    let delivered = |fx: &Fixture| fx.server.state.seat.get_pointer().unwrap().is_grabbed();

    send(&mut fx, &|| {
        pointer.button(1, BTN_LEFT, ButtonState::Pressed)
    });
    assert_eq!(
        fx.server.state.focused_client_idx(),
        Some(other),
        "the click focuses"
    );
    assert!(!delivered(&fx), "but doesn't reach the app");
    send(&mut fx, &|| {
        pointer.button(2, BTN_LEFT, ButtonState::Released)
    });
    assert!(fx.server.state.input_pointer.swallowed_buttons.is_empty());

    send(&mut fx, &|| {
        pointer.button(3, BTN_LEFT, ButtonState::Pressed)
    });
    assert!(delivered(&fx), "a click on the focused window goes through");
    send(&mut fx, &|| {
        pointer.button(4, BTN_LEFT, ButtonState::Released)
    });
    assert!(!delivered(&fx));
}
