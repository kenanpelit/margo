//! `focusstack`: focus the next / previous window of the monitor, and
//! mango's `stack_next` / `stack_prev`, which leave the master area out.

use crate::state::{FocusTarget, MargoState};

impl MargoState {
    pub fn focus_stack(&mut self, direction: i32) {
        self.focus_stack_in(direction, false);
    }

    /// `focusstack`; with `skip_master` (mango's `stack_next` /
    /// `stack_prev`) the master area's windows are left out in layouts that
    /// have one, so focus cycles through the stack only.
    pub fn focus_stack_in(&mut self, direction: i32, skip_master: bool) {
        let mon_idx = self.focused_monitor();
        if mon_idx >= self.monitors.len() {
            return;
        }
        let tagset = self.monitors[mon_idx].current_tagset();
        let masters = self.master_clients(mon_idx, skip_master);

        let visible: Vec<usize> = self
            .clients
            .iter()
            .enumerate()
            .filter(|(i, c)| c.is_visible_on(mon_idx, tagset) && !masters.contains(i))
            .filter(|(_, c)| c.takes_keyboard())
            .map(|(i, _)| i)
            .collect();

        if visible.is_empty() {
            return;
        }

        let len = visible.len();
        let current_pos = self
            .focused_client_idx()
            .and_then(|ci| visible.iter().position(|&vi| vi == ci));

        let new_pos = match current_pos {
            // Focus on a skipped master: enter the stack at its first or last window.
            None if skip_master => {
                if direction > 0 {
                    0
                } else {
                    len - 1
                }
            }
            pos => {
                let pos = pos.unwrap_or(0);
                if direction > 0 {
                    (pos + 1) % len
                } else {
                    (pos + len - 1) % len
                }
            }
        };

        let new_idx = visible[new_pos];
        self.monitors[mon_idx].prev_selected = self.monitors[mon_idx].selected;
        self.monitors[mon_idx].selected = Some(new_idx);
        let window = self.clients[new_idx].window.clone();
        self.focus_surface(Some(FocusTarget::Window(window)));
        self.arrange_monitor(mon_idx);
    }

    /// The client indices in the master area of `mon_idx`'s current
    /// layout, in the order the layout tiles them; empty unless `wanted` and
    /// the layout has a master area.
    pub(crate) fn master_clients(&self, mon_idx: usize, wanted: bool) -> Vec<usize> {
        let Some(mon) = self.monitors.get(mon_idx) else {
            return Vec::new();
        };
        if !wanted || mon.is_overview || !mon.current_layout().has_master() {
            return Vec::new();
        }
        let tagset = mon.current_tagset();
        self.clients
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                !c.is_initial_map_pending && c.is_visible_on(mon_idx, tagset) && c.is_tiled()
            })
            .map(|(i, _)| i)
            .take(mon.current_nmaster() as usize)
            .collect()
    }
}
