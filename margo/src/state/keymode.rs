//! The active keymode (`setkeymode`) and its `keymoderule`: which modes a key
//! press looks its bind up in, whether unclaimed keys are dropped, and the
//! timeout / one-shot return to `default`.

use margo_config::{KeyBinding, KeymodeRule, Modifiers};
use smithay::reexports::calloop::timer::{TimeoutAction, Timer};
use std::time::Duration;

use super::MargoState;

/// The mode margo starts in and every other mode returns to.
const DEFAULT_MODE: &str = "default";

impl MargoState {
    /// The `keymoderule` of the active mode, if it has one.
    fn keymode_rule(&self) -> Option<&KeymodeRule> {
        self.config
            .keymode_rules
            .iter()
            .find(|rule| rule.name == self.input_keyboard.mode)
    }

    /// Switch to `mode` and start its timeout. The caller has checked that
    /// the mode exists ([`crate::input::keymode_exists`]).
    pub(crate) fn set_keymode(&mut self, mode: &str) {
        if self.input_keyboard.mode != mode {
            tracing::debug!(mode = %mode, "key mode change");
            self.input_keyboard.mode = mode.to_string();
            // The shell's keymode pill / hints read `keymode` from the state
            // snapshot, so a change must push a frame.
            self.mark_state_dirty();
        }
        self.arm_keymode_timeout();
    }

    /// (Re)start the active mode's timeout; stops the old one either way.
    pub(crate) fn arm_keymode_timeout(&mut self) {
        if let Some(token) = self.input_keyboard.mode_timeout.take() {
            self.loop_handle.remove(token);
        }
        let Some(timeout) = self
            .keymode_rule()
            .map(|rule| rule.timeout_ms)
            .filter(|&ms| ms > 0)
            .map(|ms| Duration::from_millis(ms.into()))
        else {
            return;
        };
        let timer = Timer::from_duration(timeout);
        match self
            .loop_handle
            .insert_source(timer, move |_, _, state: &mut MargoState| {
                // A held key is still using the mode.
                if state.input_keyboard.bind_repeat.is_some() {
                    return TimeoutAction::ToDuration(timeout);
                }
                // The source is dropped on return: forget it first.
                state.input_keyboard.mode_timeout = None;
                state.set_keymode(DEFAULT_MODE);
                TimeoutAction::Drop
            }) {
            Ok(token) => self.input_keyboard.mode_timeout = Some(token),
            Err(e) => tracing::warn!("keymode timeout timer: {e}"),
        }
    }

    /// The modes a key press looks for its bind in, in order.
    pub(crate) fn keymode_lookup(&self) -> Vec<&str> {
        let mode = self.input_keyboard.mode.as_str();
        if self.keymode_rule().is_some_and(|rule| rule.fallthrough) {
            vec![mode, DEFAULT_MODE]
        } else {
            vec![mode]
        }
    }

    /// `bind` is about to run. One of the active mode's own binds uses the
    /// mode: a `once` mode is over (left before the action runs, so a
    /// screenshot doesn't show the mode's hints), any other one starts its
    /// timeout again. `setkeymode` picks the next mode itself.
    pub(crate) fn keymode_bind_used(&mut self, bind: &KeyBinding) {
        if bind.is_default_mode
            || bind.is_common_mode
            || bind.mode != self.input_keyboard.mode
            || bind.action == "setkeymode"
        {
            return;
        }
        if self.keymode_rule().is_some_and(|rule| rule.once) {
            self.set_keymode(DEFAULT_MODE);
        } else {
            self.arm_keymode_timeout();
        }
    }

    /// Whether a key no bind claimed is dropped rather than typed into the
    /// focused window. Combos with Ctrl / Alt / Super still pass.
    pub(crate) fn keymode_swallows(&self, mods: Modifiers) -> bool {
        (mods - Modifiers::SHIFT).is_empty() && self.keymode_rule().is_some_and(|rule| rule.swallow)
    }

    /// A layer surface (launcher, menu, prompt) takes the keyboard. A mode
    /// that lets the normal binds through is how it was opened: end the mode,
    /// or its plain-letter binds would eat what is typed there.
    pub(crate) fn keymode_yield_to_layer(&mut self) {
        if self
            .keymode_rule()
            .is_some_and(|rule| rule.fallthrough || rule.swallow)
        {
            self.set_keymode(DEFAULT_MODE);
        }
    }
}
