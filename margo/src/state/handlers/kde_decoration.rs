//! `org_kde_kwin_server_decoration` handler.
//!
//! Legacy KDE protocol kept around so older Qt5 / KDE apps that
//! predate xdg-decoration negotiate decorations correctly. Margo's
//! global decoration policy is SSD-first (compositor draws the
//! decorations), so the default mode passed to the state is
//! `Mode::Server` and the trait's default `request_mode` body
//! (acknowledge whatever the client asked for) is enough — margo
//! doesn't enforce a stricter policy here, since clients ignoring
//! the suggested mode is allowed by the protocol.

use smithay::reexports::wayland_protocols_misc::server_decoration::server::org_kde_kwin_server_decoration::{
    Mode, OrgKdeKwinServerDecoration,
};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::{Resource, WEnum};
use smithay::wayland::shell::kde::decoration::{KdeDecorationHandler, KdeDecorationState};

use crate::state::MargoState;

impl KdeDecorationHandler for MargoState {
    fn kde_decoration_state(&self) -> &KdeDecorationState {
        &self.protocols.kde_decoration
    }

    // The mode is remembered for the `csd:` window-rule condition
    // (`MargoState::client_draws_decorations`).
    fn new_decoration(&mut self, surface: &WlSurface, _decoration: &OrgKdeKwinServerDecoration) {
        self.kde_client_side.insert(surface.id(), false);
    }

    fn request_mode(
        &mut self,
        surface: &WlSurface,
        decoration: &OrgKdeKwinServerDecoration,
        mode: WEnum<Mode>,
    ) {
        if let WEnum::Value(mode) = mode {
            decoration.mode(mode);
            self.kde_client_side
                .insert(surface.id(), mode == Mode::Client);
        }
    }

    fn release(&mut self, _decoration: &OrgKdeKwinServerDecoration, surface: &WlSurface) {
        self.kde_client_side.remove(&surface.id());
    }
}
