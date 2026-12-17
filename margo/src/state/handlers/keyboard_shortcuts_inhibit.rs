//! `zwp_keyboard_shortcuts_inhibit_v1` handler.
//!
//! Clients that need to grab every keystroke (vncviewer, RDP clients,
//! VirtualBox, browser-based remote-desktop apps) request an inhibitor
//! for their focused surface. While the inhibitor is active, margo
//! forwards every key (including its own keybindings — Super, Alt+Tab,
//! etc.) straight to the client, so the keys reach the guest session.
//!
//! Policy: auto-activate on creation, mirroring niri. A future
//! confirmation-dialog policy can hook in via `new_inhibitor` if a
//! security/UX preference is added.
//!
//! The actual short-circuit lives in `input_handler/keyboard.rs`'s
//! `keyboard.input(...)` filter — this file owns the protocol lifecycle
//! only.

use smithay::{
    reexports::wayland_server::Resource,
    wayland::keyboard_shortcuts_inhibit::{
        KeyboardShortcutsInhibitHandler, KeyboardShortcutsInhibitState, KeyboardShortcutsInhibitor,
    },
};

use crate::state::MargoState;

impl KeyboardShortcutsInhibitHandler for MargoState {
    fn keyboard_shortcuts_inhibit_state(&mut self) -> &mut KeyboardShortcutsInhibitState {
        &mut self.protocols.keyboard_shortcuts_inhibit
    }

    fn new_inhibitor(&mut self, inhibitor: KeyboardShortcutsInhibitor) {
        let surface = inhibitor.wl_surface().clone();
        // mango: `allow_shortcuts_inhibit = 0` (or margo's 2, deny new)
        // never honours an inhibitor; a window rule
        // `allow_shortcuts_inhibit:0` refuses it per client. Layer
        // surfaces follow the global setting only.
        let allowed = self.config.allow_shortcuts_inhibit == margo_config::ShortcutsInhibit::Enable
            && self
                .client_idx_for_surface(&surface)
                .is_none_or(|idx| self.clients[idx].allow_shortcuts_inhibit);
        if allowed {
            inhibitor.activate();
        }
        tracing::info!(
            surface = ?surface.id(),
            allowed,
            "keyboard-shortcuts-inhibit: new inhibitor",
        );
        self.keyboard_shortcuts_inhibiting_surfaces
            .insert(surface, inhibitor);
    }

    fn inhibitor_destroyed(&mut self, inhibitor: KeyboardShortcutsInhibitor) {
        let surface = inhibitor.wl_surface().clone();
        tracing::debug!(
            surface = ?surface.id(),
            "keyboard-shortcuts-inhibit: inhibitor destroyed",
        );
        self.keyboard_shortcuts_inhibiting_surfaces.remove(&surface);
    }
}

impl MargoState {
    /// Whether margo's binds are off for the keyboard focus: it holds an
    /// active `zwp_keyboard_shortcuts_inhibit_v1` inhibitor, or it is a
    /// window with the rule `shortcuts_inhibit:1`.
    pub fn shortcuts_inhibited_by_focus(&self) -> bool {
        let Some(focus) = self.seat.get_keyboard().and_then(|kb| kb.current_focus()) else {
            return false;
        };
        if let crate::state::FocusTarget::Window(w) = &focus
            && self
                .client_idx(w)
                .is_some_and(|idx| self.clients[idx].force_shortcuts_inhibit)
        {
            return true;
        }
        smithay::wayland::seat::WaylandFocus::wl_surface(&focus)
            .and_then(|surface| self.keyboard_shortcuts_inhibiting_surfaces.get(&*surface))
            .is_some_and(KeyboardShortcutsInhibitor::is_active)
    }
}
