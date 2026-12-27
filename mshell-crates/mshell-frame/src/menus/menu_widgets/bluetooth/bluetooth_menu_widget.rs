//! Bluetooth Dashboard menu widget — content surface for
//! `MenuType::Bluetooth`.
//!
//! Mirrors the Audio Dashboard design language:
//!   * **panel-header** — icon + title + power Switch.
//!   * **DEVICES section label** — shown when adapter is on.
//!   * **Flat device rows** — icon + alias + battery % + connected
//!     check accent.  Row click → connect/disconnect (or pair if
//!     unpaired).  Compact Forget / Trust inline buttons.
//!
//! State is read from `bluetooth_service()` (wayle-bluetooth over
//! D-Bus).  Async actions are dispatched with `tokio::spawn`.
//! Discovery starts/stops on `ParentRevealChanged(true/false)`.

use crate::common_widgets::split_button::Variant;
use crate::menus::kit;
use mshell_common::WatcherToken;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{BluetoothDevice, ConfigStoreFields};
use mshell_config::schema::menu_widgets::MenuWidget;
use mshell_services::bluetooth_service;
use mshell_utils::audio_prefs::lock_prefs;
use mshell_utils::bluetooth::{
    get_bluetooth_device_icon, spawn_bluetooth_device_battery_watcher,
    spawn_bluetooth_device_watcher, spawn_bluetooth_devices_watcher,
    spawn_bluetooth_enabled_watcher,
};
use reactive_graph::traits::GetUntracked;
use relm4::gtk::glib;
use relm4::gtk::prelude::{BoxExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, RelmWidgetExt, gtk};
use std::collections::HashMap;
use std::sync::Arc;
use wayle_bluetooth::core::device::Device;

#[derive(Debug)]
pub(crate) struct BluetoothMenuWidgetModel {
    available: bool,
    enabled: bool,
    devices: Vec<Arc<Device>>,
    /// Cancels the previous per-device battery/state watchers when the
    /// device list changes.
    device_watcher_token: WatcherToken,
    /// Addresses with a connect/disconnect in flight → spinner on the row
    /// (§16 loading). Maps address → the connected state we're waiting for,
    /// so the spinner clears exactly when the op settles.
    busy: HashMap<String, bool>,
    /// MACs (uppercased) configured for login auto-connect — drives the
    /// ★ pin on each row. Snapshotted from config, refreshed on edits.
    autoconnect_macs: Vec<String>,
    /// Whether this per-monitor menu is currently revealed. The device
    /// list is only rebuilt while revealed; a state change (BlueZ battery
    /// drip, connect/disconnect) arriving while hidden is ignored until
    /// the next reveal rebuilds from current state — like notifications.rs.
    revealed: bool,
}

#[derive(Debug)]
pub(crate) enum BluetoothMenuWidgetInput {
    /// Sent by the frame when the Bluetooth menu surface is
    /// shown (`true`) or hidden (`false`). Drives discovery.
    ParentRevealChanged(bool),
    /// Internal: toggle power.
    SetEnabled(bool),
    /// Internal: connect or disconnect a device by address.
    ConnectToggle(String),
    /// Internal: pair an unpaired device.
    Pair(String),
    /// Internal: remove a paired device.
    Forget(String),
    /// Internal: flip the trusted flag.
    SetTrusted(String, bool),
    /// Internal: add/remove a device from the login auto-connect list
    /// (MAC, friendly name).
    TogglePin(String, String),
    /// Internal: assign the next free quick-connect number to a device, or
    /// clear its number if it already has one (MAC).
    ToggleNumber(String),
    /// Internal: re-read service state + rebuild list.
    RefreshState,
}

#[derive(Debug)]
pub(crate) enum BluetoothMenuWidgetOutput {}

pub(crate) struct BluetoothMenuWidgetInit {}

#[derive(Debug)]
pub(crate) enum BluetoothMenuWidgetCommandOutput {
    BluetoothStateChanged,
    BluetoothDevicesChanged,
    /// A device's battery / connected / paired / trusted property changed.
    DeviceStateChanged,
}

#[relm4::component(pub(crate))]
impl Component for BluetoothMenuWidgetModel {
    type CommandOutput = BluetoothMenuWidgetCommandOutput;
    type Input = BluetoothMenuWidgetInput;
    type Output = BluetoothMenuWidgetOutput;
    type Init = BluetoothMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: kit::GAP,

            #[template]
            kit::Header {
                #[template_child]
                icon { set_icon_name: Some("bluetooth-active-symbolic") },
                #[template_child]
                title { set_label: MenuWidget::Bluetooth.display_name() },
                #[template_child]
                status {
                    #[watch]
                    set_label: &model.status(),
                },
                #[template_child]
                toggle {
                    #[watch]
                    set_visible: model.available,
                    #[watch]
                    set_active: model.enabled,
                    connect_state_set[sender] => move |_, enabled| {
                        // Not when the switch only follows the adapter.
                        if bluetooth_service().is_some_and(|bt| bt.enabled.get() != enabled) {
                            sender.input(BluetoothMenuWidgetInput::SetEnabled(enabled));
                        }
                        glib::Propagation::Proceed
                    },
                },
            },

            #[template]
            kit::Note {
                #[watch]
                set_label: if !model.available {
                    "No Bluetooth adapter found."
                } else if !model.enabled {
                    "Turn Bluetooth on to see devices."
                } else {
                    "Looking for devices…"
                },
                #[watch]
                set_visible: !model.lists_devices(),
            },

            // Filled by `rebuild_device_list`: a section label over a card per group.
            #[name = "device_list_box"]
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: kit::GAP,
                #[watch]
                set_visible: model.lists_devices(),
            },
        }
    }

    fn init(
        _params: Self::Init,
        _root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let bt = bluetooth_service();

        spawn_bluetooth_enabled_watcher(&sender, || {
            BluetoothMenuWidgetCommandOutput::BluetoothStateChanged
        });
        spawn_bluetooth_devices_watcher(&sender, || {
            BluetoothMenuWidgetCommandOutput::BluetoothDevicesChanged
        });

        let mut model = BluetoothMenuWidgetModel {
            available: bt.as_ref().map(|b| b.available.get()).unwrap_or(false),
            enabled: bt.as_ref().map(|b| b.enabled.get()).unwrap_or(false),
            devices: bt.as_ref().map(|b| b.devices.get()).unwrap_or_default(),
            device_watcher_token: WatcherToken::new(),
            busy: HashMap::new(),
            autoconnect_macs: read_autoconnect_macs(),
            revealed: false,
        };

        let widgets = view_output!();

        // Subscribe to each device's battery + state so the rows repaint when
        // BlueZ fills the battery in (it arrives async after connect).
        model.spawn_device_watchers(&sender);

        ComponentParts { model, widgets }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            BluetoothMenuWidgetCommandOutput::BluetoothStateChanged
            | BluetoothMenuWidgetCommandOutput::BluetoothDevicesChanged => {
                let bt = bluetooth_service();
                self.available = bt.as_ref().map(|b| b.available.get()).unwrap_or(false);
                self.enabled = bt.as_ref().map(|b| b.enabled.get()).unwrap_or(false);
                self.devices = bt.as_ref().map(|b| b.devices.get()).unwrap_or_default();
                // Device set may have changed — re-subscribe per-device watchers.
                self.spawn_device_watchers(&sender);
                sender.input(BluetoothMenuWidgetInput::RefreshState);
            }
            // A device's battery/connected/etc. changed in place — repaint the
            // rows (same Arcs, fresh property values via .get()).
            BluetoothMenuWidgetCommandOutput::DeviceStateChanged => {
                sender.input(BluetoothMenuWidgetInput::RefreshState);
            }
        }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            // ── Power ────────────────────────────────────────────
            BluetoothMenuWidgetInput::SetEnabled(enabled) => {
                if let Some(bt) = bluetooth_service() {
                    if enabled {
                        tokio::spawn(async move {
                            let _ = bt.enable().await;
                        });
                    } else {
                        tokio::spawn(async move {
                            let _ = bt.disable().await;
                        });
                    }
                }
            }

            // ── Connect / disconnect ─────────────────────────────
            BluetoothMenuWidgetInput::ConnectToggle(address) => {
                if let Some(device) = self.find_device(&address) {
                    let was_connected = device.connected.get();
                    // Spinner until the device reports the flipped state.
                    self.busy.insert(address.clone(), !was_connected);
                    if was_connected {
                        tokio::spawn(async move {
                            let _ = device.disconnect().await;
                        });
                    } else {
                        // First successful connect claims a quick-connect
                        // number automatically, same as pairing a device
                        // gives it a name — the user can clear/reassign it
                        // afterwards from the badge next to the row.
                        tokio::spawn(async move {
                            if device.connect().await.is_ok() {
                                let mut prefs = lock_prefs();
                                if prefs.bt_number(&address).is_none() {
                                    let next = prefs.next_free_bt_number();
                                    prefs.set_bt_number(&address, Some(next));
                                }
                            }
                        });
                    }
                }
            }

            // ── Pair ─────────────────────────────────────────────
            BluetoothMenuWidgetInput::Pair(address) => {
                if let Some(device) = self.find_device(&address) {
                    tokio::spawn(async move {
                        let _ = device.pair().await;
                    });
                }
            }

            // ── Forget ───────────────────────────────────────────
            BluetoothMenuWidgetInput::Forget(address) => {
                if let Some(device) = self.find_device(&address) {
                    tokio::spawn(async move {
                        let _ = device.forget().await;
                    });
                }
            }

            // ── Trust ────────────────────────────────────────────
            BluetoothMenuWidgetInput::SetTrusted(address, trusted) => {
                if let Some(device) = self.find_device(&address) {
                    tokio::spawn(async move {
                        let _ = device.set_trusted(trusted).await;
                    });
                }
            }

            // ── Discovery routing (frame drives this) ────────────
            BluetoothMenuWidgetInput::ParentRevealChanged(revealed) => {
                self.revealed = revealed;
                if let Some(bt) = bluetooth_service() {
                    if revealed {
                        tokio::spawn(async move {
                            let _ = bt.start_discovery().await;
                        });
                    } else {
                        tokio::spawn(async move {
                            let _ = bt.stop_discovery().await;
                        });
                    }
                }
            }

            // ── Auto-connect pin ─────────────────────────────────
            BluetoothMenuWidgetInput::TogglePin(mac, name) => {
                toggle_autoconnect(&mac, &name);
                self.autoconnect_macs = read_autoconnect_macs();
            }

            // ── Quick-connect number ─────────────────────────────
            BluetoothMenuWidgetInput::ToggleNumber(mac) => {
                let mut prefs = lock_prefs();
                if prefs.bt_number(&mac).is_some() {
                    prefs.set_bt_number(&mac, None);
                } else {
                    let next = prefs.next_free_bt_number();
                    prefs.set_bt_number(&mac, Some(next));
                }
            }

            // ── State refresh (fired by update_cmd) ──────────────
            BluetoothMenuWidgetInput::RefreshState => {
                // Clear the spinner for any device that has reached the
                // state we were waiting for (or vanished from the list).
                let devices = &self.devices;
                self.busy.retain(|addr, want| {
                    matches!(
                        devices.iter().find(|d| d.address.get() == *addr),
                        Some(d) if d.connected.get() != *want
                    )
                });
            }
        }

        // Rebuild the device list only while revealed; a change arriving
        // while hidden (BlueZ battery drip, connect/disconnect) is picked
        // up by the rebuild that runs when ParentRevealChanged(true) next
        // sets `revealed`. Avoids rebuilding all rows on every property
        // update for a closed menu, per monitor.
        if self.revealed {
            Self::rebuild_device_list(
                &widgets.device_list_box,
                &self.devices,
                &self.busy,
                &self.autoconnect_macs,
                &sender,
            );
        }

        self.update_view(widgets, sender);
    }
}

impl BluetoothMenuWidgetModel {
    /// (Re)subscribe to every current device's battery + paired/connected/
    /// trusted properties, cancelling the previous round. BlueZ populates a
    /// device's battery asynchronously after it connects, so without these
    /// per-device watchers the list (rebuilt only on device-LIST changes)
    /// never repaints to show the battery %.
    fn spawn_device_watchers(&mut self, sender: &ComponentSender<Self>) {
        let token = self.device_watcher_token.reset();
        for device in &self.devices {
            spawn_bluetooth_device_battery_watcher(device, token.clone(), sender, || {
                BluetoothMenuWidgetCommandOutput::DeviceStateChanged
            });
            spawn_bluetooth_device_watcher(device, token.clone(), sender, || {
                BluetoothMenuWidgetCommandOutput::DeviceStateChanged
            });
        }
    }

    fn find_device(&self, address: &str) -> Option<Arc<Device>> {
        self.devices
            .iter()
            .find(|d| d.address.get() == address)
            .cloned()
    }

    /// What the header says under the title.
    fn status(&self) -> String {
        if !self.available {
            return "Not available".to_string();
        }
        if !self.enabled {
            return "Off".to_string();
        }
        let connected: Vec<String> = self
            .devices
            .iter()
            .filter(|d| d.connected.get())
            .map(|d| d.alias.get())
            .collect();
        match connected.as_slice() {
            [] => "On · nothing connected".to_string(),
            [one] => one.clone(),
            many => format!("{} devices connected", many.len()),
        }
    }

    fn lists_devices(&self) -> bool {
        self.available && self.enabled && !self.devices.is_empty()
    }

    /// Rebuild the device list. Full-wipe + repopulate; the list is short
    /// (< ~20 entries) so this is fine without a factory.
    ///
    /// Devices are split into **Paired** and **Available**, a section each, the
    /// way the Settings page does. Connected devices come first in Paired.
    fn rebuild_device_list(
        list_box: &gtk::Box,
        devices: &[Arc<Device>],
        busy: &HashMap<String, bool>,
        autoconnect_macs: &[String],
        sender: &ComponentSender<BluetoothMenuWidgetModel>,
    ) {
        kit::clear(list_box);
        let (mut paired, mut available): (Vec<_>, Vec<_>) =
            devices.iter().partition(|d| d.paired.get());
        paired.sort_by_key(|d| (!d.connected.get(), d.alias.get()));
        available.sort_by_key(|d| d.alias.get());

        for (name, group) in [("Paired", paired), ("Available", available)] {
            if group.is_empty() {
                continue;
            }
            let list = kit::list();
            for device in group {
                list.append(&Self::build_device_row(
                    device,
                    busy,
                    autoconnect_macs,
                    sender,
                ));
            }
            list_box.append(&kit::section(name));
            list_box.append(&list);
        }
    }

    /// One device. The row itself connects (or pairs); what is done rarely
    /// (trust, forget) is behind the "⋯".
    fn build_device_row(
        device: &Arc<Device>,
        busy: &HashMap<String, bool>,
        autoconnect_macs: &[String],
        sender: &ComponentSender<BluetoothMenuWidgetModel>,
    ) -> gtk::Box {
        use relm4::gtk::prelude::*;

        let address = device.address.get();
        let alias = device.alias.get();
        let connected = device.connected.get();
        let paired = device.paired.get();
        let trusted = device.trusted.get();
        let in_flight = busy.contains_key(&address);

        let detail = match (connected, device.battery_percentage.get()) {
            (true, Some(pct)) => format!("Connected · {pct}% battery"),
            (true, None) => "Connected".to_string(),
            (false, _) if in_flight => "Connecting…".to_string(),
            (false, _) => String::new(),
        };
        let content = kit::row(&get_bluetooth_device_icon(device.clone()), &alias, &detail);
        if in_flight {
            let spinner = gtk::Spinner::new();
            spinner.set_valign(gtk::Align::Center);
            spinner.start();
            content.append(&spinner);
        }

        let main = kit::row_button(&content);
        main.add_css_class("ok-row-main");
        main.set_hexpand(true);
        main.set_tooltip_text(Some(match (paired, connected) {
            (true, true) => "Disconnect",
            (true, false) => "Connect",
            (false, _) => "Pair",
        }));
        let (s, addr) = (sender.clone(), address.clone());
        main.connect_clicked(move |_| {
            s.input(if paired {
                BluetoothMenuWidgetInput::ConnectToggle(addr.clone())
            } else {
                BluetoothMenuWidgetInput::Pair(addr.clone())
            });
        });

        let row = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        row.add_css_class("ok-row-split");
        row.append(&main);
        kit::mark_active(&row, &content, connected);
        if !paired {
            return row;
        }

        // Assigned on the first successful connect; a click takes it back.
        if let Some(number) = lock_prefs().bt_number(&address) {
            let badge = gtk::Button::with_label(&format!("#{number}"));
            badge.set_css_classes(&["ok-button-flat", "ok-button-small"]);
            badge.set_valign(gtk::Align::Center);
            badge.set_tooltip_text(Some(&format!("Quick-connect #{number}. Click to remove")));
            let (s, addr) = (sender.clone(), address.clone());
            badge.connect_clicked(move |_| {
                s.input(BluetoothMenuWidgetInput::ToggleNumber(addr.clone()));
            });
            row.append(&badge);
        }

        let pinned = autoconnect_macs.contains(&address.to_ascii_uppercase());
        let (icon, name) = if pinned {
            ("starred-symbolic", "Connects at login. Click to stop")
        } else {
            ("non-starred-symbolic", "Connect this device at login")
        };
        let pin = gtk::Button::from_icon_name(icon);
        pin.add_css_class("ok-icon-button");
        pin.set_class_active("pinned", pinned);
        pin.set_valign(gtk::Align::Center);
        mshell_common::a11y::name(&pin, name);
        let (s, addr, alias_p) = (sender.clone(), address.clone(), alias.clone());
        pin.connect_clicked(move |_| {
            s.input(BluetoothMenuWidgetInput::TogglePin(
                addr.clone(),
                alias_p.clone(),
            ));
        });
        row.append(&pin);

        let (s, addr) = (sender.clone(), address.clone());
        let trust = Variant::new(if trusted { "Untrust" } else { "Trust" }, move || {
            s.input(BluetoothMenuWidgetInput::SetTrusted(addr.clone(), !trusted));
        });
        let s = sender.clone();
        let forget = Variant::new("Forget", move || {
            s.input(BluetoothMenuWidgetInput::Forget(address.clone()));
        });
        row.append(&kit::more(
            &format!("More for {alias}"),
            vec![trust, forget.dangerous()],
        ));
        row
    }
}

/// Uppercased MACs currently configured for login auto-connect.
fn read_autoconnect_macs() -> Vec<String> {
    config_manager()
        .config()
        .bluetooth()
        .get_untracked()
        .devices
        .iter()
        .map(|d| d.mac.trim().to_ascii_uppercase())
        .collect()
}

/// Add the device to the auto-connect list, or remove it if already there.
/// Matching is by MAC (case-insensitive); `name` seeds a new entry's label.
fn toggle_autoconnect(mac: &str, name: &str) {
    let mac = mac.trim().to_string();
    let name = name.trim().to_string();
    config_manager().update_config(move |c| {
        if let Some(pos) = c
            .bluetooth
            .devices
            .iter()
            .position(|d| d.mac.eq_ignore_ascii_case(&mac))
        {
            c.bluetooth.devices.remove(pos);
        } else {
            c.bluetooth.devices.push(BluetoothDevice {
                mac: mac.clone(),
                name: name.clone(),
            });
        }
    });
}
