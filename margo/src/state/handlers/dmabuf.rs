//! `linux-dmabuf-v1` + `linux-drm-syncobj-v1` (explicit-sync) handlers.
//!
//! `DmabufHandler::dmabuf_imported` is the gate Firefox / Chromium /
//! GTK / Qt clients hit when they hand us a buffer over dmabuf
//! instead of SHM — we have the backend's renderer ([`DmabufRenderer`])
//! import it, then signal success / failure on the notifier.
//!
//! The drm-syncobj global is opt-in (`syncobj_enable`): the udev
//! backend creates `drm_syncobj_state` at start-up only when it is set
//! and the primary DRM node supports syncobj eventfds; otherwise
//! `drm_syncobj_state()` returns `None` and smithay refuses to bind.
//! With it up, acquire points are waited on by the pre-commit hook in
//! `handlers/compositor.rs`, and smithay signals release points when
//! the last reference to a buffer drops.

use std::{cell::Cell, rc::Rc, time::Duration};

use smithay::{
    backend::allocator::dmabuf::Dmabuf,
    reexports::{
        calloop::timer::{TimeoutAction, Timer},
        wayland_server::protocol::wl_buffer::WlBuffer,
    },
    wayland::{
        dmabuf::{DmabufGlobal, DmabufHandler, DmabufState, ImportNotifier, get_dmabuf},
        drm_syncobj::{DrmSyncobjHandler, DrmSyncobjState},
    },
};

use crate::state::MargoState;

/// How long destroyed buffers are gathered before the renderer lets go of
/// them.
const CLEANUP_DELAY: Duration = if cfg!(test) {
    Duration::from_millis(10)
} else {
    Duration::from_secs(1)
};

/// What the handlers need of the backend's renderer. A backend without one
/// (tests, nested) leaves it out: every buffer is accepted then and only
/// imported when it is drawn.
pub struct DmabufRenderer {
    import: Box<dyn Fn(&Dmabuf) -> bool>,
    drop_dead_textures: Box<dyn Fn()>,
    cleanup_armed: Cell<bool>,
}

impl DmabufRenderer {
    pub fn new(
        import: impl Fn(&Dmabuf) -> bool + 'static,
        drop_dead_textures: impl Fn() + 'static,
    ) -> Rc<Self> {
        Rc::new(Self {
            import: Box::new(import),
            drop_dead_textures: Box::new(drop_dead_textures),
            cleanup_armed: Cell::new(false),
        })
    }
}

impl MargoState {
    /// A client destroyed `buffer`. The renderer holds a texture for every
    /// imported dmabuf and lets go of dead ones when it finishes a frame, so
    /// with the monitors off they piled up as long as a client kept making
    /// new buffers (niri `a5920c9c`). niri cleans up every second; here only
    /// a destroyed buffer starts the timer, and an idle session sleeps on.
    pub(super) fn dmabuf_destroyed(&mut self, buffer: &WlBuffer) {
        if get_dmabuf(buffer).is_err() {
            return;
        }
        let Some(renderer) = self.dmabuf_renderer.clone() else {
            return;
        };
        if renderer.cleanup_armed.replace(true) {
            return;
        }
        let timer = Timer::from_duration(CLEANUP_DELAY);
        let armed = renderer.clone();
        let res = self.loop_handle.insert_source(timer, move |_, _, _| {
            renderer.cleanup_armed.set(false);
            (renderer.drop_dead_textures)();
            TimeoutAction::Drop
        });
        if let Err(err) = res {
            tracing::warn!(error = %err, "could not start the buffer cleanup timer");
            armed.cleanup_armed.set(false);
        }
    }
}

impl DmabufHandler for MargoState {
    fn dmabuf_state(&mut self) -> &mut DmabufState {
        &mut self.protocols.dmabuf
    }

    fn dmabuf_imported(
        &mut self,
        _global: &DmabufGlobal,
        dmabuf: Dmabuf,
        notifier: ImportNotifier,
    ) {
        let imported = self
            .dmabuf_renderer
            .as_ref()
            .is_none_or(|renderer| (renderer.import)(&dmabuf));

        if imported {
            let _ = notifier.successful::<Self>();
        } else {
            notifier.failed();
        }
    }
}

impl DrmSyncobjHandler for MargoState {
    fn drm_syncobj_state(&mut self) -> Option<&mut DrmSyncobjState> {
        self.protocols.drm_syncobj.as_mut()
    }
}
