//! The Control Center tiles as mdash's **Controls** tab lays them out: one
//! dense grid of four equal columns, related tiles side by side, and what a
//! click does there (a toggle first, the related menu on the chevron /
//! right click).
//!
//! Only tiles that can do something: what the sliders above or the System
//! tab already show has no tile here ([`ORDER`]), and neither has one whose
//! hardware or program is missing ([`can_act`]). The Control Center shows
//! them all.
//!
//! Same tiles, same model, same probes as the Control Center (the registry
//! in `registry.rs`): only the arrangement and the click grammar differ, so
//! a toggle here and in the Control Center always agree.

use super::ControlCenterTilesInput;
use super::registry::TileId;
use crate::frame::MenuId;
#[cfg(test)]
use mshell_config::schema::menu_widgets::QuickActionWidget;

/// Columns of the Controls grid: every tile is one column wide, so all
/// tiles have the same size.
pub(crate) const COLUMNS: usize = 4;

/// The tab's tiles in reading order: connections, screen, focus, sound,
/// services, hardware, your own.
pub(crate) const ORDER: &[TileId] = &[
    TileId::Wifi,
    TileId::Bluetooth,
    TileId::Vpn,
    TileId::AirplaneMode,
    TileId::Hotspot,
    TileId::Valent,
    TileId::DarkMode,
    TileId::NightLight,
    TileId::Dnd,
    TileId::KeepAwake,
    TileId::MicDenoise,
    TileId::Mirror,
    TileId::ColorPicker,
    TileId::Ufw,
    TileId::Podman,
    TileId::InternalKeyboard,
    TileId::ThinkpadLed,
    TileId::CustomShortcut,
];

/// Tiles of the Control Center this tab leaves out: the sliders above it
/// name the audio devices, the System tab has the battery and the disk.
#[cfg(test)]
pub(crate) const ELSEWHERE: &[TileId] =
    &[TileId::AudioOut, TileId::Mic, TileId::Battery, TileId::Disk];

/// Whether a tile showing `subtitle` can do anything: not when its device
/// or service is missing, or the custom tile has no command yet.
pub(crate) fn can_act(subtitle: &str) -> bool {
    !matches!(
        subtitle,
        "Unavailable" | "Not found" | "No Wi-Fi device" | super::custom::UNSET_SUBTITLE
    )
}

/// One tile's cell in the Controls grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Placement {
    pub(crate) id: TileId,
    pub(crate) col: i32,
    pub(crate) row: i32,
}

/// Lay out the visible tiles in [`ORDER`]: rows of [`COLUMNS`], every one
/// full except possibly the last.
pub(crate) fn pack(visible: impl Fn(TileId) -> bool) -> Vec<Placement> {
    ORDER
        .iter()
        .copied()
        .filter(|t| visible(*t))
        .enumerate()
        .map(|(i, id)| Placement {
            id,
            col: (i % COLUMNS) as i32,
            row: (i / COLUMNS) as i32,
        })
        .collect()
}

/// What a left click on a Controls tile does.
#[derive(Clone, Copy)]
pub(crate) enum DashPrimary {
    /// Flip / run it in place (same input the Control Center sends).
    Input(fn() -> ControlCenterTilesInput),
    /// Open the related menu (closes mdash).
    Open(MenuId),
    /// The tile wires its own click (Internal Keyboard).
    Own,
}

/// A tile's click grammar on the Controls tab: the primary action, and the
/// related menu the chevron and a right click open (`None` = no chevron).
pub(crate) fn dash_actions(id: TileId) -> (DashPrimary, Option<MenuId>) {
    use ControlCenterTilesInput as In;
    use DashPrimary::{Input, Open, Own};
    match id {
        TileId::Wifi => (Open(MenuId::Network), None),
        TileId::Bluetooth => (Input(|| In::ToggleBluetooth), Some(MenuId::Bluetooth)),
        TileId::AudioOut | TileId::Mic => (Open(MenuId::AudioDashboard), None),
        TileId::Vpn => (Open(MenuId::Dns), None),
        TileId::Valent => (Open(MenuId::Valent), None),
        TileId::Battery => (Open(MenuId::Power), None),
        TileId::KeepAwake => (Input(|| In::ClickKeepAwake), Some(MenuId::KeepAwake)),
        TileId::Dnd => (Input(|| In::ClickDnd), Some(MenuId::Notification)),
        TileId::AirplaneMode => (Input(|| In::ClickAirplaneMode), Some(MenuId::Network)),
        TileId::DarkMode => (Input(|| In::ClickDarkMode), None),
        TileId::NightLight => (Input(|| In::ToggleTwilight), Some(MenuId::Twilight)),
        TileId::ColorPicker => (Input(|| In::ClickColorPicker), Some(MenuId::ColorPicker)),
        TileId::Disk => (Open(MenuId::CpuDashboard), None),
        TileId::Ufw => (Input(|| In::ToggleUfw), Some(MenuId::Ufw)),
        // Stopping machines is not a toggle: the tile opens the menu.
        TileId::Podman => (Open(MenuId::Podman), None),
        TileId::Mirror => (Input(|| In::ClickMirror), None),
        TileId::MicDenoise => (Input(|| In::ToggleDenoise), Some(MenuId::AudioDashboard)),
        TileId::Hotspot => (Input(|| In::ToggleHotspot), Some(MenuId::Network)),
        TileId::ThinkpadLed => (Input(|| In::ToggleLed), None),
        TileId::CustomShortcut => (Input(|| In::ClickCustom), None),
        TileId::InternalKeyboard => (Own, None),
    }
}

/// The toggle-style quick actions (the old mdash button grid) and the tile
/// that already is that toggle — the Controls tab shows the tile once.
/// The menu-launcher quick actions live on the Tools tab and the power
/// ones in the header's power popover.
#[cfg(test)]
pub(crate) const QUICK_ACTION_TILES: &[(QuickActionWidget, TileId)] = &[
    (QuickActionWidget::AirplaneMode, TileId::AirplaneMode),
    (QuickActionWidget::DoNotDisturb, TileId::Dnd),
    (QuickActionWidget::ColorPicker, TileId::ColorPicker),
    (QuickActionWidget::IdleInhibitor, TileId::KeepAwake),
    (QuickActionWidget::Nightlight, TileId::NightLight),
];

/// The tile that provides quick action `qa`, if it is a toggle.
#[cfg(test)]
pub(crate) fn tile_for_quick_action(qa: &QuickActionWidget) -> Option<TileId> {
    QUICK_ACTION_TILES
        .iter()
        .find(|(q, _)| q == qa)
        .map(|(_, t)| *t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// A new tile is placed on this tab or left out on purpose.
    #[test]
    fn every_tile_is_placed_or_shown_elsewhere() {
        let mut seen = HashSet::new();
        for t in ORDER.iter().chain(ELSEWHERE) {
            assert!(seen.insert(t.as_str()), "{t:?} twice");
        }
        assert_eq!(seen.len(), TileId::all().len());
    }

    #[test]
    fn hidden_tiles_leave_no_hole() {
        let hidden = [TileId::Bluetooth, TileId::Hotspot, TileId::Podman];
        let p = pack(|t| !hidden.contains(&t));
        assert_eq!(p.len(), ORDER.len() - hidden.len());
        for (i, cell) in p.iter().enumerate() {
            assert_eq!(
                (cell.row * COLUMNS as i32 + cell.col) as usize,
                i,
                "{cell:?}"
            );
        }
        assert!(pack(|_| false).is_empty());
    }

    #[test]
    fn a_tile_that_can_do_nothing_is_left_out() {
        for dead in [
            "Unavailable",
            "No Wi-Fi device",
            "Set a command in Settings",
        ] {
            assert!(!can_act(dead), "{dead}");
        }
        for live in ["Off", "On · only keyboard", "No devices", ""] {
            assert!(can_act(live), "{live}");
        }
    }

    /// The Controls tab is the union of the Control Center tiles and the
    /// QuickActions toggles: every toggle-style quick action maps onto a
    /// tile (one Wi-Fi, one night light, …) and nothing is duplicated.
    #[test]
    fn quick_action_toggles_dedupe_onto_tiles() {
        let mut mapped = HashSet::new();
        for (qa, tile) in QUICK_ACTION_TILES {
            assert_eq!(tile_for_quick_action(qa), Some(*tile), "{qa:?}");
            mapped.insert(tile.as_str());
        }
        assert_eq!(
            tile_for_quick_action(&QuickActionWidget::Shutdown),
            None,
            "power actions live in the header, not among the toggles"
        );
        let ids: Vec<TileId> = pack(|_| true).iter().map(|p| p.id).collect();
        let unique: HashSet<_> = ids.iter().map(|t| t.as_str()).collect();
        assert_eq!(unique.len(), ids.len(), "a tile shows twice");
        assert!(mapped.iter().all(|m| unique.contains(m)));
    }

    /// Only the Internal Keyboard tile (its own confirm flow) wires its
    /// own click; a toggle never also opens its menu on the primary click.
    #[test]
    fn only_the_keyboard_tile_wires_its_own_click() {
        for id in TileId::all() {
            let (primary, more) = dash_actions(id);
            assert_eq!(
                matches!(primary, DashPrimary::Own),
                id == TileId::InternalKeyboard
            );
            if let DashPrimary::Open(_) = primary {
                assert!(more.is_none(), "{id:?}: a menu tile needs no chevron");
            }
        }
    }
}
