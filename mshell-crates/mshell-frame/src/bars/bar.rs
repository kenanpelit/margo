use crate::bars::bar_widgets::active_window::{ActiveWindowInit, ActiveWindowModel};
use crate::bars::bar_widgets::agents::{AgentsInit, AgentsModel};
use crate::bars::bar_widgets::alarm_clock::{AlarmClockInit, AlarmClockModel};
use crate::bars::bar_widgets::audio_visualizer::{AudioVisualizerInit, AudioVisualizerModel};
use crate::bars::bar_widgets::bluetooth::{BluetoothInit, BluetoothModel};
use crate::bars::bar_widgets::clipboard::{ClipboardInit, ClipboardModel, ClipboardOutput};
use crate::bars::bar_widgets::clock::{ClockInit, ClockModel, ClockOutput};
use crate::bars::bar_widgets::color_picker::{
    ColorPickerInit, ColorPickerModel, ColorPickerOutput,
};
use crate::bars::bar_widgets::control_center::{ControlCenterInit, ControlCenterModel};
use crate::bars::bar_widgets::cpu_dashboard::{CpuDashboardInit, CpuDashboardModel};
use crate::bars::bar_widgets::custom::{CustomWidgetInit, CustomWidgetModel, CustomWidgetOutput};
use crate::bars::bar_widgets::dark_mode::{DarkModeInit, DarkModeModel};
use crate::bars::bar_widgets::dictation::{DictationInit, DictationModel, DictationOutput};
use crate::bars::bar_widgets::discord_voice::{DiscordVoiceInit, DiscordVoiceModel};
use crate::bars::bar_widgets::downloads::{DownloadsInit, DownloadsModel, DownloadsOutput};
use crate::bars::bar_widgets::flatpak_bg::{
    FlatpakBackgroundInit, FlatpakBackgroundModel, FlatpakBackgroundOutput,
};
use crate::bars::bar_widgets::github::{GithubInit, GithubModel};
use crate::bars::bar_widgets::host_monitor::{HostMonitorInit, HostMonitorModel};
use crate::bars::bar_widgets::ip::{IpInit, IpModel};
use crate::bars::bar_widgets::keep_awake::{KeepAwakeInit, KeepAwakeModel};
use crate::bars::bar_widgets::keybinds::{KeybindsInit, KeybindsModel};
use crate::bars::bar_widgets::keyboard::{KeyboardInit, KeyboardModel, KeyboardOutput};
use crate::bars::bar_widgets::keyboard_layout::{KeyboardLayoutInit, KeyboardLayoutModel};
use crate::bars::bar_widgets::keymode::{KeymodeInit, KeymodeModel};
use crate::bars::bar_widgets::lock::{LockInit, LockModel, LockOutput};
use crate::bars::bar_widgets::lock_keys::{LockKeysInit, LockKeysModel};
use crate::bars::bar_widgets::logout::{LogoutInit, LogoutModel};
use crate::bars::bar_widgets::lyrics::{LyricsInit, LyricsModel, LyricsOutput};
use crate::bars::bar_widgets::margo_dock::{MargoDockInit, MargoDockModel, MargoDockOutput};
use crate::bars::bar_widgets::margo_layout::{
    MargoLayoutInit, MargoLayoutModel, MargoLayoutOutput,
};
use crate::bars::bar_widgets::margo_tags::{MargoTagsInit, MargoTagsModel};
use crate::bars::bar_widgets::mdash::{MdashInit, MdashModel, MdashOutput};
use crate::bars::bar_widgets::media_player::{
    MediaPlayerInit, MediaPlayerModel, MediaPlayerOutput,
};
use crate::bars::bar_widgets::mtune::{MtuneInit, MtuneModel, MtuneOutput};
use crate::bars::bar_widgets::network::{NetworkInit, NetworkModel};
use crate::bars::bar_widgets::notes::{NotesInit, NotesModel};
use crate::bars::bar_widgets::notifications::{
    NotificationsInit, NotificationsModel, NotificationsOutput,
};
use crate::bars::bar_widgets::podman::{PodmanInit, PodmanModel};
use crate::bars::bar_widgets::power::{PowerInit, PowerModel};
use crate::bars::bar_widgets::privacy::{PrivacyInit, PrivacyModel};
use crate::bars::bar_widgets::reboot::{RebootInit, RebootModel};
use crate::bars::bar_widgets::recording_indicator::{
    RecordingIndicatorInit, RecordingIndicatorModel,
};
use crate::bars::bar_widgets::scratchpads::{ScratchpadsInit, ScratchpadsModel};
use crate::bars::bar_widgets::screen_time::{ScreenTimeInit, ScreenTimeModel, ScreenTimeOutput};
use crate::bars::bar_widgets::screenshot::{ScreenshotInit, ScreenshotModel, ScreenshotOutput};
use crate::bars::bar_widgets::scroller_ribbon::{ScrollerRibbonInit, ScrollerRibbonModel};
use crate::bars::bar_widgets::setup::{SetupInit, SetupModel, SetupOutput};
use crate::bars::bar_widgets::shelf::{ShelfInit, ShelfModel, ShelfOutput};
use crate::bars::bar_widgets::shutdown::{ShutdownInit, ShutdownModel};
use crate::bars::bar_widgets::ssh_sessions::{SshSessionsInit, SshSessionsModel};
use crate::bars::bar_widgets::storage::{StorageInit, StorageModel, StorageOutput};
use crate::bars::bar_widgets::system_tray::{SystemTrayInit, SystemTrayModel};
use crate::bars::bar_widgets::system_update::{SystemUpdateInit, SystemUpdateModel};
use crate::bars::bar_widgets::translate::{TranslateInit, TranslateModel, TranslateOutput};
use crate::bars::bar_widgets::twilight::{TwilightInit, TwilightModel};
use crate::bars::bar_widgets::ufw::{UfwInit, UfwModel};
use crate::bars::bar_widgets::usb::{UsbInit, UsbModel};
use crate::bars::bar_widgets::vpn_indicator::{VpnIndicatorInit, VpnIndicatorModel};
use crate::bars::bar_widgets::wallpaper::{WallpaperInit, WallpaperModel, WallpaperOutput};
use crate::bars::bar_widgets::weather::{WeatherInit, WeatherModel, WeatherOutput};
use crate::bars::custom_defs;
use mshell_common::dynamic_box::generic_widget_controller::GenericWidgetController;
use mshell_common::dynamic_box::simple_widget_controller::SimpleWidgetController;
use mshell_common::scoped_effects::EffectScope;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::bar_widgets::BarWidget;
use mshell_config::schema::config::CustomMenuRow;
use mshell_config::schema::config::{
    BarWidgetsStoreFields, BarsStoreFields, ConfigStoreFields, CustomWidgetConfig, HiddenBarConfig,
    HiddenBarConfigStoreFields, HorizontalBarStoreFields,
};
use mshell_utils::clear_box::clear_box;
use reactive_graph::traits::*;
use relm4::{
    Component, ComponentParts, ComponentSender,
    gtk::{self, Orientation, prelude::*},
};
use std::fmt::Debug;

/// Bar surface kind. Margo's mshell paints only horizontal bars
/// (Top / Bottom) — the vertical Left / Right variants upstream
/// OkShell shipped have been removed because they conflict with
/// scroller-default column flow.
#[derive(Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Clone, Copy)]
pub(crate) enum BarType {
    Top,
    Bottom,
}

/// Which bar container a widget list targets — selects the cached-kinds +
/// controllers field pair in [`BarModel::rebuild_slot`].
#[derive(Clone, Copy)]
enum Slot {
    Start,
    Center,
    End,
}

pub(crate) struct BarModel {
    h_expand: bool,
    v_expand: bool,
    orientation: Orientation,
    bar_type: BarType,
    start_widgets: Vec<Box<dyn GenericWidgetController>>,
    center_widgets: Vec<Box<dyn GenericWidgetController>>,
    end_widgets: Vec<Box<dyn GenericWidgetController>>,
    // Track the BarWidget kinds backing each container so we can skip
    // the destructive clear+rebuild when the config layer fires a
    // change notification with an identical widget list. Without this
    // guard, reactive-store re-notifications (a single config save in
    // any field reaches every effect bound to the root store) cause
    // the bar to visibly disappear and re-appear as its children are
    // torn down and rebuilt — the user sees this as 2-3 rapid flickers
    // every time a menu opens.
    start_widget_kinds: Vec<BarWidget>,
    center_widget_kinds: Vec<BarWidget>,
    end_widget_kinds: Vec<BarWidget>,
    /// Last-applied `(hidden_widgets, hidden_bars)` — lets `RebuildHidden`
    /// skip its destructive slot rebuild when the drawer definitions are
    /// unchanged (its triggering effect re-fires on any config save).
    hidden_sig: Option<(Vec<BarWidget>, Vec<HiddenBarConfig>)>,
    /// Last-seen `bars.widgets.custom_widgets`: `SetCustomDefs` rebuilds
    /// only the pills whose definition changed (see [`custom_defs`]).
    custom_defs: Option<Vec<CustomWidgetConfig>>,
    min_height: i32,
    min_width: i32,
    css_class: String,
    /// "Islands" appearance (`bars.islands`): transparent bar + opaque
    /// floating pills. Read once at build; toggling needs a restart.
    islands: bool,
    /// Master on/off (`HorizontalBar::enabled`). When `false` the bar is
    /// fully inert — never revealed, hover ignored. A true "disable",
    /// distinct from auto-hide (`revealed == false`).
    enabled: bool,
    revealed: bool,
    hovered: bool,
    /// Auto-hide debounce (ms the pointer must stay off before hiding).
    auto_hide_delay_ms: i32,
    /// Generation counter for the pending auto-hide timeout: a re-enter
    /// (or another leave) bumps it so a stale timer no-ops instead of
    /// hiding the bar out from under the pointer.
    hide_gen: u64,
    /// Last non-zero measured natural height of the bar content. Cached
    /// so a hide→show toggle can reserve the right exclusive zone
    /// immediately, without waiting for the Revealer slide to re-measure.
    full_height: i32,
    /// Last value emitted via `BarOutput::ReserveHeight`, to dedupe
    /// redundant emits (init `-1` so the first real value always sends).
    last_reserved: i32,
    /// Bar show/hide slide duration (ms), live from `bars.slide_duration_ms`.
    /// Match it to margo's `animation_duration_move` so the slide and the
    /// window resize stay glued. 0 = instant.
    slide_duration_ms: u32,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum BarInput {
    SetStartWidgets(Vec<BarWidget>),
    SetEndWidgets(Vec<BarWidget>),
    SetCenteredWidgets(Vec<BarWidget>),
    SetMinHeight(i32),
    SetRevealed(bool),
    ToggleRevealed,
    SetHovered(bool),
    /// `HorizontalBar::enabled` toggled — master on/off (live).
    SetEnabled(bool),
    /// `HorizontalBar::auto_hide_delay_ms` changed (live).
    SetAutoHideDelay(i32),
    /// `bars.slide_duration_ms` changed (live) — bar slide animation length.
    SetSlideDuration(u32),
    /// Pointer left the bar's hover region — start the auto-hide debounce.
    ScheduleHide,
    /// Fired by the debounce timer; hides only if no re-enter happened
    /// since (generation still matches).
    HideIfStale(u64),
    /// `bars.islands` toggled in Settings — flip the marker class live so
    /// the strip ⇄ floating-pills switch applies without a shell restart.
    SetIslands(bool),
    /// Forward a Hidden Bar IPC verb to this bar's drawers. The optional
    /// target name selects a single named drawer; `None` reaches all.
    HiddenBar(mshell_common::hidden_bar::HiddenBarVerb, Option<String>),
    /// `hidden_widgets` / `hidden_bars` config changed — rebuild the slot
    /// holding the drawer so it re-reads its contents (live add/remove
    /// from Settings). Carries the resolved definitions so the handler can
    /// skip the destructive rebuild when they're actually unchanged (the
    /// effect re-fires on any config save).
    RebuildHidden(Vec<BarWidget>, Vec<HiddenBarConfig>),
    /// `bars.widgets.custom_widgets` notified — rebuild the custom pills
    /// (and drawers holding one) whose definition changed; a slot's own
    /// list guard never sees a definition edit.
    SetCustomDefs(Vec<CustomWidgetConfig>),
    /// Apply (or clear) the frameless floating-panel inset and re-measure.
    /// Sent by the frame when "Enable frame drawing" or `bars.frame.frameless_gap`
    /// changes: with the frame OFF each bar paints its own inset floating panel
    /// (`.frame-disabled`), and `gap` px of margin separates it from the screen
    /// edges and the windows below. The margin is a GTK property (so it counts
    /// in `bar_center.measure()`), which means the tail re-measure re-emits a
    /// `ReserveHeight` that already includes the inset — windows tile below the
    /// floating bar instead of under it. `disabled = false` clears the inset.
    SetFrameInset {
        disabled: bool,
        gap: i32,
    },
}

#[derive(Debug)]
pub(crate) enum BarOutput {
    /// The bar's *reserved* height changed: the natural content height
    /// when effectively visible, or 0 when hidden. The frame forwards
    /// this to its FrameSpacer so the layer-shell exclusive zone jumps
    /// straight to the final value on a reveal toggle — instead of
    /// being driven by the Revealer's per-frame `resized` stream, which
    /// re-tiled the compositor 60×/s and left window borders lagging
    /// the slide ("tearing"). Emitted only on state changes (reveal
    /// toggle, hover, content/min-height change), never per animation
    /// frame, so the compositor runs one smooth resize animation that
    /// matches the bar slide.
    ReserveHeight(i32),
    ClockClicked,
    CatwalkClicked,
    MdashClicked,
    ClipboardClicked,
    NotificationsClicked,
    ScreenshotClicked,
    AppLauncherClicked,
    WallpaperClicked,
    UfwClicked,
    BluetoothClicked,
    CpuDashboardClicked,
    SystemUpdateClicked,
    ValentClicked,
    WeatherClicked,
    KeepAwakeClicked,
    TwilightClicked,
    KeybindsClicked,
    AlarmClockClicked,
    CountdownClicked,
    PomodoroClicked,
    ControlCenterClicked,
    SshSessionsClicked,
    UsbClicked,
    ShelfClicked,
    StorageClicked,
    FlatpakBackgroundClicked,
    DownloadsClicked,
    DictationClicked,
    ScreenTimeClicked,
    DiscordVoiceClicked,
    AudioDashboardClicked,
    VpnClicked,
    AiClicked,
    DnsClicked,
    PodmanClicked,
    GithubClicked,
    HostMonitorClicked,
    AgentsClicked,
    NotesClicked,
    IpClicked,
    VpnIndicatorClicked,
    NetworkClicked,
    PowerClicked,
    PrivacyClicked,
    MediaPlayerClicked,
    TranslateClicked,
    /// ColorPicker pill right click: the colour menu (history + editor).
    ColorPickerClicked,
    MtuneClicked,
    LyricsClicked,
    /// Margo layout switcher bar pill clicked. Frame catches and
    /// toggles the in-stack MargoLayout menu (replaces the
    /// legacy in-popover layout chooser).
    MargoLayoutClicked,
    /// A plugin's panel pill was clicked (mplugins WASM tier). Carries the
    /// compiled panel path + resolved settings so the frame can host it in the
    /// first-class plugin-panel menu.
    PluginPanelClicked {
        name: String,
        entry: String,
        settings: String,
        capabilities: String,
        min_width: i32,
        max_height: i32,
    },
    /// A plugin pill with a declarative `[[widget.menu]]` was clicked — the
    /// frame opens its command rows in the first-class plugin menu.
    PluginMenuClicked {
        name: String,
        rows: Vec<CustomMenuRow>,
        min_width: i32,
        max_height: i32,
    },
    CloseMenu,
}

pub(crate) struct BarInit {
    pub(crate) bar_type: BarType,
}

#[relm4::component(pub)]
impl Component for BarModel {
    type CommandOutput = ();
    type Input = BarInput;
    type Output = BarOutput;
    type Init = BarInit;

    view! {
        #[root]
        gtk::Box {
            set_width_request: hover_strip_width,
            set_height_request: hover_strip_height,
            add_controller = gtk::EventControllerMotion {
                connect_enter[sender] => move |_, _, _| {
                    sender.input(BarInput::SetHovered(true));
                },
                connect_leave[sender] => move |_| {
                    // Debounced hide (auto-hide bars only); see ScheduleHide.
                    // GTK sends a last leave while the shell is torn down,
                    // after the component is gone: `input` panics there, and
                    // every logout left a core dump.
                    let _ = sender.input_sender().send(BarInput::ScheduleHide);
                },
            },

            gtk::Revealer {
                // A bar with no widgets in any slot is fully inert: it
                // never reveals, not even on edge-hover — so clearing a
                // bar's widgets is a real "turn it off" (vs.
                // `reveal_by_default = false`, which is auto-hide:
                // hidden but revealed on hover).
                #[watch]
                set_reveal_child: model.enabled && !model.is_widgetless() && (model.revealed || model.hovered),
                set_transition_type: transition_type,
                // Match margo's window move-animation (`animation_duration_move`)
                // so the bar slide and the compositor's window-resize run on the
                // same clock — keeping the window edge glued to the bar instead
                // of tearing apart. Live from `bars.slide_duration_ms`.
                #[watch]
                set_transition_duration: model.slide_duration_ms,

                #[name = "bar_center"]
                gtk::CenterBox {
                    set_css_classes: &["bar", model.css_class.as_str()],
                    #[watch]
                    set_hexpand: model.h_expand,
                    set_vexpand: model.v_expand,
                    set_orientation: model.orientation,
                    #[watch]
                    set_width_request: model.min_width,
                    #[watch]
                    set_height_request: model.min_height,

                    #[wrap(Some)]
                    #[name = "start_container"]
                    set_start_widget = &gtk::Box {
                        set_css_classes: &["bar-widget-container", "start-container"],
                        set_orientation: model.orientation,
                    },

                    #[wrap(Some)]
                    #[name = "center_container"]
                    set_center_widget = &gtk::Box {
                        set_css_classes: &["bar-widget-container", "center-container"],
                        set_orientation: model.orientation,
                    },

                    #[wrap(Some)]
                    #[name = "end_container"]
                    set_end_widget = &gtk::Box {
                        set_css_classes: &["bar-widget-container", "end-container"],
                        set_orientation: model.orientation,
                    },
                },
            },
        },
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let base_config = config_manager().config();

        let orientation: Orientation;

        let h_expand: bool;
        let v_expand: bool;
        let css_class: String;
        let transition_type: gtk::RevealerTransitionType;
        let hover_strip_width: i32;
        let hover_strip_height: i32;
        let reveal_by_default: bool;
        let mut effects = EffectScope::new();

        match params.bar_type {
            BarType::Top => {
                orientation = Orientation::Horizontal;
                h_expand = true;
                v_expand = false;
                css_class = "bar-top".to_string();
                transition_type = gtk::RevealerTransitionType::SlideDown;
                hover_strip_width = -1;
                hover_strip_height = 1;
                reveal_by_default = config_manager()
                    .config()
                    .bars()
                    .top_bar()
                    .reveal_by_default()
                    .get_untracked();

                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let min = config_manager()
                        .config()
                        .bars()
                        .top_bar()
                        .minimum_height()
                        .get();
                    sender_clone.input(BarInput::SetMinHeight(min));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().top_bar().left_widgets().get();
                    sender_clone.input(BarInput::SetStartWidgets(widgets));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().top_bar().right_widgets().get();
                    sender_clone.input(BarInput::SetEndWidgets(widgets));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().top_bar().center_widgets().get();
                    sender_clone.input(BarInput::SetCenteredWidgets(widgets));
                });

                // Rebuild the Hidden Bar drawer when its contents change
                // (the drawer reads `hidden_widgets` at build time, so a live
                // edit needs the slot holding it rebuilt).
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let hidden_widgets = config.clone().bars().top_bar().hidden_widgets().get();
                    // Also rebuild when a named drawer's definition changes.
                    let hidden_bars = config.bars().widgets().hidden_bars().get();
                    sender_clone.input(BarInput::RebuildHidden(hidden_widgets, hidden_bars));
                });
            }
            BarType::Bottom => {
                orientation = Orientation::Horizontal;
                h_expand = true;
                v_expand = false;
                css_class = "bar-bottom".to_string();
                transition_type = gtk::RevealerTransitionType::SlideUp;
                hover_strip_width = -1;
                hover_strip_height = 1;
                reveal_by_default = config_manager()
                    .config()
                    .bars()
                    .bottom_bar()
                    .reveal_by_default()
                    .get_untracked();

                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let min = config_manager()
                        .config()
                        .bars()
                        .bottom_bar()
                        .minimum_height()
                        .get();
                    sender_clone.input(BarInput::SetMinHeight(min));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().bottom_bar().left_widgets().get();
                    sender_clone.input(BarInput::SetStartWidgets(widgets));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().bottom_bar().right_widgets().get();
                    sender_clone.input(BarInput::SetEndWidgets(widgets));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().bottom_bar().center_widgets().get();
                    sender_clone.input(BarInput::SetCenteredWidgets(widgets));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let hidden_widgets = config.clone().bars().bottom_bar().hidden_widgets().get();
                    // Also rebuild when a named drawer's definition changes.
                    let hidden_bars = config.bars().widgets().hidden_bars().get();
                    sender_clone.input(BarInput::RebuildHidden(hidden_widgets, hidden_bars));
                });
            }
        }

        // Islands is a global (not per-bar) setting, applied live: this
        // effect re-toggles the marker class on every change, so the
        // strip ⇄ floating-pills switch takes effect without a restart.
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let islands = config_manager().config().bars().islands().get();
            sender_clone.input(BarInput::SetIslands(islands));
        });

        // Custom pill definitions — global; an edit rebuilds the pills
        // built from a changed definition (BarInput::SetCustomDefs).
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let defs = config_manager()
                .config()
                .bars()
                .widgets()
                .custom_widgets()
                .get();
            sender_clone.input(BarInput::SetCustomDefs(defs));
        });

        // Slide-animation duration — global, applied live (the Revealer's
        // `transition_duration` is `#[watch]`ed on `slide_duration_ms`).
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let ms = config_manager().config().bars().slide_duration_ms().get();
            sender_clone.input(BarInput::SetSlideDuration(ms));
        });

        let islands = config_manager().config().bars().islands().get_untracked();

        // Enabled / auto-hide (reveal_by_default) / auto-hide delay — all
        // live, keyed on this bar's type. `enabled=false` fully disables
        // the bar; `reveal_by_default=false` is auto-hide.
        let bt = params.bar_type;
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let cfg = config_manager().config();
            let v = match bt {
                BarType::Top => cfg.bars().top_bar().enabled().get(),
                BarType::Bottom => cfg.bars().bottom_bar().enabled().get(),
            };
            sender_clone.input(BarInput::SetEnabled(v));
        });
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let cfg = config_manager().config();
            let v = match bt {
                BarType::Top => cfg.bars().top_bar().reveal_by_default().get(),
                BarType::Bottom => cfg.bars().bottom_bar().reveal_by_default().get(),
            };
            sender_clone.input(BarInput::SetRevealed(v));
        });
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let cfg = config_manager().config();
            let v = match bt {
                BarType::Top => cfg.bars().top_bar().auto_hide_delay_ms().get(),
                BarType::Bottom => cfg.bars().bottom_bar().auto_hide_delay_ms().get(),
            };
            sender_clone.input(BarInput::SetAutoHideDelay(v));
        });

        let enabled = match params.bar_type {
            BarType::Top => config_manager().config().bars().top_bar().enabled(),
            BarType::Bottom => config_manager().config().bars().bottom_bar().enabled(),
        }
        .get_untracked();
        let auto_hide_delay_ms = match params.bar_type {
            BarType::Top => config_manager()
                .config()
                .bars()
                .top_bar()
                .auto_hide_delay_ms(),
            BarType::Bottom => config_manager()
                .config()
                .bars()
                .bottom_bar()
                .auto_hide_delay_ms(),
        }
        .get_untracked();

        let model = BarModel {
            h_expand,
            v_expand,
            orientation,
            bar_type: params.bar_type,
            start_widgets: Vec::new(),
            center_widgets: Vec::new(),
            end_widgets: Vec::new(),
            start_widget_kinds: Vec::new(),
            hidden_sig: None,
            custom_defs: None,
            center_widget_kinds: Vec::new(),
            end_widget_kinds: Vec::new(),
            min_width: 0,
            min_height: 0,
            css_class,
            islands,
            enabled,
            revealed: reveal_by_default,
            hovered: false,
            auto_hide_delay_ms,
            hide_gen: 0,
            full_height: 0,
            last_reserved: -1,
            slide_duration_ms: config_manager()
                .config()
                .bars()
                .slide_duration_ms()
                .get_untracked(),
            _effects: effects,
        };

        let widgets = view_output!();

        // Opt-in "islands" look: a marker class the SCSS keys off to make
        // the bar transparent and the pills float as opaque surfaces.
        if model.islands {
            widgets.bar_center.add_css_class("islands");
        }

        let _ = sender;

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
            BarInput::HiddenBar(verb, target) => {
                use crate::bars::bar_widgets::hidden_bar::{HiddenBarInput, HiddenBarModel};
                use mshell_common::dynamic_box::generic_widget_controller::GenericWidgetControllerExtSafe;
                use relm4::ComponentController;

                // Forward to every drawer controller; each one self-filters on
                // its own `name` against the optional target (so a named verb
                // only acts on the matching drawer).
                for list in [&self.start_widgets, &self.center_widgets, &self.end_widgets] {
                    for w in list {
                        if let Some(ctrl) =
                            (**w).downcast_ref::<relm4::Controller<HiddenBarModel>>()
                        {
                            ctrl.sender()
                                .emit(HiddenBarInput::Ipc(verb, target.clone()));
                        }
                    }
                }
            }
            BarInput::SetIslands(enabled) => {
                if self.islands != enabled {
                    self.islands = enabled;
                }
                // Idempotent: GTK no-ops a redundant add/remove, so it's
                // safe to apply on every notify (incl. the effect's
                // initial fire that mirrors the init-time class).
                if enabled {
                    widgets.bar_center.add_css_class("islands");
                } else {
                    widgets.bar_center.remove_css_class("islands");
                }
            }
            BarInput::SetStartWidgets(bar_widgets) => {
                self.rebuild_slot(Slot::Start, &widgets.start_container, bar_widgets, &sender);
            }
            BarInput::SetEndWidgets(bar_widgets) => {
                self.rebuild_slot(Slot::End, &widgets.end_container, bar_widgets, &sender);
            }
            BarInput::SetCenteredWidgets(bar_widgets) => {
                self.rebuild_slot(
                    Slot::Center,
                    &widgets.center_container,
                    bar_widgets,
                    &sender,
                );
            }
            BarInput::SetMinHeight(min) => {
                self.min_height = min;
            }
            BarInput::SetRevealed(revealed) => {
                self.revealed = revealed;
            }
            BarInput::ToggleRevealed => {
                self.revealed = !self.revealed;
            }
            BarInput::SetHovered(hovered) => {
                // Any explicit hover change invalidates a pending auto-hide
                // timer (re-entering must not let a stale timer hide us).
                self.hide_gen = self.hide_gen.wrapping_add(1);
                self.hovered = hovered;
            }
            BarInput::SetEnabled(enabled) => {
                self.enabled = enabled;
            }
            BarInput::SetAutoHideDelay(ms) => {
                self.auto_hide_delay_ms = ms;
            }
            BarInput::SetSlideDuration(ms) => {
                self.slide_duration_ms = ms;
            }
            BarInput::ScheduleHide => {
                if self.revealed {
                    // Always-visible bar: hover state is cosmetic, drop it now.
                    self.hovered = false;
                } else {
                    // Auto-hide: wait `auto_hide_delay_ms` before hiding so
                    // the bar doesn't snap away the instant the pointer
                    // crosses its edge. A re-enter bumps `hide_gen`, making
                    // this timer a no-op.
                    self.hide_gen = self.hide_gen.wrapping_add(1);
                    let generation = self.hide_gen;
                    let delay = self.auto_hide_delay_ms.max(0) as u64;
                    let s = sender.clone();
                    gtk::glib::timeout_add_local_once(
                        std::time::Duration::from_millis(delay),
                        // Fallible: the bar can be torn down (monitor unplug,
                        // rebuild) while this is pending — `input()` would abort.
                        move || {
                            let _ = s.input_sender().send(BarInput::HideIfStale(generation));
                        },
                    );
                }
            }
            BarInput::HideIfStale(generation) => {
                if generation == self.hide_gen {
                    self.hovered = false;
                }
            }
            BarInput::RebuildHidden(hidden_widgets, hidden_bars) => {
                // Skip the destructive rebuild when the drawer definitions
                // are unchanged: this effect re-fires on any config save,
                // and rebuilding a slot restarts its widgets' pollers and
                // flickers the bar × 2 bars × N monitors for drawer users.
                let sig = (hidden_widgets, hidden_bars);
                if self.hidden_sig.as_ref() == Some(&sig) {
                    return;
                }
                self.hidden_sig = Some(sig);

                fn holds_drawer(kinds: &[BarWidget]) -> bool {
                    kinds
                        .iter()
                        .any(|w| matches!(w, BarWidget::HiddenBar | BarWidget::HiddenBarNamed(_)))
                }
                if holds_drawer(&self.start_widget_kinds) {
                    let kinds = self.start_widget_kinds.clone();
                    clear_box(&widgets.start_container);
                    self.start_widgets.clear();
                    for item in &kinds {
                        let c =
                            BarModel::build_widget(self.orientation, self.bar_type, item, &sender);
                        widgets.start_container.append(&c.root_widget());
                        self.start_widgets.push(c);
                    }
                }
                if holds_drawer(&self.center_widget_kinds) {
                    let kinds = self.center_widget_kinds.clone();
                    clear_box(&widgets.center_container);
                    self.center_widgets.clear();
                    for item in &kinds {
                        let c =
                            BarModel::build_widget(self.orientation, self.bar_type, item, &sender);
                        widgets.center_container.append(&c.root_widget());
                        self.center_widgets.push(c);
                    }
                }
                if holds_drawer(&self.end_widget_kinds) {
                    let kinds = self.end_widget_kinds.clone();
                    clear_box(&widgets.end_container);
                    self.end_widgets.clear();
                    for item in &kinds {
                        let c =
                            BarModel::build_widget(self.orientation, self.bar_type, item, &sender);
                        widgets.end_container.append(&c.root_widget());
                        self.end_widgets.push(c);
                    }
                }
            }
            BarInput::SetCustomDefs(defs) => {
                // The first notify mirrors what the pills were built from.
                let Some(old) = self.custom_defs.replace(defs) else {
                    return;
                };
                let new = self.custom_defs.as_deref().unwrap_or_default();
                let changed = custom_defs::changed_names(&old, new);
                if changed.is_empty() {
                    return;
                }
                let drawers: Vec<BarWidget> = self
                    .hidden_sig
                    .iter()
                    .flat_map(|(own, named)| {
                        own.iter()
                            .chain(named.iter().flat_map(|h| h.widgets.iter()))
                            .cloned()
                    })
                    .collect();
                let hit = |k: &BarWidget| custom_defs::affected(k, &changed, &drawers);
                self.rebuild_pills(Slot::Start, &widgets.start_container, &hit, &sender);
                self.rebuild_pills(Slot::Center, &widgets.center_container, &hit, &sender);
                self.rebuild_pills(Slot::End, &widgets.end_container, &hit, &sender);
            }
            BarInput::SetFrameInset { disabled, gap } => {
                // Apply the floating-panel inset as GTK margins on `bar_center`
                // (the `.bar` widget). A GTK margin counts in `measure()`, so
                // the reserve re-measure in the tail below picks it up and the
                // exclusive zone grows to keep windows clear of the bar. The
                // rest of the frameless look (border, radius, fill, shadow)
                // stays in `_frame_fallback.scss`, keyed on `.frame-disabled`.
                let m = if disabled { gap.max(0) } else { 0 };
                widgets.bar_center.set_margin_top(m);
                widgets.bar_center.set_margin_bottom(m);
                widgets.bar_center.set_margin_start(m);
                widgets.bar_center.set_margin_end(m);
                // gap == 0 → the bar is flush to the screen edges, not floating.
                // Drop the rounded corners + drop shadow then: a shadow on the
                // bottomless full-screen frame overlay paints *past* the
                // reserved exclusive zone, over the window's top edge (the 1-2px
                // "still under the bar" at gap 0); rounded corners would also cut
                // wallpaper into the screen corners. `.frameless-flush` (SCSS)
                // squares it off and removes the shadow. Any gap > 0 keeps the
                // floating-panel look (its shadow falls in the gap, not on a
                // window).
                if disabled && m == 0 {
                    widgets.bar_center.add_css_class("frameless-flush");
                } else {
                    widgets.bar_center.remove_css_class("frameless-flush");
                }
            }
        }
        self.update_view(widgets, sender.clone());

        // Reserve exactly the bar's natural content height when it is
        // effectively visible, else 0 — and tell the frame so its
        // FrameSpacer can jump the layer-shell exclusive zone straight to
        // the target. Measured off `bar_center` (the Revealer's child),
        // whose natural height is independent of the slide animation, so
        // this fires only on real state changes — never per slide frame.
        let visible = self.enabled && !self.is_widgetless() && (self.revealed || self.hovered);
        let natural = widgets.bar_center.measure(gtk::Orientation::Vertical, -1).1;
        if natural > 0 {
            self.full_height = natural;
        }
        let reserve = if visible { self.full_height } else { 0 };
        if reserve != self.last_reserved {
            self.last_reserved = reserve;
            let _ = sender.output(BarOutput::ReserveHeight(reserve));
        }
    }
}

impl BarModel {
    /// True when no widgets sit in any slot — such a bar is treated as
    /// fully off (never revealed), so clearing a bar's widgets disables
    /// it outright.
    fn is_widgetless(&self) -> bool {
        self.start_widget_kinds.is_empty()
            && self.center_widget_kinds.is_empty()
            && self.end_widget_kinds.is_empty()
    }

    /// Rebuild one bar slot's widgets from `new`, guarded distinct-until-changed.
    ///
    /// A single config save reaches every effect bound to the root store, so
    /// this can fire with an identical list; the guard skips the destructive
    /// clear+rebuild that would otherwise flicker the bar (see the
    /// `*_widget_kinds` field comment). One helper for all three slots.
    fn rebuild_slot(
        &mut self,
        slot: Slot,
        container: &gtk::Box,
        new: Vec<BarWidget>,
        sender: &ComponentSender<Self>,
    ) {
        let orientation = self.orientation;
        let bar_type = self.bar_type;
        let (cached, controllers) = match slot {
            Slot::Start => (&mut self.start_widget_kinds, &mut self.start_widgets),
            Slot::Center => (&mut self.center_widget_kinds, &mut self.center_widgets),
            Slot::End => (&mut self.end_widget_kinds, &mut self.end_widgets),
        };
        if *cached == new {
            return;
        }
        clear_box(container);
        controllers.clear();
        for item in &new {
            let controller = BarModel::build_widget(orientation, bar_type, item, sender);
            container.append(&controller.root_widget());
            controllers.push(controller);
        }
        *cached = new;
    }

    /// Rebuild, in place, the pills of one slot that `hit` selects; the
    /// other pills (and their pollers) are left alone.
    fn rebuild_pills(
        &mut self,
        slot: Slot,
        container: &gtk::Box,
        hit: &dyn Fn(&BarWidget) -> bool,
        sender: &ComponentSender<Self>,
    ) {
        let orientation = self.orientation;
        let bar_type = self.bar_type;
        let (kinds, controllers) = match slot {
            Slot::Start => (&self.start_widget_kinds, &mut self.start_widgets),
            Slot::Center => (&self.center_widget_kinds, &mut self.center_widgets),
            Slot::End => (&self.end_widget_kinds, &mut self.end_widgets),
        };
        for (kind, slot_controller) in kinds.iter().zip(controllers.iter_mut()) {
            if !hit(kind) {
                continue;
            }
            let fresh = BarModel::build_widget(orientation, bar_type, kind, sender);
            let old_root = slot_controller.root_widget();
            container.insert_child_after(&fresh.root_widget(), Some(&old_root));
            container.remove(&old_root);
            *slot_controller = fresh;
        }
    }

    fn build_widget(
        orientation: Orientation,
        bar_type: BarType,
        widget: &BarWidget,
        sender: &ComponentSender<Self>,
    ) -> Box<dyn GenericWidgetController> {
        // Every pill — native widget AND plugin (`BarWidget::Custom`) — is
        // built here, so tagging the controller's root with `.bar-pill-std`
        // in this one place gives ALL of them a single uniform surface +
        // hover + geometry (see _bar_widget.scss). No per-widget or
        // per-append-site opt-in to forget.
        let controller: Box<dyn GenericWidgetController> = match widget {
            BarWidget::HiddenBar => {
                // Build this bar's `hidden_widgets` as children to live inside
                // the drawer's revealer; keep their controllers alive in the
                // HiddenBar model. (Each Store sub-field accessor consumes
                // `self`, so every value is read from a fresh config chain.)
                let hidden = match bar_type {
                    BarType::Top => config_manager()
                        .config()
                        .bars()
                        .top_bar()
                        .hidden_widgets()
                        .get(),
                    BarType::Bottom => config_manager()
                        .config()
                        .bars()
                        .bottom_bar()
                        .hidden_widgets()
                        .get(),
                };
                let start_expanded = config_manager()
                    .config()
                    .bars()
                    .widgets()
                    .hidden_bar()
                    .start_expanded()
                    .get();
                let auto_expand = config_manager()
                    .config()
                    .bars()
                    .widgets()
                    .hidden_bar()
                    .auto_expand()
                    .get();
                let hover_delay_ms = config_manager()
                    .config()
                    .bars()
                    .widgets()
                    .hidden_bar()
                    .hover_delay_ms()
                    .get();
                let auto_collapse = config_manager()
                    .config()
                    .bars()
                    .widgets()
                    .hidden_bar()
                    .auto_collapse()
                    .get();
                let collapse_delay_ms = config_manager()
                    .config()
                    .bars()
                    .widgets()
                    .hidden_bar()
                    .collapse_delay_ms()
                    .get();

                let mut child_controllers: Vec<Box<dyn GenericWidgetController>> = Vec::new();
                let mut children: Vec<gtk::Widget> = Vec::new();
                for w in &hidden {
                    if matches!(w, BarWidget::HiddenBar | BarWidget::HiddenBarNamed(_)) {
                        continue; // no nesting a drawer inside itself
                    }
                    let ctrl = Self::build_widget(orientation, bar_type, w, sender);
                    children.push(ctrl.root_widget());
                    child_controllers.push(ctrl);
                }

                Box::new(
                    crate::bars::bar_widgets::hidden_bar::HiddenBarModel::builder()
                        .launch(crate::bars::bar_widgets::hidden_bar::HiddenBarInit {
                            name: String::new(),
                            orientation,
                            children,
                            child_controllers,
                            start_expanded,
                            auto_expand,
                            hover_delay_ms,
                            auto_collapse,
                            collapse_delay_ms,
                        })
                        .detach(),
                )
            }
            BarWidget::HiddenBarNamed(name) => {
                // A named drawer pulls its widget list + behaviour from the
                // matching `bars.widgets.hidden_bars` entry (read from a
                // snapshot; reactivity for live edits is driven by the
                // `RebuildHidden` effect, like the default drawer). An unknown
                // name yields an empty, default-behaviour drawer.
                let cfg = config_manager().config().read_untracked().clone();
                let def = cfg
                    .bars
                    .widgets
                    .hidden_bars
                    .iter()
                    .find(|d| &d.name == name)
                    .cloned()
                    .unwrap_or_default();

                let mut child_controllers: Vec<Box<dyn GenericWidgetController>> = Vec::new();
                let mut children: Vec<gtk::Widget> = Vec::new();
                for w in &def.widgets {
                    // Never nest a drawer inside a drawer.
                    if matches!(w, BarWidget::HiddenBar | BarWidget::HiddenBarNamed(_)) {
                        continue;
                    }
                    let ctrl = Self::build_widget(orientation, bar_type, w, sender);
                    children.push(ctrl.root_widget());
                    child_controllers.push(ctrl);
                }

                Box::new(
                    crate::bars::bar_widgets::hidden_bar::HiddenBarModel::builder()
                        .launch(crate::bars::bar_widgets::hidden_bar::HiddenBarInit {
                            name: def.name.clone(),
                            orientation,
                            children,
                            child_controllers,
                            start_expanded: def.start_expanded,
                            auto_expand: def.auto_expand,
                            hover_delay_ms: def.hover_delay_ms,
                            auto_collapse: def.auto_collapse,
                            collapse_delay_ms: def.collapse_delay_ms,
                        })
                        .detach(),
                )
            }
            BarWidget::Catwalk => Box::new(
                crate::bars::bar_widgets::catwalk::CatwalkModel::builder()
                    .launch(crate::bars::bar_widgets::catwalk::CatwalkInit {})
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::catwalk::CatwalkOutput::Clicked => {
                            BarOutput::CatwalkClicked
                        }
                    }),
            ),
            BarWidget::AudioDashboard => Box::new(
                crate::bars::bar_widgets::audio_dashboard::AudioDashboardModel::builder()
                    .launch(crate::bars::bar_widgets::audio_dashboard::AudioDashboardInit {})
                    .forward(sender.output_sender(), |msg| {
                        match msg {
                        crate::bars::bar_widgets::audio_dashboard::AudioDashboardOutput::Clicked
                            => BarOutput::AudioDashboardClicked,
                    }
                    }),
            ),
            BarWidget::ActiveWindow => Box::new(
                ActiveWindowModel::builder()
                    .launch(ActiveWindowInit {})
                    .detach(),
            ),
            BarWidget::Bluetooth => {
                Box::new(BluetoothModel::builder().launch(BluetoothInit {}).forward(
                    sender.output_sender(),
                    |msg| match msg {
                        crate::bars::bar_widgets::bluetooth::BluetoothOutput::Clicked => {
                            BarOutput::BluetoothClicked
                        }
                    },
                ))
            }
            BarWidget::Weather => Box::new(
                WeatherModel::builder()
                    .launch(WeatherInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        WeatherOutput::Clicked => BarOutput::WeatherClicked,
                    }),
            ),
            BarWidget::Clipboard => Box::new(
                ClipboardModel::builder()
                    .launch(ClipboardInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        ClipboardOutput::Clicked => BarOutput::ClipboardClicked,
                    }),
            ),
            BarWidget::Translate => Box::new(
                TranslateModel::builder()
                    .launch(TranslateInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        TranslateOutput::Clicked => BarOutput::TranslateClicked,
                    }),
            ),
            BarWidget::Clock => Box::new(
                ClockModel::builder()
                    .launch(ClockInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        ClockOutput::Clicked => BarOutput::ClockClicked,
                    }),
            ),
            BarWidget::CpuDashboard => Box::new(
                CpuDashboardModel::builder()
                    .launch(CpuDashboardInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::cpu_dashboard::CpuDashboardOutput::Clicked => {
                            BarOutput::CpuDashboardClicked
                        }
                    }),
            ),
            BarWidget::Mdash => Box::new(
                MdashModel::builder()
                    .launch(MdashInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        MdashOutput::Clicked => BarOutput::MdashClicked,
                    }),
            ),
            BarWidget::DarkMode => Box::new(
                DarkModeModel::builder()
                    .launch(DarkModeInit { orientation })
                    .detach(),
            ),
            BarWidget::KeepAwake => Box::new(
                KeepAwakeModel::builder()
                    .launch(KeepAwakeInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::keep_awake::KeepAwakeOutput::Clicked => {
                            BarOutput::KeepAwakeClicked
                        }
                    }),
            ),
            // The sleep timer is set in the Keep Awake menu.
            BarWidget::SleepTimer => Box::new(
                crate::bars::bar_widgets::sleep_timer::SleepTimerModel::builder()
                    .launch(crate::bars::bar_widgets::sleep_timer::SleepTimerInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::sleep_timer::SleepTimerOutput::Clicked => {
                            BarOutput::KeepAwakeClicked
                        }
                    }),
            ),
            BarWidget::KeyboardLayout => Box::new(
                KeyboardLayoutModel::builder()
                    .launch(KeyboardLayoutInit { orientation })
                    .detach(),
            ),
            BarWidget::Keymode => Box::new(
                KeymodeModel::builder()
                    .launch(KeymodeInit { orientation })
                    .detach(),
            ),
            BarWidget::Keyboard => Box::new(
                KeyboardModel::builder()
                    .launch(KeyboardInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        KeyboardOutput::CloseMenu => BarOutput::CloseMenu,
                    }),
            ),
            BarWidget::AudioVisualizer => Box::new(
                AudioVisualizerModel::builder()
                    .launch(AudioVisualizerInit { orientation })
                    .detach(),
            ),
            BarWidget::Twilight => Box::new(
                TwilightModel::builder()
                    .launch(TwilightInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::twilight::TwilightOutput::Clicked => {
                            BarOutput::TwilightClicked
                        }
                    }),
            ),
            BarWidget::Keybinds => Box::new(
                KeybindsModel::builder()
                    .launch(KeybindsInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::keybinds::KeybindsOutput::Clicked => {
                            BarOutput::KeybindsClicked
                        }
                    }),
            ),
            BarWidget::AlarmClock => Box::new(
                AlarmClockModel::builder()
                    .launch(AlarmClockInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::alarm_clock::AlarmClockOutput::Clicked => {
                            BarOutput::AlarmClockClicked
                        }
                    }),
            ),
            BarWidget::Countdown => Box::new(
                crate::bars::bar_widgets::countdown::CountdownModel::builder()
                    .launch(crate::bars::bar_widgets::countdown::CountdownInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::countdown::CountdownOutput::Clicked => {
                            BarOutput::CountdownClicked
                        }
                    }),
            ),
            BarWidget::EyeCare => Box::new(
                crate::bars::bar_widgets::eyecare::EyeCareModel::builder()
                    .launch(crate::bars::bar_widgets::eyecare::EyeCareInit { orientation })
                    .detach(),
            ),
            BarWidget::Pomodoro => Box::new(
                crate::bars::bar_widgets::pomodoro::PomodoroModel::builder()
                    .launch(crate::bars::bar_widgets::pomodoro::PomodoroInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::pomodoro::PomodoroOutput::Clicked => {
                            BarOutput::PomodoroClicked
                        }
                    }),
            ),
            BarWidget::ControlCenter => Box::new(
                ControlCenterModel::builder()
                    .launch(ControlCenterInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::control_center::ControlCenterOutput::Clicked => {
                            BarOutput::ControlCenterClicked
                        }
                    }),
            ),
            BarWidget::SshSessions => Box::new(
                SshSessionsModel::builder()
                    .launch(SshSessionsInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::ssh_sessions::SshSessionsOutput::Clicked => {
                            BarOutput::SshSessionsClicked
                        }
                    }),
            ),
            BarWidget::Usb => {
                Box::new(UsbModel::builder().launch(UsbInit { orientation }).forward(
                    sender.output_sender(),
                    |msg| match msg {
                        crate::bars::bar_widgets::usb::UsbOutput::Clicked => BarOutput::UsbClicked,
                    },
                ))
            }
            BarWidget::Shelf => Box::new(
                ShelfModel::builder()
                    .launch(ShelfInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        ShelfOutput::Clicked => BarOutput::ShelfClicked,
                    }),
            ),
            BarWidget::Storage => Box::new(
                StorageModel::builder()
                    .launch(StorageInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        StorageOutput::Clicked => BarOutput::StorageClicked,
                    }),
            ),
            BarWidget::FlatpakBackground => Box::new(
                FlatpakBackgroundModel::builder()
                    .launch(FlatpakBackgroundInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        FlatpakBackgroundOutput::Clicked => BarOutput::FlatpakBackgroundClicked,
                    }),
            ),
            BarWidget::Downloads => Box::new(
                DownloadsModel::builder()
                    .launch(DownloadsInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        DownloadsOutput::Clicked => BarOutput::DownloadsClicked,
                    }),
            ),
            BarWidget::Dictation => Box::new(
                DictationModel::builder()
                    .launch(DictationInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        DictationOutput::Clicked => BarOutput::DictationClicked,
                    }),
            ),
            BarWidget::ScreenTime => Box::new(
                ScreenTimeModel::builder()
                    .launch(ScreenTimeInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        ScreenTimeOutput::Clicked => BarOutput::ScreenTimeClicked,
                    }),
            ),
            BarWidget::DiscordVoice => Box::new(
                DiscordVoiceModel::builder()
                    .launch(DiscordVoiceInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::discord_voice::DiscordVoiceOutput::Clicked => {
                            BarOutput::DiscordVoiceClicked
                        }
                    }),
            ),
            BarWidget::LockKeys => Box::new(
                LockKeysModel::builder()
                    .launch(LockKeysInit { orientation })
                    .detach(),
            ),
            BarWidget::MargoDock => Box::new(
                MargoDockModel::builder()
                    .launch(MargoDockInit {
                        orientation,
                        bar_type,
                    })
                    .forward(sender.output_sender(), |msg| match msg {
                        MargoDockOutput::AppLauncherClicked => BarOutput::AppLauncherClicked,
                    }),
            ),
            BarWidget::MargoLayoutSwitcher => Box::new(
                MargoLayoutModel::builder()
                    .launch(MargoLayoutInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        MargoLayoutOutput::Clicked => BarOutput::MargoLayoutClicked,
                    }),
            ),
            BarWidget::MargoTags => Box::new(
                MargoTagsModel::builder()
                    .launch(MargoTagsInit { orientation })
                    .detach(),
            ),
            BarWidget::Scratchpads => Box::new(
                ScratchpadsModel::builder()
                    .launch(ScratchpadsInit { orientation })
                    .detach(),
            ),
            BarWidget::ScrollerRibbon => Box::new(
                ScrollerRibbonModel::builder()
                    .launch(ScrollerRibbonInit { orientation })
                    .detach(),
            ),
            BarWidget::ColorPicker => Box::new(
                ColorPickerModel::builder()
                    .launch(ColorPickerInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        ColorPickerOutput::OpenMenu => BarOutput::ColorPickerClicked,
                    }),
            ),
            BarWidget::Lock => Box::new(
                LockModel::builder()
                    .launch(LockInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        LockOutput::CloseMenu => BarOutput::CloseMenu,
                    }),
            ),
            BarWidget::Setup => Box::new(
                SetupModel::builder()
                    .launch(SetupInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        SetupOutput::CloseMenu => BarOutput::CloseMenu,
                    }),
            ),
            BarWidget::Logout => Box::new(
                LogoutModel::builder()
                    .launch(LogoutInit { orientation })
                    .detach(),
            ),
            // AI pill — opens the native streaming chat menu (`MenuType::Ai`).
            BarWidget::Ai => Box::new(
                crate::bars::bar_widgets::ai::AiModel::builder()
                    .launch(crate::bars::bar_widgets::ai::AiInit {})
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::ai::AiOutput::Clicked => BarOutput::AiClicked,
                    }),
            ),
            // DNS pill — opens the standalone DNS menu (`mshellctl menu dns`).
            BarWidget::Dns => Box::new(
                crate::bars::bar_widgets::dns::DnsModel::builder()
                    .launch(crate::bars::bar_widgets::dns::DnsInit {})
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::dns::DnsOutput::Clicked => BarOutput::DnsClicked,
                    }),
            ),
            // Mullvad VPN pill — drives the `mvpn` binary for status/toggle,
            // but its left-click opens the shell's own native layer-shell VPN
            // menu (`MenuType::Vpn`) instead of a standalone popup, so it
            // routes through `VpnClicked` → `ToggleVpnMenu`.
            BarWidget::Vpn => Box::new(
                crate::bars::bar_widgets::vpn::VpnModel::builder()
                    .launch(crate::bars::bar_widgets::vpn::VpnInit {})
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::vpn::VpnOutput::Clicked => BarOutput::VpnClicked,
                    }),
            ),
            BarWidget::Ip => Box::new(IpModel::builder().launch(IpInit {}).forward(
                sender.output_sender(),
                |msg| match msg {
                    crate::bars::bar_widgets::ip::IpOutput::Clicked => BarOutput::IpClicked,
                },
            )),
            BarWidget::Network => Box::new(NetworkModel::builder().launch(NetworkInit {}).forward(
                sender.output_sender(),
                |msg| match msg {
                    crate::bars::bar_widgets::network::NetworkOutput::Clicked => {
                        BarOutput::NetworkClicked
                    }
                },
            )),
            BarWidget::Notes => Box::new(NotesModel::builder().launch(NotesInit {}).forward(
                sender.output_sender(),
                |msg| match msg {
                    crate::bars::bar_widgets::notes::NotesOutput::Clicked => {
                        BarOutput::NotesClicked
                    }
                },
            )),
            BarWidget::Agents => Box::new(AgentsModel::builder().launch(AgentsInit {}).forward(
                sender.output_sender(),
                |msg| match msg {
                    crate::bars::bar_widgets::agents::AgentsOutput::Clicked => {
                        BarOutput::AgentsClicked
                    }
                },
            )),
            BarWidget::Github => Box::new(GithubModel::builder().launch(GithubInit {}).forward(
                sender.output_sender(),
                |msg| match msg {
                    crate::bars::bar_widgets::github::GithubOutput::Clicked => {
                        BarOutput::GithubClicked
                    }
                },
            )),
            BarWidget::HostMonitor => Box::new(
                HostMonitorModel::builder()
                    .launch(HostMonitorInit {})
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::host_monitor::HostMonitorOutput::Clicked => {
                            BarOutput::HostMonitorClicked
                        }
                    }),
            ),
            BarWidget::Podman => Box::new(PodmanModel::builder().launch(PodmanInit {}).forward(
                sender.output_sender(),
                |msg| match msg {
                    crate::bars::bar_widgets::podman::PodmanOutput::Clicked => {
                        BarOutput::PodmanClicked
                    }
                },
            )),
            BarWidget::Power => Box::new(PowerModel::builder().launch(PowerInit {}).forward(
                sender.output_sender(),
                |msg| match msg {
                    crate::bars::bar_widgets::power::PowerOutput::Clicked => {
                        BarOutput::PowerClicked
                    }
                },
            )),
            BarWidget::MediaPlayer => Box::new(
                MediaPlayerModel::builder()
                    .launch(MediaPlayerInit {})
                    .forward(sender.output_sender(), |msg| match msg {
                        MediaPlayerOutput::Clicked => BarOutput::MediaPlayerClicked,
                    }),
            ),
            BarWidget::Mtune => Box::new(MtuneModel::builder().launch(MtuneInit {}).forward(
                sender.output_sender(),
                |msg| match msg {
                    MtuneOutput::Clicked => BarOutput::MtuneClicked,
                },
            )),
            BarWidget::Lyrics => Box::new(LyricsModel::builder().launch(LyricsInit {}).forward(
                sender.output_sender(),
                |msg| match msg {
                    LyricsOutput::Clicked => BarOutput::LyricsClicked,
                },
            )),
            BarWidget::Ufw => Box::new(UfwModel::builder().launch(UfwInit {}).forward(
                sender.output_sender(),
                |msg| match msg {
                    crate::bars::bar_widgets::ufw::UfwOutput::Clicked => BarOutput::UfwClicked,
                },
            )),
            BarWidget::Notifications => Box::new(
                NotificationsModel::builder()
                    .launch(NotificationsInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        NotificationsOutput::Clicked => BarOutput::NotificationsClicked,
                    }),
            ),
            BarWidget::Privacy => Box::new(
                PrivacyModel::builder()
                    .launch(PrivacyInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::privacy::PrivacyOutput::Clicked => {
                            BarOutput::PrivacyClicked
                        }
                    }),
            ),
            BarWidget::Reboot => Box::new(
                RebootModel::builder()
                    .launch(RebootInit { orientation })
                    .detach(),
            ),
            BarWidget::RecordingIndicator => Box::new(
                RecordingIndicatorModel::builder()
                    .launch(RecordingIndicatorInit { orientation })
                    .detach(),
            ),
            BarWidget::Screenshot => Box::new(
                ScreenshotModel::builder()
                    .launch(ScreenshotInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        ScreenshotOutput::Clicked => BarOutput::ScreenshotClicked,
                    }),
            ),
            BarWidget::Shutdown => Box::new(
                ShutdownModel::builder()
                    .launch(ShutdownInit { orientation })
                    .detach(),
            ),
            BarWidget::Tray => Box::new(
                SystemTrayModel::builder()
                    .launch(SystemTrayInit { orientation })
                    .detach(),
            ),
            BarWidget::SystemUpdate => Box::new(
                SystemUpdateModel::builder()
                    .launch(SystemUpdateInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::system_update::SystemUpdateOutput::Clicked => {
                            BarOutput::SystemUpdateClicked
                        }
                    }),
            ),
            BarWidget::Valent => Box::new(
                crate::bars::bar_widgets::valent::ValentModel::builder()
                    .launch(crate::bars::bar_widgets::valent::ValentInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::valent::ValentOutput::Clicked => {
                            BarOutput::ValentClicked
                        }
                    }),
            ),
            BarWidget::VpnIndicator => Box::new(
                VpnIndicatorModel::builder()
                    .launch(VpnIndicatorInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        crate::bars::bar_widgets::vpn_indicator::VpnIndicatorOutput::Clicked => {
                            BarOutput::VpnIndicatorClicked
                        }
                    }),
            ),
            BarWidget::Spacer(width) => {
                // Render-only blank gap of the configured pixel width.
                let b = gtk::Box::new(Orientation::Horizontal, 0);
                b.add_css_class("bar-spacer");
                b.set_size_request(*width as i32, -1);
                Box::new(SimpleWidgetController::new(b.upcast()))
            }
            BarWidget::Separator => {
                // Render-only thin vertical divider line.
                let b = gtk::Box::new(Orientation::Horizontal, 0);
                b.add_css_class("bar-separator");
                Box::new(SimpleWidgetController::new(b.upcast()))
            }
            BarWidget::Custom(name) => {
                // Resolve the named definition from bars.widgets.custom_widgets;
                // an unknown name falls back to an empty (inert) pill.
                let config = config_manager()
                    .config()
                    .bars()
                    .widgets()
                    .custom_widgets()
                    .get_untracked()
                    .into_iter()
                    .find(|c| &c.name == name)
                    .unwrap_or_default();
                Box::new(
                    CustomWidgetModel::builder()
                        .launch(CustomWidgetInit { config })
                        .forward(sender.output_sender(), |msg| match msg {
                            CustomWidgetOutput::OpenPanel {
                                name,
                                entry,
                                settings,
                                capabilities,
                                min_width,
                                max_height,
                            } => BarOutput::PluginPanelClicked {
                                name,
                                entry,
                                settings,
                                capabilities,
                                min_width,
                                max_height,
                            },
                            CustomWidgetOutput::OpenMenu {
                                name,
                                rows,
                                min_width,
                                max_height,
                            } => BarOutput::PluginMenuClicked {
                                name,
                                rows,
                                min_width,
                                max_height,
                            },
                        }),
                )
            }
            BarWidget::Wallpaper => Box::new(
                WallpaperModel::builder()
                    .launch(WallpaperInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        WallpaperOutput::Clicked => BarOutput::WallpaperClicked,
                    }),
            ),
        };
        // One pill standard for EVERY widget + plugin: the `.bar-pill-std`
        // surface/hover/radius (see _bar_widget.scss) PLUS centre alignment so
        // each pill takes its natural, content-sized box (centred in the bar)
        // instead of stretching to fill the bar height/width. This is exactly
        // what the dashboard pill does, applied uniformly here so a widget that
        // set `hexpand/vexpand: true` internally can no longer balloon.
        // Spacer / Separator are render-only layout helpers, not pills — the
        // pill standard would override the separator's own colour/width
        // (`.bar-pill-std` paints transparent) and make it vanish.
        if !matches!(widget, BarWidget::Spacer(_) | BarWidget::Separator) {
            let root = controller.root_widget();
            root.add_css_class("bar-pill-std");
            root.set_halign(gtk::Align::Center);
            root.set_valign(gtk::Align::Center);
            // Most pills are icon-only: name them for screen readers (and
            // give the ones without a tooltip a hover hint) in this one place.
            let name = match widget {
                BarWidget::Custom(plugin) => plugin.as_str(),
                other => other.display_name(),
            };
            mshell_common::a11y::name_pill(root.upcast_ref(), name);
        }
        controller
    }
}

impl Debug for BarModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BarModel")
            .field("expanded", &self.h_expand)
            .field("orientation", &self.orientation)
            .finish()
    }
}
