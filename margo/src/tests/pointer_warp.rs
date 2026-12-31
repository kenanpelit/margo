//! `wp_pointer_warp_v1`: a client puts the pointer on a spot of its own
//! window, and only there (`state/handlers/pointer_warp.rs`).

use smithay::reexports::wayland_protocols::wp::pointer_warp::v1::client::wp_pointer_warp_v1::WpPointerWarpV1;
use wayland_client::{
    delegate_noop,
    protocol::{wl_pointer::WlPointer, wl_surface::WlSurface},
};

use super::{
    client::{ClientId, ClientState},
    fixture::Fixture,
    repaint::map_window,
};

delegate_noop!(ClientState: WpPointerWarpV1);

/// A window of 64×64 with the pointer at (20, 20) in it, beside another one.
struct Setup {
    fx: Fixture,
    id: ClientId,
    surface: WlSurface,
    pointer: WlPointer,
    other: (ClientId, WlSurface),
    /// Where the window is on screen.
    origin: (f64, f64),
}

const START: (f64, f64) = (20.0, 20.0);

impl Setup {
    fn new() -> Self {
        let config = margo_config::Config {
            sloppyfocus: false,
            ..Default::default()
        };
        let mut fx = Fixture::with_config(config);
        fx.add_keyboard();
        fx.add_output("DP-1", (1920, 1080));
        let other = map_window(&mut fx);
        let (id, surface) = map_window(&mut fx);
        let pointer = fx.client(id).create_pointer();
        fx.roundtrip(id);
        let window = &fx.server.state.clients[1].window;
        let at = fx.server.state.space.element_location(window).unwrap();
        let mut setup = Self {
            fx,
            id,
            surface,
            pointer,
            other,
            origin: (at.x as f64, at.y as f64),
        };
        setup.put_pointer_in_window();
        setup
    }

    fn put_pointer_in_window(&mut self) {
        let (x, y) = (self.origin.0 + START.0, self.origin.1 + START.1);
        self.fx.server.state.warp_pointer(x, y);
        self.fx.roundtrip(self.id);
        assert_eq!(self.pointer_at(), START);
    }

    fn serial(&mut self) -> u32 {
        let entered = self.fx.client(self.id).state.pointer_enter;
        entered.expect("the pointer entered the window")
    }

    fn ask(&mut self, surface: &WlSurface, x: f64, y: f64, serial: u32) -> (f64, f64) {
        let pointer = self.pointer.clone();
        let client = self.fx.client(self.id);
        let warp: WpPointerWarpV1 = client.bind_global(1);
        warp.warp_pointer(surface, &pointer, x, y, serial);
        client.flush();
        self.fx.roundtrip(self.id);
        self.pointer_at()
    }

    /// The pointer relative to the window; both of margo's copies agree.
    fn pointer_at(&self) -> (f64, f64) {
        let state = &self.fx.server.state;
        let seat = state.seat.get_pointer().unwrap().current_location();
        assert_eq!(
            (seat.x, seat.y),
            (state.input_pointer.x, state.input_pointer.y)
        );
        (seat.x - self.origin.0, seat.y - self.origin.1)
    }
}

#[test]
fn a_client_moves_the_pointer_within_its_window() {
    let mut s = Setup::new();
    let (surface, serial) = (s.surface.clone(), s.serial());
    assert_eq!(s.ask(&surface, 40.0, 50.5, serial), (40.0, 50.5));
    // It never left the window, so the serial is still the right one.
    assert_eq!(s.ask(&surface, 0.0, 0.0, serial), (0.0, 0.0));
}

#[test]
fn it_works_with_a_button_held() {
    use smithay::{
        backend::input::{ButtonState, InputTime},
        input::pointer::ButtonEvent,
        utils::SERIAL_COUNTER,
    };
    let mut s = Setup::new();
    let state = &mut s.fx.server.state;
    let pointer = state.seat.get_pointer().unwrap();
    let press = ButtonEvent {
        serial: SERIAL_COUNTER.next_serial(),
        time: InputTime::from_millis(1),
        button: 0x110,
        state: ButtonState::Pressed,
    };
    pointer.button(state, &press);
    pointer.frame(state);
    assert!(pointer.is_grabbed());
    let (surface, serial) = (s.surface.clone(), s.serial());
    assert_eq!(s.ask(&surface, 40.0, 50.0, serial), (40.0, 50.0));
}

#[test]
fn a_spot_outside_the_surface_or_an_old_serial_is_refused() {
    let mut s = Setup::new();
    let (surface, serial) = (s.surface.clone(), s.serial());
    for (x, y) in [(64.0, 10.0), (10.0, 64.0), (-1.0, 10.0), (10.0, -0.5)] {
        assert_eq!(s.ask(&surface, x, y, serial), START, "({x}, {y})");
    }
    assert_eq!(s.ask(&surface, 40.0, 40.0, serial.wrapping_sub(1)), START);
}

#[test]
fn a_client_without_the_pointer_gets_nothing() {
    let mut s = Setup::new();
    // The pointer is on the other window now.
    let old = s.serial();
    let other = s.fx.server.state.clients[0].window.clone();
    let at = s.fx.server.state.space.element_location(&other).unwrap();
    let state = &mut s.fx.server.state;
    state.warp_pointer(at.x as f64 + 5.0, at.y as f64 + 5.0);
    s.fx.roundtrip(s.other.0);
    let before = s.pointer_at();
    let surface = s.surface.clone();
    assert_eq!(s.ask(&surface, 40.0, 40.0, old), before);

    // And a surface of its own that is not on screen is no target either.
    s.put_pointer_in_window();
    let (_compositor, hidden) = s.fx.client(s.id).create_surface();
    let serial = s.serial();
    assert_eq!(s.ask(&hidden, 1.0, 1.0, serial), START);
}

#[test]
fn a_locked_pointer_and_the_overview_refuse_it() {
    let mut s = Setup::new();
    let (surface, pointer, serial) = (s.surface.clone(), s.pointer.clone(), s.serial());
    s.fx.server.state.open_overview();
    assert!(s.fx.server.state.is_overview_open());
    let before = s.pointer_at();
    assert_eq!(s.ask(&surface, 40.0, 40.0, serial), before);
    s.fx.server.state.close_overview(None);

    let mut s = Setup::new();
    let (surface2, pointer2, serial) = (s.surface.clone(), s.pointer.clone(), s.serial());
    drop((surface, pointer));
    let locked = s.fx.client(s.id).lock_pointer(&surface2, &pointer2);
    surface2.commit();
    s.fx.client(s.id).flush();
    s.fx.roundtrip(s.id);
    assert_eq!(s.ask(&surface2, 40.0, 40.0, serial), START);
    // The control: unlocked, the same request goes through.
    locked.destroy();
    assert_eq!(s.ask(&surface2, 40.0, 40.0, serial), (40.0, 40.0));
}
