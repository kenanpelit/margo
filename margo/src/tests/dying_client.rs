//! A client that dies (SIGKILL, crash) while it has the focus.
//!
//! libwayland then destroys the client's objects one by one, in id order.
//! margo moves the focus away on the first of them, while the client's
//! keyboard, pointer or text input may still be there. Sending an event to one
//! of those panics inside wayland-backend, in a C callback: the whole session
//! aborts. Object ids are reused, so any order can happen.

use smithay::reexports::wayland_protocols::wp::text_input::zv3::client::{
    zwp_text_input_manager_v3::ZwpTextInputManagerV3, zwp_text_input_v3::ZwpTextInputV3,
};
use smithay::reexports::wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1::{Layer, ZwlrLayerShellV1},
    zwlr_layer_surface_v1::KeyboardInteractivity,
};
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_keyboard::WlKeyboard;
use wayland_client::protocol::wl_seat::WlSeat;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};

use super::client::{ClientId, ClientState};
use super::fixture::Fixture;
use crate::state::FocusTarget;

macro_rules! ignore_events {
    ($($proxy:ty),*) => {$(
        impl Dispatch<$proxy, ()> for ClientState {
            fn event(
                _: &mut Self,
                _: &$proxy,
                _: <$proxy as Proxy>::Event,
                _: &(),
                _: &Connection,
                _: &QueueHandle<Self>,
            ) {
            }
        }
    )*};
}
ignore_events!(WlKeyboard, ZwpTextInputManagerV3, ZwpTextInputV3);

#[derive(Clone, Copy, PartialEq)]
enum Device {
    Keyboard,
    Pointer,
    TextInput,
}

fn focus(fx: &Fixture) -> Option<FocusTarget> {
    fx.server.state.seat.get_keyboard()?.current_focus()
}

/// Open `layers` menus of one client, with `device` as its youngest object.
/// Each layer surface is older than the `wl_surface` it belongs to.
fn menus(fx: &mut Fixture, device: Device, layers: usize) -> ClientId {
    let id = fx.add_client();
    let compositor: WlCompositor = fx.client(id).bind_global(6);
    let shell: ZwlrLayerShellV1 = fx.client(id).bind_global(4);
    let seat: WlSeat = fx.client(id).bind_global(7);
    let text_inputs: ZwpTextInputManagerV3 = fx.client(id).bind_global(1);
    fx.roundtrip(id);

    let qh = fx.client(id).qh.clone();
    for _ in 0..layers {
        let spare: Vec<_> = (0..4).map(|_| compositor.create_surface(&qh, ())).collect();
        let surface = compositor.create_surface(&qh, ());
        for old in &spare {
            old.destroy();
        }
        fx.client(id).flush();
        fx.roundtrip(id);
        let _reuses_the_sync_id = compositor.create_surface(&qh, ());
        let layer = shell.get_layer_surface(&surface, None, Layer::Top, "menu".into(), &qh, ());
        assert!(layer.id().protocol_id() < surface.id().protocol_id());
        layer.set_size(100, 30);
        layer.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
        surface.commit();
        fx.client(id).flush();
        fx.roundtrip(id);
        let buffer = fx.client(id).create_shm_buffer(100, 30);
        surface.attach(Some(&buffer), 0, 0);
        surface.commit();
        fx.client(id).flush();
        fx.roundtrip(id);
    }

    // Take the ids that are free again, so the device is the last to go.
    for _ in 0..16 {
        compositor.create_surface(&qh, ());
    }
    match device {
        Device::Keyboard => drop(seat.get_keyboard(&qh, ())),
        Device::Pointer => drop(seat.get_pointer(&qh, ())),
        Device::TextInput => drop(text_inputs.get_text_input(&seat, &qh, ())),
    }
    fx.client(id).flush();
    fx.roundtrip(id);
    id
}

fn a_menu_dies(device: Device, layers: usize) {
    let mut fx = Fixture::new();
    fx.server.state.config.animations = false;
    fx.add_keyboard();
    fx.add_output("DP-1", (1920, 1080));

    let win = fx.add_client();
    let (_toplevel, surface) = fx.client(win).create_toplevel();
    surface.commit();
    fx.client(win).flush();
    fx.roundtrip(win);

    let menu = menus(&mut fx, device, layers);
    if device == Device::Pointer {
        let state = &mut fx.server.state;
        (state.input_pointer.x, state.input_pointer.y) = (960.0, 540.0);
        state.refresh_pointer_focus();
        let pointer = state.seat.get_pointer().expect("a pointer");
        assert!(
            pointer.current_focus().is_some(),
            "the menu is under the pointer"
        );
    }
    assert!(matches!(focus(&fx), Some(FocusTarget::LayerSurface(_))));

    fx.kill_client(menu);
    fx.roundtrip(win);

    assert!(
        matches!(focus(&fx), Some(FocusTarget::Window(_))),
        "the window under the menu gets the focus back"
    );
}

#[test]
fn a_menu_with_a_text_field_dies() {
    a_menu_dies(Device::TextInput, 1);
}

#[test]
fn a_menu_with_a_late_keyboard_dies() {
    a_menu_dies(Device::Keyboard, 1);
}

#[test]
fn a_menu_under_the_pointer_dies() {
    a_menu_dies(Device::Pointer, 1);
}

/// The focus must not go from one surface of the dying client to its next.
#[test]
fn a_client_with_two_menus_dies() {
    a_menu_dies(Device::TextInput, 2);
    a_menu_dies(Device::Keyboard, 2);
    a_menu_dies(Device::Pointer, 2);
}
