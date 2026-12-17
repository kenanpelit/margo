//! Compositor-initiated move / resize grabs (`moveresize,curmove` and
//! `moveresize,curresize`). The grab types themselves live in
//! `input::grabs`.

use super::dispatch::MIN_FLOAT_SIZE;
use super::*;
use crate::state::FullscreenMode;

impl MargoState {
    /// Start an interactive move grab on the currently focused window.
    /// Triggered by the `moveresize,curmove` action (typically a super+
    /// left-drag mousebind). No-op if there's no focused client or no
    /// pointer button is currently pressed.
    pub fn start_interactive_move(&mut self) {
        let Some(idx) = self.focused_client_idx() else {
            return;
        };
        let window = self.clients[idx].window.clone();
        let original_float_geom = self.clients[idx].float_geom;
        let fullscreen_before = self.leave_fullscreen_for_move(idx);
        let start = if fullscreen_before.mode == FullscreenMode::Off {
            self.clients[idx].geom
        } else {
            self.clients[idx].float_geom
        };
        let initial_loc =
            smithay::utils::Point::<i32, smithay::utils::Logical>::from((start.x, start.y));
        // Remember the pre-grab tiled state so the grab's drop
        // handler can decide between "swap with target tile" and
        // "restore to original float geometry". A client governed by
        // `Mosaic` counts too (it's always `is_floating`, but dropping it
        // on another Mosaic client should still swap their packing order)
        // — see `resolve_drag_tile_drop`.
        let was_tiled = !self.clients[idx].is_floating
            || self.clients[idx].auto_float_owner == Some(crate::layout::LayoutId::Mosaic);
        self.clients[idx].interactive_grab = true;
        let Some(pointer) = self.seat.get_pointer() else {
            return;
        };
        // Use the most recent serial we've seen — we're driving the grab
        // ourselves from a synthesized command, so just take the next one.
        let serial = SERIAL_COUNTER.next_serial();
        let start_data = smithay::input::pointer::GrabStartData {
            focus: None,
            button: 0x110, // BTN_LEFT
            location: smithay::utils::Point::<f64, smithay::utils::Logical>::from((
                self.input_pointer.x,
                self.input_pointer.y,
            )),
        };
        let grab = crate::input::grabs::MoveSurfaceGrab {
            start_data,
            window,
            initial_loc,
            was_tiled,
            original_float_geom,
            fullscreen_before,
        };
        pointer.set_grab(self, grab, serial, smithay::input::pointer::Focus::Clear);
    }

    /// Start an interactive resize grab on the focused window. Edge
    /// defaults to bottom-right (the natural drag-corner gesture). If
    /// you want a specific edge, pass it in the action arg later.
    pub fn start_interactive_resize(&mut self) {
        let Some(idx) = self.focused_client_idx() else {
            return;
        };
        let c = &self.clients[idx];
        let window = c.window.clone();
        let initial_loc =
            smithay::utils::Point::<i32, smithay::utils::Logical>::from((c.geom.x, c.geom.y));
        let initial_size = smithay::utils::Size::<i32, smithay::utils::Logical>::from((
            c.geom.width.max(1),
            c.geom.height.max(1),
        ));
        let (edges, corner) = crate::input::grabs::resize_corner(
            self.config.drag_corner,
            (self.input_pointer.x, self.input_pointer.y),
            c.geom,
        );
        self.clients[idx].interactive_grab = true;
        let Some(pointer) = self.seat.get_pointer() else {
            return;
        };
        let serial = SERIAL_COUNTER.next_serial();
        // `drag_warp_cursor`: start the drag with the pointer on the
        // grabbed corner, so the corner tracks the cursor exactly.
        if self.config.drag_warp_cursor {
            let old = smithay::utils::Point::from((self.input_pointer.x, self.input_pointer.y));
            self.input_pointer.x = corner.x;
            self.input_pointer.y = corner.y;
            self.clamp_pointer_to_outputs();
            pointer.motion(
                self,
                None,
                &smithay::input::pointer::MotionEvent {
                    location: smithay::utils::Point::from((
                        self.input_pointer.x,
                        self.input_pointer.y,
                    )),
                    serial,
                    time: smithay::backend::input::InputTime::from_millis(crate::utils::now_ms()),
                },
            );
            pointer.frame(self);
            for output in self
                .space
                .output_under(old)
                .chain(self.space.output_under(corner))
                .cloned()
                .collect::<Vec<_>>()
            {
                self.request_repaint_output(&output);
            }
        }
        let start_data = smithay::input::pointer::GrabStartData {
            focus: None,
            button: 0x111, // BTN_RIGHT
            location: smithay::utils::Point::<f64, smithay::utils::Logical>::from((
                self.input_pointer.x,
                self.input_pointer.y,
            )),
        };
        let grab = crate::input::grabs::ResizeSurfaceGrab {
            start_data,
            window,
            edges,
            initial_loc,
            initial_size,
        };
        pointer.set_grab(self, grab, serial, smithay::input::pointer::Focus::Clear);
    }

    /// A fullscreen (or maximised) window being dragged leaves that state
    /// for the drag, so it can be moved like any other (mango `20f18c91`).
    /// Its floating geometry is placed under the cursor at the same relative
    /// spot the cursor had on the fullscreen window, so the pointer keeps
    /// holding it. Returns the mode to put back when the drag ends
    /// ([`Self::restore_fullscreen_after_move`]); `Off` when it was not
    /// fullscreen.
    pub(crate) fn leave_fullscreen_for_move(&mut self, idx: usize) -> FullscreenBeforeDrag {
        let Some(c) = self.clients.get(idx) else {
            return FullscreenBeforeDrag::default();
        };
        let before = FullscreenBeforeDrag {
            mode: c.fullscreen_mode,
            floating: c.is_floating,
        };
        if before.mode == FullscreenMode::Off {
            return before;
        }
        let full = c.geom;
        self.set_client_fullscreen_mode(idx, FullscreenMode::Off);
        let c = &mut self.clients[idx];
        if c.float_geom.width < MIN_FLOAT_SIZE || c.float_geom.height < MIN_FLOAT_SIZE {
            // Never floated: take the size the layout gives it now.
            c.float_geom = c.geom;
        }
        let (px, py) = (self.input_pointer.x, self.input_pointer.y);
        let g = &mut c.float_geom;
        g.x = grab_origin(px, full.x, full.width, g.width);
        g.y = grab_origin(py, full.y, full.height, g.height);
        before
    }

    /// End of a drag that began with [`Self::leave_fullscreen_for_move`]:
    /// the window is fullscreen again, where it was dropped, and tiled or
    /// floating as before (a drop on a tile has swapped it there).
    pub(crate) fn restore_fullscreen_after_move(
        &mut self,
        window: &smithay::desktop::Window,
        before: FullscreenBeforeDrag,
    ) {
        if before.mode == FullscreenMode::Off {
            return;
        }
        let Some(idx) = self.client_idx(window) else {
            return;
        };
        self.clients[idx].is_floating = before.floating;
        self.set_client_fullscreen_mode(idx, before.mode);
    }
}

/// A window's fullscreen state before a drag took it out of it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FullscreenBeforeDrag {
    /// `Off` when the window was not fullscreen: nothing to put back.
    pub mode: FullscreenMode,
    pub floating: bool,
}

/// Where a window of length `len` starts so that point `p`, which was at a
/// fraction of the `full_len` span starting at `full_start`, is at the same
/// fraction of it.
pub(crate) fn grab_origin(p: f64, full_start: i32, full_len: i32, len: i32) -> i32 {
    let frac = if full_len > 0 {
        ((p - f64::from(full_start)) / f64::from(full_len)).clamp(0.0, 1.0)
    } else {
        0.5
    };
    (p - frac * f64::from(len)).round() as i32
}
