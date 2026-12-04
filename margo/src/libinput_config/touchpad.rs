//! The `toggle_touchpad` action (niri `toggle-touchpad`, 4e3661b3): turn
//! every touchpad off / on at runtime, e.g. from `XF86TouchpadToggle`.
//! `disable_trackpad` is the configured state; the action's choice wins
//! over it until a reload changes that key. The state is published in
//! `watch state` (`touchpad`) for the shell's toast.

use super::internal_keyboard::Request;
use crate::state::MargoState;

impl MargoState {
    /// Whether touchpads are off now: the `toggle_touchpad` choice, else
    /// `disable_trackpad`.
    pub(crate) fn touchpad_off(&self) -> bool {
        self.input_pointer
            .touchpad_override
            .unwrap_or(self.config.disable_trackpad)
    }

    /// Action `toggle_touchpad [on|off|toggle]` (`on` = usable).
    pub fn touchpad_request(&mut self, req: Request) {
        let off = match req {
            Request::On => false,
            Request::Off => true,
            Request::Toggle => !self.touchpad_off(),
        };
        if off == self.touchpad_off() && self.input_pointer.touchpad_override.is_some() {
            return;
        }
        self.input_pointer.touchpad_override = Some(off);
        let config = &self.config;
        for device in &mut self.libinput_devices {
            if super::is_touchpad(device) {
                super::apply_to_device(device, config, off);
            }
        }
        tracing::info!(off, "touchpad");
        self.mark_state_dirty();
    }

    /// The `touchpad` object of the state snapshot.
    pub(crate) fn touchpad_json(&self) -> serde_json::Value {
        let present = self.libinput_devices.iter().any(super::is_touchpad);
        serde_json::json!({
            "disabled": self.touchpad_off(),
            "present": present,
        })
    }
}
