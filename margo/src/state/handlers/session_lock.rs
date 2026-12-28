//! `ext-session-lock-v1` handler — locking + unlocking + per-output
//! lock surfaces.
//!
//! The protocol requires the compositor to send a configure with a
//! non-zero size before the client attaches a buffer; without it the
//! lock surface stays unmapped and the screen renders solid black
//! ("alt+l → black screen" symptom).

use smithay::{
    backend::input::InputTime,
    input::pointer::CursorImageStatus,
    output::Output,
    reexports::wayland_protocols::ext::session_lock::v1::server::ext_session_lock_v1::ExtSessionLockV1,
    reexports::wayland_server::Resource,
    reexports::wayland_server::protocol::wl_output::WlOutput,
    utils::{SERIAL_COUNTER, Size},
    wayland::session_lock::{
        LockSurface, SessionLockHandler, SessionLockManagerState, SessionLocker,
    },
};

use crate::state::MargoState;

impl SessionLockHandler for MargoState {
    fn lock_state(&mut self) -> &mut SessionLockManagerState {
        &mut self.protocols.session_lock
    }

    fn lock(&mut self, confirmation: SessionLocker) {
        tracing::info!(
            "session_lock: lock() called (was locked={}, lock_surfaces={})",
            self.session_locked,
            self.lock_surfaces.len()
        );
        // Only one live locker at a time (niri does the same). Confirming a
        // second lock would make it the owner, and its `unlock_and_destroy`
        // would then unlock the session the first locker is holding.
        // Dropping `confirmation` sends `finished` to the refused client.
        if self.session_locked
            && self
                .session_lock_owner
                .as_ref()
                .is_some_and(|lock| lock.is_alive())
        {
            tracing::warn!("session_lock: refusing lock, already locked by a live client");
            return;
        }
        let lock = confirmation.ext_session_lock().clone();
        confirmation.lock();
        self.session_lock_owner = Some(lock);
        self.session_locked = true;
        self.mark_state_dirty();
        // The protocol is now locked even before the client creates its first
        // lock surface. Clear any desktop focus immediately so keys arriving
        // in that gap can never be forwarded to the previously focused app.
        if let Some(pointer) = self.seat.get_pointer() {
            pointer.unset_grab(self, SERIAL_COUNTER.next_serial(), InputTime::now());
        }
        if let Some(keyboard) = self.seat.get_keyboard() {
            keyboard.unset_grab(self);
        }
        self.set_keyboard_focus(None, SERIAL_COUNTER.next_serial());
        if let Some(touch) = self.seat.get_touch() {
            touch.unset_grab(self);
            // A finger already down on a window keeps its focus in smithay;
            // without a cancel its motion would still reach that window
            // behind the lock.
            touch.cancel(self);
        }
        self.cursor_status = CursorImageStatus::default_named();
        self.input_gesture = Default::default();
        self.input_touch = Default::default();
        self.arrange_all();
    }

    fn unlock(&mut self) {
        tracing::info!("session_lock: unlock() called");
        // The locker authenticated the user: drop the lock state, reset
        // the locker-restart budget, finish the maps deferred while locked
        // (they stayed deferred so they could neither map nor steal focus)
        // and push focus back to a real window, so keys reach the toplevel
        // without nudging the mouse first.
        self.end_session_lock();
    }

    /// For a lock the compositor has yet to confirm. `lock` confirms or
    /// refuses at once, so there is never one to drop here.
    fn lock_destroyed(&mut self, _lock: &ExtSessionLockV1) {}

    fn new_surface(&mut self, surface: LockSurface, output: WlOutput) {
        let Some(output) = Output::from_resource(&output) else {
            tracing::warn!("session_lock: new_surface for unknown output");
            return;
        };

        // CRITICAL: ext-session-lock-v1 requires the compositor to send a
        // configure WITH a non-zero size before the client will attach a
        // buffer. Without this, the lock surface stays unmapped and we
        // render solid black with just the cursor on top.
        let size = lock_surface_size(&output);

        surface.with_pending_state(|state| {
            state.size = Some(size);
        });
        crate::state::handlers::compositor::send_scale_transform(
            surface.wl_surface(),
            output.current_scale(),
            output.current_transform(),
        );
        surface.send_configure();

        tracing::info!(
            "session_lock: new lock surface on {} size {}x{}",
            output.name(),
            size.w,
            size.h
        );

        self.lock_surfaces.push((output.clone(), surface));
        // Don't try to set focus here: the wl_surface exists but has no
        // buffer yet, so `wl_keyboard.enter` arrives before Qt's
        // QQuickWindow is paint-ready and the password TextInput's
        // `forceActiveFocus()` no-ops. The commit handler runs the
        // refresh once the surface attaches its first buffer, which
        // both fixes that timing AND picks the lock surface on the
        // user's monitor instead of the first one in `lock_surfaces`.
        self.request_repaint_output(&output);
    }
}

/// The size a lock surface on `output` must cover: the output's logical
/// size (mode, rotated by its transform, divided by its scale).
pub(crate) fn lock_surface_size(output: &Output) -> Size<u32, smithay::utils::Logical> {
    output
        .current_mode()
        .map(|m| {
            // Apply the output's transform so portrait outputs get the
            // logical (post-transform) size.
            let transform = output.current_transform();
            let physical = transform.transform_size(m.size);
            let scale = output.current_scale().fractional_scale();
            Size::<u32, smithay::utils::Logical>::from((
                (physical.w as f64 / scale).round().max(1.0) as u32,
                (physical.h as f64 / scale).round().max(1.0) as u32,
            ))
        })
        .unwrap_or_else(|| Size::<u32, smithay::utils::Logical>::from((1280, 720)))
}

impl MargoState {
    /// Re-configure the lock surfaces on `output` after its mode, scale or
    /// transform changed, so they keep covering the whole output. Also
    /// re-sends the preferred buffer scale / transform.
    pub(crate) fn reconfigure_lock_surfaces(&self, output: &Output) {
        let size = lock_surface_size(output);
        for (_, surface) in self.lock_surfaces.iter().filter(|(o, _)| o == output) {
            surface.with_pending_state(|state| state.size = Some(size));
            crate::state::handlers::compositor::send_scale_transform(
                surface.wl_surface(),
                output.current_scale(),
                output.current_transform(),
            );
            surface.send_configure();
        }
    }
}
