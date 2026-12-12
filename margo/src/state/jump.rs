//! Overview jump mode (mango a515ad9b, e5786bf2): `togglejump` opens the
//! grid overview with a character on each window; pressing that character
//! focuses the window and closes the overview, Escape closes it without a
//! choice. `togglejump, 1` gives hints only to the windows of each
//! monitor's current tags (the overview still shows every window).

use super::MargoState;

/// The hints of an open jump mode: client id → its character.
#[derive(Debug, Default, Clone)]
pub struct JumpMode {
    pub hints: Vec<(u64, char)>,
}

/// `XK_Escape`.
const ESCAPE: u32 = 0xff1b;

impl MargoState {
    /// `togglejump [1]`: closes an open overview (of either style), or opens
    /// the grid overview in jump mode.
    pub fn toggle_jump(&mut self, current_tags_only: bool) {
        if self.is_scroller_overview_open() {
            self.close_scroller_overview();
            return;
        }
        if self.is_overview_open() {
            self.close_overview(None);
            return;
        }
        // Hints need the grid: every window gets a card to carry one.
        self.open_overview();
        let mut labels = self.config.jump_labels.chars();
        let mut hints = Vec::new();
        let focused = self.focused_monitor();
        let order =
            std::iter::once(focused).chain((0..self.monitors.len()).filter(|&m| m != focused));
        'monitors: for mon_idx in order {
            let Some(mon) = self.monitors.get(mon_idx) else {
                continue;
            };
            let tags = mon.overview_backup_tagset;
            for idx in self.overview_visible_clients_for_monitor(mon_idx) {
                let c = &self.clients[idx];
                if current_tags_only && c.tags & tags == 0 {
                    continue;
                }
                let Some(label) = labels.next() else {
                    break 'monitors;
                };
                hints.push((c.id, label));
            }
        }
        self.jump = Some(JumpMode { hints });
        self.request_repaint();
    }

    /// The jump hint of the client with `id`, while jump mode is open.
    pub(crate) fn jump_hint(&self, id: u64) -> Option<char> {
        self.jump
            .as_ref()?
            .hints
            .iter()
            .find(|(c, _)| *c == id)
            .map(|(_, l)| *l)
    }

    /// A key pressed in jump mode with no modifier but Shift: its hint
    /// focuses that window, Escape leaves, any other character is
    /// swallowed so it does not reach the focused app. Returns whether
    /// the key was taken.
    pub(crate) fn jump_key(&mut self, keysym: u32) -> bool {
        let Some(jump) = self.jump.as_ref() else {
            return false;
        };
        if keysym == ESCAPE {
            self.close_overview(None);
            return true;
        }
        let Some(ch) = char::from_u32(keysym).filter(|c| c.is_ascii_graphic()) else {
            return false;
        };
        let ch = ch.to_ascii_uppercase();
        let target = jump.hints.iter().find(|(_, l)| *l == ch).map(|(id, _)| *id);
        if let Some(window) = target
            .and_then(|id| self.clients.iter().find(|c| c.id == id))
            .map(|c| c.window.clone())
        {
            self.close_overview(Some(window));
        }
        true
    }
}
