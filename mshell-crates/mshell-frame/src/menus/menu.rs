use crate::menus::builder::build_widget;
use crate::menus::list_fit::{MenuLists, lists_follow_menu_height};
use crate::menus::menu_column::MenuColumn;
use crate::menus::menu_widgets::agents::agents_menu_widget::{
    AgentsMenuWidgetInput, AgentsMenuWidgetModel,
};
use crate::menus::menu_widgets::ai::ai_menu_widget::{AiMenuWidgetInput, AiMenuWidgetModel};
use crate::menus::menu_widgets::alarm_clock::alarm_clock_menu_widget::{
    AlarmClockMenuWidgetInput, AlarmClockMenuWidgetModel,
};
use crate::menus::menu_widgets::app_launcher::app_launcher::{AppLauncherInput, AppLauncherModel};
use crate::menus::menu_widgets::audio_in::audio_in_menu_widget::{
    AudioInMenuWidgetInput, AudioInMenuWidgetModel,
};
use crate::menus::menu_widgets::audio_out::audio_out_menu_widget::{
    AudioOutMenuWidgetInput, AudioOutMenuWidgetModel,
};
use crate::menus::menu_widgets::bluetooth::bluetooth_menu_widget::{
    BluetoothMenuWidgetInput, BluetoothMenuWidgetModel,
};
use crate::menus::menu_widgets::calendar::{CalendarInput, CalendarModel};
use crate::menus::menu_widgets::calendar_grid::{CalendarGridInput, CalendarGridModel};
use crate::menus::menu_widgets::clipboard::clipboard::{ClipboardInput, ClipboardModel};
use crate::menus::menu_widgets::clock::{ClockInput, ClockModel};
use crate::menus::menu_widgets::control_center::control_center_menu_widget::{
    ControlCenterMenuWidgetInput, ControlCenterMenuWidgetModel,
};
use crate::menus::menu_widgets::cpu_dashboard::cpu_dashboard_menu_widget::{
    CpuDashboardMenuWidgetInput, CpuDashboardMenuWidgetModel,
};
use crate::menus::menu_widgets::crashes::crashes_menu_widget::{
    CrashesMenuWidgetInput, CrashesMenuWidgetModel,
};
use crate::menus::menu_widgets::dns::dns_menu_widget::{DnsMenuWidgetInput, DnsMenuWidgetModel};
use crate::menus::menu_widgets::github::github_menu_widget::{
    GithubMenuWidgetInput, GithubMenuWidgetModel,
};
use crate::menus::menu_widgets::host_monitor::host_monitor_menu_widget::{
    HostMonitorMenuWidgetInput, HostMonitorMenuWidgetModel,
};
use crate::menus::menu_widgets::ip::ip_menu_widget::{IpMenuWidgetInput, IpMenuWidgetModel};
use crate::menus::menu_widgets::keep_awake::keep_awake_menu_widget::{
    KeepAwakeMenuWidgetInput, KeepAwakeMenuWidgetModel,
};
use crate::menus::menu_widgets::lyrics::lyrics_menu_widget::{
    LyricsMenuWidgetInput, LyricsMenuWidgetModel,
};
use crate::menus::menu_widgets::margo_layout::margo_layout_menu_widget::{
    MargoLayoutMenuWidgetInput, MargoLayoutMenuWidgetModel,
};
use crate::menus::menu_widgets::mdash::dashboard::{DashboardInput, DashboardModel};
use crate::menus::menu_widgets::media_player::media_players::{
    MediaPlayersInput, MediaPlayersModel,
};
use crate::menus::menu_widgets::network::network_menu_widget::{
    NetworkMenuWidgetInput, NetworkMenuWidgetModel,
};
use crate::menus::menu_widgets::network_toggle::network_menu_widget::{
    NetworkToggleMenuWidgetInput, NetworkToggleMenuWidgetModel,
};
use crate::menus::menu_widgets::notifications::notifications::{
    NotificationsInput, NotificationsModel,
};
use crate::menus::menu_widgets::overview_intel::{OverviewIntelInput, OverviewIntelModel};
use crate::menus::menu_widgets::podman::podman_menu_widget::{
    PodmanMenuWidgetInput, PodmanMenuWidgetModel,
};
use crate::menus::menu_widgets::qr::qr_menu_widget::{QrMenuWidgetInput, QrMenuWidgetModel};
use crate::menus::menu_widgets::screenshare::screenshare_menu_widget::{
    ScreenshareMenuWidgetInit, ScreenshareMenuWidgetInput, ScreenshareMenuWidgetModel,
    ScreenshareMenuWidgetOutput,
};
use crate::menus::menu_widgets::screenshot::screenshot_menu_widget::{
    ScreenshotMenuWidgetInput, ScreenshotMenuWidgetModel,
};
use crate::menus::menu_widgets::session::session_menu_widget::{
    SessionMenuWidgetInput, SessionMenuWidgetModel,
};
use crate::menus::menu_widgets::ssh_sessions::ssh_sessions_menu_widget::{
    SshSessionsMenuWidgetInput, SshSessionsMenuWidgetModel,
};
use crate::menus::menu_widgets::system_status::{SystemStatusInput, SystemStatusModel};
use crate::menus::menu_widgets::system_update::system_update_menu_widget::{
    SystemUpdateMenuWidgetInput, SystemUpdateMenuWidgetModel,
};
use crate::menus::menu_widgets::twilight::twilight_menu_widget::{
    TwilightMenuWidgetInput, TwilightMenuWidgetModel,
};
use crate::menus::menu_widgets::ufw::ufw_menu_widget::{UfwMenuWidgetInput, UfwMenuWidgetModel};
use crate::menus::menu_widgets::vpn::vpn_menu_widget::{VpnMenuWidgetInput, VpnMenuWidgetModel};
use crate::menus::menu_widgets::vpn_indicator::vpn_indicator_menu_widget::{
    VpnIndicatorMenuWidgetInput, VpnIndicatorMenuWidgetModel,
};
use crate::menus::menu_widgets::wallpaper::wallpaper_menu_widget::{
    WallpaperMenuWidgetInput, WallpaperMenuWidgetModel,
};
use crate::menus::menu_widgets::wizard::wizard_menu_widget::{
    WizardMenuWidgetInit, WizardMenuWidgetInput, WizardMenuWidgetModel, WizardMenuWidgetOutput,
};
use mshell_common::dynamic_box::generic_widget_controller::{
    GenericWidgetController, GenericWidgetControllerExtSafe,
};
use mshell_common::scoped_effects::EffectScope;
use mshell_config::schema::config::{ConfigStoreFields, MenuStoreFields, MenusStoreFields};
use mshell_config::schema::menu_widgets::MenuWidget;
use mshell_utils::clear_box::clear_box;
use reactive_graph::traits::Get;
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, Controller, RelmWidgetExt,
    gtk, gtk::prelude::*,
};
use std::fmt::Debug;

pub(crate) enum MenuType {
    Clipboard,
    Translate,
    ColorPicker,
    Clock,
    Notifications,
    Screenshot,
    AppLauncher,
    Wallpaper,
    HyprlandScreenshare,
    Wizard,
    Ufw,
    Dns,
    Vpn,
    Ai,
    Podman,
    Github,
    HostMonitor,
    Qr,
    Agents,
    Notes,
    Ip,
    VpnIndicator,
    Network,
    Power,
    Bluetooth,
    CpuDashboard,
    AudioDashboard,
    /// `system_update` bar pill's panel — pending updates grouped
    /// by source (repo / AUR / Flatpak) with Refresh + Update.
    SystemUpdate,
    /// `valent` bar pill's panel — paired phone status + actions.
    Valent,
    /// `weather` bar pill's panel — the Current / Hourly / Daily surface.
    Weather,
    /// `keep_awake` bar pill's panel — duration grid + countdown.
    KeepAwake,
    /// `twilight` bar pill's panel — toggle + temperature + mode +
    /// schedule presets.
    Twilight,
    /// `keybinds` bar pill's panel — searchable cheatsheet of every
    /// shortcut parsed live from margo's `config.conf`.
    Keybinds,
    /// `alarm_clock` bar pill's panel — tabbed Alarms + Stopwatch.
    AlarmClock,
    /// mdock as a bar-attached menu (the "layer-shell" mdock style) —
    /// the pinned/running app strip opened inside the frame.
    Dock,
    /// `control_center` bar pill's panel — system preferences and
    /// quick-access controls.
    ControlCenter,
    /// `ssh_sessions` bar pill's panel — searchable `~/.ssh/config`
    /// host list with active-session indicators.
    SshSessions,
    /// `usb` bar pill's panel — removable drives (udisks2).
    Usb,
    Shelf,
    Storage,
    FlatpakBackground,
    Downloads,
    Dictation,
    ScreenTime,
    DiscordVoice,
    /// Crash history + this boot's journal errors (`crashes` menu).
    Crashes,
    /// `privacy` bar pill's panel — live "in use now" rows + a
    /// clearable mic / camera / screen-share access log.
    Privacy,
    MediaPlayer,
    /// `mtune` bar pill's panel — now-playing + transport + the
    /// folder-first library controls (folder picker, scan status).
    Mtune,
    /// `lyrics` bar pill's panel — scrolling synced lyrics of the
    /// now-playing track.
    Lyrics,
    Session,
    /// `mdash` — the dashboard menu. Renders a greeting header, then the
    /// two-pane calendar/weather + intel/connectivity/audio/system/media
    /// body and a two-row action grid. Driven by the `mdash_menu` config;
    /// opened by `mshellctl menu mdash` or the Mdash bar pill.
    Mdash,
    /// Margo layout switcher. Replaces the legacy in-bar
    /// `gtk::PopoverMenu` (xdg_popup, detached window feel)
    /// with a regular menu surface that slides out from the
    /// bar like every other menu.
    MargoLayout,
    /// Audio Route picker — the Audio Route bar pill's right-click
    /// surface. Lists every routable output so the user can jump
    /// straight to one (left-click on the pill cycles instead).
    /// First-class surface for a plugin-provided WASM panel (mplugins WASM
    /// tier). Content is injected from the frame via
    /// [`MenuInput::SetExternalContent`] (this crate stays GTK-only — the
    /// wasm runtime lives in the frame behind `wasm-plugins`).
    PluginPanel,
}

pub(crate) struct MenuModel {
    widget_controllers: Vec<Box<dyn GenericWidgetController>>,
    // The `MenuWidget` kinds backing `widget_controllers`, so
    // `SetWidget` can skip the destructive clear+rebuild when the
    // config layer re-notifies with an identical list. The config
    // store is coarse — a write to any field reaches every effect
    // bound to it — so without this guard every unrelated config
    // touch tears down and recreates each menu's content widgets,
    // which silently re-runs their probe loops (dns / ufw /
    // podman shell out on init). Mirrors the bar's guard.
    widget_kinds: Vec<MenuWidget>,
    /// The list scrollers the content build marked (`list_fit`), re-capped
    /// when the content is built and when `maximum_height` changes.
    menu_lists: MenuLists,
    minimum_width: i32,
    /// Maximum visible content height in pixels. 0 = no cap
    /// (legacy "grow to fit children" behaviour). When > 0, the
    /// outer ScrolledWindow caps the viewport at this value and
    /// the inner content scrolls vertically. Maps onto GTK's
    /// `set_max_content_height` — works as advertised here
    /// because `vscrollbar_policy` is Automatic.
    maximum_height: i32,
    css_class: String,
    /// The menu is there for one widget (weather, media); passed to
    /// `build_widget`. Elsewhere weather is one row that leads here, and media says
    /// that nothing plays instead of leaving an empty panel.
    own_menu: bool,
    /// `false` until the content widget tree has been built. Building is
    /// deferred to the first reveal (the menu's `map`), so menus the user
    /// never opens never construct their GTK trees — otherwise ~30 menus
    /// per monitor build their full content at shell startup.
    built: bool,
    /// Latest reveal state from `map`/`unmap`. The per-widget reveal
    /// broadcasts (which kick off pollers) are deferred off the reveal
    /// frame and read this, so a fast open→close collapses to one apply
    /// reflecting the final state.
    revealed: bool,
    /// A deferred `BroadcastReveal` is already queued — coalesces rapid
    /// map/unmap toggles into a single idle-tick apply.
    reveal_broadcast_pending: bool,
    /// `true` only for the wizard menu, whose dedicated widget is built
    /// lazily on first reveal (via `AddWizardWidget`) instead of from the
    /// config-driven `widget_kinds`. Screenshare can't do this (it must
    /// exist before the portal reply lands), so it stays eager.
    lazy_wizard: bool,
    /// `maximum_height` then SETS a fixed content height (min == max), not just a
    /// cap — so the gear's height control actually resizes the surface instead of
    /// only clamping a tall one. For a plugin panel it follows from the content
    /// (`SetExternalContent`). Other menus keep grow-to-fit.
    fixed_height: bool,
    /// A `MdashSelectTab` that arrived before the content was built.
    pending_mdash_tab: Option<(mshell_config::schema::dashboard::DashboardTab, bool)>,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum MenuInput {
    RevealChanged(bool),
    /// Deferred companion to `RevealChanged`: runs the per-widget reveal
    /// broadcasts (poller kick-offs) on the next idle tick so they don't
    /// stall the open/close animation's first frames.
    BroadcastReveal,
    /// Esc was pressed while the clipboard `/` filter is open — leave
    /// search mode (instead of closing the menu). Routed by the frame.
    ClipboardExitSearch,
    SetWidget(Vec<MenuWidget>),
    SetMinimumWidth(i32),
    SetMaximumHeight(i32),
    /// Replace the menu's content with a single externally-built widget — used
    /// by the `PluginPanel` menu, whose content is a WASM plugin panel the
    /// frame builds and hands over (keeping its own reference alive). Only the
    /// frame's `wasm-plugins` path constructs this.
    #[cfg_attr(not(feature = "wasm-plugins"), allow(dead_code))]
    SetExternalContent(gtk::Widget),
    AddHyprlandScreenshareWidget,
    ForwardHyprlandScreenshareReply(tokio::sync::oneshot::Sender<String>, String),
    AddWizardWidget,
    /// Forward a category-tab pick to the embedded
    /// AppLauncherModel when this menu hosts one. Used by
    /// `mshellctl menu launcher --tab <name>` to open the
    /// launcher on a specific tab — frame fires the toggle,
    /// then sends this so the runtime's `select_category` runs.
    AppLauncherSelectCategory(String),
    /// `mshellctl menu mdash <tab>`: show `tab` on the hosted dashboard;
    /// `was_open` = the menu was already on screen (same tab again closes
    /// it). Kept until the content is built when it arrives first.
    MdashSelectTab {
        tab: mshell_config::schema::dashboard::DashboardTab,
        was_open: bool,
    },
}

#[derive(Debug)]
pub(crate) enum MenuOutput {
    CloseMenu,
    /// A menu widget (the control center power icon) asks the frame to open
    /// the session / power menu.
    ToggleSessionMenu,
    /// The mdock menu's launcher button asks the frame to open the app
    /// launcher (which also swaps out the dock menu).
    OpenAppLauncher,
    /// A dashboard shortcut: close every menu, then open this one.
    OpenMenu(crate::frame::MenuId),
    /// The screen-share chooser has a request on screen: open it (never
    /// toggle) if it is not open.
    ShowScreenshareMenu,
}

pub(crate) struct MenuInit {
    pub(crate) menu_type: MenuType,
}

// ── Per-menu reactive config effects ─────────────────────────────────────
// Every menu type wired the same widgets / minimum_width / maximum_height
// effect by hand (clone config, clone sender, push a closure that reads one
// reactive field and forwards a `Set*` input). These macros hold that shape
// once; a menu-type arm just calls the effects it needs with its config
// accessor (e.g. `effect_widgets!(effects, base_config, sender, clock_menu)`).
macro_rules! effect_widgets {
    ($e:expr, $cfg:expr, $s:expr, $acc:ident) => {{
        let config = $cfg.clone();
        let sender_clone = $s.clone();
        $e.push(move |_| {
            let config = config.clone();
            let mut widgets = config.menus().$acc().widgets().get();
            // A profile baked before this menu existed (or one that never
            // customised it) serialises nothing for it, so it deserialises to
            // `Menu::default()` with an EMPTY widget list — the rich per-menu
            // default in `Menus::default()` is shadowed. An empty menu is never
            // intended, so fall back to that per-menu default here. (See the
            // serde-default rebake trap.)
            if widgets.is_empty() {
                widgets = mshell_config::schema::config::Menus::default().$acc.widgets;
            }
            sender_clone.input(MenuInput::SetWidget(widgets));
        });
    }};
}
macro_rules! effect_min_width {
    ($e:expr, $cfg:expr, $s:expr, $acc:ident) => {{
        let config = $cfg.clone();
        let sender_clone = $s.clone();
        $e.push(move |_| {
            let config = config.clone();
            sender_clone.input(MenuInput::SetMinimumWidth(
                config.menus().$acc().minimum_width().get(),
            ));
        });
    }};
}
macro_rules! effect_max_height {
    ($e:expr, $cfg:expr, $s:expr, $acc:ident) => {{
        let config = $cfg.clone();
        let sender_clone = $s.clone();
        $e.push(move |_| {
            let config = config.clone();
            sender_clone.input(MenuInput::SetMaximumHeight(
                config.menus().$acc().maximum_height().get(),
            ));
        });
    }};
}

#[relm4::component(pub)]
impl Component for MenuModel {
    type CommandOutput = ();
    type Input = MenuInput;
    type Output = MenuOutput;
    type Init = MenuInit;

    view! {
        #[root]
        #[name = "scrolled_window"]
        gtk::ScrolledWindow {
            // CSS classes are wired post-`view_output!` so mdash's
            // space-separated `"quick-settings-menu mdash-menu"` is
            // split into two distinct classes (a single slice entry
            // would be treated as one multi-word class and break
            // `.quick-settings-menu` descendant selectors).
            set_css_classes: &["menu-scroll-window"],
            set_vscrollbar_policy: gtk::PolicyType::Automatic,
            set_hscrollbar_policy: gtk::PolicyType::Never,
            // The plugin panel hosts selectable text (chat bubbles); kinetic
            // scrolling would steal the click-drag and scroll instead of
            // selecting. Disable it there so drag-select + Ctrl+C works.
            set_kinetic_scrolling: !model.fixed_height,
            set_propagate_natural_height: true,
            // Pin the viewport to exactly `minimum_width` on both
            // axes (min_content_width = max_content_width = w).
            // `set_width_request` alone is just a floor; the
            // ScrolledWindow would still grow if any nested
            // widget reported a larger natural width (the launcher
            // result list does — long row names + the binds-strip
            // footer push the natural well past 720). Clamping the
            // *content area* with min == max gives GTK a hard
            // outer dimension regardless of what the child wants,
            // and makes the Settings → Menus minimum-width spinner
            // actually shrink the panel.
            #[watch]
            set_width_request: model.minimum_width,
            set_propagate_natural_width: false,
            // The content min/max bounds (the actual width pin + the
            // vertical height cap) are applied imperatively by
            // `pin_scroller_bounds` — at init and whenever
            // `minimum_width` / `maximum_height` change. Setting them
            // here as `#[watch]` tripped `set_min/max_content_*`
            // `min <= max` assertions on every grow/shrink: a single
            // static setter order can't stay valid in both directions
            // (min-first breaks on grow, max-first breaks on shrink).
            // The helper does a `-1`-reset-then-set dance that's
            // assertion-safe regardless of the previous value. The
            // vertical cap only takes effect because `vscrollbar_policy`
            // is Automatic (GTK's `min/max_content_*` are no-ops with
            // the Never policy, see gtkscrolledwindow.c:1896).

            MenuColumn {
                #[watch]
                set_width: model.minimum_width,

                #[name = "widget_container"]
                set_child = &gtk::Box {
                    set_margin_all: 16,
                    set_orientation: gtk::Orientation::Vertical,
                    set_hexpand: false,
                }
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let base_config = mshell_config::config_manager::config_manager().config();

        let mut effects = EffectScope::new();

        let css_class: String;

        match params.menu_type {
            MenuType::Clock => {
                css_class = "clock-menu".to_string();
                effect_widgets!(effects, base_config, sender, clock_menu);
                effect_min_width!(effects, base_config, sender, clock_menu);
                effect_max_height!(effects, base_config, sender, clock_menu);
            }
            MenuType::Clipboard => {
                css_class = "clipboard-menu".to_string();
                effect_widgets!(effects, base_config, sender, clipboard_menu);
                effect_min_width!(effects, base_config, sender, clipboard_menu);
                // NOTE: unlike other menus, the clipboard does NOT cap its
                // *outer* scroller at `maximum_height`. The clipboard
                // widget applies that cap to its own inner history
                // scroller instead (see clipboard.rs), so the header +
                // tabs stay fixed while only the list scrolls — and the
                // bounded inner viewport lets the ListView virtualize.
                // (Plain list menus do cap the outer scroller: GTK then
                // squeezes their list scroller instead — see list_fit.rs.)
            }
            MenuType::ColorPicker => {
                css_class = "color-picker-menu".to_string();
                effect_widgets!(effects, base_config, sender, color_picker_menu);
                effect_min_width!(effects, base_config, sender, color_picker_menu);
                effect_max_height!(effects, base_config, sender, color_picker_menu);
            }
            MenuType::Translate => {
                css_class = "translate-menu".to_string();
                effect_widgets!(effects, base_config, sender, translate_menu);
                effect_min_width!(effects, base_config, sender, translate_menu);
                effect_max_height!(effects, base_config, sender, translate_menu);
            }
            MenuType::Notifications => {
                css_class = "notifications-menu".to_string();
                effect_widgets!(effects, base_config, sender, notification_menu);
                effect_min_width!(effects, base_config, sender, notification_menu);
                // NOTE: like the clipboard, the notifications menu does NOT
                // cap its *outer* scroller at `maximum_height`. The widget
                // applies that cap to its own inner history scroller (see
                // notifications.rs) so the header stays fixed while only the
                // list scrolls — and the bounded inner viewport is what lets
                // the ListView virtualize.
            }
            MenuType::Screenshot => {
                css_class = "screenshot-menu".to_string();
                effect_widgets!(effects, base_config, sender, screenshot_menu);
                effect_min_width!(effects, base_config, sender, screenshot_menu);
                effect_max_height!(effects, base_config, sender, screenshot_menu);
            }
            MenuType::AppLauncher => {
                css_class = "launcher-menu".to_string();
                effect_widgets!(effects, base_config, sender, app_launcher_menu);
                effect_min_width!(effects, base_config, sender, app_launcher_menu);
                effect_max_height!(effects, base_config, sender, app_launcher_menu);
            }
            MenuType::Wallpaper => {
                css_class = "wallpaper-menu".to_string();
                effect_widgets!(effects, base_config, sender, wallpaper_menu);
                effect_min_width!(effects, base_config, sender, wallpaper_menu);
                effect_max_height!(effects, base_config, sender, wallpaper_menu);
            }
            MenuType::HyprlandScreenshare => {
                css_class = "hyprland-screenshare-menu".to_string();
                sender.input(MenuInput::AddHyprlandScreenshareWidget);
            }
            MenuType::Wizard => {
                css_class = "wizard-menu".to_string();
                // Built lazily on first reveal (see `lazy_wizard` +
                // RevealChanged) — no eager AddWizardWidget here, so the
                // pages and their startup nmcli scan only happen when
                // the user actually opens the wizard.
            }
            MenuType::Ufw => {
                css_class = "ufw-menu".to_string();
                effect_widgets!(effects, base_config, sender, ufw_menu);
                effect_min_width!(effects, base_config, sender, ufw_menu);
                effect_max_height!(effects, base_config, sender, ufw_menu);
            }
            MenuType::Dns => {
                css_class = "dns-menu".to_string();
                effect_widgets!(effects, base_config, sender, dns_menu);
                effect_min_width!(effects, base_config, sender, dns_menu);
                effect_max_height!(effects, base_config, sender, dns_menu);
            }
            MenuType::Vpn => {
                css_class = "vpn-menu".to_string();
                effect_widgets!(effects, base_config, sender, vpn_menu);
                effect_min_width!(effects, base_config, sender, vpn_menu);
                effect_max_height!(effects, base_config, sender, vpn_menu);
            }
            MenuType::Ai => {
                css_class = "ai-menu".to_string();
                effect_widgets!(effects, base_config, sender, ai_menu);
                effect_min_width!(effects, base_config, sender, ai_menu);
                effect_max_height!(effects, base_config, sender, ai_menu);
            }
            MenuType::Agents => {
                css_class = "agents-menu".to_string();
                effect_widgets!(effects, base_config, sender, agents_menu);
                effect_min_width!(effects, base_config, sender, agents_menu);
                effect_max_height!(effects, base_config, sender, agents_menu);
            }
            MenuType::HostMonitor => {
                css_class = "host-monitor-menu".to_string();
                effect_widgets!(effects, base_config, sender, host_monitor_menu);
                effect_min_width!(effects, base_config, sender, host_monitor_menu);
                effect_max_height!(effects, base_config, sender, host_monitor_menu);
            }
            MenuType::Qr => {
                css_class = "quick-settings-menu qr-menu".to_string();
                effect_widgets!(effects, base_config, sender, qr_menu);
                effect_min_width!(effects, base_config, sender, qr_menu);
                effect_max_height!(effects, base_config, sender, qr_menu);
            }
            MenuType::Github => {
                css_class = "github-menu".to_string();
                effect_widgets!(effects, base_config, sender, github_menu);
                effect_min_width!(effects, base_config, sender, github_menu);
                effect_max_height!(effects, base_config, sender, github_menu);
            }
            MenuType::Podman => {
                css_class = "podman-menu".to_string();
                effect_widgets!(effects, base_config, sender, podman_menu);
                effect_min_width!(effects, base_config, sender, podman_menu);
                effect_max_height!(effects, base_config, sender, podman_menu);
            }
            MenuType::Notes => {
                css_class = "notes-menu".to_string();
                effect_widgets!(effects, base_config, sender, notes_menu);
                effect_min_width!(effects, base_config, sender, notes_menu);
                effect_max_height!(effects, base_config, sender, notes_menu);
            }
            MenuType::Ip => {
                css_class = "ip-menu".to_string();
                effect_widgets!(effects, base_config, sender, ip_menu);
                effect_min_width!(effects, base_config, sender, ip_menu);
                effect_max_height!(effects, base_config, sender, ip_menu);
            }
            MenuType::VpnIndicator => {
                css_class = "vpn-indicator-menu".to_string();
                effect_widgets!(effects, base_config, sender, vpn_indicator_menu);
                effect_min_width!(effects, base_config, sender, vpn_indicator_menu);
                effect_max_height!(effects, base_config, sender, vpn_indicator_menu);
            }
            MenuType::Network => {
                css_class = "network-menu".to_string();
                effect_widgets!(effects, base_config, sender, network_menu);
                effect_min_width!(effects, base_config, sender, network_menu);
                effect_max_height!(effects, base_config, sender, network_menu);
            }
            MenuType::Bluetooth => {
                // Reuses the .quick-settings-menu CSS so the
                // existing BluetoothMenuWidget revealer-row gets
                // the same card chrome it has inside QS panel.
                css_class = "quick-settings-menu bluetooth-menu".to_string();
                effect_widgets!(effects, base_config, sender, bluetooth_menu);
                effect_min_width!(effects, base_config, sender, bluetooth_menu);
                effect_max_height!(effects, base_config, sender, bluetooth_menu);
            }
            MenuType::CpuDashboard => {
                css_class = "cpu-dashboard-menu".to_string();
                effect_widgets!(effects, base_config, sender, cpu_dashboard_menu);
                effect_min_width!(effects, base_config, sender, cpu_dashboard_menu);
                effect_max_height!(effects, base_config, sender, cpu_dashboard_menu);
            }
            MenuType::AudioDashboard => {
                css_class = "audio-dashboard-menu".to_string();
                effect_widgets!(effects, base_config, sender, audio_dashboard_menu);
                effect_min_width!(effects, base_config, sender, audio_dashboard_menu);
                effect_max_height!(effects, base_config, sender, audio_dashboard_menu);
            }
            MenuType::SystemUpdate => {
                css_class = "system-update-menu".to_string();
                effect_widgets!(effects, base_config, sender, system_update_menu);
                effect_min_width!(effects, base_config, sender, system_update_menu);
                effect_max_height!(effects, base_config, sender, system_update_menu);
            }
            MenuType::Valent => {
                css_class = "valent-menu".to_string();
                effect_widgets!(effects, base_config, sender, valent_menu);
                effect_min_width!(effects, base_config, sender, valent_menu);
                effect_max_height!(effects, base_config, sender, valent_menu);
            }
            MenuType::Weather => {
                css_class = "weather-menu".to_string();
                effect_widgets!(effects, base_config, sender, weather_menu);
                effect_min_width!(effects, base_config, sender, weather_menu);
                effect_max_height!(effects, base_config, sender, weather_menu);
            }
            MenuType::KeepAwake => {
                css_class = "keep-awake-menu".to_string();
                effect_widgets!(effects, base_config, sender, keep_awake_menu);
                effect_min_width!(effects, base_config, sender, keep_awake_menu);
                effect_max_height!(effects, base_config, sender, keep_awake_menu);
            }
            MenuType::Twilight => {
                css_class = "twilight-menu".to_string();
                effect_widgets!(effects, base_config, sender, twilight_menu);
                effect_min_width!(effects, base_config, sender, twilight_menu);
                effect_max_height!(effects, base_config, sender, twilight_menu);
            }
            MenuType::Keybinds => {
                css_class = "keybinds-menu".to_string();
                effect_widgets!(effects, base_config, sender, keybinds_menu);
                effect_min_width!(effects, base_config, sender, keybinds_menu);
                effect_max_height!(effects, base_config, sender, keybinds_menu);
            }
            MenuType::AlarmClock => {
                css_class = "alarm-clock-menu".to_string();
                effect_widgets!(effects, base_config, sender, alarmclock_menu);
                effect_min_width!(effects, base_config, sender, alarmclock_menu);
                effect_max_height!(effects, base_config, sender, alarmclock_menu);
            }
            MenuType::Dock => {
                css_class = "mdock-menu".to_string();
                effect_widgets!(effects, base_config, sender, dock_menu);
                effect_min_width!(effects, base_config, sender, dock_menu);
                effect_max_height!(effects, base_config, sender, dock_menu);
            }
            MenuType::ControlCenter => {
                css_class = "control-center-menu".to_string();
                effect_widgets!(effects, base_config, sender, control_center_menu);
                effect_min_width!(effects, base_config, sender, control_center_menu);
                effect_max_height!(effects, base_config, sender, control_center_menu);
            }
            MenuType::Crashes => {
                css_class = "quick-settings-menu crashes-menu".to_string();
                effect_widgets!(effects, base_config, sender, crashes_menu);
                effect_min_width!(effects, base_config, sender, crashes_menu);
                effect_max_height!(effects, base_config, sender, crashes_menu);
            }
            MenuType::SshSessions => {
                css_class = "ssh-sessions-menu".to_string();
                effect_widgets!(effects, base_config, sender, ssh_menu);
                effect_min_width!(effects, base_config, sender, ssh_menu);
                effect_max_height!(effects, base_config, sender, ssh_menu);
            }
            MenuType::Usb => {
                css_class = "quick-settings-menu usb-menu".to_string();
                effect_widgets!(effects, base_config, sender, usb_menu);
                effect_min_width!(effects, base_config, sender, usb_menu);
                effect_max_height!(effects, base_config, sender, usb_menu);
            }
            MenuType::Shelf => {
                css_class = "quick-settings-menu shelf-menu".to_string();
                effect_widgets!(effects, base_config, sender, shelf_menu);
                effect_min_width!(effects, base_config, sender, shelf_menu);
                effect_max_height!(effects, base_config, sender, shelf_menu);
            }
            MenuType::Storage => {
                css_class = "quick-settings-menu storage-menu".to_string();
                effect_widgets!(effects, base_config, sender, storage_menu);
                effect_min_width!(effects, base_config, sender, storage_menu);
                effect_max_height!(effects, base_config, sender, storage_menu);
            }
            MenuType::FlatpakBackground => {
                css_class = "quick-settings-menu flatpak-bg-menu".to_string();
                effect_widgets!(effects, base_config, sender, flatpak_bg_menu);
                effect_min_width!(effects, base_config, sender, flatpak_bg_menu);
                effect_max_height!(effects, base_config, sender, flatpak_bg_menu);
            }
            MenuType::Downloads => {
                css_class = "quick-settings-menu downloads-menu".to_string();
                effect_widgets!(effects, base_config, sender, downloads_menu);
                effect_min_width!(effects, base_config, sender, downloads_menu);
                effect_max_height!(effects, base_config, sender, downloads_menu);
            }
            MenuType::Dictation => {
                css_class = "quick-settings-menu dictation-menu".to_string();
                effect_widgets!(effects, base_config, sender, dictation_menu);
                effect_min_width!(effects, base_config, sender, dictation_menu);
                effect_max_height!(effects, base_config, sender, dictation_menu);
            }
            MenuType::ScreenTime => {
                css_class = "quick-settings-menu screen-time-menu".to_string();
                effect_widgets!(effects, base_config, sender, screen_time_menu);
                effect_min_width!(effects, base_config, sender, screen_time_menu);
                effect_max_height!(effects, base_config, sender, screen_time_menu);
            }
            MenuType::DiscordVoice => {
                css_class = "quick-settings-menu discord-voice-menu".to_string();
                effect_widgets!(effects, base_config, sender, discord_voice_menu);
                effect_min_width!(effects, base_config, sender, discord_voice_menu);
                effect_max_height!(effects, base_config, sender, discord_voice_menu);
            }
            MenuType::Power => {
                css_class = "power-menu".to_string();
                effect_widgets!(effects, base_config, sender, power_menu);
                effect_min_width!(effects, base_config, sender, power_menu);
                effect_max_height!(effects, base_config, sender, power_menu);
            }
            MenuType::Privacy => {
                css_class = "privacy-menu".to_string();
                effect_widgets!(effects, base_config, sender, privacy_menu);
                effect_min_width!(effects, base_config, sender, privacy_menu);
                effect_max_height!(effects, base_config, sender, privacy_menu);
            }
            MenuType::MediaPlayer => {
                css_class = "media-player-menu".to_string();
                effect_widgets!(effects, base_config, sender, media_player_menu);
                effect_min_width!(effects, base_config, sender, media_player_menu);
                effect_max_height!(effects, base_config, sender, media_player_menu);
            }
            MenuType::Mtune => {
                css_class = "mtune-menu".to_string();
                effect_widgets!(effects, base_config, sender, mtune_menu);
                effect_min_width!(effects, base_config, sender, mtune_menu);
                // NOTE: like the clipboard, notifications, and lyrics
                // menus, this does NOT cap its *outer* scroller at
                // `maximum_height`. The mtune widget applies that cap to
                // its own inner queue scroller instead (see mtune.rs),
                // so the header + hero + seek + controls stay fixed
                // while only the queue scrolls.
            }
            MenuType::Lyrics => {
                css_class = "lyrics-menu".to_string();
                effect_widgets!(effects, base_config, sender, lyrics_menu);
                effect_min_width!(effects, base_config, sender, lyrics_menu);
                // NOTE: like the clipboard and notifications menus, this does
                // NOT cap its *outer* scroller at `maximum_height`. The
                // lyrics widget applies that cap to its own inner lines
                // scroller instead (see lyrics_menu_widget.rs), so the
                // header + badge stay fixed while only the lyric lines
                // scroll. Capping both would let the outer scroller's
                // min-content floor (from the inner scroller's own minimum)
                // silently defeat any configured cap below it.
            }
            MenuType::Session => {
                css_class = "session-menu".to_string();
                effect_widgets!(effects, base_config, sender, session_menu);
                effect_min_width!(effects, base_config, sender, session_menu);
                effect_max_height!(effects, base_config, sender, session_menu);
            }
            MenuType::Mdash => {
                // Card-stack CSS: reuses the `.quick-settings-menu` class
                // so all the surface-variant card rules apply, plus the
                // `.mdash-menu` class for the 2-col body's card chrome.
                css_class = "quick-settings-menu mdash-menu".to_string();
                effect_widgets!(effects, base_config, sender, mdash_menu);
                effect_min_width!(effects, base_config, sender, mdash_menu);
                effect_max_height!(effects, base_config, sender, mdash_menu);
            }
            MenuType::MargoLayout => {
                css_class = "quick-settings-menu margo-layout-menu".to_string();
                effect_widgets!(effects, base_config, sender, margo_layout_menu);
                effect_min_width!(effects, base_config, sender, margo_layout_menu);
                effect_max_height!(effects, base_config, sender, margo_layout_menu);
            }
            MenuType::PluginPanel => {
                css_class = "plugin-panel-menu".to_string();
                // No SetWidget — content is injected via SetExternalContent.
                effect_min_width!(effects, base_config, sender, plugin_panel_menu);
                effect_max_height!(effects, base_config, sender, plugin_panel_menu);
            }
        }

        // The wizard is the one menu that isn't config-driven (its arm
        // above deliberately skips effect_min_width!/effect_max_height!),
        // so it carries its own fixed start size here: a 640×720
        // layer-shell surface. The width is pinned (min == max content
        // width) and `fixed_height` pins the height too (min == max
        // content height = 720), so the wizard opens at a
        // stable size instead of jumping as the user steps through pages.
        let (minimum_width, maximum_height) = match params.menu_type {
            MenuType::Wizard => (640, 720),
            _ => (mshell_config::schema::config::width::NORMAL, 0),
        };
        let model = MenuModel {
            widget_controllers: Vec::new(),
            revealed: false,
            reveal_broadcast_pending: false,
            widget_kinds: Vec::new(),
            menu_lists: MenuLists::default(),
            minimum_width,
            maximum_height,
            css_class,
            own_menu: matches!(params.menu_type, MenuType::Weather | MenuType::MediaPlayer),
            built: false,
            pending_mdash_tab: None,
            lazy_wizard: matches!(params.menu_type, MenuType::Wizard),
            // Fixed-height menus: a plain `maximum_height` is only a cap, which
            // does nothing when the content is short/dynamic. Pinning the height
            // (min == max, only when `maximum_height > 0`) makes the configured
            // size a real target the content fills/scrolls within — so the
            // Settings → Widgets size knobs actually resize these menus (AI chat,
            // the VPN menu with its collapsible sections, the plugin panel).
            fixed_height: matches!(
                params.menu_type,
                MenuType::PluginPanel
                    | MenuType::Wizard
                    | MenuType::Ai
                    | MenuType::Vpn
                    | MenuType::AppLauncher
            ),
            _effects: effects,
        };

        let widgets = view_output!();

        // Apply per-menu CSS classes one-by-one so multi-class
        // strings like mdash's `"quick-settings-menu mdash-menu"`
        // register as two separate classes — letting
        // `.quick-settings-menu .network-menu-widget` rules match
        // descendants of the mdash root.
        let mut classes: Vec<&str> = vec!["menu-scroll-window"];
        classes.extend(model.css_class.split_whitespace());
        widgets.scrolled_window.set_css_classes(&classes);

        // Apply the initial content min/max bounds (width pin + height
        // cap) imperatively — see `pin_scroller_bounds` and the note in
        // the `view!` block above.
        pin_scroller_bounds(
            &widgets.scrolled_window,
            model.minimum_width,
            model.maximum_height,
            model.fixed_height,
        );

        if let MenuType::Wallpaper = params.menu_type {
            widgets.widget_container.set_margin_all(8);
        }

        // Lazy content build. The menu lives inside a Revealer→Stack, so
        // GTK maps its root only when the menu is actually shown — `map`
        // / `unmap` therefore mark open/close for *every* menu, regardless
        // of whether the frame's per-name RevealChanged dispatch covers
        // it. The first `map` builds the content (deferred from init);
        // both also drive the inner widgets' reveal state.
        let map_sender = sender.clone();
        widgets.scrolled_window.connect_map(move |_| {
            map_sender.input(MenuInput::RevealChanged(true));
        });
        let unmap_sender = sender.clone();
        widgets.scrolled_window.connect_unmap(move |_| {
            unmap_sender.input(MenuInput::RevealChanged(false));
        });

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            MenuInput::RevealChanged(visible) => {
                // Build the content tree on first reveal (deferred from
                // init) — most menus are never opened, so this skips ~30
                // GTK tree builds per monitor at startup. Kept SYNCHRONOUS:
                // the revealer animates to the child's real size, so the
                // tree must exist before the slide starts (deferring it
                // would slide an empty child in, then jump to full size).
                if visible && !self.built {
                    if self.lazy_wizard {
                        // Dedicated widget, not config-driven: build it
                        // (sets `built`) instead of the widget_kinds path.
                        sender.input(MenuInput::AddWizardWidget);
                    } else {
                        self.build_content(&widgets.widget_container, &sender);
                    }
                }
                // Defer the per-widget reveal broadcasts (which kick off
                // pollers — network/BT scans, launcher requery, …) off the
                // reveal frame so they don't stall the open/close
                // animation's first frames. Coalesced via the pending flag;
                // the deferred apply reads the latest `revealed` so a fast
                // open→close settles on the final state.
                self.revealed = visible;
                if !self.reveal_broadcast_pending {
                    self.reveal_broadcast_pending = true;
                    let apply_sender = sender.clone();
                    gtk::glib::idle_add_local_once(move || {
                        let _ = apply_sender.input_sender().send(MenuInput::BroadcastReveal);
                    });
                }
            }
            MenuInput::BroadcastReveal => {
                self.reveal_broadcast_pending = false;
                let visible = self.revealed;
                // On the way out: what a menu shows often comes after it opened.
                if !visible {
                    self.report_overflow(&widgets.widget_container);
                }
                // Let widgets that care know they are being revealed
                for controller in &self.widget_controllers {
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<WizardMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(WizardMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<AppLauncherModel>>()
                    {
                        controller
                            .sender()
                            .send(AppLauncherInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) = controller.downcast_ref::<Controller<
                        crate::menus::menu_widgets::world_clocks::WorldClocksModel,
                    >>() {
                        controller
                            .sender()
                            .send(
                                crate::menus::menu_widgets::world_clocks::WorldClocksInput::ParentRevealChanged(
                                    visible,
                                ),
                            )
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<AlarmClockMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(AlarmClockMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<NetworkToggleMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(NetworkToggleMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<BluetoothMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(BluetoothMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<AudioOutMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(AudioOutMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<AudioInMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(AudioInMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<ScreenshareMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(ScreenshareMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<ScreenshotMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(ScreenshotMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<WallpaperMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(WallpaperMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<SessionMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(SessionMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<MargoLayoutMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(MargoLayoutMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<ClipboardModel>>()
                    {
                        controller
                            .sender()
                            .send(ClipboardInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<NotificationsModel>>()
                    {
                        controller
                            .sender()
                            .send(NotificationsInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<CrashesMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(CrashesMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<SshSessionsMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(SshSessionsMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<ControlCenterMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(ControlCenterMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<SystemUpdateMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(SystemUpdateMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<IpMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(IpMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<VpnIndicatorMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(VpnIndicatorMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<DnsMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(DnsMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<VpnMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(VpnMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<AiMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(AiMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<UfwMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(UfwMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<AgentsMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(AgentsMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<HostMonitorMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(HostMonitorMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<QrMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(QrMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<GithubMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(GithubMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<PodmanMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(PodmanMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<NetworkMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(NetworkMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<TwilightMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(TwilightMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<KeepAwakeMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(KeepAwakeMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<CpuDashboardMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(CpuDashboardMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<MediaPlayersModel>>()
                    {
                        controller
                            .sender()
                            .send(MediaPlayersInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<LyricsMenuWidgetModel>>()
                    {
                        controller
                            .sender()
                            .send(LyricsMenuWidgetInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<SystemStatusModel>>()
                    {
                        controller
                            .sender()
                            .send(SystemStatusInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<DashboardModel>>()
                    {
                        controller
                            .sender()
                            .send(DashboardInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<OverviewIntelModel>>()
                    {
                        controller
                            .sender()
                            .send(OverviewIntelInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) = controller.downcast_ref::<Controller<ClockModel>>() {
                        controller
                            .sender()
                            .send(ClockInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) = controller.downcast_ref::<Controller<CalendarModel>>()
                    {
                        controller
                            .sender()
                            .send(CalendarInput::ParentRevealChanged(visible))
                            .ok();
                    }
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<CalendarGridModel>>()
                    {
                        controller
                            .sender()
                            .send(CalendarGridInput::ParentRevealChanged(visible))
                            .ok();
                    }
                }
            }
            MenuInput::ClipboardExitSearch => {
                for controller in &self.widget_controllers {
                    if let Some(controller) =
                        controller.downcast_ref::<Controller<ClipboardModel>>()
                    {
                        controller.sender().send(ClipboardInput::ExitSearch).ok();
                    }
                }
            }
            MenuInput::SetWidget(menu_widgets) => {
                // Skip the destructive clear+rebuild when the config
                // layer re-notifies with an identical widget list —
                // see the `widget_kinds` field comment.
                if self.widget_kinds != menu_widgets {
                    self.widget_kinds = menu_widgets;
                    // Only build now if the content is already live (a
                    // config hot-reload while the menu is open). Otherwise
                    // the build is deferred to the first reveal — see
                    // `RevealChanged` and the `map` hook in `init`.
                    if self.built {
                        self.build_content(&widgets.widget_container, &sender);
                    }
                }
            }
            MenuInput::SetMinimumWidth(width) => {
                self.minimum_width = width;
                pin_scroller_bounds(
                    &widgets.scrolled_window,
                    self.minimum_width,
                    self.maximum_height,
                    self.fixed_height,
                );
            }
            MenuInput::SetMaximumHeight(height) => {
                self.maximum_height = height;
                self.fit_lists();
                pin_scroller_bounds(
                    &widgets.scrolled_window,
                    self.minimum_width,
                    self.maximum_height,
                    self.fixed_height,
                );
            }
            MenuInput::SetExternalContent(content) => {
                clear_box(&widgets.widget_container);
                widgets.widget_container.append(&content);
                // Content is externally owned and now live — skip the
                // config-driven lazy build on reveal.
                self.built = true;
                // A panel with something that scrolls fills the height it was
                // given; one with a few rows is as tall as they are.
                self.fixed_height = widgets
                    .widget_container
                    .compute_expand(gtk::Orientation::Vertical);
                pin_scroller_bounds(
                    &widgets.scrolled_window,
                    self.minimum_width,
                    self.maximum_height,
                    self.fixed_height,
                );
            }
            MenuInput::AddHyprlandScreenshareWidget => {
                let controller = Box::new(
                    ScreenshareMenuWidgetModel::builder()
                        .launch(ScreenshareMenuWidgetInit {})
                        .forward(sender.output_sender(), |msg| match msg {
                            ScreenshareMenuWidgetOutput::CloseMenu => MenuOutput::CloseMenu,
                            ScreenshareMenuWidgetOutput::ShowMenu => {
                                MenuOutput::ShowScreenshareMenu
                            }
                        }),
                );
                widgets.widget_container.append(&controller.root_widget());
                self.widget_controllers.push(controller);
                // The screenshare menu builds its one widget eagerly here
                // (not from the config-driven `widget_kinds`), so mark it
                // built: otherwise the lazy first-reveal `build_content`
                // would clear+rebuild from the empty `widget_kinds` and
                // destroy this widget — taking the pending portal reply
                // Sender with it (→ the picker returns empty → screen-share
                // "user cancelled"). See `RevealChanged`.
                self.built = true;
            }
            MenuInput::AddWizardWidget => {
                let controller = Box::new(
                    WizardMenuWidgetModel::builder()
                        .launch(WizardMenuWidgetInit {})
                        .forward(sender.output_sender(), |msg| match msg {
                            WizardMenuWidgetOutput::CloseMenu => MenuOutput::CloseMenu,
                        }),
                );
                widgets.widget_container.append(&controller.root_widget());
                self.widget_controllers.push(controller);
                // Eagerly built (not from config widget_kinds) — mark built
                // so the lazy first-reveal rebuild doesn't wipe it.
                self.built = true;
            }
            MenuInput::ForwardHyprlandScreenshareReply(reply, payload) => {
                if let Some(first_controller) = self.widget_controllers.first()
                    && let Some(controller) =
                        first_controller.downcast_ref::<Controller<ScreenshareMenuWidgetModel>>()
                {
                    controller
                        .sender()
                        .send(ScreenshareMenuWidgetInput::SetReply(reply, payload))
                        .ok();
                }
            }
            MenuInput::MdashSelectTab { tab, was_open } => {
                self.pending_mdash_tab = Some((tab, was_open));
                self.deliver_mdash_tab();
            }
            MenuInput::AppLauncherSelectCategory(label) => {
                // Forward to the AppLauncherModel if this menu
                // hosts one. The launcher widget is the only
                // controller in the AppLauncher menu's widget
                // list (per `app_launcher_menu.widgets =
                // [AppLauncher]` in the default config), but we
                // scan-and-downcast to stay robust against future
                // configs that interleave other widgets.
                for controller in &self.widget_controllers {
                    if let Some(launcher) =
                        controller.downcast_ref::<Controller<AppLauncherModel>>()
                    {
                        launcher
                            .sender()
                            .send(AppLauncherInput::SelectCategory(label.clone()))
                            .ok();
                        break;
                    }
                }
            }
        }
        self.update_view(widgets, sender);
    }
}

impl MenuModel {
    /// (Re)build the content widget tree from `widget_kinds` into the
    /// container. Called on the first reveal (lazy startup deferral) and
    /// on config hot-reload while the menu is already open.
    fn build_content(&mut self, container: &gtk::Box, sender: &ComponentSender<Self>) {
        clear_box(container);
        self.widget_controllers.clear();
        let own_menu = self.own_menu;
        // Move the kinds out so the build loop isn't holding an immutable
        // borrow of `self` while it pushes into `widget_controllers`.
        let kinds = std::mem::take(&mut self.widget_kinds);
        let controllers = &mut self.widget_controllers;
        // Register the list scrollers the widgets mark while they build.
        self.menu_lists = MenuLists::collect(|| {
            for item in &kinds {
                let controller = build_widget(item, gtk::Orientation::Vertical, sender, own_menu);
                container.append(&controller.root_widget());
                controllers.push(controller);
            }
        });
        self.widget_kinds = kinds;
        self.built = true;
        self.fit_lists();
        self.deliver_mdash_tab();
    }

    /// Forward the waiting tab request to the hosted dashboard(s). It waits on
    /// while there is none: on the first open the content is built from an
    /// empty list before the config's widgets arrive.
    fn deliver_mdash_tab(&mut self) {
        let Some((tab, was_open)) = self.pending_mdash_tab else {
            return;
        };
        for controller in &self.widget_controllers {
            if let Some(dash) = controller.downcast_ref::<Controller<DashboardModel>>() {
                dash.sender()
                    .send(DashboardInput::Request { tab, was_open })
                    .ok();
                self.pending_mdash_tab = None;
            }
        }
    }

    /// GTK widens a menu whose content does not fit, and it no longer lines
    /// up with the others (§5 "Widths"). Say which one it was.
    fn report_overflow(&self, content: &gtk::Box) {
        use relm4::gtk::prelude::*;
        let (needs, _, _, _) = content.measure(gtk::Orientation::Horizontal, -1);
        if needs > self.minimum_width {
            tracing::warn!(
                menu = %self.css_class,
                needs,
                width = self.minimum_width,
                at = %widest_part(content.upcast_ref()),
                "menu content is wider than the menu"
            );
        }
    }

    /// Cap the content's list scrollers for the current height (see
    /// `list_fit`). Free when nothing changed since the last fit.
    fn fit_lists(&mut self) {
        let follows = lists_follow_menu_height(&self.widget_kinds);
        self.menu_lists.fit(self.maximum_height, follows);
    }
}

impl Debug for MenuModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MenuModel").finish()
    }
}

/// The way down to what asks for the width of `root`: each step the child that
/// needs the most, until none of them needs nearly that much by itself.
fn widest_part(root: &gtk::Widget) -> String {
    use relm4::gtk::prelude::*;
    let needs = |w: &gtk::Widget| w.measure(gtk::Orientation::Horizontal, -1).0;
    let mut path = Vec::new();
    let mut at = root.clone();
    loop {
        let limit = needs(&at) * 9 / 10;
        let widest = std::iter::successors(at.first_child(), |c| c.next_sibling())
            // Its own flag: `is_visible` asks the parents too, and a menu on its
            // way out has a hidden one.
            .filter(|c| c.get_visible())
            .max_by_key(&needs);
        match widest {
            Some(child) if needs(&child) >= limit => at = child,
            _ => return path.join(" > "),
        }
        let classes = at.css_classes().join(".");
        path.push(format!("{}.{classes}", at.css_name()));
    }
}

/// Pin a menu's scrolled-window content bounds without tripping GTK's
/// `set_min/max_content_*` `min <= max` assertions.
///
/// Width is pinned to a hard `min == max == minimum_width` (the
/// horizontal axis ignores the child's natural width only when both are
/// equal). Height caps at `maximum_height` (0 → -1 = no cap);
/// `fixed_height` additionally pins the *minimum* content height so the
/// plugin panel gets a fixed surface rather than just a scroll cap.
///
/// Each axis drops its floor to `-1` before setting the new pair, so no
/// transient state ever has `min > max` — safe whether the value grew
/// or shrank since the last call. A single static `view!` setter order
/// can't promise that (min-first asserts on grow, max-first on shrink),
/// which is why this runs imperatively from `init` and the
/// `SetMinimumWidth` / `SetMaximumHeight` handlers.
fn pin_scroller_bounds(
    sw: &gtk::ScrolledWindow,
    minimum_width: i32,
    maximum_height: i32,
    fixed_height: bool,
) {
    use relm4::gtk::prelude::*;

    sw.set_width_request(minimum_width);

    sw.set_min_content_width(-1);
    sw.set_max_content_width(minimum_width);
    sw.set_min_content_width(minimum_width);

    let max_h = if maximum_height > 0 {
        maximum_height
    } else {
        -1
    };
    let min_h = if fixed_height && maximum_height > 0 {
        maximum_height
    } else {
        -1
    };
    sw.set_min_content_height(-1);
    sw.set_max_content_height(max_h);
    sw.set_min_content_height(min_h);
}
