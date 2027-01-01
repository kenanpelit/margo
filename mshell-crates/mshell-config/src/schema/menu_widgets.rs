pub use crate::schema::dashboard::DashboardConfig;
use crate::schema::position::Orientation;
use reactive_stores::{KeyMap, PatchField, Store, StorePath};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
pub enum MenuWidget {
    /// Alarm Clock menu — tabbed Alarms + Stopwatch panel. The menu
    /// content for the `alarm_clock` bar pill: an alarms list with
    /// per-alarm enable / time / repeat-day chips / delete, an
    /// add/edit row, and a stopwatch with start / pause / reset.
    AlarmClock,
    /// Control Center menu — system preferences and quick-access
    /// controls panel. The menu content for the `control_center`
    /// bar pill.
    ControlCenter,
    AppLauncher,
    /// Audio Dashboard menu — output + input mute / slider /
    /// device-picker card stack. The menu content for the
    /// `audio_dashboard` bar pill.
    AudioDashboard,
    AudioInput,
    AudioOutput,
    Bluetooth,
    Calendar,
    /// Month grid only — the same `gtk::Calendar` half of the
    /// `Calendar` widget without the primary-tinted hero band on
    /// top. Used by the dashboard menu where the hero role is
    /// already filled by the `Clock` widget; pairing the full
    /// `Calendar` here would show two clocks.
    CalendarGrid,
    Clipboard,
    Clock,
    /// Compact two-row Volume + Mic slider tile. Drops the
    /// revealer-row chrome the standalone AudioOutput +
    /// AudioInput widgets carry, surfacing just the sliders +
    /// percentages in a single card.
    CompactAudio,
    /// Compact horizontal WiFi + Bluetooth status row. Replaces
    /// the stacked Network + Bluetooth widget pair when the
    /// dashboard wants a tighter "connectivity at a glance" view.
    Connectivity,
    Container(ContainerConfig),
    /// mdash's tabbed dashboard — header, status strip and the Today /
    /// Controls / System / Tools tabs sharing one panel size. The default
    /// `mdash_menu` content; see [`DashboardConfig`].
    Dashboard(DashboardConfig),
    /// CPU Dashboard menu — hero (CPU% + temp), per-core bars,
    /// RAM bar, load-avg footer. The menu content for the
    /// `cpu_dashboard` bar pill.
    CpuDashboard,
    Divider,
    /// Margo layout switcher — a vertical list of the 11 layouts
    /// the compositor knows about (tile / scroller / grid /
    /// monocle / deck / dwindle / etc.) with the currently-active
    /// row highlighted. Lives in the LayoutMenu surface so it
    /// opens contiguous with the bar instead of as a separate
    /// xdg_popup window.
    MargoLayout,
    /// mdock as a Frame menu — the pinned/running app strip rendered inside the
    /// bar's frame (the "layer-shell", bar-attached mdock style). Toggled by
    /// `mshellctl dock`.
    MargoDock,
    MediaPlayer,
    /// Tune menu content — now-playing + transport + the folder-first
    /// library controls (folder picker, scan status, rescan).
    Mtune,
    /// Lyrics menu content — the scrolling synced-lyrics column.
    Lyrics,
    Dns,
    /// VPN menu — the full Mullvad control surface the `mvpn` bar pill
    /// opens: status hero, connect / random / fastest, lockdown /
    /// auto-connect / quantum-resistant toggles, anti-censorship mode,
    /// and the favourites list. Shells out to the `mvpn` binary.
    Vpn,
    /// AI assistant menu — a streaming multi-provider chat panel. Config
    /// (provider / model / key) lives in Settings → AI.
    Ai,
    NetworkToggle,
    Ip,
    /// Generic-VPN detail menu — one card per active OpenVPN / WireGuard
    /// tunnel (Mullvad excluded) with type, local tunnel IP(s), and live
    /// RX/TX throughput. Opened by the `vpn_indicator` bar pill.
    VpnIndicator,
    Network,
    Notes,
    Notifications,
    Podman,
    /// AI agents pill — Claude Code / Codex plan limits with burn-rate forecast, today's local stats and the live Claude Code sessions.
    Agents,
    /// GitHub pill — unread notification count (gh CLI); the menu is an inbox plus the user's open PRs with CI / review state.
    Github,
    /// Host Monitor menu — the monitored hosts with up / down and round-trip time, add / remove, check now.
    HostMonitor,
    /// QR menu — share a text / URL, the current Wi-Fi network or the hotspot as a QR code to scan from a phone (`mshellctl qr`).
    Qr,
    Power,
    /// `privacy` bar pill's panel — live "in use now" rows (mic /
    /// camera / screen-share + which apps) plus a clearable access
    /// log of recent started/stopped events.
    Privacy,
    /// Dashboard "what's happening now" summary card — pulls
    /// notification count, low-battery state, and CPU thermals
    /// into one glanceable list. Lives at the top of the
    /// dashboard's left column.
    OverviewIntel,
    Ufw,
    QuickActions(QuickActionsConfig),
    Session,
    Screenshots,
    ScreenRecording,
    Spacer(SpacerConfig),
    /// Standalone section heading — a small uppercase-feel tonal
    /// caption that titles a run of tiles or actions in a panel (the
    /// dashboard uses one above the Quick Actions grid). Purely
    /// decorative; carries only its text.
    SectionLabel(SectionLabelConfig),
    /// Reusable §12 panel header — leading icon + a SemiBold display
    /// title + a live date + a circular settings gear. Sits at the
    /// head of a panel (the dashboard uses it in place of the Clock
    /// hero); any future panel can reuse it.
    PanelHeader(PanelHeaderConfig),
    /// Combined system-health tile — active power profile, battery
    /// %, and CPU package temperature in one compact card. Lives
    /// in the dashboard's right column where each of the three
    /// metrics was previously its own widget.
    SystemStatus,
    /// `system_update` bar pill's panel — pending updates grouped by
    /// source (repo / AUR / Flatpak) with Refresh + Update.
    SystemUpdate,
    /// `valent` bar pill's panel — paired phone status (battery,
    /// connectivity) + find / ping / browse / share / pair actions.
    Valent,
    /// `keep_awake` bar pill's panel — duration grid (30m / 1h / …
    /// / ∞), live countdown, quick-extend, turn-off.
    KeepAwake,
    /// `twilight` bar pill's panel — master toggle, current temp /
    /// phase, mode selector, temperature slider, schedule presets.
    Twilight,
    /// `keybinds` bar pill's panel — searchable cheatsheet of every
    /// shortcut parsed live from margo's `config.conf`, grouped by
    /// action category.
    Keybinds,
    /// `ssh_sessions` bar pill's panel — searchable host list parsed
    /// from `~/.ssh/config`, active connections first, click to
    /// connect in a new terminal.
    SshSessions,
    /// `usb` bar pill's panel — removable drives with mount / open,
    /// LUKS unlock / lock and safe removal (udisks2).
    Usb,
    /// `shelf` bar pill's panel — files dropped in to hold, dragged out
    /// into other apps; open / show in folder / copy path / remove / clear.
    Shelf,
    /// Storage menu (disk usage and cleanup)
    Storage,
    /// Flatpak Background menu (Flatpak apps running without a window)
    FlatpakBackground,
    /// Downloads menu (yt-dlp queue: progress, cancel, open folder)
    Downloads,
    /// Dictation menu (engines, translation, the last texts)
    Dictation,
    /// Toggle the Screen Time menu (today's focused time per app, last 7 days)
    ScreenTime,
    DiscordVoice,
    /// Crash history (systemd-coredump, your own processes) with
    /// per-program mute, plus this boot's journal errors.
    Crashes,
    ThemePicker,
    /// ColorPicker pill's panel (right click): the selected colour with
    /// editable HEX / RGB / HSL + alpha, and the recent picks.
    ColorPicker,
    /// `translate` bar pill's panel — source/target language picker +
    /// swap, manual entry, result card, and a short history list.
    Translate,
    Wallpaper,
    Weather,
    /// World clocks — the device time compared with `tempo.world_clocks`:
    /// offset, the other city's day, working hours and an hour strip per
    /// city, with add / reorder / remove / "make device timezone". For the
    /// Clock menu (Settings → Widgets → Clock adds it).
    WorldClocks,
}

impl PatchField for MenuWidget {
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

impl MenuWidget {
    pub fn display_name(&self) -> &'static str {
        match self {
            MenuWidget::AlarmClock => "Alarm Clock",
            MenuWidget::ControlCenter => "Control Center",
            MenuWidget::AppLauncher => "Launcher",
            MenuWidget::AudioDashboard => "Audio Dashboard",
            MenuWidget::AudioInput => "Audio Input",
            MenuWidget::AudioOutput => "Audio Output",
            MenuWidget::Bluetooth => "Bluetooth",
            MenuWidget::Calendar => "Calendar",
            MenuWidget::CalendarGrid => "Calendar Grid",
            MenuWidget::Clipboard => "Clipboard",
            MenuWidget::Clock => "Clock",
            MenuWidget::CompactAudio => "Compact Audio",
            MenuWidget::Connectivity => "Connectivity",
            MenuWidget::Container(_) => "Container",
            MenuWidget::Dashboard(_) => "Dashboard",
            MenuWidget::CpuDashboard => "CPU Dashboard",
            MenuWidget::Divider => "Divider",
            MenuWidget::MargoLayout => "Margo Layout",
            MenuWidget::MargoDock => "mdock",
            MenuWidget::MediaPlayer => "Media Player",
            MenuWidget::Mtune => "Tune",
            MenuWidget::Lyrics => "Lyrics",
            MenuWidget::Dns => "DNS / VPN",
            MenuWidget::Vpn => "VPN",
            MenuWidget::Ai => "AI Assistant",
            MenuWidget::NetworkToggle => "Network Toggle",
            MenuWidget::Ip => "Public IP",
            MenuWidget::VpnIndicator => "VPN Tunnels",
            MenuWidget::Network => "Network",
            MenuWidget::Notes => "Notes Hub",
            MenuWidget::Notifications => "Notifications",
            MenuWidget::Podman => "Podman",
            MenuWidget::Github => "GitHub",
            MenuWidget::HostMonitor => "Host Monitor",
            MenuWidget::Qr => "QR Code",
            MenuWidget::Agents => "AI Agents",
            MenuWidget::Power => "Power",
            MenuWidget::Privacy => "Privacy",
            MenuWidget::OverviewIntel => "Overview Intelligence",
            MenuWidget::Ufw => "UFW Firewall",
            MenuWidget::QuickActions(_) => "Quick Actions",
            MenuWidget::Session => "Session",
            MenuWidget::Screenshots => "Screenshots",
            MenuWidget::ScreenRecording => "Screen Recording",
            MenuWidget::Spacer(_) => "Spacer",
            MenuWidget::SectionLabel(_) => "Section Label",
            MenuWidget::PanelHeader(_) => "Panel Header",
            MenuWidget::SystemStatus => "System Status",
            MenuWidget::SystemUpdate => "System Updates",
            MenuWidget::Valent => "Valent Connect",
            MenuWidget::KeepAwake => "Keep Awake",
            MenuWidget::Twilight => "Twilight",
            MenuWidget::Keybinds => "Keyboard Shortcuts",
            MenuWidget::SshSessions => "SSH Sessions",
            MenuWidget::Usb => "USB Drives",
            MenuWidget::Shelf => "Shelf",
            MenuWidget::Storage => "Storage",
            MenuWidget::FlatpakBackground => "Flatpak Background",
            MenuWidget::Downloads => "Downloads",
            MenuWidget::Dictation => "Dictation",
            MenuWidget::ScreenTime => "Screen Time",
            MenuWidget::DiscordVoice => "Discord Voice",
            MenuWidget::Crashes => "Crashes",
            MenuWidget::ThemePicker => "Theme Picker",
            MenuWidget::ColorPicker => "Color Picker",
            MenuWidget::Translate => "Translate",
            MenuWidget::Wallpaper => "Wallpaper",
            MenuWidget::Weather => "Weather",
            MenuWidget::WorldClocks => "World Clocks",
        }
    }

    pub fn action_name(&self) -> String {
        // GAction names only accept `[A-Za-z0-9._-]`; map every
        // other char (spaces, `/`, parens…) to `-` so detailed
        // action strings like `menuwidget.<name>` stay parseable.
        self.display_name()
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect()
    }

    /// Returns all widget types with default configs
    pub fn all_defaults() -> Vec<MenuWidget> {
        vec![
            MenuWidget::AlarmClock,
            MenuWidget::ControlCenter,
            MenuWidget::AppLauncher,
            MenuWidget::AudioDashboard,
            MenuWidget::AudioInput,
            MenuWidget::AudioOutput,
            MenuWidget::Bluetooth,
            MenuWidget::Calendar,
            MenuWidget::CalendarGrid,
            MenuWidget::Clipboard,
            MenuWidget::Clock,
            MenuWidget::CompactAudio,
            MenuWidget::Connectivity,
            MenuWidget::Container(ContainerConfig::default()),
            MenuWidget::Dashboard(DashboardConfig::default()),
            MenuWidget::CpuDashboard,
            MenuWidget::Divider,
            MenuWidget::MargoLayout,
            MenuWidget::MediaPlayer,
            MenuWidget::Mtune,
            MenuWidget::Lyrics,
            MenuWidget::Dns,
            MenuWidget::Vpn,
            MenuWidget::Ai,
            MenuWidget::NetworkToggle,
            MenuWidget::Ip,
            MenuWidget::VpnIndicator,
            MenuWidget::Network,
            MenuWidget::Notes,
            MenuWidget::Notifications,
            MenuWidget::Podman,
            MenuWidget::Github,
            MenuWidget::HostMonitor,
            MenuWidget::Qr,
            MenuWidget::Agents,
            MenuWidget::Power,
            MenuWidget::Privacy,
            MenuWidget::OverviewIntel,
            MenuWidget::Ufw,
            MenuWidget::QuickActions(QuickActionsConfig::default()),
            MenuWidget::Session,
            MenuWidget::Screenshots,
            MenuWidget::ScreenRecording,
            MenuWidget::Spacer(SpacerConfig::default()),
            MenuWidget::SectionLabel(SectionLabelConfig::default()),
            MenuWidget::PanelHeader(PanelHeaderConfig::default()),
            MenuWidget::SystemStatus,
            MenuWidget::SystemUpdate,
            MenuWidget::Valent,
            MenuWidget::KeepAwake,
            MenuWidget::Twilight,
            MenuWidget::Keybinds,
            MenuWidget::SshSessions,
            MenuWidget::Usb,
            MenuWidget::Shelf,
            MenuWidget::Storage,
            MenuWidget::FlatpakBackground,
            MenuWidget::Downloads,
            MenuWidget::Dictation,
            MenuWidget::ScreenTime,
            MenuWidget::DiscordVoice,
            MenuWidget::Crashes,
            MenuWidget::ThemePicker,
            MenuWidget::ColorPicker,
            MenuWidget::Translate,
            MenuWidget::Wallpaper,
            MenuWidget::Weather,
            MenuWidget::WorldClocks,
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema, Default)]
#[serde(default)]
pub struct QuickActionsConfig {
    pub widgets: Vec<QuickActionWidget>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
pub enum QuickActionWidget {
    AirplaneMode,
    DoNotDisturb,
    ColorPicker,
    IdleInhibitor,
    Lock,
    Logout,
    Nightlight,
    Reboot,
    Wallpaper,
    Screenshot,
    Settings,
    Shutdown,
    // ── Menu-launcher buttons ──────────────────────────────────────
    // Each opens another shell menu (`mshellctl menu <name>`) and closes
    // the dashboard it lives in. Used by mdash's bottom shortcut grid.
    Network,
    Bluetooth,
    CpuDashboard,
    AudioDashboard,
    Vpn,
    ControlCenter,
    Twilight,
    Keybinds,
    Dns,
    Power,
    Session,
    Ip,
    AlarmClock,
    SystemUpdate,
}

impl QuickActionWidget {
    pub fn display_name(&self) -> &'static str {
        match self {
            QuickActionWidget::AirplaneMode => "Airplane Mode",
            QuickActionWidget::DoNotDisturb => "Do Not Disturb",
            QuickActionWidget::ColorPicker => "Color Picker",
            QuickActionWidget::IdleInhibitor => "Idle Inhibitor",
            QuickActionWidget::Lock => "Lock",
            QuickActionWidget::Logout => "Logout",
            QuickActionWidget::Nightlight => "Night Light",
            QuickActionWidget::Reboot => "Reboot",
            QuickActionWidget::Wallpaper => "Wallpaper",
            QuickActionWidget::Screenshot => "Screenshot",
            QuickActionWidget::Settings => "Settings",
            QuickActionWidget::Shutdown => "Shutdown",
            QuickActionWidget::Network => "Network",
            QuickActionWidget::Bluetooth => "Bluetooth",
            QuickActionWidget::CpuDashboard => "CPU Dashboard",
            QuickActionWidget::AudioDashboard => "Audio Dashboard",
            QuickActionWidget::Vpn => "VPN",
            QuickActionWidget::ControlCenter => "Control Center",
            QuickActionWidget::Twilight => "Twilight",
            QuickActionWidget::Keybinds => "Keybinds",
            QuickActionWidget::Dns => "DNS",
            QuickActionWidget::Power => "Power",
            QuickActionWidget::Session => "Session",
            QuickActionWidget::Ip => "IP",
            QuickActionWidget::AlarmClock => "Alarm Clock",
            QuickActionWidget::SystemUpdate => "System Update",
        }
    }

    pub fn action_name(&self) -> String {
        format!("{:?}", self).to_lowercase()
    }

    pub fn all() -> &'static [QuickActionWidget] {
        &[
            QuickActionWidget::AirplaneMode,
            QuickActionWidget::DoNotDisturb,
            QuickActionWidget::ColorPicker,
            QuickActionWidget::IdleInhibitor,
            QuickActionWidget::Lock,
            QuickActionWidget::Logout,
            QuickActionWidget::Nightlight,
            QuickActionWidget::Reboot,
            QuickActionWidget::Wallpaper,
            QuickActionWidget::Screenshot,
            QuickActionWidget::Settings,
            QuickActionWidget::Shutdown,
            QuickActionWidget::Network,
            QuickActionWidget::Bluetooth,
            QuickActionWidget::CpuDashboard,
            QuickActionWidget::AudioDashboard,
            QuickActionWidget::Vpn,
            QuickActionWidget::ControlCenter,
            QuickActionWidget::Twilight,
            QuickActionWidget::Keybinds,
            QuickActionWidget::Dns,
            QuickActionWidget::Power,
            QuickActionWidget::Session,
            QuickActionWidget::Ip,
            QuickActionWidget::AlarmClock,
            QuickActionWidget::SystemUpdate,
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
#[serde(default)]
pub struct SpacerConfig {
    pub size: i32,
}

impl Default for SpacerConfig {
    /// The size the Settings widget palette inserts a new spacer at.
    fn default() -> Self {
        Self { size: 16 }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
pub struct SectionLabelConfig {
    /// The heading text (e.g. "Quick Actions"). Rendered as a small
    /// tonal caption; a field so the same widget can title any group.
    #[serde(default = "default_section_label_text")]
    pub text: String,
}

fn default_section_label_text() -> String {
    "Section".to_string()
}

impl Default for SectionLabelConfig {
    fn default() -> Self {
        Self {
            text: default_section_label_text(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
pub struct PanelHeaderConfig {
    /// Display-size panel title (e.g. "Dashboard"), shown SemiBold at
    /// the head of the panel beside a live date + a settings gear
    /// (DESIGN.md §12 header). A field so the header is reusable.
    /// Ignored when `greeting` is on (the greeting replaces the title).
    #[serde(default = "default_panel_title")]
    pub title: String,
    /// When true the title is replaced by a time-aware greeting
    /// ("Good morning/afternoon/evening, <user>") that updates as the
    /// day rolls over. Used by `mdash`; defaults off so a plain
    /// `PanelHeader` keeps its static title.
    #[serde(default)]
    pub greeting: bool,
}

fn default_panel_title() -> String {
    "Dashboard".to_string()
}

impl Default for PanelHeaderConfig {
    fn default() -> Self {
        Self {
            title: default_panel_title(),
            greeting: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
#[serde(default)]
pub struct ContainerConfig {
    pub widgets: Vec<MenuWidget>,
    pub spacing: i32,
    pub orientation: Orientation,
    pub minimum_width: i32,
    /// Force every child to the same size along the orientation
    /// axis. Used by the dashboard's 2-column body so the left and
    /// right panes get identical widths regardless of which side's
    /// content is naturally wider. Default-on-missing so older YAML
    /// still parses.
    #[serde(default)]
    pub homogeneous: bool,
    /// Make the LAST child stretch to fill the container's
    /// remaining space (children above keep natural sizes, stacked
    /// from the top). Used by the dashboard columns so the bottom
    /// anchor card (Weather / MediaPlayer) grows to fill the column
    /// — and since both columns share the same total height, the
    /// two bottom cards end up the same size. Default-off.
    #[serde(default)]
    pub fill: bool,
}

impl Default for ContainerConfig {
    fn default() -> Self {
        Self {
            widgets: Vec::new(),
            spacing: 0,
            orientation: Orientation::Horizontal,
            minimum_width: 0,
            homogeneous: false,
            fill: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hand-written (or older) profile that lists a `Container` / `Spacer` /
    /// `QuickActions` item with only some keys must still parse: figment's deep
    /// merge doesn't reach inside list items, so a missing key there is not
    /// filled from `Config::default()` — the struct itself has to default it.
    /// Before `#[serde(default)]` this failed the whole profile at startup.
    #[test]
    fn list_item_configs_parse_with_missing_fields() {
        let yaml = "- !Container\n  widgets: [Weather]\n- !Spacer {}\n- !QuickActions {}\n";
        let widgets: Vec<MenuWidget> =
            yaml_serde::from_str(yaml).expect("partial list items parse");
        assert_eq!(
            widgets,
            vec![
                MenuWidget::Container(ContainerConfig {
                    widgets: vec![MenuWidget::Weather],
                    ..ContainerConfig::default()
                }),
                MenuWidget::Spacer(SpacerConfig::default()),
                MenuWidget::QuickActions(QuickActionsConfig::default()),
            ]
        );
    }
}
