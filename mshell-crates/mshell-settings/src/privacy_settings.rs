//! Settings → Privacy page.
//!
//! Sections:
//!   * **Location Services** — geoclue toggle (pkexec mask/unmask).
//!     Insensitive + note when geoclue is not installed.
//!   * **Active Sensors** — read-only mic + camera indicators.
//!     Mic: subscribes `audio_service().recording_streams` via `watch!`.
//!     Camera: 3 s `fuser /dev/video*` poll while the page is visible.
//!   * **Screen Lock** — one-line summary of idle lock state + deep
//!     link to Settings → Widgets → Lock.
//!
//! Attachment points for future tasks:
//!   // File History — Task 5
//!   // App Permissions — Task 6

use mshell_common::scoped_effects::EffectScope;
use mshell_common::watch;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{ConfigStoreFields, IdleStoreFields, PrivacyConfigStoreFields};
use mshell_launcher::notify;
use mshell_services::audio_service;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::glib;
use relm4::gtk::prelude::{BoxExt, ButtonExt, OrientableExt, RecentManagerExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::time::Duration;

use crate::sys;

const CAMERA_POLL_INTERVAL: Duration = Duration::from_secs(3);

// ── Model ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub(crate) struct PrivacySettingsModel {
    // Location Services (geoclue)
    location_installed: bool,
    location_enabled: bool,
    // Active sensors
    mic_apps: Vec<String>,
    camera_in_use: bool,
    // Screen lock summary
    lock_enabled: bool,
    lock_timeout: u32,
    // File History
    remember_recent: bool,
    // App Permissions (flatpak portal)
    flatpak_available: bool,
    perms: Vec<sys::permissions::PermEntry>,
    // EffectScope keeps config-watcher effects alive for the lifetime
    // of this component.
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum PrivacySettingsInput {
    /// Async result from `sys::geoclue::status()` on init.
    GeoclueStatus(bool, bool),
    /// User toggled the Location Services switch.
    SetLocation(bool),
    // Mic watch result (driven via command channel).
    // Camera poll result (driven via command channel).
    /// User toggled "Remember recently-used files".
    SetRememberRecent(bool),
    /// Config reactive effect — mirrors `privacy.remember_recent` into model.
    RememberRecentEffect(bool),
    /// User clicked "Clear History".
    ClearRecent,
    /// Flatpak CLI presence result.
    PermsAvailability(bool),
    /// Loaded portal permission entries.
    PermsLoaded(Vec<sys::permissions::PermEntry>),
    /// User clicked Revoke for (table, object, app).
    RevokePerm(String, String, String),
    /// Re-query flatpak permissions (after revoke or on re-map).
    ReloadPerms,
}

#[derive(Debug)]
pub(crate) enum PrivacySettingsOutput {}

pub(crate) struct PrivacySettingsInit {}

#[derive(Debug)]
pub(crate) enum PrivacySettingsCommandOutput {
    MicChanged(Vec<String>),
    CameraChanged(bool),
    /// Camera poll loop exited (shutdown).
    #[allow(dead_code)]
    CameraLoopDone,
}

// ── Component ─────────────────────────────────────────────────────────────────

#[relm4::component(pub)]
impl Component for PrivacySettingsModel {
    type CommandOutput = PrivacySettingsCommandOutput;
    type Input = PrivacySettingsInput;
    type Output = PrivacySettingsOutput;
    type Init = PrivacySettingsInit;

    view! {
        #[root]
        gtk::ScrolledWindow {
            set_vscrollbar_policy: gtk::PolicyType::Automatic,
            set_hscrollbar_policy: gtk::PolicyType::Never,
            set_propagate_natural_height: false,
            set_propagate_natural_width: false,
            set_hexpand: true,
            set_vexpand: true,

            gtk::Box {
                add_css_class: "settings-page",
                set_orientation: gtk::Orientation::Vertical,
                set_hexpand: true,
                set_spacing: 16,

                // ── Hero ──────────────────────────────────────────
                gtk::Box {
                    add_css_class: "settings-hero",
                    set_orientation: gtk::Orientation::Horizontal,
                    set_halign: gtk::Align::Start,
                    set_spacing: 16,
                    gtk::Image {
                        add_css_class: "settings-hero-icon",
                        set_icon_name: Some("security-high-symbolic"),
                        set_valign: gtk::Align::Center,
                    },
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_valign: gtk::Align::Center,
                        gtk::Label {
                            add_css_class: "settings-hero-title",
                            set_label: "Privacy",
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            add_css_class: "settings-hero-subtitle",
                            set_label: "Location services, microphone and camera usage, and screen lock.",
                            set_halign: gtk::Align::Start,
                            set_xalign: 0.0,
                            set_wrap: true,
                        },
                    },
                },

                // ── Location Services ─────────────────────────────
                gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: "Location Services",
                    set_halign: gtk::Align::Start,
                },

                // geoclue not-installed banner
                gtk::Box {
                    add_css_class: "privacy-location-missing",
                    set_orientation: gtk::Orientation::Horizontal,
                    set_spacing: 8,
                    set_halign: gtk::Align::Start,
                    #[watch]
                    set_visible: !model.location_installed,

                    gtk::Image {
                        set_icon_name: Some("dialog-information-symbolic"),
                        set_valign: gtk::Align::Center,
                    },
                    gtk::Label {
                        add_css_class: "label-small",
                        set_label: "geoclue is not installed — location services unavailable.",
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                    },
                },

                gtk::Box {
                    add_css_class: "boxed-list",
                    set_orientation: gtk::Orientation::Vertical,
                    #[watch]
                    set_visible: model.location_installed,

                    gtk::Box {
                        add_css_class: "action-row",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 20,
                        #[watch]
                        set_visible: model.location_installed,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,
                            set_hexpand: true,
                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_halign: gtk::Align::Start,
                                set_label: "Enabled",
                                set_hexpand: true,
                            },
                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_label: "Controls the system geoclue location provider.",
                                set_hexpand: true,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::Switch {
                            set_valign: gtk::Align::Center,
                            #[watch]
                            #[block_signal(location_toggle_handler)]
                            set_active: model.location_enabled,
                            #[watch]
                            set_sensitive: model.location_installed,
                            connect_state_set[sender] => move |_, on| {
                                sender.input(PrivacySettingsInput::SetLocation(on));
                                glib::Propagation::Proceed
                            } @location_toggle_handler,
                        },
                    },
                },

                // ── Active Sensors ────────────────────────────────
                gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: "Active Sensors",
                    set_halign: gtk::Align::Start,
                },

                gtk::Box {
                    add_css_class: "boxed-list",
                    set_orientation: gtk::Orientation::Vertical,

                    // Microphone row
                    gtk::Box {
                        add_css_class: "action-row",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 12,

                        gtk::Image {
                            set_icon_name: Some("microphone-sensitivity-high-symbolic"),
                            set_valign: gtk::Align::Center,
                        },
                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,
                            set_hexpand: true,

                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_label: "Microphone",
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                #[watch]
                                set_label: &mic_status_label(&model.mic_apps),
                            },
                        },
                    },

                    // Camera row
                    gtk::Box {
                        add_css_class: "action-row",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 12,

                        gtk::Image {
                            set_icon_name: Some("camera-video-symbolic"),
                            set_valign: gtk::Align::Center,
                        },
                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,
                            set_hexpand: true,

                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_label: "Camera",
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                #[watch]
                                set_label: if model.camera_in_use { "In use" } else { "Not in use" },
                            },
                        },
                    },
                },

                // ── Screen Lock ───────────────────────────────────
                gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: "Screen Lock",
                    set_halign: gtk::Align::Start,
                },

                gtk::Box {
                    add_css_class: "boxed-list",
                    set_orientation: gtk::Orientation::Vertical,

                    gtk::Box {
                        add_css_class: "action-row",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 20,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_hexpand: true,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_halign: gtk::Align::Start,
                                set_label: "Automatic lock",
                            },
                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                #[watch]
                                set_label: &lock_summary(model.lock_enabled, model.lock_timeout),
                            },
                        },

                        gtk::Button {
                            add_css_class: "ok-button-surface",
                            set_label: "Open Lock settings",
                            set_valign: gtk::Align::Center,
                            connect_clicked[sender] => move |_| {
                                let _ = sender.clone();
                                crate::open_settings_at_section("widgets/lock");
                            },
                        },
                    },
                },

                // ── File History ──────────────────────────────────
                gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: "File History",
                    set_halign: gtk::Align::Start,
                },

                // Remember recently-used files row
                gtk::Box {
                    add_css_class: "boxed-list",
                    set_orientation: gtk::Orientation::Vertical,

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/privacy/remember_recent",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 20,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,
                            set_hexpand: true,
                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_halign: gtk::Align::Start,
                                set_label: "Remember recently-used files",
                                set_hexpand: true,
                            },
                        },

                        gtk::Switch {
                            set_valign: gtk::Align::Center,
                            #[watch]
                            #[block_signal(remember_handler)]
                            set_active: model.remember_recent,
                            connect_state_set[sender] => move |_, on| {
                                sender.input(PrivacySettingsInput::SetRememberRecent(on));
                                glib::Propagation::Proceed
                            } @remember_handler,
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 20,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_valign: gtk::Align::Center,
                            set_hexpand: true,
                            gtk::Label {
                                add_css_class: "label-medium-bold",
                                set_halign: gtk::Align::Start,
                                set_label: "Clear the list",
                            },
                            gtk::Label {
                                add_css_class: "label-small",
                                set_halign: gtk::Align::Start,
                                set_label: "Applies at once. Apps that ignore the setting above may still add entries.",
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::Button {
                            add_css_class: "ok-button-error",
                            set_label: "Clear History",
                            set_valign: gtk::Align::Center,
                            connect_clicked[sender] => move |_| {
                                sender.input(PrivacySettingsInput::ClearRecent);
                            },
                        },
                    },
                },

                // ── App Permissions ───────────────────────────────
                gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: "App Permissions",
                    set_halign: gtk::Align::Start,
                },

                // Rebuilt dynamically in update_with_view
                #[name = "perms_box"]
                gtk::Box {
                    add_css_class: "boxed-list",
                    set_orientation: gtk::Orientation::Vertical,
                },
            }
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        // ── Config reactive effects ──────────────────────────────────
        let mut effects = EffectScope::new();
        {
            let s = sender.clone();
            effects.push(move |_| {
                let v = config_manager().config().privacy().remember_recent().get();
                s.input(PrivacySettingsInput::RememberRecentEffect(v));
            });
        }

        // ── Geoclue status (async, fires GeoclueStatus) ────────────
        {
            let s = sender.clone();
            glib::spawn_future_local(async move {
                let (installed, enabled) = sys::geoclue::status().await;
                s.input(PrivacySettingsInput::GeoclueStatus(installed, enabled));
            });
        }

        // ── Mic watcher ─────────────────────────────────────────────
        // Copy the bar widget's `watch!` pattern exactly.
        if let Some(audio) = audio_service() {
            let recording_streams = audio.recording_streams.clone();
            watch!(sender, [recording_streams.watch()], |out| {
                let snapshot: Vec<String> = recording_streams
                    .get()
                    .iter()
                    .map(|s| s.application_name.get().unwrap_or_else(|| s.name.get()))
                    .collect();
                let _ = out.send(PrivacySettingsCommandOutput::MicChanged(snapshot));
            });
        }

        // Prime mic state synchronously (same as bar widget).
        let initial_mic: Vec<String> = audio_service()
            .map(|a| a.recording_streams.get())
            .unwrap_or_default()
            .iter()
            .map(|s| s.application_name.get().unwrap_or_else(|| s.name.get()))
            .collect();

        // ── Camera poll (start on map, stop on unmap) ────────────────
        // We use a glib SourceId approach: start a periodic idle that polls
        // `fuser` every 3 s while the page is visible. On unmap we stop the
        // poll so we don't waste cycles when the page is hidden.
        // The `sender.command` approach (as in the bar widget) runs
        // forever while the component lives; for a settings page we gate
        // on visibility instead.
        {
            use std::sync::{
                Arc,
                atomic::{AtomicBool, Ordering},
            };
            let active = Arc::new(AtomicBool::new(false));
            let active_map = active.clone();
            let active_unmap = active.clone();
            let sender_poll = sender.clone();

            // On map: mark active, kick off the poll loop; re-purge if needed;
            // also reload flatpak portal permissions.
            root.connect_map(move |_| {
                // Best-effort re-purge recent files if the setting is off.
                if !config_manager()
                    .config()
                    .privacy()
                    .remember_recent()
                    .get_untracked()
                {
                    gtk::RecentManager::default().purge_items().ok();
                }

                active_map.store(true, Ordering::Relaxed);
                let active_loop = active_map.clone();
                let sender_loop = sender_poll.clone();
                glib::spawn_future_local(async move {
                    loop {
                        if !active_loop.load(Ordering::Relaxed) {
                            break;
                        }
                        let in_use = camera_in_use().await;
                        let _ = sender_loop
                            .command_sender()
                            .send(PrivacySettingsCommandOutput::CameraChanged(in_use));
                        // Sleep for the poll interval, but check active periodically
                        let mut elapsed = 0u64;
                        while elapsed < CAMERA_POLL_INTERVAL.as_millis() as u64 {
                            glib::timeout_future(Duration::from_millis(200)).await;
                            elapsed += 200;
                            if !active_loop.load(Ordering::Relaxed) {
                                return;
                            }
                        }
                    }
                });

                // Load flatpak portal permissions while this page is visible.
                let s = sender_poll.clone();
                glib::spawn_future_local(async move {
                    if sys::permissions::available().await {
                        s.input(PrivacySettingsInput::PermsAvailability(true));
                        match sys::permissions::list().await {
                            Ok(v) => s.input(PrivacySettingsInput::PermsLoaded(v)),
                            Err(e) => notify::toast("Privacy", &e),
                        }
                    } else {
                        s.input(PrivacySettingsInput::PermsAvailability(false));
                    }
                });
            });

            // On unmap: mark inactive (the loop above will exit on next iteration)
            root.connect_unmap(move |_| {
                active_unmap.store(false, Ordering::Relaxed);
            });
        }

        // Read lock state from config
        let lock_enabled = config_manager()
            .config()
            .idle()
            .lock_enabled()
            .get_untracked();
        let lock_timeout = config_manager()
            .config()
            .idle()
            .lock_timeout_minutes()
            .get_untracked();

        // Read remember_recent from config
        let remember_recent = config_manager()
            .config()
            .privacy()
            .remember_recent()
            .get_untracked();

        let model = PrivacySettingsModel {
            location_installed: false,
            location_enabled: false,
            mic_apps: initial_mic,
            camera_in_use: false,
            lock_enabled,
            lock_timeout,
            remember_recent,
            flatpak_available: false,
            perms: Vec::new(),
            _effects: effects,
        };

        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            PrivacySettingsCommandOutput::MicChanged(apps) => {
                self.mic_apps = apps;
            }
            PrivacySettingsCommandOutput::CameraChanged(in_use) => {
                self.camera_in_use = in_use;
            }
            PrivacySettingsCommandOutput::CameraLoopDone => {}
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
            PrivacySettingsInput::GeoclueStatus(installed, enabled) => {
                self.location_installed = installed;
                self.location_enabled = enabled;
            }
            PrivacySettingsInput::SetLocation(on) => {
                let s = sender.clone();
                glib::spawn_future_local(async move {
                    if let Err(e) = sys::geoclue::set_enabled(on).await {
                        notify::toast("Privacy", &e);
                    }
                    // Re-query to reflect actual state (in case pkexec was denied)
                    let (installed, enabled) = sys::geoclue::status().await;
                    s.input(PrivacySettingsInput::GeoclueStatus(installed, enabled));
                });
            }
            PrivacySettingsInput::SetRememberRecent(v) => {
                config_manager().update_config(|c| c.privacy.remember_recent = v);
                if !v {
                    gtk::RecentManager::default().purge_items().ok();
                }
            }
            PrivacySettingsInput::RememberRecentEffect(v) => {
                self.remember_recent = v;
            }
            PrivacySettingsInput::ClearRecent => {
                let _ = gtk::RecentManager::default().purge_items();
                notify::toast("Privacy", "Recent files cleared");
            }
            PrivacySettingsInput::PermsAvailability(b) => {
                self.flatpak_available = b;
            }
            PrivacySettingsInput::PermsLoaded(v) => {
                self.perms = v
                    .into_iter()
                    .filter(|e| {
                        matches!(
                            e.table.as_str(),
                            "devices" | "location" | "screencast" | "screenshot"
                        )
                    })
                    .collect();
            }
            PrivacySettingsInput::RevokePerm(table, object, app) => {
                let s = sender.clone();
                glib::spawn_future_local(async move {
                    match sys::permissions::revoke(&table, &object, &app).await {
                        Ok(()) => s.input(PrivacySettingsInput::ReloadPerms),
                        Err(e) => notify::toast("Privacy", &e),
                    }
                });
            }
            PrivacySettingsInput::ReloadPerms => {
                let s = sender.clone();
                glib::spawn_future_local(async move {
                    if sys::permissions::available().await {
                        s.input(PrivacySettingsInput::PermsAvailability(true));
                        match sys::permissions::list().await {
                            Ok(v) => s.input(PrivacySettingsInput::PermsLoaded(v)),
                            Err(e) => notify::toast("Privacy", &e),
                        }
                    } else {
                        s.input(PrivacySettingsInput::PermsAvailability(false));
                    }
                });
            }
        }

        // Rebuild the App Permissions box from current model state.
        rebuild_perms_box(
            &widgets.perms_box,
            self.flatpak_available,
            &self.perms,
            &sender,
        );

        self.update_view(widgets, sender);
    }
}

// ── View helpers ──────────────────────────────────────────────────────────────

fn mic_status_label(apps: &[String]) -> String {
    if apps.is_empty() {
        "Not in use".to_string()
    } else if apps.len() == 1 {
        format!("In use by {}", apps[0])
    } else {
        format!("In use by {} apps ({})", apps.len(), apps.join(", "))
    }
}

fn lock_summary(enabled: bool, timeout_minutes: u32) -> String {
    if enabled {
        format!(
            "Screen locks after {} minute{} idle",
            timeout_minutes,
            if timeout_minutes == 1 { "" } else { "s" }
        )
    } else {
        "Automatic screen lock is off".to_string()
    }
}

// ── App Permissions rebuild ───────────────────────────────────────────────────

/// Rebuild the `perms_box` from the current model state.
///
/// Called on every `update_with_view` so the list stays in sync.
/// Short lists (< 50 entries) make a full rebuild on each change affordable.
fn rebuild_perms_box(
    perms_box: &gtk::Box,
    flatpak_available: bool,
    perms: &[sys::permissions::PermEntry],
    sender: &ComponentSender<PrivacySettingsModel>,
) {
    use relm4::gtk::prelude::*;

    // Clear existing children.
    while let Some(child) = perms_box.first_child() {
        perms_box.remove(&child);
    }

    if !flatpak_available {
        perms_box.append(&crate::row::empty(
            "flatpak is not installed: portal permissions unavailable.",
        ));
        return;
    }

    if perms.is_empty() {
        perms_box.append(&crate::row::empty("No app permissions recorded."));
        return;
    }

    for entry in perms {
        // Row: horizontal box with text labels on the left, Revoke button on the right.
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        row.add_css_class("action-row");

        // Text column
        let text_col = gtk::Box::new(gtk::Orientation::Vertical, 2);
        text_col.set_hexpand(true);
        text_col.set_valign(gtk::Align::Center);

        // The portal has no name for a program that isn't a Flatpak.
        let app_label = gtk::Label::new(Some(if entry.app.is_empty() {
            "Apps outside Flatpak"
        } else {
            &entry.app
        }));
        app_label.add_css_class("label-medium-bold");
        app_label.set_halign(gtk::Align::Start);

        let detail_label = gtk::Label::new(Some(&format!(
            "{} · {} · {}",
            entry.table, entry.object, entry.perms
        )));
        detail_label.add_css_class("label-small");
        detail_label.set_halign(gtk::Align::Start);
        detail_label.set_xalign(0.0);
        detail_label.set_wrap(true);

        text_col.append(&app_label);
        text_col.append(&detail_label);
        row.append(&text_col);

        // Revoke button
        let revoke_btn = gtk::Button::with_label("Revoke");
        revoke_btn.add_css_class("ok-button-error");
        revoke_btn.set_valign(gtk::Align::Center);

        let table = entry.table.clone();
        let object = entry.object.clone();
        let app = entry.app.clone();
        let s = sender.clone();
        revoke_btn.connect_clicked(move |_| {
            s.input(PrivacySettingsInput::RevokePerm(
                table.clone(),
                object.clone(),
                app.clone(),
            ));
        });

        row.append(&revoke_btn);
        perms_box.append(&row);
    }
}

// ── Camera probe ──────────────────────────────────────────────────────────────
//
// Same implementation as the privacy bar widget: glob `/dev/video*` ourselves,
// then call `fuser` — exit 0 means at least one process holds a device open.
async fn camera_in_use() -> bool {
    let Ok(entries) = std::fs::read_dir("/dev") else {
        return false;
    };
    let mut devices: Vec<std::path::PathBuf> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name();
            let s = name.to_string_lossy();
            if s.starts_with("video") && s.chars().skip(5).all(|c| c.is_ascii_digit()) {
                Some(e.path())
            } else {
                None
            }
        })
        .collect();
    if devices.is_empty() {
        return false;
    }
    devices.sort();

    let res = tokio::process::Command::new("fuser")
        .args(devices.iter().map(|p| p.as_os_str()))
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .await;
    matches!(res, Ok(s) if s.success())
}
