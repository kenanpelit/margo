//! `wp_pointer_warp_v1` handler: a client asks for the pointer to be put on
//! a spot of its own window (niri `d9656a7b`).
//!
//! SDL re-centres the mouse with it and Wine implements `SetCursorPos` on
//! top of it. The global alone tells them that it works, so every request
//! is either carried out or refused by the rules below, never ignored.
//!
//! The client must hold the pointer (the serial of its last `enter`), and
//! the target must lie on a surface of the window the pointer is on, on the
//! same monitor, and inside an active pointer constraint. That way no
//! client can take the pointer away from another one.

use smithay::{
    backend::renderer::utils::with_renderer_surface_state,
    desktop::PopupPointerGrab,
    input::pointer::{ClickGrab, PointerGrab, PointerHandle},
    reexports::wayland_server::{
        Resource,
        protocol::{wl_pointer::WlPointer, wl_surface::WlSurface},
    },
    utils::{Logical, Point, Serial},
    wayland::{
        compositor::{SubsurfaceCachedState, get_parent, with_states},
        pointer_constraints::{PointerConstraint, with_pointer_constraint},
        pointer_warp::PointerWarpHandler,
    },
};

use crate::state::MargoState;

impl PointerWarpHandler for MargoState {
    fn warp_pointer(
        &mut self,
        surface: WlSurface,
        pointer: WlPointer,
        pos: Point<f64, Logical>,
        serial: Serial,
    ) {
        if let Some(target) = self.client_warp_target(&surface, &pointer, pos, serial) {
            MargoState::warp_pointer(self, target.x, target.y);
        }
    }
}

impl MargoState {
    /// Where a client's warp request puts the pointer, in global
    /// coordinates; `None` when it is refused.
    fn client_warp_target(
        &self,
        surface: &WlSurface,
        pointer: &WlPointer,
        pos: Point<f64, Logical>,
        serial: Serial,
    ) -> Option<Point<f64, Logical>> {
        let handle = self.seat.get_pointer()?;
        if PointerHandle::from_resource(pointer).as_ref() != Some(&handle)
            || handle.last_enter() != Some(serial)
            // Windows are shown scaled there, so their coordinates mean
            // nothing on screen.
            || self.is_overview_open()
        {
            return None;
        }

        // Any surface in the subsurface tree the pointer is on.
        let focused = handle.current_focus()?;
        let (focused_root, focused_offset) = subsurface_root_and_offset(&focused);
        let (target_root, target_offset) = subsurface_root_and_offset(surface);
        if focused_root != target_root {
            return None;
        }
        let size = with_renderer_surface_state(surface, |s| s.surface_size())
            .flatten()?
            .to_f64();
        if !(0.0 <= pos.x && pos.x < size.w && 0.0 <= pos.y && pos.y < size.h) {
            return None;
        }

        // While a button is held the client gets coordinates relative to
        // where its surface was at the press, so take the origin from there.
        // margo's own grabs (moving or resizing a window) own the pointer.
        let click = match handle.with_grab(|_, grab| {
            let click = grab.downcast_ref::<ClickGrab<Self>>();
            let menu = grab.downcast_ref::<PopupPointerGrab<Self>>().is_some();
            (click.map(|grab| grab.start_data().clone()), menu)
        }) {
            Some((None, false)) => return None,
            Some((click, _)) => click,
            None => None,
        };
        let in_click = click.is_some();
        let (origin, from) = match click {
            Some(start) => (start.focus, start.location),
            None => {
                let here = handle.current_location();
                (self.pointer_surface_under(here), here)
            }
        };
        let (_, focused_origin) = origin.filter(|(surface, _)| *surface == focused)?;
        let target = focused_origin - focused_offset + target_offset + pos;

        let under = self.pointer_surface_under(target).map(|(s, _)| s);
        let allowed = with_pointer_constraint(&focused, &handle, |constraint| {
            let Some(constraint) = constraint.filter(|c| c.is_active()) else {
                return true;
            };
            match &*constraint {
                PointerConstraint::Locked(_) => false,
                PointerConstraint::Confined(confined) => {
                    // The surface check catches a hole in the input region,
                    // which the constraint's own region need not have.
                    let local = (target - focused_origin).to_i32_round();
                    under.as_ref() == Some(&focused)
                        && confined.region().is_none_or(|r| r.contains(local))
                }
            }
        });
        // Part of a window can hang over onto the next monitor.
        let output = |p| self.space.output_under(p).next();
        if !allowed || output(from)? != output(target)? {
            return None;
        }
        // Without a held button the focus follows the pointer, so the spot
        // must belong to this client and not to something above its window.
        if !in_click && under?.client() != focused.client() {
            return None;
        }
        Some(target)
    }
}

/// The root of a subsurface tree and where `surface` sits in it.
fn subsurface_root_and_offset(surface: &WlSurface) -> (WlSurface, Point<f64, Logical>) {
    let mut root = surface.clone();
    let mut offset = Point::default();
    while let Some(parent) = get_parent(&root) {
        offset += with_states(&root, |states| {
            states
                .cached_state
                .get::<SubsurfaceCachedState>()
                .current()
                .location
                .to_f64()
        });
        root = parent;
    }
    (root, offset)
}
