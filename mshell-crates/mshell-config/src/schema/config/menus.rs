//! Menu config: every menu surface, their default widget layouts.

use super::*;

/// How wide a menu is. Three widths for all of them, so menus opened one after
/// the other keep their edges; which one a menu gets depends on what is in it.
/// The few surfaces that are laid out by themselves (launcher, dashboard,
/// wallpapers, Settings) have a width of their own. The user can set any width
/// per menu in Settings → Widgets.
pub mod width {
    /// A short list or a few switches.
    pub const NARROW: i32 = 420;
    /// Most menus.
    pub const NORMAL: i32 = 540;
    /// Text to read or two columns.
    pub const WIDE: i32 = 720;
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct Menus {
    pub clock_menu: Menu,
    pub clipboard_menu: Menu,
    pub notification_menu: Menu,
    pub screenshot_menu: Menu,
    pub app_launcher_menu: Menu,
    pub wallpaper_menu: Menu,
    pub screenshare_menu: ScreenshareMenu,
    pub ufw_menu: Menu,
    pub dns_menu: Menu,
    pub vpn_menu: Menu,
    pub ai_menu: Menu,
    pub podman_menu: Menu,
    /// `github` bar pill's panel. Default-on-missing so profiles
    /// predating it still parse.
    #[serde(default = "default_github_menu")]
    pub github_menu: Menu,
    /// `agents` bar pill's panel. Default-on-missing so profiles
    /// predating it still parse.
    #[serde(default = "default_agents_menu")]
    pub agents_menu: Menu,
    /// The QR menu (`mshellctl qr`, the Network menu's share). Default-on-
    /// missing so profiles predating it still parse.
    #[serde(default = "default_qr_menu")]
    pub qr_menu: Menu,
    /// The Host Monitor pill's panel. Default-on-missing so profiles
    /// predating it still parse.
    #[serde(default = "default_host_monitor_menu")]
    pub host_monitor_menu: Menu,
    pub notes_menu: Menu,
    pub ip_menu: Menu,
    pub network_menu: Menu,
    pub power_menu: Menu,
    // Default-on-missing so older user YAML predating these menu
    // types still parses cleanly.
    #[serde(default = "default_bluetooth_menu")]
    pub bluetooth_menu: Menu,
    #[serde(default = "default_cpu_dashboard_menu")]
    pub cpu_dashboard_menu: Menu,
    #[serde(default = "default_audio_dashboard_menu")]
    pub audio_dashboard_menu: Menu,
    #[serde(default = "default_system_update_menu")]
    pub system_update_menu: Menu,
    #[serde(default = "default_valent_menu")]
    pub valent_menu: Menu,
    #[serde(default = "default_keep_awake_menu")]
    pub keep_awake_menu: Menu,
    #[serde(default = "default_weather_menu")]
    pub weather_menu: Menu,
    #[serde(default = "default_twilight_menu")]
    pub twilight_menu: Menu,
    #[serde(default = "default_keybinds_menu")]
    pub keybinds_menu: Menu,
    #[serde(default = "default_alarmclock_menu")]
    pub alarmclock_menu: Menu,
    #[serde(default = "default_dock_menu")]
    pub dock_menu: Menu,
    #[serde(default = "default_control_center_menu")]
    pub control_center_menu: Menu,
    #[serde(default = "default_ssh_menu")]
    pub ssh_menu: Menu,
    #[serde(default = "default_usb_menu")]
    pub usb_menu: Menu,
    #[serde(default = "default_shelf_menu")]
    pub shelf_menu: Menu,
    #[serde(default = "default_storage_menu")]
    pub storage_menu: Menu,
    #[serde(default = "default_flatpak_bg_menu")]
    pub flatpak_bg_menu: Menu,
    #[serde(default = "default_downloads_menu")]
    pub downloads_menu: Menu,
    #[serde(default = "default_dictation_menu")]
    pub dictation_menu: Menu,
    #[serde(default = "default_screen_time_menu")]
    pub screen_time_menu: Menu,
    #[serde(default = "default_discord_voice_menu")]
    pub discord_voice_menu: Menu,
    #[serde(default = "default_crashes_menu")]
    pub crashes_menu: Menu,
    #[serde(default = "default_privacy_menu")]
    pub privacy_menu: Menu,
    /// Generic-VPN detail menu opened by the `vpn_indicator` bar pill.
    /// Default-on-missing so older YAML predating this menu still parses.
    #[serde(default = "default_vpn_indicator_menu")]
    pub vpn_indicator_menu: Menu,
    /// `translate` bar pill's panel. Default-on-missing so profiles
    /// predating it still parse.
    #[serde(default = "default_translate_menu")]
    pub translate_menu: Menu,
    /// ColorPicker pill's panel (right click). Default-on-missing so
    /// profiles predating it still parse.
    #[serde(default = "default_color_picker_menu")]
    pub color_picker_menu: Menu,
    pub media_player_menu: Menu,
    /// Dedicated `mtune` (folder-first music player) menu. Default-on-missing
    /// so profiles predating it still parse.
    #[serde(default = "default_mtune_menu")]
    pub mtune_menu: Menu,
    pub lyrics_menu: Menu,
    pub session_menu: Menu,
    /// Settings panel — embeds in the frame's menu stack instead
    /// of launching a separate `gtk::Window` toplevel.
    pub settings_menu: Menu,
    /// `mdash` — the dashboard menu. A time-aware greeting header,
    /// the two-pane calendar/weather + intel/connectivity/audio/system/
    /// media body, and a two-row action grid (toggles + a menu-shortcut
    /// grid + power actions). Opened by `mshellctl menu mdash` or the
    /// Mdash bar pill.
    /// Default-on-missing so older YAML parses. `skip_serializing_if`
    /// keeps it OUT of the written profile while it equals the code
    /// default, so future default changes win instead of a stale baked
    /// copy overriding them (it's only persisted once edited in Settings).
    ///
    /// A profile that baked the pre-tabs default (the 5.1 two-pane layout,
    /// written before this skip existed) is read as the current default:
    /// see [`migrate_mdash_menu`]. Any other custom layout is kept as is.
    #[serde(
        default = "default_mdash_menu",
        skip_serializing_if = "mdash_menu_is_default",
        deserialize_with = "deserialize_mdash_menu"
    )]
    pub mdash_menu: Menu,
    /// Margo layout switcher — replaces the legacy bar-popover
    /// variant. Anchored to whichever side the user pins it to;
    /// content is a single `MargoLayout` widget rendering a
    /// vertical list of compositor layouts.
    pub margo_layout_menu: Menu,
    /// First-class surface for plugin-provided WASM panels (mplugins WASM
    /// tier). One menu hosts whichever plugin panel is opened (by key), so an
    /// installed plugin's panel is as position/size-configurable as any
    /// built-in menu. Default-on-missing so older YAML parses.
    #[serde(default = "default_plugin_panel_menu")]
    pub plugin_panel_menu: Menu,
    pub left_menu_expansion_type: VerticalMenuExpansion,
    pub right_menu_expansion_type: VerticalMenuExpansion,
}

pub(super) fn default_plugin_panel_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        // Content is the injected WASM panel, not config widgets.
        widgets: vec![],
        minimum_width: width::NORMAL,
        maximum_height: 560,
    }
}

/// True when `mdash_menu` is still an untouched code default (today's or
/// the pre-tabs one), so the profile serializer can omit it (see the
/// field's `skip_serializing_if`).
pub(super) fn mdash_menu_is_default(m: &Menu) -> bool {
    *m == default_mdash_menu() || *m == legacy_mdash_menu()
}

/// A profile whose `mdash_menu` is exactly the pre-tabs default gets the
/// current default: it never chose that layout, it only baked it.
pub(super) fn migrate_mdash_menu(m: Menu) -> Menu {
    if m == legacy_mdash_menu() {
        default_mdash_menu()
    } else {
        m
    }
}

fn deserialize_mdash_menu<'de, D>(deserializer: D) -> Result<Menu, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Menu::deserialize(deserializer).map(migrate_mdash_menu)
}

/// The code default of `mdash_menu`: the tabbed dashboard (header +
/// status strip + Today / Controls / System / Tools), at the top centre.
/// 960 px (the pre-tabs dashboard's width) = a 920 px dashboard inside the
/// menu's 20 px margins — what the four-column tiles and the six-column
/// tools need at body-size type (--font-sm) in a monospace UI font without
/// cutting a tile title, a tool label or a default subtitle.
pub(super) fn default_mdash_menu() -> Menu {
    Menu {
        position: Position::Top,
        widgets: vec![MenuWidget::Dashboard(DashboardConfig::default())],
        minimum_width: 960,
        maximum_height: 0,
    }
}

/// The pre-tabs (5.1) `mdash` default — kept only to recognise a profile
/// that baked it (see [`migrate_mdash_menu`]).
///
/// It was a compact, polished dashboard. A balanced two-pane body sized
/// to fit on screen, a time-aware greeting header, and a two-row action
/// grid where the power actions sit apart from the toggles so a stray
/// click can't reach Shutdown.
///
/// What it intentionally does NOT do: cram in the full Notes hub / inline
/// notification center / system-update panel. Those are tall, full-feature
/// surfaces — stacking them here turned the panel into a giant scroll that
/// pushed the quick actions off-screen and stretched the media tile. They
/// live in their own menus (`mshellctl menu notifications`, etc.); the
/// OverviewIntel tile still surfaces the counts at a glance.
///
/// `fill: false` on the columns keeps tiles at their natural height (top
/// aligned) instead of stretching the last tile.
pub(super) fn legacy_mdash_menu() -> Menu {
    Menu {
        position: Position::Top,
        widgets: vec![
            // Greeting header (replaces the static "Dashboard" title).
            MenuWidget::PanelHeader(PanelHeaderConfig {
                title: "Dashboard".to_string(),
                greeting: true,
            }),
            MenuWidget::Spacer(SpacerConfig { size: 8 }),
            // ── 2-col body ──
            MenuWidget::Container(ContainerConfig {
                widgets: vec![
                    // Left = "today at a glance".
                    MenuWidget::Container(ContainerConfig {
                        widgets: vec![MenuWidget::CalendarGrid, MenuWidget::Weather],
                        spacing: 10,
                        orientation: Orientation::Vertical,
                        minimum_width: 400,
                        homogeneous: false,
                        fill: false,
                    }),
                    // Right = intel + controls + media.
                    MenuWidget::Container(ContainerConfig {
                        widgets: vec![
                            MenuWidget::OverviewIntel,
                            MenuWidget::Connectivity,
                            MenuWidget::CompactAudio,
                            MenuWidget::SystemStatus,
                            MenuWidget::MediaPlayer,
                        ],
                        spacing: 8,
                        orientation: Orientation::Vertical,
                        minimum_width: 400,
                        homogeneous: false,
                        fill: false,
                    }),
                ],
                spacing: 12,
                orientation: Orientation::Horizontal,
                minimum_width: 0,
                homogeneous: true,
                fill: false,
            }),
            // ── Bottom action grid: everything in two dense rows (~12
            //    per row) — toggles, menu shortcuts, and the power
            //    actions. Each shortcut opens its menu and closes mdash.
            //    A "Quick Actions" heading titles the grid so the
            //    bottom half reads with the same rhythm as the cards.
            MenuWidget::Spacer(SpacerConfig { size: 10 }),
            MenuWidget::SectionLabel(SectionLabelConfig {
                text: "Quick Actions".to_string(),
            }),
            MenuWidget::Spacer(SpacerConfig { size: 4 }),
            MenuWidget::QuickActions(QuickActionsConfig {
                widgets: vec![
                    QuickActionWidget::AirplaneMode,
                    QuickActionWidget::Nightlight,
                    QuickActionWidget::ColorPicker,
                    QuickActionWidget::Wallpaper,
                    QuickActionWidget::Screenshot,
                    QuickActionWidget::Settings,
                    QuickActionWidget::Network,
                    QuickActionWidget::Bluetooth,
                    QuickActionWidget::CpuDashboard,
                    QuickActionWidget::AudioDashboard,
                    QuickActionWidget::Vpn,
                    QuickActionWidget::ControlCenter,
                ],
            }),
            MenuWidget::Spacer(SpacerConfig { size: 6 }),
            MenuWidget::QuickActions(QuickActionsConfig {
                widgets: vec![
                    QuickActionWidget::Twilight,
                    QuickActionWidget::Keybinds,
                    QuickActionWidget::Dns,
                    QuickActionWidget::Power,
                    QuickActionWidget::Session,
                    QuickActionWidget::Ip,
                    QuickActionWidget::AlarmClock,
                    QuickActionWidget::SystemUpdate,
                    QuickActionWidget::Logout,
                    QuickActionWidget::Lock,
                    QuickActionWidget::Reboot,
                    QuickActionWidget::Shutdown,
                ],
            }),
        ],
        minimum_width: 860,
        maximum_height: 0,
    }
}

pub(super) fn default_bluetooth_menu() -> Menu {
    Menu {
        position: Position::Top,
        widgets: vec![MenuWidget::Bluetooth],
        minimum_width: width::NORMAL,
        maximum_height: 0,
    }
}

pub(super) fn default_agents_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::Agents],
        minimum_width: width::NORMAL,
        maximum_height: 0,
    }
}

pub(super) fn default_qr_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::Qr],
        minimum_width: width::NARROW,
        maximum_height: 0,
    }
}

pub(super) fn default_host_monitor_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::HostMonitor],
        minimum_width: width::NARROW,
        maximum_height: 0,
    }
}

pub(super) fn default_github_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::Github],
        minimum_width: width::NORMAL,
        maximum_height: 0,
    }
}

pub(super) fn default_color_picker_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::ColorPicker],
        minimum_width: width::NARROW,
        maximum_height: 0,
    }
}

pub(super) fn default_translate_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::Translate],
        minimum_width: width::NORMAL,
        maximum_height: 0,
    }
}

pub(super) fn default_vpn_indicator_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::VpnIndicator],
        minimum_width: width::NARROW,
        maximum_height: 0,
    }
}

pub(super) fn default_mtune_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::Mtune],
        minimum_width: width::NARROW,
        maximum_height: 760,
    }
}

pub(super) fn default_system_update_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::SystemUpdate],
        minimum_width: width::NORMAL,
        maximum_height: 620,
    }
}

pub(super) fn default_valent_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::Valent],
        minimum_width: width::NORMAL,
        maximum_height: 620,
    }
}

pub(super) fn default_keep_awake_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::KeepAwake],
        minimum_width: width::NARROW,
        maximum_height: 0,
    }
}

pub(super) fn default_weather_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::Weather],
        minimum_width: width::WIDE,
        maximum_height: 0,
    }
}

pub(super) fn default_twilight_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::Twilight],
        minimum_width: width::NORMAL,
        maximum_height: 0,
    }
}

pub(super) fn default_keybinds_menu() -> Menu {
    Menu {
        position: Position::Top,
        widgets: vec![MenuWidget::Keybinds],
        // Wide enough for the two-column "combo | description" rows
        // without wrapping common labels; capped height so the long
        // shortcut list scrolls instead of overflowing the screen.
        minimum_width: width::WIDE,
        maximum_height: 720,
    }
}

pub(super) fn default_alarmclock_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::AlarmClock],
        // Roomy enough for the alarm rows (time + repeat-day chips +
        // delete) and the stopwatch hero; capped height so a long
        // alarm list scrolls instead of overflowing the screen.
        minimum_width: width::NORMAL,
        maximum_height: 640,
    }
}

pub(super) fn default_dock_menu() -> Menu {
    Menu {
        position: Position::Bottom,
        widgets: vec![MenuWidget::MargoDock],
        minimum_width: 0,
        maximum_height: 0,
    }
}

pub(super) fn default_control_center_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::ControlCenter],
        minimum_width: width::NORMAL,
        maximum_height: 720,
    }
}

pub(super) fn default_usb_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::Usb],
        minimum_width: width::NARROW,
        maximum_height: 0,
    }
}

/// File shelf: header (copy all / clear), drop zone and the item list.
pub(super) fn default_shelf_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::Shelf],
        minimum_width: width::NARROW,
        maximum_height: 0,
    }
}

/// Storage menu (disk usage and cleanup)
pub(super) fn default_storage_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::Storage],
        minimum_width: width::NORMAL,
        maximum_height: 0,
    }
}

/// Flatpak Background menu (Flatpak apps running without a window)
pub(super) fn default_flatpak_bg_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::FlatpakBackground],
        minimum_width: width::NARROW,
        maximum_height: 0,
    }
}

/// Downloads menu (yt-dlp queue: progress, cancel, open folder)
pub(super) fn default_downloads_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::Downloads],
        minimum_width: width::NARROW,
        maximum_height: 0,
    }
}

/// Dictation menu (engines, translation, the last texts)
pub(super) fn default_dictation_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::Dictation],
        minimum_width: width::NARROW,
        maximum_height: 0,
    }
}

/// Screen time: today's focused time per app and the last days.
pub(super) fn default_screen_time_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::ScreenTime],
        minimum_width: width::NARROW,
        maximum_height: 0,
    }
}

pub(super) fn default_crashes_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::Crashes],
        minimum_width: width::NORMAL,
        maximum_height: 640,
    }
}

pub(super) fn default_ssh_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::SshSessions],
        // Roomy enough for "host + user@hostname:port" rows; capped
        // height so a large ~/.ssh/config scrolls.
        minimum_width: width::NORMAL,
        maximum_height: 720,
    }
}

/// Discord voice panel: header, call controls and a participant list
/// with per-user volume sliders.
pub(super) fn default_discord_voice_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::DiscordVoice],
        minimum_width: width::NARROW,
        maximum_height: 640,
    }
}

pub(super) fn default_privacy_menu() -> Menu {
    Menu {
        position: Position::TopRight,
        widgets: vec![MenuWidget::Privacy],
        // Roomy enough for the "in use now" rows + the access-log list
        // (icon + app + time + started/stopped); capped so a long log
        // scrolls instead of overflowing the screen.
        minimum_width: width::NARROW,
        maximum_height: 560,
    }
}

pub(super) fn default_cpu_dashboard_menu() -> Menu {
    Menu {
        position: Position::Top,
        widgets: vec![MenuWidget::CpuDashboard],
        minimum_width: width::NORMAL,
        maximum_height: 0,
    }
}

pub(super) fn default_audio_dashboard_menu() -> Menu {
    Menu {
        position: Position::Top,
        widgets: vec![MenuWidget::AudioDashboard],
        minimum_width: width::NORMAL,
        maximum_height: 0,
    }
}

impl Default for Menus {
    fn default() -> Self {
        Self {
            clock_menu: Menu {
                position: Position::Top,
                widgets: vec![
                    MenuWidget::Calendar,
                    MenuWidget::Spacer(SpacerConfig { size: 8 }),
                    MenuWidget::Weather,
                ],
                minimum_width: width::NORMAL,
                maximum_height: 0,
            },
            clipboard_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::Clipboard],
                // Golden-ratio proportions (φ ≈ 1.618): the tabbed
                // ListBox reads best as a portrait golden rectangle
                // (890/550 ≈ φ) that is also the golden section of a
                // 1440-tall screen (890/1440 ≈ 1/φ). Tune in Settings
                // → Widgets → Clipboard for other monitor heights.
                minimum_width: width::WIDE,
                maximum_height: 890,
            },
            notification_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::Notifications],
                minimum_width: width::NORMAL,
                maximum_height: 0,
            },
            screenshot_menu: Menu {
                position: Position::TopRight,
                widgets: vec![
                    MenuWidget::Screenshots,
                    MenuWidget::Divider,
                    MenuWidget::ScreenRecording,
                ],
                minimum_width: width::NORMAL,
                maximum_height: 0,
            },
            app_launcher_menu: Menu {
                position: Position::TopLeft,
                widgets: vec![MenuWidget::AppLauncher],
                minimum_width: 800,
                maximum_height: 1080,
            },
            wallpaper_menu: Menu {
                position: Position::Top,
                widgets: vec![MenuWidget::Wallpaper, MenuWidget::ThemePicker],
                minimum_width: 1200,
                maximum_height: 0,
            },
            screenshare_menu: ScreenshareMenu {
                position: Position::TopRight,
            },
            ufw_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::Ufw],
                minimum_width: width::NORMAL,
                maximum_height: 0,
            },
            dns_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::Dns],
                minimum_width: width::NORMAL,
                maximum_height: 0,
            },
            vpn_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::Vpn],
                minimum_width: width::NORMAL,
                maximum_height: 0,
            },
            ai_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::Ai],
                minimum_width: width::WIDE,
                maximum_height: 560,
            },
            agents_menu: default_agents_menu(),
            github_menu: default_github_menu(),
            qr_menu: default_qr_menu(),
            host_monitor_menu: default_host_monitor_menu(),
            podman_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::Podman],
                minimum_width: width::NORMAL,
                maximum_height: 0,
            },
            notes_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::Notes],
                minimum_width: width::WIDE,
                maximum_height: 0,
            },
            ip_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::Ip],
                minimum_width: width::NARROW,
                maximum_height: 0,
            },
            network_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::Network],
                minimum_width: width::NORMAL,
                maximum_height: 0,
            },
            power_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::Power],
                minimum_width: width::NORMAL,
                maximum_height: 0,
            },
            bluetooth_menu: default_bluetooth_menu(),
            cpu_dashboard_menu: default_cpu_dashboard_menu(),
            audio_dashboard_menu: default_audio_dashboard_menu(),
            system_update_menu: default_system_update_menu(),
            valent_menu: default_valent_menu(),
            keep_awake_menu: default_keep_awake_menu(),
            weather_menu: default_weather_menu(),
            twilight_menu: default_twilight_menu(),
            keybinds_menu: default_keybinds_menu(),
            alarmclock_menu: default_alarmclock_menu(),
            dock_menu: default_dock_menu(),
            control_center_menu: default_control_center_menu(),
            ssh_menu: default_ssh_menu(),
            usb_menu: default_usb_menu(),
            shelf_menu: default_shelf_menu(),
            storage_menu: default_storage_menu(),
            flatpak_bg_menu: default_flatpak_bg_menu(),
            downloads_menu: default_downloads_menu(),
            dictation_menu: default_dictation_menu(),
            screen_time_menu: default_screen_time_menu(),
            discord_voice_menu: default_discord_voice_menu(),
            crashes_menu: default_crashes_menu(),
            privacy_menu: default_privacy_menu(),
            vpn_indicator_menu: default_vpn_indicator_menu(),
            translate_menu: default_translate_menu(),
            color_picker_menu: default_color_picker_menu(),
            plugin_panel_menu: default_plugin_panel_menu(),
            media_player_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::MediaPlayer],
                minimum_width: width::NARROW,
                maximum_height: 0,
            },
            mtune_menu: default_mtune_menu(),
            lyrics_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::Lyrics],
                minimum_width: width::NORMAL,
                maximum_height: 560,
            },
            session_menu: Menu {
                position: Position::Top,
                widgets: vec![MenuWidget::Session],
                minimum_width: width::NORMAL,
                maximum_height: 0,
            },
            settings_menu: Menu {
                // Settings is a wide / tall panel. Top anchor with
                // a generous width — same family as the wallpaper
                // and notifications menus. `widgets` is empty
                // because the settings panel renders itself; the
                // generic MenuWidget pipeline isn't used.
                position: Position::Top,
                widgets: vec![],
                minimum_width: 780,
                maximum_height: 0,
            },
            mdash_menu: default_mdash_menu(),
            margo_layout_menu: Menu {
                // Replaces the legacy `gtk::PopoverMenu` that
                // opened as a separate `xdg_popup` window. Lives
                // in the frame's menu stack now so it slides out
                // contiguous with the bar like every other menu.
                // The single `MargoLayout` widget renders the
                // full list of compositor layouts with the
                // currently-active row highlighted.
                position: Position::Top,
                widgets: vec![MenuWidget::MargoLayout],
                minimum_width: width::NARROW,
                maximum_height: 0,
            },
            left_menu_expansion_type: VerticalMenuExpansion::AlwaysExpanded,
            right_menu_expansion_type: VerticalMenuExpansion::AlwaysExpanded,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct Menu {
    pub position: Position,
    pub widgets: Vec<MenuWidget>,
    pub minimum_width: i32,
    /// Maximum content height in pixels. 0 = no cap (legacy
    /// "grow to fit children" behaviour). When > 0, the menu's
    /// outer ScrolledWindow caps the visible height at this value
    /// and the inner content scrolls vertically — useful for
    /// menus with long, scrollable result lists (app launcher,
    /// clipboard history…) so the panel doesn't grow taller than
    /// the user's monitor.
    pub maximum_height: i32,
}

impl Default for Menu {
    fn default() -> Self {
        Self {
            position: Position::Left,
            widgets: Vec::new(),
            minimum_width: width::NORMAL,
            maximum_height: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct ScreenshareMenu {
    pub position: Position,
}

impl Default for ScreenshareMenu {
    fn default() -> Self {
        Self {
            position: Position::Left,
        }
    }
}

#[cfg(test)]
mod width_tests {
    use super::*;

    /// Large panels with a width of their own (DESIGN.md §5 "Widths"), and the
    /// dock, whose menu is as wide as its words.
    const LARGE: &[&str] = &[
        "app_launcher_menu",
        "wallpaper_menu",
        "settings_menu",
        "dock_menu",
    ];

    #[test]
    fn a_menu_has_one_of_three_widths() {
        let menus = yaml_serde::to_value(Menus::default()).expect("serialises");
        let menus = menus.as_mapping().expect("a mapping");
        let odd: Vec<_> = menus
            .iter()
            .filter_map(|(name, menu)| Some((name.as_str()?, menu.get("minimum_width")?.as_i64()?)))
            .filter(|(name, width)| {
                let steps = [width::NARROW, width::NORMAL, width::WIDE];
                !LARGE.contains(name) && !steps.iter().any(|step| i64::from(*step) == *width)
            })
            .collect();
        assert!(odd.is_empty(), "neither 420, 540 nor 720: {odd:?}");
    }
}

#[cfg(test)]
mod mdash_tests {
    use super::*;
    use crate::schema::dashboard::{DashboardCard, DashboardTab, DashboardTabConfig};

    /// A user's own `mdash_menu` (a Container + QuickActions layout from
    /// before the tabs) still parses and is kept exactly as written.
    #[test]
    fn a_custom_legacy_mdash_layout_parses_and_is_kept() {
        let yaml = "mdash_menu:\n  position: Top\n  minimum_width: 700\n  widgets:\n    - !PanelHeader\n      title: Mine\n    - !Container\n      widgets: [CalendarGrid, Weather]\n      orientation: Vertical\n    - !QuickActions\n      widgets: [Lock, Settings]\n";
        let menus: Menus = yaml_serde::from_str(yaml).expect("legacy custom mdash parses");
        assert_eq!(menus.mdash_menu.minimum_width, 700);
        assert_eq!(menus.mdash_menu.widgets.len(), 3);
        assert!(matches!(
            &menus.mdash_menu.widgets[2],
            MenuWidget::QuickActions(q) if q.widgets == [QuickActionWidget::Lock, QuickActionWidget::Settings]
        ));
        assert!(!mdash_menu_is_default(&menus.mdash_menu));
        // Written back, it stays in the profile.
        let out = yaml_serde::to_string(&menus).expect("serialises");
        assert!(out.contains("mdash_menu"), "{out}");
    }

    /// A profile that merely baked the old two-pane default is read as the
    /// current default and is not written back.
    #[test]
    fn a_baked_legacy_default_reads_as_the_current_default() {
        let menus = Menus {
            mdash_menu: legacy_mdash_menu(),
            ..Menus::default()
        };
        let yaml = yaml_serde::to_string(&menus.mdash_menu).expect("serialises");
        let back: Menus =
            yaml_serde::from_str(&format!("mdash_menu:\n{}", indent(&yaml))).expect("parses");
        assert_eq!(back.mdash_menu, default_mdash_menu());
        assert!(mdash_menu_is_default(&legacy_mdash_menu()));
        let out = yaml_serde::to_string(&Menus::default()).expect("serialises");
        assert!(
            !out.contains("mdash_menu"),
            "the default stays out of the profile"
        );
    }

    /// The tabbed dashboard config round-trips through YAML.
    #[test]
    fn a_customised_dashboard_round_trips() {
        let menu = Menu {
            widgets: vec![MenuWidget::Dashboard(DashboardConfig {
                tabs: vec![
                    DashboardTabConfig {
                        hidden_cards: vec![DashboardCard::Media],
                        ..DashboardTabConfig::new(DashboardTab::Today)
                    },
                    DashboardTabConfig {
                        visible: false,
                        ..DashboardTabConfig::new(DashboardTab::Tools)
                    },
                ],
            })],
            ..default_mdash_menu()
        };
        let yaml = yaml_serde::to_string(&menu).expect("serialises");
        let back: Menu = yaml_serde::from_str(&yaml).expect("parses");
        assert_eq!(back, menu);
        assert!(!mdash_menu_is_default(&menu));
    }

    fn indent(text: &str) -> String {
        text.lines().map(|l| format!("  {l}\n")).collect()
    }
}
