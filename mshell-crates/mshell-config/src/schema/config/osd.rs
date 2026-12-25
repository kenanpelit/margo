//! The volume / brightness OSD capsule config (split out of `config.rs`
//! to keep that file under its size cap).

use super::*;
use reactive_stores::{KeyMap, PatchField, StorePath};

/// On-screen-display capsule (volume / brightness / mic / network pulse)
/// geometry + chrome. `radius` and `border_width` drive CSS vars (live);
/// `width`, `position` and `distance` are applied to the layer-shell
/// windows when they're (re)created — a shell restart picks up changes,
/// like the screen-corner overlays. Border colour follows the matugen
/// `--outline` role — the same one the compositor paints idle window
/// borders with — so the OSD ring matches the window border (DESIGN.md:
/// surfaces over hardcoded colours).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct Osd {
    /// Capsule width in px (the OSD's only user-meaningful dimension —
    /// height is content-driven). Drives `--osd-width` (min-width).
    pub width: i32,
    /// Which screen edge the capsule docks against.
    pub position: OsdPosition,
    /// Margin from the docked edge in px (ignored for `Center`).
    pub distance: i32,
    /// Corner radius in px. Drives `--osd-radius`.
    pub radius: i32,
    /// Border thickness in px (`0` hides it). Drives `--osd-border-width`.
    pub border_width: i32,
    /// Where the active keymode's keys are listed (`setkeymode`).
    pub keymode_hints: KeymodeHints,
    /// Which screen edge the on-screen key list docks against.
    pub keymode_position: OsdPosition,
    /// Margin of the on-screen key list from that edge in px (ignored for
    /// `Center`). The default clears a volume capsule at its own default.
    pub keymode_distance: i32,
}

/// Where the keys of margo's active keymode are listed: the Keymode bar
/// pill, an on-screen strip, or both.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
pub enum KeymodeHints {
    /// In the bar pill while it can be seen and has room for the whole list;
    /// on screen otherwise (no pill in the bar, a narrow slot, a hidden bar,
    /// a fullscreen window over it).
    #[default]
    Auto,
    Bar,
    Screen,
    Both,
    /// Nowhere: the pill shows only the mode's name.
    Off,
}

impl PatchField for KeymodeHints {
    fn patch_field(
        &mut self,
        new: Self,
        path: &StorePath,
        notify: &mut dyn FnMut(&StorePath),
        _keys: Option<&KeyMap>,
    ) {
        if *self != new {
            *self = new;
            notify(path);
        }
    }
}

impl KeymodeHints {
    pub const ALL: [KeymodeHints; 5] = [
        KeymodeHints::Auto,
        KeymodeHints::Bar,
        KeymodeHints::Screen,
        KeymodeHints::Both,
        KeymodeHints::Off,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            KeymodeHints::Auto => "Automatic",
            KeymodeHints::Bar => "Bar only",
            KeymodeHints::Screen => "Screen only",
            KeymodeHints::Both => "Bar and screen",
            KeymodeHints::Off => "Off",
        }
    }

    pub fn display_names() -> Vec<&'static str> {
        Self::ALL.iter().map(|p| p.display_name()).collect()
    }

    pub fn to_index(self) -> u32 {
        Self::ALL.iter().position(|p| *p == self).unwrap_or(0) as u32
    }

    pub fn from_index(idx: u32) -> Self {
        Self::ALL.get(idx as usize).copied().unwrap_or_default()
    }

    /// Whether the bar pill lists the keys.
    pub fn in_bar(self) -> bool {
        matches!(self, Self::Auto | Self::Bar | Self::Both)
    }

    /// Whether the on-screen strip shows, given whether the bar pill can be
    /// seen on that output right now.
    pub fn on_screen(self, pill_visible: bool) -> bool {
        match self {
            Self::Auto => !pill_visible,
            Self::Screen | Self::Both => true,
            Self::Bar | Self::Off => false,
        }
    }
}

impl Default for Osd {
    fn default() -> Self {
        Self {
            width: 280,
            position: OsdPosition::Bottom,
            distance: 48,
            radius: 24,
            border_width: 2,
            keymode_hints: KeymodeHints::Auto,
            keymode_position: OsdPosition::Bottom,
            keymode_distance: 112,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keymode_hints_round_trip_through_the_dropdown() {
        for place in KeymodeHints::ALL {
            assert_eq!(KeymodeHints::from_index(place.to_index()), place);
        }
        assert_eq!(KeymodeHints::from_index(99), KeymodeHints::Auto);
    }

    #[test]
    fn automatic_hints_use_the_screen_only_without_a_visible_pill() {
        assert!(KeymodeHints::Auto.in_bar());
        assert!(!KeymodeHints::Auto.on_screen(true));
        assert!(KeymodeHints::Auto.on_screen(false));
        assert!(KeymodeHints::Both.on_screen(true));
        assert!(!KeymodeHints::Bar.on_screen(false));
        assert!(!KeymodeHints::Screen.in_bar());
    }
}
