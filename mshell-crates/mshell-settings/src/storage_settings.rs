//! Settings → Widgets → Storage (`config.storage`): the low-space warning,
//! the pill's tint and the journal cleanup size. `watch_mounts` and
//! `bar_mount` are config-only (`storage.watch_mounts`, `storage.bar_mount`).

use crate::row::Row;
use mshell_common::scoped_effects::EffectScope;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{ConfigStoreFields, StorageConfigStoreFields};
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::glib;
use relm4::gtk::prelude::{BoxExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug, Clone)]
pub(crate) struct StorageSettingsModel {
    low_space_warning: bool,
    low_space_percent: u32,
    low_space_gb: u32,
    bar_warn_percent: u32,
    journal_vacuum_mb: u32,
    _effects: EffectScope,
}

reactive_settings! {
    model: StorageSettingsModel,
    input: StorageSettingsInput,
    group: storage,
    fields {
        LowSpaceWarning => low_space_warning: bool => low_space_warning,
    }
    clamped {
        LowSpacePercent => low_space_percent: u32 => low_space_percent in 0 ..= 50,
        LowSpaceGb => low_space_gb: u32 => low_space_gb in 0 ..= 1000,
        BarWarnPercent => bar_warn_percent: u32 => bar_warn_percent in 0 ..= 90,
        JournalVacuumMb => journal_vacuum_mb: u32 => journal_vacuum_mb in 16 ..= 10000,
    }
}

#[derive(Debug)]
pub(crate) enum StorageSettingsOutput {}

pub(crate) struct StorageSettingsInit {}

#[relm4::component(pub)]
impl Component for StorageSettingsModel {
    type CommandOutput = ();
    type Input = StorageSettingsInput;
    type Output = StorageSettingsOutput;
    type Init = StorageSettingsInit;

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

                gtk::Box {
                    add_css_class: "settings-hero",
                    set_orientation: gtk::Orientation::Horizontal,
                    set_halign: gtk::Align::Start,
                    set_spacing: 16,
                    gtk::Image {
                        add_css_class: "settings-hero-icon",
                        set_icon_name: Some("drive-harddisk-symbolic"),
                        set_valign: gtk::Align::Center,
                    },
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_valign: gtk::Align::Center,
                        gtk::Label {
                            add_css_class: "settings-hero-title",
                            set_label: "Storage",
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            add_css_class: "settings-hero-subtitle",
                            set_label: "What fills your disks and what can be freed: open `mshellctl menu storage`, or add the Storage pill to a bar (free space of `storage.bar_mount`, default /). Nothing is deleted without a confirmation in the menu.",
                            set_halign: gtk::Align::Start,
                            set_xalign: 0.0,
                            set_wrap: true,
                        },
                    },
                },
                gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: "Low-space warning",
                    set_halign: gtk::Align::Start,
                },
                gtk::Box {
                    add_css_class: "boxed-list",
                    set_orientation: gtk::Orientation::Vertical,
                    #[template]
                    Row {
                        set_widget_name: "setting:/storage/low_space_warning",
                        #[template_child] title { set_label: "Warn when space runs low" },
                        #[template_child] desc { set_label: "Checks the watched mounts (storage.watch_mounts, default /) every 10 minutes and notifies once, with an Open Storage button; it warns again only after space recovered." },
                        gtk::Switch {
                            set_valign: gtk::Align::Center,
                            #[watch]
                            #[block_signal(low_space_warning_handler)]
                            set_active: model.low_space_warning,
                            connect_state_set[sender] => move |_, v| {
                                sender.input(StorageSettingsInput::LowSpaceWarningChanged(v));
                                glib::Propagation::Proceed
                            } @low_space_warning_handler,
                        },
                    },
                    #[template]
                    Row {
                        set_widget_name: "setting:/storage/low_space_percent",
                        #[template_child] title { set_label: "Below percent free" },
                        #[template_child] desc { set_label: "Warn under this much free space, in percent (0 = off). The pill turns red under it too." },
                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_numeric: true,
                            set_digits: 0,
                            set_adjustment: &gtk::Adjustment::new(0.0, 0.0, 50.0, 1.0, 5.0, 0.0),
                            #[watch]
                            #[block_signal(low_space_percent_handler)]
                            set_value: model.low_space_percent as f64,
                            connect_value_changed[sender] => move |sb| {
                                sender.input(StorageSettingsInput::LowSpacePercentChanged(sb.value() as u32));
                            } @low_space_percent_handler,
                        },
                    },
                    #[template]
                    Row {
                        set_widget_name: "setting:/storage/low_space_gb",
                        #[template_child] title { set_label: "Below GiB free" },
                        #[template_child] desc { set_label: "Warn under this many GiB free (0 = off). Either rule triggers the warning." },
                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_numeric: true,
                            set_digits: 0,
                            set_adjustment: &gtk::Adjustment::new(0.0, 0.0, 1000.0, 1.0, 5.0, 0.0),
                            #[watch]
                            #[block_signal(low_space_gb_handler)]
                            set_value: model.low_space_gb as f64,
                            connect_value_changed[sender] => move |sb| {
                                sender.input(StorageSettingsInput::LowSpaceGbChanged(sb.value() as u32));
                            } @low_space_gb_handler,
                        },
                    },
                    #[template]
                    Row {
                        set_widget_name: "setting:/storage/bar_warn_percent",
                        #[template_child] title { set_label: "Pill amber below" },
                        #[template_child] desc { set_label: "Percent free under which the Storage pill turns amber." },
                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_numeric: true,
                            set_digits: 0,
                            set_adjustment: &gtk::Adjustment::new(0.0, 0.0, 90.0, 1.0, 5.0, 0.0),
                            #[watch]
                            #[block_signal(bar_warn_percent_handler)]
                            set_value: model.bar_warn_percent as f64,
                            connect_value_changed[sender] => move |sb| {
                                sender.input(StorageSettingsInput::BarWarnPercentChanged(sb.value() as u32));
                            } @bar_warn_percent_handler,
                        },
                    },
                    #[template]
                    Row {
                        set_widget_name: "setting:/storage/journal_vacuum_mb",
                        #[template_child] title { set_label: "Journal cleanup size" },
                        #[template_child] desc { set_label: "MiB the System journal item vacuums down to (journalctl --vacuum-size, through pkexec)." },
                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_numeric: true,
                            set_digits: 0,
                            set_adjustment: &gtk::Adjustment::new(16.0, 16.0, 10000.0, 1.0, 5.0, 0.0),
                            #[watch]
                            #[block_signal(journal_vacuum_mb_handler)]
                            set_value: model.journal_vacuum_mb as f64,
                            connect_value_changed[sender] => move |sb| {
                                sender.input(StorageSettingsInput::JournalVacuumMbChanged(sb.value() as u32));
                            } @journal_vacuum_mb_handler,
                        },
                    },
                },
            }
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = Self::from_config_store(&sender);
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        self.apply_reactive(message);
    }
}
