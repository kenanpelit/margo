//! `watch hold-key <keysym>…`: tell a client when one of its keys goes down
//! and up, for push-to-talk.
//!
//! The client would otherwise have to read every key from `/dev/input`. Here it
//! learns about the keys it named, and of the others only that one was pressed
//! while its own was down (so that AltGr+Q stays a character), once for each
//! hold and never which. The key still reaches the window in front. Keys of a
//! virtual keyboard do not count, and while the session is locked nothing is
//! told but that a key which was down came up.

use crate::state::MargoState;
use serde_json::{Value, json};
use smithay::input::keyboard::xkb;

pub const TOPIC: &str = "hold-key";

/// A key that is down and has somebody waiting for it.
pub struct Held {
    keycode: u32,
    /// Who was told, and the name they know the key by.
    watchers: Vec<(u32, String)>,
    /// They were told that something else was typed.
    typed: bool,
}

/// The keysym called `name`, or None when there is none.
fn keysym(name: &str) -> Option<u32> {
    // xkbcommon takes a C string and would panic on a NUL from the client.
    if name.contains('\0') {
        return None;
    }
    let sym = xkb::keysym_from_name(name, xkb::KEYSYM_NO_FLAGS).raw();
    (sym != xkb::keysyms::KEY_NoSymbol).then_some(sym)
}

/// The first frame: which of the names asked for are keys.
pub fn summary(names: &[String]) -> Value {
    if names.is_empty() {
        return json!({ "error": "hold-key: name at least one keysym, e.g. Alt_R" });
    }
    let (keys, unknown): (Vec<_>, Vec<_>) = names.iter().partition(|n| keysym(n).is_some());
    json!({ "hold_key": { "keys": keys, "unknown": unknown } })
}

fn frame(key: &str, state: &str) -> Value {
    json!({ "hold_key": { "key": key, "state": state } })
}

impl MargoState {
    /// A key of a real keyboard went down or up. `syms` are the symbols it has
    /// by itself, without the modifiers held.
    pub(crate) fn hold_key_event(&mut self, keycode: u32, pressed: bool, syms: &[u32]) {
        if !pressed {
            let Some(at) = self.ipc.held.iter().position(|h| h.keycode == keycode) else {
                return;
            };
            let held = self.ipc.held.swap_remove(at);
            for (token, key) in held.watchers {
                self.ipc_send(token, &frame(&key, "up"));
            }
            return;
        }
        if self.session_locked || self.ipc.held.iter().any(|h| h.keycode == keycode) {
            return;
        }
        let watchers: Vec<(u32, String)> = self
            .ipc
            .watches
            .watches
            .iter()
            .filter(|w| w.topic == TOPIC)
            .filter_map(|w| {
                let is_key = |name: &&String| keysym(name).is_some_and(|sym| syms.contains(&sym));
                Some((w.token, w.args.iter().find(is_key)?.clone()))
            })
            .collect();
        if watchers.is_empty() {
            let mut told = Vec::new();
            for held in self.ipc.held.iter_mut().filter(|held| !held.typed) {
                held.typed = true;
                told.extend(held.watchers.iter().cloned());
            }
            for (token, key) in told {
                self.ipc_send(token, &frame(&key, "typed"));
            }
            return;
        }
        for (token, key) in &watchers {
            self.ipc_send(*token, &frame(key, "down"));
        }
        self.ipc.held.push(Held {
            keycode,
            watchers,
            typed: false,
        });
    }
}
