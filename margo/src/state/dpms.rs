//! DPMS (display power) + per-monitor enable/disable methods on `MargoState`.
//!
//! Extracted from `state.rs` (state.rs split): blanking/waking outputs and
//! toggling a monitor on or off. Pure `MargoState` glue, no new types.

use super::*;

impl MargoState {
    /// Request a DPMS power change (real panel off/on via the udev
    /// backend's `DrmCompositor::clear()` / re-render). `on = Some(false)`
    /// powers the panel(s) OFF, `Some(true)` ON; `None` toggles (any of the
    /// addressed panels off → all of them on, else off — for one output,
    /// its own state). `target = Some(name)` scopes to one output, `None` =
    /// all. The state is kept per output (`dpms_off`). Pushes to
    /// `output_pending.dpms` + kicks a repaint; no-ops on winit. Any
    /// subsequent input wakes the screen (see `wake_dpms_on_input`), so a
    /// black screen is always recoverable.
    pub fn request_dpms(&mut self, on: Option<bool>, target: Option<&str>) {
        let outputs: Vec<Output> = self
            .monitors
            .iter()
            .filter(|m| self.dpms_reachable(m))
            .filter(|m| target.is_none_or(|t| m.output.name() == t))
            .map(|m| m.output.clone())
            .collect();
        if outputs.is_empty() {
            return;
        }
        let want_on =
            on.unwrap_or_else(|| outputs.iter().any(|o| self.dpms_off.contains(&o.name())));
        for o in &outputs {
            self.output_pending.dpms.push((o.clone(), want_on));
            // Tell wlr-output-power clients (swayidle etc.) about the change,
            // whatever triggered it (protocol, keybind, or mctl).
            self.protocols
                .output_power_manager
                .output_power_changed(o, want_on);
            if want_on {
                self.dpms_off.remove(&o.name());
            } else {
                self.dpms_off.insert(o.name());
                // Not rendered while off: fail its queued captures.
                self.protocols.screencopy.remove_output(o);
            }
        }
        if !want_on {
            self.dpms_off_at = Some(std::time::Instant::now());
        } else if !self.any_dpms_off() {
            self.dpms_off_at = None;
        }
        self.wake_repaint_backend();
    }

    /// Whether DPMS acts on `mon`: an output in the layout, or the active
    /// mirror target — out of the layout but lit with the mirror, so
    /// "screen off" must darken it too.
    fn dpms_reachable(&self, mon: &MargoMonitor) -> bool {
        mon.enabled || self.mirror.is_target(&mon.name)
    }

    /// Whether any panel DPMS can wake is switched off. An output that
    /// left DPMS' reach never counts: it would make every key press a
    /// "wake" that is swallowed.
    pub fn any_dpms_off(&self) -> bool {
        self.monitors
            .iter()
            .any(|m| self.dpms_reachable(m) && self.dpms_off.contains(&m.name))
    }

    /// Whether `output` shows a picture the render path draws (and so
    /// serves screencopies for): in the layout or the mirror target, and
    /// not DPMS-off.
    pub fn output_capturable(&self, output: &Output) -> bool {
        self.monitors
            .iter()
            .find(|m| m.output == *output)
            .is_some_and(|m| self.dpms_reachable(m) && !self.dpms_off.contains(&m.name))
    }

    /// Whether `name`'s panel is on as far as DPMS goes (what
    /// wlr-output-power reports).
    pub fn output_dpms_on(&self, name: &str) -> bool {
        !self.dpms_off.contains(name)
    }

    /// Safety net: called from `handle_input` on any real input event. If a
    /// panel is DPMS-off, wake all outputs — so the user can never get stuck
    /// on a black screen. Ignores input within a short grace after the off so
    /// the triggering keystroke / click (its release, the Enter that ran
    /// `mctl`, settling pointer motion) doesn't bounce the panel straight
    /// back on.
    /// Returns `true` if this call actually woke a darkened panel — the
    /// caller then swallows the triggering event so the keystroke / click
    /// that wakes the screen doesn't also reach the focused surface (e.g. a
    /// stray newline in the terminal you ran `mctl dispatch dpms off` from).
    pub fn wake_dpms_on_input(&mut self) -> bool {
        const GRACE: std::time::Duration = std::time::Duration::from_millis(1200);
        if self.any_dpms_off() && self.dpms_off_at.is_none_or(|t| t.elapsed() >= GRACE) {
            self.request_dpms(Some(true), None);
            return true;
        }
        false
    }

    /// Soft-disable a monitor: mark it inactive, migrate every client
    /// to the first remaining enabled monitor, and clear focus from it.
    /// Render and arrange paths skip disabled monitors so the panel
    /// stops getting dirty repaints; the underlying smithay `Output`
    /// stays alive so a later `enable_monitor` call can restore it
    /// without a full hotplug round-trip. Pertag state survives across
    /// the cycle.
    ///
    /// The panel is blanked through the DPMS path
    /// (`output_pending.dpms`, `DrmCompositor::clear()`), the output leaves
    /// the space, its `wl_output` global is withdrawn (its
    /// wlr-output-management head stays), and the pointer is moved onto an
    /// enabled output.
    ///
    /// `true` when the monitor is off afterwards; `false` when refused
    /// (unknown index, already off, or no other monitor to move to).
    pub fn disable_monitor(&mut self, mon_idx: usize) -> bool {
        if mon_idx >= self.monitors.len() {
            return false;
        }
        // Switching off either end of a mirror ends it first (that puts a
        // mirror target back, so it is then switched off for real).
        let name = self.monitors[mon_idx].name.clone();
        self.mirror_output_gone(&name);
        self.take_monitor_out_of_layout(mon_idx, true)
    }

    /// Take a monitor out of the layout: clients migrate to another
    /// enabled monitor, the pointer and focus leave it, it leaves the
    /// space. `blank` also powers the panel down (a soft-disable); a
    /// mirror target keeps it lit to show the mirrored picture. `false`
    /// when refused (already out, or no other enabled monitor).
    pub(crate) fn take_monitor_out_of_layout(&mut self, mon_idx: usize, blank: bool) -> bool {
        if mon_idx >= self.monitors.len() {
            return false;
        }
        if !self.monitors[mon_idx].enabled {
            return false;
        }
        // Pick a migration target — first OTHER enabled monitor.
        let target = (0..self.monitors.len()).find(|&i| i != mon_idx && self.monitors[i].enabled);
        let Some(target) = target else {
            tracing::warn!(
                "disable_monitor: refusing to disable {} — no other enabled monitor",
                self.monitors[mon_idx].name
            );
            return false;
        };
        let target_tagset = self.monitors[target].current_tagset();
        let target_name = self.monitors[target].name.clone();
        let src_name = self.monitors[mon_idx].name.clone();
        // Only when keyboard focus is on this output does it move (to the
        // migration target); typing on a third output carries on.
        let focus_was_here = self.keyboard_focus_on_monitor(mon_idx);

        // Migrate every client living on the doomed monitor; they come back
        // when it is switched on again (`state/monitor_memory.rs`).
        self.remember_displaced_clients(mon_idx, target);
        for c in self.clients.iter_mut() {
            if c.monitor == mon_idx {
                c.monitor = target;
                // Pull onto an active tag of the new home so the
                // client doesn't vanish into a hidden tagset.
                if c.tags & target_tagset == 0 {
                    c.tags = target_tagset;
                }
            }
        }
        // Its clients live on `target` now: its own focus memory goes.
        // Other monitors' `selected` still name their own clients.
        self.monitors[mon_idx].selected = None;
        self.monitors[mon_idx].prev_selected = None;
        self.monitors[mon_idx].enabled = false;
        // Blank the panel the way DPMS off does: otherwise the CRTC keeps
        // scanning out the last frame, since the render loop skips a
        // disabled output. And take it out of the space so surfaces leave
        // it and nothing hit-tests against it.
        let output = self.monitors[mon_idx].output.clone();
        if blank {
            self.output_pending.dpms.push((output.clone(), false));
            // Dark because it is off now, not because of DPMS.
            self.dpms_off.remove(&src_name);
            // Not rendered any more: fail its queued captures.
            self.protocols.screencopy.remove_output(&output);
            // Switched off: no longer advertised (a mirror target, lit
            // with the mirror, stays).
            self.withdraw_output(&output);
        }
        self.space.unmap_output(&output);
        self.wake_repaint_backend();
        // Move the pointer off the dark area onto an enabled output.
        self.clamp_pointer_to_outputs();
        self.refresh_pointer_monitor_tracking();
        self.drop_output_clock(&src_name);
        self.arrange_monitor(target);
        if focus_was_here {
            self.focus_most_recent_visible_or_clear(target);
        }
        self.publish_output_topology();
        self.mark_state_dirty();
        tracing::info!(
            from = %src_name,
            to = %target_name,
            "disabled output: migrated clients"
        );
        true
    }

    /// Whether keyboard focus is on monitor `mon_idx`: a window living
    /// there, a layer surface on its output, or nothing focused while the
    /// pointer is on it.
    fn keyboard_focus_on_monitor(&self, mon_idx: usize) -> bool {
        let focus = self.seat.get_keyboard().and_then(|k| k.current_focus());
        match focus {
            Some(FocusTarget::Window(w)) => self
                .client_idx(&w)
                .is_none_or(|i| self.clients[i].monitor == mon_idx),
            Some(FocusTarget::LayerSurface(l)) => {
                smithay::desktop::layer_map_for_output(&self.monitors[mon_idx].output)
                    .layer_for_surface(
                        l.wl_surface(),
                        smithay::desktop::WindowSurfaceType::TOPLEVEL,
                    )
                    .is_some()
            }
            Some(FocusTarget::SessionLock(_) | FocusTarget::Popup(_)) => false,
            None => self.pointer_monitor().is_none_or(|m| m == mon_idx),
        }
    }

    /// Re-enable a previously soft-disabled monitor. New windows can
    /// land on it again; arrange picks it up; render starts drawing
    /// it on the next frame.
    pub fn enable_monitor(&mut self, mon_idx: usize) {
        if mon_idx >= self.monitors.len() {
            return;
        }
        // Switching a mirror target on ends the mirror, which puts it back.
        if self.mirror.is_target(&self.monitors[mon_idx].name) {
            let name = self.monitors[mon_idx].name.clone();
            self.mirror_output_gone(&name);
            return;
        }
        self.put_monitor_back_in_layout(mon_idx);
    }

    /// Undo [`Self::take_monitor_out_of_layout`].
    pub(crate) fn put_monitor_back_in_layout(&mut self, mon_idx: usize) {
        if mon_idx >= self.monitors.len() {
            return;
        }
        if self.monitors[mon_idx].enabled {
            return;
        }
        self.monitors[mon_idx].enabled = true;
        let output = self.monitors[mon_idx].output.clone();
        self.advertise_output(&output);
        let area = self.monitors[mon_idx].monitor_area;
        self.space.map_output(&output, (area.x, area.y));
        // Light the panel again, unless DPMS has it off (a mirror target
        // switched off by DPMS) or has every other panel off: the next
        // wake turns this one on with the rest.
        let name = self.monitors[mon_idx].name.clone();
        let mut others = self
            .monitors
            .iter()
            .enumerate()
            .filter(|&(i, m)| i != mon_idx && self.dpms_reachable(m))
            .peekable();
        let screen_off =
            others.peek().is_some() && others.all(|(_, m)| self.dpms_off.contains(&m.name));
        if self.dpms_off.contains(&name) || screen_off {
            self.dpms_off.insert(name);
        } else {
            self.output_pending.dpms.push((output, true));
            self.wake_repaint_backend();
        }
        self.arrange_monitor(mon_idx);
        self.restore_enabled_monitor(mon_idx);
        self.publish_output_topology();
        self.mark_state_dirty();
        tracing::info!(output = %self.monitors[mon_idx].name, "re-enabled output");
    }
}
