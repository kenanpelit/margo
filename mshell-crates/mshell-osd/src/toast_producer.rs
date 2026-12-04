//! The single, headless toast producer.
//!
//! One instance is spawned for the whole shell (mirroring
//! [`crate::sound_alerts::SoundAlertsModel`]). It subscribes to every system
//! event source *once* — battery / AC power, default audio devices, keyboard
//! layout, lock keys, VPN, now-playing — tracks the previous value of each so
//! it only fires on a *change* (the reactive watchers emit the current value
//! on subscribe, which would otherwise toast a flurry at login), gates each
//! event on its config switch, and calls [`crate::toast::push_toast`]. The
//! per-output [`crate::toast::ToastSurfaceModel`] surfaces render whatever it
//! broadcasts.
//!
//! Centralising here is deliberate: the subprocess pollers (VPN `mvpn`,
//! lock-key sysfs reads) run once total, not once per monitor.

use crate::toast::{ToastEvent, ToastSeverity, push_toast};
use futures::StreamExt;
use gtk4::glib;
use gtk4::prelude::{GtkWindowExt, WidgetExt};
use gtk4_layer_shell::{Layer, LayerShell};
use mshell_common::{WatcherToken, watch_cancellable};
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{ConfigStoreFields, GameModeStoreFields, Toasts};
use mshell_services::{
    audio_service, battery_service, bluetooth_service, line_power_service, margo_service,
    media_service, notification_service, power_profile_service,
};
use mshell_utils::audio::{spawn_default_input_watcher, spawn_default_output_watcher};
use mshell_utils::battery::{
    get_battery_icon, spawn_battery_online_watcher, spawn_battery_watcher,
};
use mshell_utils::bluetooth::{
    spawn_bluetooth_device_watcher, spawn_bluetooth_devices_watcher,
    spawn_bluetooth_enabled_watcher,
};
use mshell_utils::idle::{idle_inhibited, spawn_idle_inhibitor_watcher};
use mshell_utils::media::spawn_media_players_watcher;
use mshell_utils::mvpn::VPN_POLL;
use mshell_utils::network::{
    active_network_label, spawn_network_watcher, spawn_wifi_watcher, spawn_wired_watcher,
};
use mshell_utils::notifications::spawn_dnd_watcher;
use mshell_utils::power_profile::{
    get_power_profile_icon, get_power_profile_label, spawn_active_profile_watcher,
};
use reactive_graph::effect::Effect;
use reactive_graph::traits::{Get, GetUntracked};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::path::Path;
use std::time::Duration;
use wayle_battery::types::DeviceState;

pub struct ToastProducerModel {
    /// Skip the first line-power sample (the watcher emits the current state
    /// on subscribe — we baseline it rather than toasting at login).
    line_power_first: bool,
    prev_online: Option<bool>,
    prev_layout: Option<String>,
    /// Last seen margo keymode (`None` = not yet baselined).
    prev_keymode: Option<String>,
    /// Last seen built-in keyboard off-state (`None` = not yet baselined).
    prev_internal_kb: Option<bool>,
    prev_touchpad_off: Option<bool>,
    prev_out_dev: Option<String>,
    prev_in_dev: Option<String>,
    prev_caps: Option<bool>,
    prev_num: Option<bool>,
    prev_vpn: Option<bool>,
    prev_track: Option<String>,
    /// Active primary network link label (`None` inner = disconnected). Outer
    /// `None` = not yet baselined.
    prev_net: Option<Option<String>>,
    /// Sorted names of the currently-connected Bluetooth devices. Outer `None`
    /// = not yet baselined.
    prev_bt: Option<Vec<String>>,
    prev_profile: Option<String>,
    prev_dnd: Option<bool>,
    prev_idle: Option<bool>,
    prev_game_mode: Option<bool>,
    /// Cancels the per-player metadata watchers when the player list changes.
    media_token: WatcherToken,
    /// Cancels the per-Bluetooth-device connectivity watchers when the device
    /// list changes (re-armed on every list change, like the bluetooth pill).
    bt_token: WatcherToken,
    /// Cancel + re-arm the Wi-Fi / wired sub-watchers on hot-plug (the
    /// top-level network watcher only re-fires when a device appears/vanishes).
    net_wifi_token: WatcherToken,
    net_wired_token: WatcherToken,
    /// Lowest battery warn level already toasted this discharge cycle.
    bat_warned: Option<u8>,
    bat_crit_warned: bool,
}

#[derive(Debug)]
pub enum ToastProducerInput {
    LockKeysTick,
    /// Re-baseline the Caps/Num state without toasting. Sent when the poller is
    /// (re-)armed, so a key toggled while the toast was disabled doesn't fire a
    /// stale toast the moment it's switched back on.
    LockKeysReset,
    /// Game Mode is a config flag, not a service — an effect delivers it.
    GameModeChanged(bool),
}

#[derive(Debug)]
pub enum ToastProducerOutput {}

#[derive(Debug)]
pub enum ToastProducerCmd {
    Charging,
    Battery,
    Layout(String),
    /// margo's keymode (`None` on a margo that doesn't report it).
    Keymode(Option<String>),
    /// margo's built-in keyboard toggle (`None` on an older margo).
    InternalKeyboard(Option<mshell_margo_client::state_json::RawInternalKeyboard>),
    /// margo's touchpad toggle (`None` on an older margo).
    Touchpad(Option<mshell_margo_client::state_json::RawTouchpad>),
    OutputDevice,
    InputDevice,
    Vpn(bool),
    MediaListChanged,
    Track,
    /// Primary network link changed.
    Network,
    /// Wi-Fi device (un)plugged — re-arm its sub-watcher, then re-check.
    NetworkWifi,
    /// Wired device (un)plugged — re-arm its sub-watcher, then re-check.
    NetworkWired,
    /// Bluetooth adapter or device list changed — re-arm per-device watchers.
    Bluetooth,
    /// A per-device `connected` flag flipped — re-check the connected set.
    BluetoothConn,
    PowerProfile,
    Dnd,
    Idle,
    /// margo's pushed (Caps, Num) lock state; `None` when the running margo
    /// doesn't report it (then the sysfs poll takes over).
    LockKeys(Option<(bool, bool)>),
}

/// Fallback sysfs poll for a margo that doesn't publish `lock_keys`. Lock
/// keys never toggle fast; a slow tick keeps CPU at zero.
const LOCK_KEYS_TICK: Duration = Duration::from_millis(700);

fn toasts_cfg() -> Toasts {
    config_manager().config().toasts().get_untracked()
}

fn lock_keys_wanted() -> bool {
    let cfg = toasts_cfg();
    cfg.enabled && cfg.lock_keys
}

thread_local! {
    static LOCK_KEYS_TIMER_RUNNING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// margo publishes the lock-key state, so no sysfs poll is needed.
    static MARGO_REPORTS_LOCK_KEYS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The sysfs poll runs only as a fallback: when the toast is on and margo
/// doesn't push the lock-key state itself.
fn sysfs_lock_keys_poll_needed(margo_reports: bool, toast_wanted: bool) -> bool {
    !margo_reports && toast_wanted
}

fn lock_keys_poll_needed() -> bool {
    sysfs_lock_keys_poll_needed(
        MARGO_REPORTS_LOCK_KEYS.with(|m| m.get()),
        lock_keys_wanted(),
    )
}

/// Install the Caps/Num sysfs poller, but only while the toast is switched on.
///
/// It used to be installed unconditionally and to `read_lock_state()` *before*
/// consulting the config, so a user who had never enabled lock-key toasts still
/// paid a sysfs LED read and a main-loop wakeup every 700 ms for the whole
/// session. Main-loop wakeups are not free here — each one walks the full
/// GSource list — so the timer is created on demand and removes itself when the
/// toggle goes off. Idempotent; main-thread only.
fn ensure_lock_keys_timer(sender: &ComponentSender<ToastProducerModel>) {
    if LOCK_KEYS_TIMER_RUNNING.with(|r| r.get()) || !lock_keys_poll_needed() {
        return;
    }
    LOCK_KEYS_TIMER_RUNNING.with(|r| r.set(true));
    let _ = sender
        .input_sender()
        .send(ToastProducerInput::LockKeysReset);
    let s = sender.clone();
    glib::timeout_add_local(LOCK_KEYS_TICK, move || {
        // `Break` removes the source; never also call `SourceId::remove()` on
        // it, since removing an already-finished source aborts the process.
        if !lock_keys_poll_needed()
            || s.input_sender()
                .send(ToastProducerInput::LockKeysTick)
                .is_err()
        {
            LOCK_KEYS_TIMER_RUNNING.with(|r| r.set(false));
            return glib::ControlFlow::Break;
        }
        glib::ControlFlow::Continue
    });
}

#[relm4::component(pub)]
impl Component for ToastProducerModel {
    type CommandOutput = ToastProducerCmd;
    type Input = ToastProducerInput;
    type Output = ToastProducerOutput;
    type Init = ();

    view! {
        #[root]
        gtk::Window {
            add_css_class: "toast-producer",
            set_decorated: false,
            set_visible: false,
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        // Headless: a never-shown background surface, like SoundAlerts.
        root.init_layer_shell();
        root.set_layer(Layer::Background);
        root.set_exclusive_zone(-1);

        // Reactive event sources (each emits the current value on subscribe).
        spawn_battery_online_watcher(&sender, || ToastProducerCmd::Charging);
        spawn_battery_watcher(&sender, || ToastProducerCmd::Battery);
        spawn_default_output_watcher(&sender, None, || ToastProducerCmd::OutputDevice);
        spawn_default_input_watcher(&sender, None, || ToastProducerCmd::InputDevice);
        spawn_media_players_watcher(
            &sender,
            || ToastProducerCmd::MediaListChanged,
            || ToastProducerCmd::MediaListChanged,
        );
        spawn_network_watcher(
            &sender,
            || ToastProducerCmd::Network,
            || ToastProducerCmd::NetworkWifi,
            || ToastProducerCmd::NetworkWired,
        );
        spawn_bluetooth_enabled_watcher(&sender, || ToastProducerCmd::Bluetooth);
        spawn_bluetooth_devices_watcher(&sender, || ToastProducerCmd::Bluetooth);
        spawn_active_profile_watcher(&sender, None, || ToastProducerCmd::PowerProfile);
        spawn_dnd_watcher(&sender, || ToastProducerCmd::Dnd);
        spawn_idle_inhibitor_watcher(&sender, || ToastProducerCmd::Idle);

        // Keyboard layout — reactive String mirrored from the compositor.
        sender.command(|out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            let mut stream = margo_service().keyboard_layout.watch();
            loop {
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    next = stream.next() => match next {
                        Some(name) => { let _ = out.send(ToastProducerCmd::Layout(name)); }
                        None => break,
                    },
                }
            }
        });

        // Keymode — reactive mirror of margo's `setkeymode` state.
        sender.command(|out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            let mut stream = margo_service().keymode.watch();
            loop {
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    next = stream.next() => match next {
                        Some(mode) => { let _ = out.send(ToastProducerCmd::Keymode(mode)); }
                        None => break,
                    },
                }
            }
        });

        // Built-in keyboard — margo's `internal_keyboard` toggle.
        sender.command(|out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            let mut stream = margo_service().internal_keyboard.watch();
            loop {
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    next = stream.next() => match next {
                        Some(s) => { let _ = out.send(ToastProducerCmd::InternalKeyboard(s)); }
                        None => break,
                    },
                }
            }
        });

        // Touchpad — margo's `toggle_touchpad`.
        sender.command(|out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            let mut stream = margo_service().touchpad.watch();
            loop {
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    next = stream.next() => match next {
                        Some(s) => { let _ = out.send(ToastProducerCmd::Touchpad(s)); }
                        None => break,
                    },
                }
            }
        });

        // VPN — the shared `mvpn` poll (one loop with the VPN pills),
        // counted as a subscriber only while VPN toasts are enabled, so the
        // subprocess never runs for the toast when the toggle is off.
        let vpn_poll = std::rc::Rc::new(VPN_POLL.subscribe());
        {
            let poll = vpn_poll.clone();
            Effect::new(move |_| {
                let cfg = config_manager().config().toasts().get();
                poll.set_active(cfg.enabled && cfg.vpn);
            });
        }
        let mut vpn_rx = vpn_poll.receiver();
        sender.command(|out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            loop {
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    changed = vpn_rx.changed() => if changed.is_err() { break },
                }
                let connected = vpn_rx
                    .borrow_and_update()
                    .as_ref()
                    .map(|p| p.status.connected);
                let cfg = toasts_cfg();
                if let Some(connected) = connected
                    && cfg.enabled
                    && cfg.vpn
                {
                    let _ = out.send(ToastProducerCmd::Vpn(connected));
                }
            }
        });

        // Lock keys — pushed by margo in `watch state`. Only a margo that
        // doesn't report them (`None`) arms the sysfs fallback poll below.
        sender.command(|out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            let mut stream = margo_service().lock_keys.watch();
            loop {
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    next = stream.next() => match next {
                        Some(keys) => {
                            let keys = keys.map(|k| (k.caps, k.num));
                            let _ = out.send(ToastProducerCmd::LockKeys(keys));
                        }
                        None => break,
                    },
                }
            }
        });

        // Fallback lock-key sysfs LED poll on the glib main loop, armed only
        // while the toast is enabled and margo doesn't report the state. The
        // tracked read of `toasts()` re-runs this effect when the switch
        // flips, which is what brings the poller back.
        {
            let s = sender.clone();
            Effect::new(move |_| {
                let _cfg = config_manager().config().toasts().get();
                ensure_lock_keys_timer(&s);
            });
        }

        // Game Mode has no service watcher — it is a config flag. It used to
        // ride the 700 ms lock-keys tick; an effect is exact and costs nothing
        // when nothing changes.
        {
            let s = sender.clone();
            Effect::new(move |_| {
                let active = config_manager().config().game_mode().active().get();
                let _ = s
                    .input_sender()
                    .send(ToastProducerInput::GameModeChanged(active));
            });
        }

        let mut model = ToastProducerModel {
            line_power_first: false,
            prev_online: None,
            prev_layout: None,
            prev_keymode: None,
            prev_internal_kb: None,
            prev_touchpad_off: None,
            prev_out_dev: None,
            prev_in_dev: None,
            prev_caps: None,
            prev_num: None,
            prev_vpn: None,
            prev_track: None,
            prev_net: None,
            prev_bt: None,
            prev_profile: None,
            prev_dnd: None,
            prev_idle: None,
            prev_game_mode: None,
            media_token: WatcherToken::new(),
            bt_token: WatcherToken::new(),
            net_wifi_token: WatcherToken::new(),
            net_wired_token: WatcherToken::new(),
            bat_warned: None,
            bat_crit_warned: false,
        };

        // Arm the per-device Bluetooth connectivity watchers + the Wi-Fi /
        // wired sub-watchers for whatever's already present — the list /
        // top-level watchers only re-fire when a device appears or vanishes.
        model.arm_bt_watchers(&sender);
        let wifi_token = model.net_wifi_token.reset();
        spawn_wifi_watcher(&sender, wifi_token, || ToastProducerCmd::Network);
        let wired_token = model.net_wired_token.reset();
        spawn_wired_watcher(&sender, wired_token, || ToastProducerCmd::Network);

        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            ToastProducerInput::LockKeysTick => {
                let (caps, num, _) = read_lock_state();
                self.on_lock_keys(caps, num);
            }
            ToastProducerInput::LockKeysReset => {
                self.prev_caps = None;
                self.prev_num = None;
            }
            ToastProducerInput::GameModeChanged(active) => self.on_game_mode(active),
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            ToastProducerCmd::Charging => self.on_charging(),
            ToastProducerCmd::Battery => self.on_battery(),
            ToastProducerCmd::Layout(name) => self.on_layout(name),
            ToastProducerCmd::Keymode(mode) => self.on_keymode(mode),
            ToastProducerCmd::InternalKeyboard(s) => self.on_internal_keyboard(s),
            ToastProducerCmd::Touchpad(s) => self.on_touchpad(s),
            ToastProducerCmd::OutputDevice => self.on_audio_device(true),
            ToastProducerCmd::InputDevice => self.on_audio_device(false),
            ToastProducerCmd::Vpn(connected) => self.on_vpn(connected),
            ToastProducerCmd::MediaListChanged => self.on_media_list_changed(&sender),
            ToastProducerCmd::Track => self.on_track(),
            ToastProducerCmd::Network => self.on_network(),
            ToastProducerCmd::NetworkWifi => {
                let token = self.net_wifi_token.reset();
                spawn_wifi_watcher(&sender, token, || ToastProducerCmd::Network);
                self.on_network();
            }
            ToastProducerCmd::NetworkWired => {
                let token = self.net_wired_token.reset();
                spawn_wired_watcher(&sender, token, || ToastProducerCmd::Network);
                self.on_network();
            }
            ToastProducerCmd::Bluetooth => {
                self.arm_bt_watchers(&sender);
                self.on_bluetooth();
            }
            ToastProducerCmd::BluetoothConn => self.on_bluetooth(),
            ToastProducerCmd::PowerProfile => self.on_power_profile(),
            ToastProducerCmd::Dnd => self.on_dnd(),
            ToastProducerCmd::Idle => self.on_idle(),
            ToastProducerCmd::LockKeys(Some((caps, num))) => {
                MARGO_REPORTS_LOCK_KEYS.with(|m| m.set(true));
                self.on_lock_keys(caps, num);
            }
            ToastProducerCmd::LockKeys(None) => {
                MARGO_REPORTS_LOCK_KEYS.with(|m| m.set(false));
                ensure_lock_keys_timer(&sender);
            }
        }
    }
}

impl ToastProducerModel {
    /// Toast a Caps/Num change against the last seen state. The state is
    /// tracked even while the toast is off, so switching it on never fires
    /// for a stale change.
    fn on_lock_keys(&mut self, caps: bool, num: bool) {
        let cfg = toasts_cfg();
        lock_key_step(self.prev_caps, caps, "Caps Lock", &cfg);
        lock_key_step(self.prev_num, num, "Num Lock", &cfg);
        self.prev_caps = Some(caps);
        self.prev_num = Some(num);
    }

    fn on_charging(&mut self) {
        let Some(service) = line_power_service() else {
            return;
        };
        let online = service.device.online.get();
        if !self.line_power_first {
            self.line_power_first = true;
            self.prev_online = Some(online);
            return;
        }
        if self.prev_online == Some(online) {
            return;
        }
        self.prev_online = Some(online);

        let cfg = toasts_cfg();
        if !cfg.enabled || !cfg.charging {
            return;
        }
        if online {
            push_toast(ToastEvent {
                icon: "battery-level-100-charging-symbolic".to_string(),
                title: "Charging".to_string(),
                body: Some("AC power connected".to_string()),
                severity: ToastSeverity::Positive,
            });
        } else {
            let pct = battery_service().map_or(0.0, |b| b.device.percentage.get());
            push_toast(ToastEvent {
                icon: get_battery_icon(pct).to_string(),
                title: "On battery".to_string(),
                body: Some(format!("{}% remaining", pct.round() as i32)),
                severity: ToastSeverity::Calm,
            });
        }
    }

    fn on_battery(&mut self) {
        let Some(battery) = battery_service() else {
            return;
        };
        let device = battery.device.clone();
        if !device.is_present.get() {
            return;
        }
        let pct = device.percentage.get();
        let state = device.state.get();
        let charging = matches!(state, DeviceState::Charging | DeviceState::FullyCharged)
            || line_power_service()
                .map(|s| s.device.online.get())
                .unwrap_or(false);

        // Recharging re-arms the ladder for the next discharge cycle.
        if charging {
            self.bat_warned = None;
            self.bat_crit_warned = false;
            return;
        }

        let cfg = toasts_cfg();
        if !cfg.enabled || !cfg.battery {
            return;
        }
        let pctu = pct.round().clamp(0.0, 100.0) as u8;

        match battery_alert(
            pctu,
            cfg.battery_critical_level,
            &cfg.battery_warn_levels,
            self.bat_warned,
            self.bat_crit_warned,
        ) {
            BatteryAlert::Quiet => {}
            BatteryAlert::Critical => {
                self.bat_crit_warned = true;
                push_toast(ToastEvent {
                    icon: get_battery_icon(pct).to_string(),
                    title: "Battery critical".to_string(),
                    body: Some(format!("{pctu}% — plug in now")),
                    severity: ToastSeverity::Danger,
                });
            }
            BatteryAlert::Low(level) => {
                self.bat_warned = Some(level);
                push_toast(ToastEvent {
                    icon: get_battery_icon(pct).to_string(),
                    title: "Battery low".to_string(),
                    body: Some(format!("{pctu}% remaining")),
                    severity: ToastSeverity::Warn,
                });
            }
        }
    }

    fn on_layout(&mut self, layout: String) {
        if layout.is_empty() {
            return;
        }
        match &self.prev_layout {
            None => {
                self.prev_layout = Some(layout);
                return;
            }
            Some(p) if *p == layout => return,
            Some(_) => {}
        }
        self.prev_layout = Some(layout.clone());

        let cfg = toasts_cfg();
        if !cfg.enabled || !cfg.kb_layout {
            return;
        }
        push_toast(ToastEvent {
            icon: "input-keyboard-symbolic".to_string(),
            title: "Keyboard layout".to_string(),
            body: Some(layout),
            severity: ToastSeverity::Calm,
        });
    }

    /// Toast a keymode change. The first value only baselines (the shell may
    /// start inside a mode); the mode is tracked even while the toast is
    /// off so switching it on never fires for a stale change.
    fn on_keymode(&mut self, mode: Option<String>) {
        let Some(mode) = mode else {
            return;
        };
        let changed =
            mshell_margo_client::indicators::keymode_change(self.prev_keymode.as_deref(), &mode)
                .map(str::to_string);
        self.prev_keymode = Some(mode);
        let cfg = toasts_cfg();
        if let Some(mode) = changed
            && cfg.enabled
            && cfg.keymode
        {
            push_toast(ToastEvent {
                icon: "input-keyboard-symbolic".to_string(),
                title: "Keymode".to_string(),
                body: Some(mode),
                severity: ToastSeverity::Calm,
            });
        }
    }

    /// Toast the built-in keyboard going off / on (the plugin's OSD). The
    /// first value only baselines; every toggle is user-driven (the tile,
    /// a bind) or a hotplug the user should know about, so it follows the
    /// master toast switch only.
    fn on_internal_keyboard(
        &mut self,
        state: Option<mshell_margo_client::state_json::RawInternalKeyboard>,
    ) {
        let changed = mshell_margo_client::indicators::internal_keyboard_change(
            self.prev_internal_kb,
            state.as_ref(),
        );
        if let Some(s) = &state {
            self.prev_internal_kb = Some(s.disabled);
        }
        if let Some(disabled) = changed
            && toasts_cfg().enabled
        {
            push_toast(ToastEvent {
                icon: "input-keyboard-symbolic".to_string(),
                title: "Built-in keyboard".to_string(),
                body: Some(
                    if disabled {
                        "Off — the other keyboard types now"
                    } else {
                        "On"
                    }
                    .to_string(),
                ),
                severity: ToastSeverity::Calm,
            });
        }
    }

    /// Toast the touchpad going off / on (`XF86TouchpadToggle`, a bind):
    /// the laptop key has no light of its own on most machines. The first
    /// value only baselines.
    fn on_touchpad(&mut self, state: Option<mshell_margo_client::state_json::RawTouchpad>) {
        let changed = mshell_margo_client::indicators::touchpad_change(
            self.prev_touchpad_off,
            state.as_ref(),
        );
        if let Some(s) = &state {
            self.prev_touchpad_off = Some(s.disabled);
        }
        if let Some(disabled) = changed
            && toasts_cfg().enabled
        {
            push_toast(ToastEvent {
                icon: "input-touchpad-symbolic".to_string(),
                title: "Touchpad".to_string(),
                body: Some(if disabled { "Off" } else { "On" }.to_string()),
                severity: ToastSeverity::Calm,
            });
        }
    }

    fn on_audio_device(&mut self, output: bool) {
        let name = if output {
            audio_service()
                .and_then(|a| a.default_output.get())
                .map(|d| d.description.get())
                .unwrap_or_default()
        } else {
            audio_service()
                .and_then(|a| a.default_input.get())
                .map(|d| d.description.get())
                .unwrap_or_default()
        };
        if name.is_empty() {
            return;
        }
        let prev = if output {
            &mut self.prev_out_dev
        } else {
            &mut self.prev_in_dev
        };
        match prev {
            None => {
                *prev = Some(name);
                return;
            }
            Some(p) if *p == name => return,
            Some(_) => {}
        }
        *prev = Some(name.clone());

        let cfg = toasts_cfg();
        if !cfg.enabled || !cfg.audio_device {
            return;
        }
        push_toast(ToastEvent {
            icon: if output {
                "audio-volume-high-symbolic"
            } else {
                "microphone-sensitivity-high-symbolic"
            }
            .to_string(),
            title: if output {
                "Audio output"
            } else {
                "Audio input"
            }
            .to_string(),
            body: Some(name),
            severity: ToastSeverity::Calm,
        });
    }

    fn on_vpn(&mut self, connected: bool) {
        match self.prev_vpn {
            None => {
                self.prev_vpn = Some(connected);
                return;
            }
            Some(p) if p == connected => return,
            Some(_) => {}
        }
        self.prev_vpn = Some(connected);

        let cfg = toasts_cfg();
        if !cfg.enabled || !cfg.vpn {
            return;
        }
        push_toast(ToastEvent {
            icon: "network-vpn-symbolic".to_string(),
            title: if connected {
                "VPN connected"
            } else {
                "VPN disconnected"
            }
            .to_string(),
            body: None,
            severity: if connected {
                ToastSeverity::Positive
            } else {
                ToastSeverity::Calm
            },
        });
    }

    fn on_media_list_changed(&mut self, sender: &ComponentSender<Self>) {
        // Re-subscribe to every player's title/artist under a fresh token, so
        // a track change on any player fires `Track`.
        let token = self.media_token.reset();
        for player in media_service()
            .map(|m| m.player_list.get())
            .unwrap_or_default()
        {
            let title = player.metadata.title.clone();
            let artist = player.metadata.artist.clone();
            let t = token.clone();
            watch_cancellable!(sender, t, [title.watch(), artist.watch()], |out| {
                let _ = out.send(ToastProducerCmd::Track);
            });
        }
    }

    fn on_track(&mut self) {
        let track = current_track();
        if track.is_empty() {
            // Playback stopped — baseline so the next track toasts.
            self.prev_track = Some(String::new());
            return;
        }
        match &self.prev_track {
            None => {
                self.prev_track = Some(track);
                return;
            }
            Some(p) if *p == track => return,
            Some(_) => {}
        }
        self.prev_track = Some(track.clone());

        let cfg = toasts_cfg();
        if !cfg.enabled || !cfg.now_playing {
            return;
        }
        push_toast(ToastEvent {
            icon: "media-playback-start-symbolic".to_string(),
            title: "Now playing".to_string(),
            body: Some(track),
            severity: ToastSeverity::Calm,
        });
    }

    /// Re-attach the per-Bluetooth-device connectivity watchers under a fresh
    /// token (cancelling the previous batch). Called on init and whenever the
    /// device list changes, mirroring the bluetooth bar pill — without it a
    /// `connected` flip on an already-listed device would never fire.
    fn arm_bt_watchers(&mut self, sender: &ComponentSender<Self>) {
        let Some(bt) = bluetooth_service() else {
            return;
        };
        let token = self.bt_token.reset();
        for device in bt.devices.get() {
            spawn_bluetooth_device_watcher(&device, token.clone(), sender, || {
                ToastProducerCmd::BluetoothConn
            });
        }
    }

    fn on_network(&mut self) {
        let label = active_network_label();
        match &self.prev_net {
            None => {
                self.prev_net = Some(label);
                return;
            }
            Some(p) if *p == label => return,
            Some(_) => {}
        }
        self.prev_net = Some(label.clone());

        let cfg = toasts_cfg();
        if !cfg.enabled || !cfg.network {
            return;
        }
        match label {
            Some(name) => push_toast(ToastEvent {
                icon: "network-wireless-symbolic".to_string(),
                title: "Network".to_string(),
                body: Some(name),
                severity: ToastSeverity::Positive,
            }),
            None => push_toast(ToastEvent {
                icon: "network-wireless-offline-symbolic".to_string(),
                title: "Network disconnected".to_string(),
                body: None,
                severity: ToastSeverity::Calm,
            }),
        }
    }

    fn on_bluetooth(&mut self) {
        let Some(svc) = bluetooth_service() else {
            return;
        };
        // Only the adapter being present + on counts — a stale `connected`
        // flag on a disabled adapter shouldn't surface as a device.
        let mut connected: Vec<String> = if svc.available.get() && svc.enabled.get() {
            svc.devices
                .get()
                .iter()
                .filter(|d| d.connected.get())
                .map(|d| d.alias.get().to_string())
                .collect()
        } else {
            Vec::new()
        };
        connected.sort();

        let prev = match self.prev_bt.take() {
            None => {
                self.prev_bt = Some(connected);
                return;
            }
            Some(p) => p,
        };
        if prev == connected {
            self.prev_bt = Some(prev);
            return;
        }
        let (newly, gone) = connection_diff(&prev, &connected);
        self.prev_bt = Some(connected);

        let cfg = toasts_cfg();
        if !cfg.enabled || !cfg.bluetooth {
            return;
        }
        for name in newly {
            push_toast(ToastEvent {
                icon: "bluetooth-active-symbolic".to_string(),
                title: "Bluetooth connected".to_string(),
                body: Some(name),
                severity: ToastSeverity::Positive,
            });
        }
        for name in gone {
            push_toast(ToastEvent {
                icon: "bluetooth-disabled-symbolic".to_string(),
                title: "Bluetooth disconnected".to_string(),
                body: Some(name),
                severity: ToastSeverity::Calm,
            });
        }
    }

    fn on_power_profile(&mut self) {
        let Some(svc) = power_profile_service() else {
            return;
        };
        let profile = svc.power_profiles.active_profile.get();
        let label = get_power_profile_label(&profile).to_string();
        match &self.prev_profile {
            None => {
                self.prev_profile = Some(label);
                return;
            }
            Some(p) if *p == label => return,
            Some(_) => {}
        }
        self.prev_profile = Some(label.clone());

        let cfg = toasts_cfg();
        if !cfg.enabled || !cfg.power_profile {
            return;
        }
        push_toast(ToastEvent {
            icon: get_power_profile_icon(&profile).to_string(),
            title: "Power profile".to_string(),
            body: Some(label),
            severity: ToastSeverity::Calm,
        });
    }

    fn on_dnd(&mut self) {
        let Some(svc) = notification_service() else {
            return;
        };
        let on = svc.dnd.get();
        match self.prev_dnd {
            None => {
                self.prev_dnd = Some(on);
                return;
            }
            Some(p) if p == on => return,
            Some(_) => {}
        }
        self.prev_dnd = Some(on);

        let cfg = toasts_cfg();
        if !cfg.enabled || !cfg.dnd {
            return;
        }
        push_toast(ToastEvent {
            icon: if on {
                "notifications-disabled-symbolic"
            } else {
                "notification-symbolic"
            }
            .to_string(),
            title: format!("Do Not Disturb {}", if on { "on" } else { "off" }),
            body: None,
            severity: ToastSeverity::Calm,
        });
    }

    fn on_idle(&mut self) {
        let on = idle_inhibited();
        match self.prev_idle {
            None => {
                self.prev_idle = Some(on);
                return;
            }
            Some(p) if p == on => return,
            Some(_) => {}
        }
        self.prev_idle = Some(on);

        let cfg = toasts_cfg();
        if !cfg.enabled || !cfg.idle_inhibitor {
            return;
        }
        push_toast(ToastEvent {
            icon: "preferences-desktop-screensaver-symbolic".to_string(),
            title: format!("Keep awake {}", if on { "on" } else { "off" }),
            body: None,
            severity: ToastSeverity::Calm,
        });
    }

    fn on_game_mode(&mut self, active: bool) {
        match self.prev_game_mode {
            None => {
                self.prev_game_mode = Some(active);
                return;
            }
            Some(p) if p == active => return,
            Some(_) => {}
        }
        self.prev_game_mode = Some(active);

        let cfg = toasts_cfg();
        if !cfg.enabled || !cfg.game_mode {
            return;
        }
        push_toast(ToastEvent {
            icon: "applications-games-symbolic".to_string(),
            title: format!("Game Mode {}", if active { "on" } else { "off" }),
            body: None,
            severity: ToastSeverity::Calm,
        });
    }
}

/// Toast a Caps/Num lock transition. Fires only when `prev` is a known
/// previous value that differs from `cur` (the first observation just
/// baselines), and the toggle is on. The caller stores `cur` as the new prev.
fn lock_key_step(prev: Option<bool>, cur: bool, label: &str, cfg: &Toasts) {
    if let Some(event) = lock_key_toast(prev, cur, label, cfg) {
        push_toast(event);
    }
}

fn lock_key_toast(prev: Option<bool>, cur: bool, label: &str, cfg: &Toasts) -> Option<ToastEvent> {
    if matches!(prev, Some(p) if p != cur) && cfg.enabled && cfg.lock_keys {
        Some(ToastEvent {
            icon: "input-keyboard-symbolic".to_string(),
            title: format!("{label} {}", if cur { "on" } else { "off" }),
            body: None,
            severity: ToastSeverity::Calm,
        })
    } else {
        None
    }
}

/// What the battery ladder should announce for a (non-charging) sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BatteryAlert {
    Quiet,
    /// At or below the critical level, not yet announced this cycle.
    Critical,
    /// The most urgent warn level reached; the caller records it as warned.
    Low(u8),
}

/// The battery warning ladder for one sample at `pct` %. `crit == 0`
/// disables the critical toast; warn levels at or below `crit` are ignored
/// (the critical toast covers that range). `warned` / `crit_warned` are what
/// was already announced this discharge cycle.
fn battery_alert(
    pct: u8,
    crit: u8,
    levels: &[u8],
    warned: Option<u8>,
    crit_warned: bool,
) -> BatteryAlert {
    if crit > 0 && pct <= crit {
        return if crit_warned {
            BatteryAlert::Quiet
        } else {
            BatteryAlert::Critical
        };
    }
    // The most urgent warn level reached (lowest threshold ≥ which the
    // charge has fallen). Firing only when it is more urgent than the last
    // one announced gives exactly one toast per level as the battery drains,
    // and a reading that jitters back up across a threshold stays quiet.
    let reached = levels
        .iter()
        .copied()
        .filter(|&l| l > crit && pct <= l)
        .min();
    match reached {
        Some(level) if warned.is_none_or(|w| level < w) => BatteryAlert::Low(level),
        _ => BatteryAlert::Quiet,
    }
}

/// Names in `cur` but not `prev` (newly connected) and in `prev` but not
/// `cur` (gone), each in the order of its source list.
fn connection_diff(prev: &[String], cur: &[String]) -> (Vec<String>, Vec<String>) {
    let newly = cur.iter().filter(|n| !prev.contains(n)).cloned().collect();
    let gone = prev.iter().filter(|n| !cur.contains(n)).cloned().collect();
    (newly, gone)
}

/// `title — artist`, or just the title when the artist is blank. Empty when
/// the title is blank (nothing worth announcing).
fn format_track(title: &str, artist: &str) -> String {
    let title = title.trim();
    let artist = artist.trim();
    if title.is_empty() {
        String::new()
    } else if artist.is_empty() {
        title.to_string()
    } else {
        format!("{title} — {artist}")
    }
}

/// The currently displayed track as `title — artist` (mirrors the media pill's
/// `display_player`: prefer the active player, else the first). Empty when
/// nothing is playing.
fn current_track() -> String {
    let Some(svc) = media_service() else {
        return String::new();
    };
    let player = svc
        .active_player
        .get()
        .or_else(|| svc.player_list.get().into_iter().next());
    match player {
        Some(p) => {
            let title = p.metadata.title.get();
            let artist = p.metadata.artist.get();
            format_track(&title, &artist)
        }
        None => String::new(),
    }
}

/// Read Caps / Num lock from `/sys/class/leds` (kernel LED state, focus- and
/// display-server-independent). Mirrors the lock-keys bar pill.
fn read_lock_state() -> (bool, bool, bool) {
    read_lock_state_in(Path::new("/sys/class/leds"))
}

/// [`read_lock_state`] against an arbitrary LED class directory. The first
/// readable LED of each kind wins; a missing kind reads as off.
fn read_lock_state_in(dir: &Path) -> (bool, bool, bool) {
    let (mut caps, mut num, mut scroll) = (None, None, None);
    let Ok(entries) = std::fs::read_dir(dir) else {
        return (false, false, false);
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(n) = name.to_str() else { continue };
        let target = if n.ends_with("::capslock") {
            &mut caps
        } else if n.ends_with("::numlock") {
            &mut num
        } else if n.ends_with("::scrolllock") {
            &mut scroll
        } else {
            continue;
        };
        if target.is_some() {
            continue;
        }
        if let Ok(s) = std::fs::read_to_string(entry.path().join("brightness")) {
            *target = Some(s.trim() != "0");
        }
    }
    (
        caps.unwrap_or(false),
        num.unwrap_or(false),
        scroll.unwrap_or(false),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVELS: &[u8] = &[20, 10, 5];

    /// Feed a discharge curve through the ladder the way `on_battery` does,
    /// returning the alerts that fired.
    fn drain(samples: &[u8], crit: u8, levels: &[u8]) -> Vec<BatteryAlert> {
        let (mut warned, mut crit_warned) = (None, false);
        let mut fired = Vec::new();
        for &pct in samples {
            let alert = battery_alert(pct, crit, levels, warned, crit_warned);
            match alert {
                BatteryAlert::Quiet => continue,
                BatteryAlert::Critical => crit_warned = true,
                BatteryAlert::Low(l) => warned = Some(l),
            }
            fired.push(alert);
        }
        fired
    }

    #[test]
    fn battery_ladder_fires_once_per_level_then_critical() {
        let curve: Vec<u8> = (0..=30).rev().collect();
        assert_eq!(
            drain(&curve, 3, LEVELS),
            vec![
                BatteryAlert::Low(20),
                BatteryAlert::Low(10),
                BatteryAlert::Low(5),
                BatteryAlert::Critical,
            ]
        );
    }

    #[test]
    fn battery_ladder_jumping_past_levels_announces_the_most_urgent() {
        // Resume from suspend: 50 % → 7 % in one sample skips 20 and 10.
        assert_eq!(drain(&[50, 7], 3, LEVELS), vec![BatteryAlert::Low(10)]);
        assert_eq!(drain(&[50, 2], 3, LEVELS), vec![BatteryAlert::Critical]);
    }

    #[test]
    fn battery_ladder_ignores_warn_levels_inside_the_critical_band() {
        // crit 10 swallows the 10 and 5 warn levels.
        assert_eq!(
            drain(&[25, 20, 15, 10, 5, 1], 10, LEVELS),
            vec![BatteryAlert::Low(20), BatteryAlert::Critical]
        );
    }

    #[test]
    fn battery_ladder_crit_zero_disables_the_critical_toast() {
        assert_eq!(
            drain(&[6, 5, 1, 0], 0, LEVELS),
            vec![BatteryAlert::Low(10), BatteryAlert::Low(5)]
        );
    }

    #[test]
    fn battery_ladder_empty_levels_only_criticals() {
        assert_eq!(drain(&[50, 10, 3, 2], 3, &[]), vec![BatteryAlert::Critical]);
        assert_eq!(drain(&[50, 10, 0], 0, &[]), vec![]);
    }

    #[test]
    fn battery_ladder_does_not_repeat_on_an_upward_wobble() {
        // The reading jitters around a threshold while still discharging
        // (or recovers a little under lighter load). 10 % was announced;
        // bouncing to 11 % must not re-announce the 20 % level, and dropping
        // back to 10 % must not repeat the 10 % toast.
        assert_eq!(
            drain(&[21, 20, 11, 10, 11, 10, 11, 9], 3, LEVELS),
            vec![BatteryAlert::Low(20), BatteryAlert::Low(10)]
        );
    }

    #[test]
    fn battery_ladder_unsorted_levels_are_fine() {
        assert_eq!(
            drain(&[21, 20, 10, 5], 3, &[5, 20, 10]),
            vec![
                BatteryAlert::Low(20),
                BatteryAlert::Low(10),
                BatteryAlert::Low(5)
            ]
        );
    }

    #[test]
    fn connection_diff_splits_new_and_gone() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let (newly, gone) = connection_diff(&s(&["Buds", "Mouse"]), &s(&["Keyboard", "Mouse"]));
        assert_eq!(newly, s(&["Keyboard"]));
        assert_eq!(gone, s(&["Buds"]));

        let (newly, gone) = connection_diff(&[], &s(&["A", "B"]));
        assert_eq!((newly, gone), (s(&["A", "B"]), vec![]));
        let (newly, gone) = connection_diff(&s(&["A"]), &[]);
        assert_eq!((newly, gone), (vec![], s(&["A"])));
        let (newly, gone) = connection_diff(&s(&["A"]), &s(&["A"]));
        assert!(newly.is_empty() && gone.is_empty());
    }

    #[test]
    fn format_track_trims_and_drops_blank_parts() {
        assert_eq!(format_track("Song", "Band"), "Song — Band");
        assert_eq!(format_track("  Song \n", "  "), "Song");
        assert_eq!(format_track("", "Band"), "");
        assert_eq!(format_track("   ", "Band"), "");
    }

    #[test]
    fn lock_key_toast_only_on_a_known_change_with_toggle_on() {
        let cfg = Toasts {
            enabled: true,
            lock_keys: true,
            ..Toasts::default()
        };
        // First observation baselines.
        assert!(lock_key_toast(None, true, "Caps Lock", &cfg).is_none());
        assert!(lock_key_toast(Some(true), true, "Caps Lock", &cfg).is_none());
        let on = lock_key_toast(Some(false), true, "Caps Lock", &cfg).map(|e| e.title);
        assert_eq!(on.as_deref(), Some("Caps Lock on"));
        let off = lock_key_toast(Some(true), false, "Num Lock", &cfg).map(|e| e.title);
        assert_eq!(off.as_deref(), Some("Num Lock off"));

        let muted = Toasts {
            lock_keys: false,
            ..cfg.clone()
        };
        assert!(lock_key_toast(Some(false), true, "Caps Lock", &muted).is_none());
        let disabled = Toasts {
            enabled: false,
            ..cfg
        };
        assert!(lock_key_toast(Some(false), true, "Caps Lock", &disabled).is_none());
    }

    #[test]
    fn sysfs_lock_keys_poll_is_only_a_fallback() {
        assert!(sysfs_lock_keys_poll_needed(false, true));
        assert!(!sysfs_lock_keys_poll_needed(true, true), "margo pushes it");
        assert!(!sysfs_lock_keys_poll_needed(false, false), "toast off");
        assert!(!sysfs_lock_keys_poll_needed(true, false));
    }

    fn led(dir: &Path, name: &str, brightness: Option<&str>) {
        let d = dir.join(name);
        std::fs::create_dir(&d).unwrap();
        if let Some(b) = brightness {
            std::fs::write(d.join("brightness"), b).unwrap();
        }
    }

    #[test]
    fn lock_state_reads_led_brightness_by_suffix() {
        let tmp = tempfile::tempdir().unwrap();
        led(tmp.path(), "input3::capslock", Some("1\n"));
        led(tmp.path(), "input3::numlock", Some("0\n"));
        led(tmp.path(), "input3::scrolllock", Some("255"));
        led(tmp.path(), "phy0-led", Some("1"));
        assert_eq!(read_lock_state_in(tmp.path()), (true, false, true));
    }

    #[test]
    fn lock_state_skips_unreadable_leds_and_defaults_off() {
        let tmp = tempfile::tempdir().unwrap();
        // No `brightness` file on the first capslock LED → the next one counts.
        led(tmp.path(), "input1::capslock", None);
        led(tmp.path(), "input9::capslock", Some("1"));
        assert_eq!(read_lock_state_in(tmp.path()), (true, false, false));
        assert_eq!(
            read_lock_state_in(&tmp.path().join("missing")),
            (false, false, false)
        );
    }
}
