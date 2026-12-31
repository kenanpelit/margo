//! `wp_security_context_v1` handler.
//!
//! Sandboxed clients (Flatpak, Snap-style isolation engines) call
//! through this protocol to ask the compositor to listen on a
//! separate socket the sandbox engine pre-allocates, so the
//! sandboxed app talks Wayland through it. The compositor inserts
//! the listener source into its calloop and accepts incoming
//! connections from there.
//!
//! Clients that connect through such a socket get
//! `MargoClientData { restricted: true }`, and every privileged global
//! (screen capture, clipboard managers, virtual input, session lock,
//! layer shell, output management, window lists, …) filters them out via
//! `state::client_is_unrestricted` — the same split niri makes.
//!
//! [`listen_restricted`] offers the same to sandboxes that don't speak the
//! protocol (a container, bubblewrap): a second socket whose clients are
//! restricted from the start.

use std::{
    ffi::{OsStr, OsString},
    os::unix::net::UnixStream,
    sync::Arc,
};

use smithay::{
    reexports::calloop::LoopHandle,
    wayland::{
        security_context::{
            SecurityContext, SecurityContextHandler, SecurityContextListenerSource,
        },
        socket::ListeningSocketSource,
    },
};

use crate::state::{MargoClientData, MargoState};

/// Name of the restricted socket beside `socket` (niri `0a7be692` appends
/// the word). In front, because scripts find the session with
/// `$XDG_RUNTIME_DIR/wayland-*`: a screen locker started on the restricted
/// socket would not get to lock.
pub fn restricted_socket_name(socket: &OsStr) -> OsString {
    let mut name = OsString::from("restricted-");
    name.push(socket);
    name
}

/// Open a restricted socket called `name`. margo runs without it when that
/// fails.
pub fn listen_restricted(loop_handle: &LoopHandle<'static, MargoState>, name: &OsStr) {
    let source = match ListeningSocketSource::with_name(name) {
        Ok(source) => source,
        Err(err) => {
            tracing::warn!(error = %err, ?name, "no restricted Wayland socket");
            return;
        }
    };
    match loop_handle.insert_source(source, |stream, _, state| {
        state.insert_restricted_client(stream);
    }) {
        Ok(_) => tracing::info!("Restricted Wayland socket: {name:?}"),
        Err(err) => tracing::warn!(error = %err, "no restricted Wayland socket"),
    }
}

impl MargoState {
    /// Take on a client that must not see the privileged globals.
    ///
    /// The data must be `MargoClientData` (not `()`): every client needs a
    /// `CompositorClientState`, and `client_compositor_state` panics
    /// ("unknown client data type") on any other data type. With `()` the
    /// first `wl_output` bind of a Flatpak app took margo down.
    pub(crate) fn insert_restricted_client(&mut self, stream: UnixStream) {
        let data = Arc::new(MargoClientData {
            restricted: true,
            ..Default::default()
        });
        if let Err(err) = self.display_handle.insert_client(stream, data) {
            tracing::warn!(error = %err, "failed to insert a restricted client");
        }
    }
}

impl SecurityContextHandler for MargoState {
    fn context_created(&mut self, source: SecurityContextListenerSource, context: SecurityContext) {
        let res = self
            .loop_handle
            .insert_source(source, move |client_stream, _, state| {
                tracing::debug!(?context, "security-context: new sandboxed client");
                state.insert_restricted_client(client_stream);
            });
        if let Err(err) = res {
            tracing::warn!(
                error = %err,
                "security-context: failed to register listener with calloop",
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::restricted_socket_name;

    #[test]
    fn a_search_for_the_session_socket_does_not_find_the_restricted_one() {
        let name = restricted_socket_name("wayland-1".as_ref());
        assert_eq!(name, "restricted-wayland-1");
        assert!(!name.to_string_lossy().starts_with("wayland-"));
    }
}
