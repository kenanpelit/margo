//! Monitors remember their state across a hot-unplug or a soft-disable.
//!
//! When a monitor goes (cable pulled, laptop undocked) or is switched off
//! with `disable_monitor`, its windows move to another monitor. margo
//! remembers, per monitor:
//!
//!  * its tags and per-tag layouts, mfact and nmaster (a
//!    [`MonitorSnapshot`], the same record `session_save` writes),
//!  * whether the user had switched it off, and
//!  * which windows were moved away from it, with their tags.
//!
//! When the same monitor comes back (plugged in again, or switched on), it
//! gets its tags and layouts back, stays off if it was off, and the windows
//! that were moved away return with their tags — as long as each is still
//! on the monitor it was moved to: a window the user has since sent to a
//! third monitor stays there.
//!
//! A monitor is known by its connector name together with its make, model
//! and serial. Ported from mango's monitor state cache (`3a3ce11a`); the
//! windows' return is margo's own.

use std::collections::VecDeque;

use smithay::output::Output;

use super::MargoState;
use crate::session::{MonitorSnapshot, apply_monitor_snapshot};

/// How many monitors are remembered; the oldest is forgotten first.
pub const REMEMBERED_MONITORS: usize = 8;

/// What identifies a monitor across an unplug.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputKey {
    pub name: String,
    pub make: String,
    pub model: String,
    pub serial: String,
}

impl OutputKey {
    pub fn of(output: &Output) -> Self {
        let phys = output.physical_properties();
        Self {
            name: output.name(),
            make: phys.make,
            model: phys.model,
            serial: phys.serial_number,
        }
    }
}

/// A window moved off a monitor that went away.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Displaced {
    /// [`super::MargoClient::id`].
    pub client: u64,
    /// Its tags on the monitor it left.
    pub tags: u32,
    /// The monitor it was moved to.
    pub moved_to: String,
}

#[derive(Debug, Clone)]
pub struct Remembered {
    pub key: OutputKey,
    /// Tags and layouts; `None` while the monitor is only switched off
    /// (it keeps them itself then).
    pub snapshot: Option<MonitorSnapshot>,
    /// Switched off with `disable_monitor` when it was unplugged.
    pub disabled: bool,
    pub displaced: Vec<Displaced>,
}

/// The remembered monitors, oldest first.
#[derive(Debug, Default)]
pub struct MonitorMemory {
    entries: VecDeque<Remembered>,
}

impl MonitorMemory {
    fn entry(&mut self, key: &OutputKey) -> &mut Remembered {
        // Most recently touched goes last, so it is forgotten last.
        let existing = self
            .entries
            .iter()
            .position(|e| &e.key == key)
            .and_then(|pos| self.entries.remove(pos));
        let entry = existing.unwrap_or_else(|| {
            if self.entries.len() >= REMEMBERED_MONITORS {
                self.entries.pop_front();
            }
            Remembered {
                key: key.clone(),
                snapshot: None,
                disabled: false,
                displaced: Vec::new(),
            }
        });
        self.entries.push_back(entry);
        let last = self.entries.len() - 1;
        &mut self.entries[last]
    }

    /// Forget and return what is remembered for `key`.
    pub fn take(&mut self, key: &OutputKey) -> Option<Remembered> {
        let pos = self.entries.iter().position(|e| &e.key == key)?;
        self.entries.remove(pos)
    }

    pub fn get(&self, key: &OutputKey) -> Option<&Remembered> {
        self.entries.iter().find(|e| &e.key == key)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl MargoState {
    /// A monitor is being unplugged: remember it and move its windows to
    /// another monitor (an enabled one when there is one), on an active tag
    /// there. Its closing animations go with it.
    pub(crate) fn migrate_clients_off_output(&mut self, removed: &Output) {
        let removed_idx = self.monitors.iter().position(|m| &m.output == removed);
        let Some(removed_idx) = removed_idx else {
            return;
        };

        // Close animations are drawn by monitor index: drop the removed
        // output's (nothing left to draw them on) and shift the rest, or a
        // snapshot would flash on whichever output inherits the index.
        self.closing_clients.retain(|cc| cc.monitor != removed_idx);
        for cc in self.closing_clients.iter_mut() {
            if cc.monitor > removed_idx {
                cc.monitor -= 1;
            }
        }

        // Remember its tags, layouts and on/off state for when it is plugged
        // in again (`state/monitor_memory.rs`).
        self.remember_unplugged_monitor(removed_idx);

        // An enabled monitor if there is one: a switched-off one shows nothing.
        let others = || (0..self.monitors.len()).filter(|&i| i != removed_idx);
        let target_idx = others()
            .find(|&i| self.monitors[i].enabled)
            .or_else(|| others().next());

        let Some(target_idx) = target_idx else {
            return;
        };
        self.remember_displaced_clients(removed_idx, target_idx);

        let target_tagset = self.monitors[target_idx].current_tagset();
        let target_name = self.monitors[target_idx].name.clone();

        let target_after = if target_idx > removed_idx {
            target_idx - 1
        } else {
            target_idx
        };

        let mut migrated = 0;
        for client in self.clients.iter_mut() {
            if client.monitor == removed_idx {
                client.monitor = target_after;
                if client.tags & target_tagset == 0 {
                    client.tags |= target_tagset;
                }
                migrated += 1;
            } else if client.monitor > removed_idx {
                client.monitor -= 1;
            }
        }
        if migrated > 0 {
            tracing::info!(
                migrated = migrated,
                from = %removed.name(),
                to = %target_name,
                "migrated clients off removed output",
            );
        }
    }

    /// Note the windows on monitor `from` before they move to monitor `to`
    /// (a hot-unplug or a soft-disable), so they can come back.
    pub(crate) fn remember_displaced_clients(&mut self, from: usize, to: usize) {
        let (Some(src), Some(dst)) = (self.monitors.get(from), self.monitors.get(to)) else {
            return;
        };
        let key = OutputKey::of(&src.output);
        let moved_to = dst.name.clone();
        let moved: Vec<Displaced> = self
            .clients
            .iter()
            .filter(|c| c.monitor == from)
            .map(|c| Displaced {
                client: c.id,
                tags: c.tags,
                moved_to: moved_to.clone(),
            })
            .collect();
        let entry = self.monitor_memory.entry(&key);
        for d in moved {
            entry.displaced.retain(|old| old.client != d.client);
            entry.displaced.push(d);
        }
    }

    /// Monitor `idx` is about to be unplugged: remember its tags, layouts
    /// and whether it was switched off. Call before its windows migrate.
    pub(crate) fn remember_unplugged_monitor(&mut self, idx: usize) {
        let Some(m) = self.monitors.get(idx) else {
            return;
        };
        let key = OutputKey::of(&m.output);
        let snapshot = MonitorSnapshot::of(m);
        let disabled = !m.enabled;
        let entry = self.monitor_memory.entry(&key);
        entry.snapshot = Some(snapshot);
        entry.disabled = disabled;
    }

    /// A monitor that was unplugged is back as `idx`: give it its tags and
    /// layouts, switch it off again if it was off, else bring its windows
    /// back. Call once the output is fully set up.
    pub(crate) fn restore_plugged_monitor(&mut self, idx: usize) {
        let Some(m) = self.monitors.get(idx) else {
            return;
        };
        let key = OutputKey::of(&m.output);
        let Some(mut remembered) = self.monitor_memory.take(&key) else {
            return;
        };
        if let Some(snapshot) = &remembered.snapshot {
            let forced = self
                .config
                .taglayout_force
                .then(|| self.config.taglayouts.clone());
            apply_monitor_snapshot(&mut self.monitors[idx], snapshot, forced.as_deref());
            tracing::info!(monitor = %key.name, "restored the monitor's tags and layouts");
        }
        if remembered.disabled {
            // Keep the windows' way back for when it is switched on.
            remembered.snapshot = None;
            remembered.disabled = false;
            let displaced = std::mem::take(&mut remembered.displaced);
            if self.disable_monitor(idx) {
                let entry = self.monitor_memory.entry(&key);
                for d in displaced {
                    if !entry.displaced.iter().any(|old| old.client == d.client) {
                        entry.displaced.push(d);
                    }
                }
                tracing::info!(monitor = %key.name, "monitor was switched off: kept off");
                return;
            }
            remembered.displaced = displaced;
        }
        self.return_displaced_clients(idx, remembered.displaced);
    }

    /// Monitor `idx` was switched on again: bring its windows back.
    pub(crate) fn restore_enabled_monitor(&mut self, idx: usize) {
        let Some(m) = self.monitors.get(idx) else {
            return;
        };
        let key = OutputKey::of(&m.output);
        let Some(remembered) = self.monitor_memory.take(&key) else {
            return;
        };
        self.return_displaced_clients(idx, remembered.displaced);
    }

    /// Move each displaced window that is still on the monitor it was moved
    /// to back to monitor `idx`, with its old tags.
    fn return_displaced_clients(&mut self, idx: usize, displaced: Vec<Displaced>) {
        let mut touched: Vec<usize> = vec![idx];
        let mut returned = 0usize;
        for d in displaced {
            let Some(ci) = self.clients.iter().position(|c| c.id == d.client) else {
                continue;
            };
            let current = self.clients[ci].monitor;
            if self
                .monitors
                .get(current)
                .is_none_or(|m| m.name != d.moved_to)
            {
                continue;
            }
            let tags = d.tags & crate::TAGMASK;
            let c = &mut self.clients[ci];
            c.monitor = idx;
            if tags != 0 {
                c.tags = tags;
            }
            if !touched.contains(&current) {
                touched.push(current);
            }
            // Neither monitor's focus memory may point at a window that
            // changed monitor.
            for m in [current, idx] {
                let mon = &mut self.monitors[m];
                if mon.selected == Some(ci) {
                    mon.selected = None;
                }
                if mon.prev_selected == Some(ci) {
                    mon.prev_selected = None;
                }
            }
            returned += 1;
        }
        if returned > 0 {
            tracing::info!(
                monitor = %self.monitors[idx].name,
                returned,
                "brought windows back to their monitor"
            );
            self.arrange_monitors(&touched);
            self.mark_state_dirty();
        }
    }
}
