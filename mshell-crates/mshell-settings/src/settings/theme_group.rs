//! The Theme group: scheme, fonts, wallpaper, bundles, cursor, icons and app
//! themes under one entry of the main sidebar, which keeps that one short and
//! makes the theming of other programs part of the same place.

use super::sub_group::{Group, Routes, SubPage, add_group};
use super::*;
use crate::cursor_settings::{CursorSettingsInit, CursorSettingsModel};
use crate::icon_settings::{IconSettingsInit, IconSettingsModel};
use crate::theme_bundle_settings::{ThemeBundleSettingsInit, ThemeBundleSettingsModel};

pub(super) fn add_theme_group(routes: &Routes) {
    let page = |name, label, icon, build| SubPage {
        name,
        label,
        icon,
        build,
    };
    add_group(
        routes,
        Group {
            route: "theme",
            title: "Theme",
            pages: vec![
                page(
                    "scheme",
                    "Scheme",
                    "palette-symbolic",
                    page_factory!(ThemeSettingsModel => ThemeSettingsInit {}),
                ),
                page(
                    "fonts",
                    "Fonts",
                    "xsi-font-symbolic",
                    page_factory!(FontsSettingsModel => FontsSettingsInit {}),
                ),
                page(
                    "wallpaper",
                    "Wallpaper",
                    "wallpaper-symbolic",
                    page_factory!(WallpaperSettingsModel => WallpaperSettingsInit {}),
                ),
                page(
                    "bundles",
                    "Bundles",
                    "view-grid-symbolic",
                    page_factory!(ThemeBundleSettingsModel => ThemeBundleSettingsInit {}),
                ),
                page(
                    "cursor",
                    "Cursor",
                    "input-mouse-symbolic",
                    page_factory!(CursorSettingsModel => CursorSettingsInit {}),
                ),
                page(
                    "icons",
                    "Icons",
                    "folder-pictures-symbolic",
                    page_factory!(IconSettingsModel => IconSettingsInit {}),
                ),
                page(
                    "apps",
                    "Apps",
                    "web-browser-symbolic",
                    page_factory!(HeliumThemeSettingsModel => HeliumThemeSettingsInit {}),
                ),
            ],
            qualified: false,
            outside: || 0,
        },
    );
}
