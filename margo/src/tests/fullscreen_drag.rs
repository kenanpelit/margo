//! A fullscreen (or maximised) window can be dragged: it leaves fullscreen
//! for the drag, held under the cursor, and is fullscreen again where it is
//! dropped (mango `20f18c91`).

use smithay::backend::input::{ButtonState, InputTime};
use smithay::input::pointer::ButtonEvent;
use smithay::utils::SERIAL_COUNTER;

use super::fixture::Fixture;
use crate::state::FullscreenMode;
use crate::state::interactive_grab::grab_origin;

fn fullscreen_window(mode: FullscreenMode) -> Fixture {
    let mut fx = Fixture::new();
    fx.add_output("DP-1", (1920, 1080));
    fx.add_keyboard();
    let _window = super::repaint::map_window(&mut fx);
    let _other = super::repaint::map_window(&mut fx);
    fx.server.state.set_client_fullscreen_mode(0, mode);
    let s = &mut fx.server.state;
    let w = s.clients[0].window.clone();
    s.focus_surface(Some(crate::state::FocusTarget::Window(w)));
    s.clients[0].float_geom = crate::layout::Rect::new(100, 100, 800, 600);
    // A quarter across and halfway down the fullscreen window.
    s.input_pointer.x = 480.0;
    s.input_pointer.y = 540.0;
    fx
}

fn release_button(fx: &mut Fixture) {
    let pointer = fx.server.state.seat.get_pointer().unwrap();
    pointer.button(
        &mut fx.server.state,
        &ButtonEvent {
            serial: SERIAL_COUNTER.next_serial(),
            time: InputTime::from_millis(0),
            button: 0x110,
            state: ButtonState::Released,
        },
    );
    pointer.frame(&mut fx.server.state);
}

#[test]
fn a_fullscreen_window_leaves_fullscreen_while_dragged_and_comes_back() {
    let mut fx = fullscreen_window(FullscreenMode::Exclusive);
    fx.server.state.start_interactive_move();
    let c = &fx.server.state.clients[0];
    assert!(c.interactive_grab, "dragging");
    assert_eq!(
        c.fullscreen_mode,
        FullscreenMode::Off,
        "not fullscreen while dragged"
    );
    // Held at the same spot: a quarter across, halfway down its 800x600.
    assert_eq!((c.float_geom.x, c.float_geom.y), (480 - 200, 540 - 300));
    assert_eq!((c.float_geom.width, c.float_geom.height), (800, 600));

    release_button(&mut fx);
    let c = &fx.server.state.clients[0];
    assert!(!c.interactive_grab, "the drag is over");
    assert_eq!(
        c.fullscreen_mode,
        FullscreenMode::Exclusive,
        "fullscreen again"
    );
    assert!(!c.is_floating, "and tiled, as before");
}

#[test]
fn a_maximised_window_is_maximised_again_after_a_cancelled_drag() {
    let mut fx = fullscreen_window(FullscreenMode::WorkArea);
    fx.server.state.start_interactive_move();
    assert_eq!(
        fx.server.state.clients[0].fullscreen_mode,
        FullscreenMode::Off
    );

    let pointer = fx.server.state.seat.get_pointer().unwrap();
    pointer.unset_grab(
        &mut fx.server.state,
        SERIAL_COUNTER.next_serial(),
        InputTime::from_millis(0),
    );
    fx.dispatch();
    let c = &fx.server.state.clients[0];
    assert!(!c.interactive_grab);
    assert_eq!(c.fullscreen_mode, FullscreenMode::WorkArea);
    assert!(!c.is_floating);
}

#[test]
fn dragging_a_normal_window_leaves_its_state_alone() {
    let mut fx = fullscreen_window(FullscreenMode::Off);
    let before = fx.server.state.clients[0].float_geom;
    fx.server.state.start_interactive_move();
    assert_eq!(fx.server.state.clients[0].float_geom, before);
    release_button(&mut fx);
    let c = &fx.server.state.clients[0];
    assert_eq!(c.fullscreen_mode, FullscreenMode::Off);
}

#[test]
fn a_window_never_floated_is_dragged_at_its_tiled_size() {
    let mut fx = fullscreen_window(FullscreenMode::WorkArea);
    fx.server.state.clients[0].float_geom = crate::layout::Rect::default();
    fx.server.state.start_interactive_move();
    let c = &fx.server.state.clients[0];
    assert!(
        c.float_geom.width >= 50 && c.float_geom.height >= 50,
        "{:?}",
        c.float_geom
    );
    let (px, py) = (480, 540);
    assert!(
        (c.float_geom.x..c.float_geom.x + c.float_geom.width).contains(&px)
            && (c.float_geom.y..c.float_geom.y + c.float_geom.height).contains(&py),
        "the cursor holds it: {:?}",
        c.float_geom
    );
}

#[test]
fn grab_origin_keeps_the_cursor_at_the_same_fraction() {
    // Cursor at 25% of a 0..1920 span; window 800 wide starts 200 left of it.
    assert_eq!(grab_origin(480.0, 0, 1920, 800), 280);
    // Outside the span clamps to its edge.
    assert_eq!(grab_origin(-10.0, 0, 1920, 800), -10);
    assert_eq!(grab_origin(2000.0, 0, 1920, 800), 1200);
    // An empty span centres the window on the cursor.
    assert_eq!(grab_origin(500.0, 0, 0, 800), 100);
}
