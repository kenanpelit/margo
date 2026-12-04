//! What the lock screen shows besides the lock surface (niri 886f4294,
//! 2da4b28a): the lock surface's own popups (a dropdown on the lock
//! screen; an input method's candidate window while typing the
//! password) and the input method's layer surfaces (an on-screen
//! keyboard to type it with). Nothing else of the desktop is drawn or
//! reachable while locked.

use smithay::{
    desktop::{LayerSurface, layer_map_for_output},
    output::Output,
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    wayland::{input_method::InputMethodSeat, shell::wlr_layer::Layer},
};

use super::MargoState;

impl MargoState {
    /// Whether `surface` is one of the lock surfaces.
    pub(crate) fn is_lock_surface(&self, surface: &WlSurface) -> bool {
        self.lock_surfaces
            .iter()
            .any(|(_, l)| l.wl_surface() == surface)
    }

    /// The layer surfaces on `output` the lock screen shows and lets you
    /// touch, topmost first: the Overlay and Top layers of the client that
    /// holds the input method (an on-screen keyboard). Any other client's
    /// layers stay hidden.
    pub(crate) fn lock_screen_layers(&self, output: &Output) -> Vec<LayerSurface> {
        let Some(ime) = self.seat.input_method().client() else {
            return Vec::new();
        };
        let map = layer_map_for_output(output);
        [Layer::Overlay, Layer::Top]
            .into_iter()
            .flat_map(|layer| map.layers_on(layer).rev())
            .filter(|l| l.wl_surface().client().as_ref() == Some(&ime))
            .cloned()
            .collect()
    }
}
