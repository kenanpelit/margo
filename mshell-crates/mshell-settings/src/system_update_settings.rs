//! Settings → Widgets → System Updates.
//!
//! The system-update widget's own page: menu size/position on top,
//! then the behaviour knobs — how often to re-check (in hours) and the
//! per-source toggles (official repo / AUR / Flatpak). Writes flow to
//! `config.menus.system_update_menu` (size) and
//! `config.bars.widgets.system_update` (cadence + sources). The
//! check interval is stored in minutes; the spin here edits whole
//! hours (the widget only re-probes once per interval, persisting the
//! last check across restarts).

use mshell_common::scoped_effects::EffectScope;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{
    BarWidgetsStoreFields, BarsStoreFields, ConfigStoreFields, SystemUpdateBackend,
    SystemUpdateBarWidgetStoreFields, SystemUpdateMode,
};
use mshell_config::schema::position::Position;
use reactive_graph::traits::{Get, GetUntracked};
use relm4::gtk::glib;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub(crate) struct SystemUpdateSettingsModel {
    position_model: gtk::StringList,
    hidden: Vec<String>,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum SystemUpdateSettingsInput {
    // Menu surface size / position (config.menus.system_update_menu).
    SetPosition(u32),
    SetMinWidth(i32),
    SetMaxHeight(i32),
    // Behaviour (config.bars.widgets.system_update).
    SetIntervalHours(i32),
    SetCheckRepo(bool),
    SetCheckAur(bool),
    SetCheckFlatpak(bool),
    SetCheckNews(bool),
    SetUpdateMode(u32),
    SetCheckAudit(bool),
    SetBackend(u32),
    Unhide(String),
    HiddenChanged(Vec<String>),
}

#[derive(Debug)]
pub(crate) enum SystemUpdateSettingsOutput {}

pub(crate) struct SystemUpdateSettingsInit {}

#[derive(Debug)]
pub(crate) enum SystemUpdateSettingsCommandOutput {}

#[relm4::component(pub(crate))]
impl Component for SystemUpdateSettingsModel {
    type CommandOutput = SystemUpdateSettingsCommandOutput;
    type Input = SystemUpdateSettingsInput;
    type Output = SystemUpdateSettingsOutput;
    type Init = SystemUpdateSettingsInit;

    view! {
        #[root]
        gtk::ScrolledWindow {
            set_vscrollbar_policy: gtk::PolicyType::Automatic,
            set_hscrollbar_policy: gtk::PolicyType::Never,
            set_hexpand: true,
            set_vexpand: true,

            #[name = "page_box"]
            gtk::Box {
                add_css_class: "settings-page",
                set_orientation: gtk::Orientation::Vertical,
                set_hexpand: true,
                set_spacing: 16,

                // Hero ─────────────────────────────────────────
                gtk::Box {
                    add_css_class: "settings-hero",
                    set_orientation: gtk::Orientation::Horizontal,
                    set_halign: gtk::Align::Start,
                    set_spacing: 16,
                    gtk::Image {
                        add_css_class: "settings-hero-icon",
                        set_icon_name: Some("software-update-available-symbolic"),
                        set_valign: gtk::Align::Center,
                    },
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_valign: gtk::Align::Center,
                        gtk::Label {
                            add_css_class: "settings-hero-title",
                            set_label: "System Updates",
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            add_css_class: "settings-hero-subtitle",
                            set_label: "Counts pending updates across the official \
                                        repos, AUR, and Flatpak. The check runs once \
                                        per interval and survives restarts — \
                                        right-click the pill to refresh immediately.",
                            set_halign: gtk::Align::Start,
                            set_xalign: 0.0,
                            set_wrap: true,
                        },
                    },
                },

                // Menu size / position ─────────────────────────
                gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: "Menu size & position",
                    set_halign: gtk::Align::Start,
                    set_margin_top: 12,
                },

                gtk::Box {
                    add_css_class: "boxed-list",
                    set_orientation: gtk::Orientation::Vertical,

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/menus/system_update_menu/position",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 12,
                        gtk::Label { set_label: "Position", set_hexpand: true, set_halign: gtk::Align::Start },
                        #[name = "pos_dd"]
                        gtk::DropDown {
                            set_valign: gtk::Align::Center,
                            set_model: Some(&model.position_model),
                            connect_selected_notify[sender] => move |d| {
                                sender.input(SystemUpdateSettingsInput::SetPosition(d.selected()));
                            },
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/menus/system_update_menu/minimum_width",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 12,
                        gtk::Label { set_label: "Width (px)", set_hexpand: true, set_halign: gtk::Align::Start },
                        #[name = "width_spin"]
                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_adjustment: &gtk::Adjustment::new(420.0, 280.0, 1200.0, 10.0, 50.0, 0.0),
                            set_digits: 0,
                            connect_value_changed[sender] => move |s| {
                                sender.input(SystemUpdateSettingsInput::SetMinWidth(s.value() as i32));
                            },
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/menus/system_update_menu/maximum_height",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 12,
                        gtk::Label { set_label: "Max height (px, 0 = no cap)", set_hexpand: true, set_halign: gtk::Align::Start },
                        #[name = "height_spin"]
                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_adjustment: &gtk::Adjustment::new(600.0, 0.0, 2000.0, 20.0, 100.0, 0.0),
                            set_digits: 0,
                            connect_value_changed[sender] => move |s| {
                                sender.input(SystemUpdateSettingsInput::SetMaxHeight(s.value() as i32));
                            },
                        },
                    },
                },

                gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: "Hidden packages",
                    set_halign: gtk::Align::Start,
                },
                gtk::Label {
                    add_css_class: "label-small",
                    add_css_class: "dim-label",
                    set_label: "Hidden from the count only — these packages still upgrade. Unhide them here even when no update is pending.",
                    set_wrap: true,
                    set_xalign: 0.0,
                },
                #[name = "hidden_list"]
                gtk::Box {
                    add_css_class: "boxed-list",
                    set_widget_name: "setting:/bars/widgets/system_update/hidden_packages",
                    set_orientation: gtk::Orientation::Vertical,
                },

                // Update checks ────────────────────────────────
                gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: "Update checks",
                    set_halign: gtk::Align::Start,
                    set_margin_top: 12,
                },

                gtk::Box {
                    add_css_class: "boxed-list",
                    set_orientation: gtk::Orientation::Vertical,

                    gtk::Box {
                        add_css_class: "action-row",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 12,
                        gtk::Label { set_label: "Check every (hours)", set_hexpand: true, set_halign: gtk::Align::Start },
                        #[name = "interval_spin"]
                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_adjustment: &gtk::Adjustment::new(3.0, 1.0, 48.0, 1.0, 6.0, 0.0),
                            set_digits: 0,
                            connect_value_changed[sender] => move |s| {
                                sender.input(SystemUpdateSettingsInput::SetIntervalHours(s.value() as i32));
                            },
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 12,
                        gtk::Label { set_label: "Official repo updates", set_hexpand: true, set_halign: gtk::Align::Start },
                        #[name = "su_repo"]
                        gtk::Switch {
                            set_valign: gtk::Align::Center,
                            connect_state_set[sender] => move |_, state| {
                                sender.input(SystemUpdateSettingsInput::SetCheckRepo(state));
                                glib::Propagation::Proceed
                            },
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 12,
                        gtk::Label { set_label: "AUR updates (paru / yay)", set_hexpand: true, set_halign: gtk::Align::Start },
                        #[name = "su_aur"]
                        gtk::Switch {
                            set_valign: gtk::Align::Center,
                            connect_state_set[sender] => move |_, state| {
                                sender.input(SystemUpdateSettingsInput::SetCheckAur(state));
                                glib::Propagation::Proceed
                            },
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 12,
                        gtk::Label { set_label: "Flatpak updates", set_hexpand: true, set_halign: gtk::Align::Start },
                        #[name = "su_flatpak"]
                        gtk::Switch {
                            set_valign: gtk::Align::Center,
                            connect_state_set[sender] => move |_, state| {
                                sender.input(SystemUpdateSettingsInput::SetCheckFlatpak(state));
                                glib::Propagation::Proceed
                            },
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/bars/widgets/system_update/check_news",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 12,
                        gtk::Label { set_label: "Arch news heads-up before upgrading", set_hexpand: true, set_halign: gtk::Align::Start },
                        #[name = "su_news"]
                        gtk::Switch {
                            set_valign: gtk::Align::Center,
                            connect_state_set[sender] => move |_, state| {
                                sender.input(SystemUpdateSettingsInput::SetCheckNews(state));
                                glib::Propagation::Proceed
                            },
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/bars/widgets/system_update/check_audit",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 12,
                        gtk::Label { set_label: "Security advisories (arch-audit)", set_hexpand: true, set_halign: gtk::Align::Start },
                        #[name = "su_audit"]
                        gtk::Switch {
                            set_valign: gtk::Align::Center,
                            connect_state_set[sender] => move |_, state| {
                                sender.input(SystemUpdateSettingsInput::SetCheckAudit(state));
                                glib::Propagation::Proceed
                            },
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/bars/widgets/system_update/upgrade_backend",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 12,
                        gtk::Box {
                            set_valign: gtk::Align::Center,
                            set_orientation: gtk::Orientation::Vertical,
                            set_hexpand: true,
                            gtk::Label { set_label: "Upgrade with", set_halign: gtk::Align::Start },
                            gtk::Label {
                                add_css_class: "label-small",
                                add_css_class: "dim-label",
                                set_label: "topgrade (package topgrade) also updates cargo, pipx, firmware… per your topgrade.toml. It always runs in a terminal.",
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                            },
                        },
                        #[name = "backend_dd"]
                        gtk::DropDown {
                            set_valign: gtk::Align::Center,
                            set_model: Some(&gtk::StringList::new(&["pacman / AUR / Flatpak", "topgrade"])),
                            connect_selected_notify[sender] => move |d| {
                                sender.input(SystemUpdateSettingsInput::SetBackend(d.selected()));
                            },
                        },
                    },

                    gtk::Box {
                        add_css_class: "action-row",
                        set_widget_name: "setting:/bars/widgets/system_update/update_mode",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 12,
                        gtk::Box {
                            set_valign: gtk::Align::Center,
                            set_orientation: gtk::Orientation::Vertical,
                            set_hexpand: true,
                            gtk::Label { set_label: "Run upgrades", set_halign: gtk::Align::Start },
                            gtk::Label {
                                add_css_class: "label-small",
                                add_css_class: "dim-label",
                                set_label: "Background: polkit asks for the password, the panel shows the live log, a notification reports the result. It upgrades the official repos and Flatpak only: AUR packages are never built unattended, the panel's Review in terminal runs paru / yay with the PKGBUILD diffs.",
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                            },
                        },
                        #[name = "mode_dd"]
                        gtk::DropDown {
                            set_valign: gtk::Align::Center,
                            set_model: Some(&gtk::StringList::new(&["In a terminal", "In the background"])),
                            connect_selected_notify[sender] => move |d| {
                                sender.input(SystemUpdateSettingsInput::SetUpdateMode(d.selected()));
                            },
                        },
                    },
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let position_refs: Vec<&str> = Position::all().iter().map(|p| p.display_name()).collect();
        let position_model = gtk::StringList::new(&position_refs);

        let mut effects = EffectScope::new();
        let sc = sender.clone();
        effects.push(move |_| {
            let names = config_manager()
                .config()
                .bars()
                .widgets()
                .system_update()
                .hidden_packages()
                .get();
            sc.input(SystemUpdateSettingsInput::HiddenChanged(names));
        });
        let model = SystemUpdateSettingsModel {
            position_model,
            hidden: config_manager()
                .config()
                .bars()
                .widgets()
                .system_update()
                .hidden_packages()
                .get_untracked(),
            _effects: effects,
        };
        let widgets = view_output!();
        rebuild_hidden(&widgets.hidden_list, &model.hidden, &sender);

        // Prime all controls from config.
        let cfg = config_manager().config().get_untracked();
        let m = &cfg.menus.system_update_menu;
        let pos_idx = Position::all()
            .iter()
            .position(|p| *p == m.position)
            .unwrap_or(0) as u32;
        widgets.pos_dd.set_selected(pos_idx);
        widgets.width_spin.set_value(m.minimum_width as f64);
        widgets.height_spin.set_value(m.maximum_height as f64);

        let su = &cfg.bars.widgets.system_update;
        // Minutes → whole hours (floor, min 1) for the spin.
        widgets
            .interval_spin
            .set_value((su.check_interval_minutes / 60).max(1) as f64);
        widgets.su_repo.set_active(su.check_repo);
        widgets.su_aur.set_active(su.check_aur);
        widgets.su_flatpak.set_active(su.check_flatpak);
        widgets.su_news.set_active(su.check_news);
        widgets.su_audit.set_active(su.check_audit);
        widgets.backend_dd.set_selected(match su.upgrade_backend {
            SystemUpdateBackend::Native => 0,
            SystemUpdateBackend::Topgrade => 1,
        });
        widgets.mode_dd.set_selected(match su.update_mode {
            SystemUpdateMode::Terminal => 0,
            SystemUpdateMode::Background => 1,
        });

        let _ = root;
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
            SystemUpdateSettingsInput::Unhide(name) => {
                config_manager().update_config(move |c| {
                    c.bars
                        .widgets
                        .system_update
                        .hidden_packages
                        .retain(|n| n != &name);
                });
            }
            SystemUpdateSettingsInput::HiddenChanged(names) => {
                if self.hidden != names {
                    self.hidden = names;
                    rebuild_hidden(&widgets.hidden_list, &self.hidden, &sender);
                }
            }
            SystemUpdateSettingsInput::SetPosition(i) => {
                config_manager().update_config(|c| {
                    c.menus.system_update_menu.position = Position::from_index(i)
                });
            }
            SystemUpdateSettingsInput::SetMinWidth(v) => {
                config_manager()
                    .update_config(|c| c.menus.system_update_menu.minimum_width = v.max(1));
            }
            SystemUpdateSettingsInput::SetMaxHeight(v) => {
                config_manager()
                    .update_config(|c| c.menus.system_update_menu.maximum_height = v.max(0));
            }
            SystemUpdateSettingsInput::SetIntervalHours(h) => {
                let minutes = (h.max(1) as u32).saturating_mul(60);
                config_manager().update_config(|c| {
                    c.bars.widgets.system_update.check_interval_minutes = minutes
                });
            }
            SystemUpdateSettingsInput::SetCheckRepo(on) => {
                config_manager().update_config(|c| c.bars.widgets.system_update.check_repo = on);
            }
            SystemUpdateSettingsInput::SetCheckAur(on) => {
                config_manager().update_config(|c| c.bars.widgets.system_update.check_aur = on);
            }
            SystemUpdateSettingsInput::SetCheckFlatpak(on) => {
                config_manager().update_config(|c| c.bars.widgets.system_update.check_flatpak = on);
            }
            SystemUpdateSettingsInput::SetUpdateMode(i) => {
                let mode = if i == 1 {
                    SystemUpdateMode::Background
                } else {
                    SystemUpdateMode::Terminal
                };
                config_manager()
                    .update_config(move |c| c.bars.widgets.system_update.update_mode = mode);
            }
            SystemUpdateSettingsInput::SetBackend(i) => {
                let backend = if i == 1 {
                    SystemUpdateBackend::Topgrade
                } else {
                    SystemUpdateBackend::Native
                };
                config_manager()
                    .update_config(move |c| c.bars.widgets.system_update.upgrade_backend = backend);
            }
            SystemUpdateSettingsInput::SetCheckAudit(on) => {
                config_manager().update_config(|c| c.bars.widgets.system_update.check_audit = on);
            }
            SystemUpdateSettingsInput::SetCheckNews(on) => {
                config_manager().update_config(|c| c.bars.widgets.system_update.check_news = on);
            }
        }
    }
}

/// Every configured name, not just those with pending updates. Plain
/// action rows match the neighbouring settings; Unhide never edits pacman.conf.
fn rebuild_hidden(
    list: &gtk::Box,
    names: &[String],
    sender: &ComponentSender<SystemUpdateSettingsModel>,
) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
    if names.is_empty() {
        let label = gtk::Label::new(Some("No packages hidden."));
        label.add_css_class("action-row");
        label.add_css_class("dim-label");
        list.append(&label);
    }
    let mut names = names.to_vec();
    names.sort();
    names.dedup();
    for name in names {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        row.add_css_class("action-row");
        let label = gtk::Label::new(Some(&name));
        label.set_xalign(0.0);
        label.set_hexpand(true);
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        row.append(&label);
        let button = gtk::Button::with_label("Unhide");
        button.add_css_class("ok-button-surface");
        button.set_valign(gtk::Align::Center);
        let sc = sender.clone();
        button.connect_clicked(move |_| sc.input(SystemUpdateSettingsInput::Unhide(name.clone())));
        row.append(&button);
        list.append(&row);
    }
}
