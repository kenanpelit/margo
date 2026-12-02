//! Settings → Widgets → Keep Awake: the sleep timer (`config.sleep_timer`).
//! The timer itself runs in `mshell-frame/src/sleep_timer`; these are read
//! when a timer starts (end action: when it ends).

use crate::row::Row;
use mshell_common::scoped_effects::EffectScope;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{
    ConfigStoreFields, SleepEndAction, SleepTimerConfigStoreFields,
};
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::glib;
use relm4::gtk::prelude::{BoxExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug, Clone)]
pub(crate) struct SleepTimerSettingsModel {
    end_action: SleepEndAction,
    fade: bool,
    warn: bool,
    _effects: EffectScope,
}

reactive_settings! {
    model: SleepTimerSettingsModel,
    input: SleepTimerSettingsInput,
    group: sleep_timer,
    fields {
        EndAction => end_action: SleepEndAction => end_action,
        Fade => fade: bool => fade,
        Warn => warn: bool => warn,
    }
}

#[derive(Debug)]
pub(crate) enum SleepTimerSettingsOutput {}

pub(crate) struct SleepTimerSettingsInit {}

#[relm4::component(pub)]
impl Component for SleepTimerSettingsModel {
    type CommandOutput = ();
    type Input = SleepTimerSettingsInput;
    type Output = SleepTimerSettingsOutput;
    type Init = SleepTimerSettingsInit;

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
                        set_icon_name: Some("weather-clear-night-symbolic"),
                        set_valign: gtk::Align::Center,
                    },
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_valign: gtk::Align::Center,
                        gtk::Label {
                            add_css_class: "settings-hero-title",
                            set_label: "Sleep timer",
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            add_css_class: "settings-hero-subtitle",
                            set_label: "Pause every media player after a while, then optionally suspend or power off. Start it from the Keep Awake menu (15 / 30 / 45 / 60 / 90 min), the Sleep Timer pill, or `mshellctl sleep-timer start 30`. A running timer survives an mshell restart.",
                            set_halign: gtk::Align::Start,
                            set_xalign: 0.0,
                            set_wrap: true,
                        },
                    },
                },
                gtk::Box {
                    add_css_class: "boxed-list",
                    set_orientation: gtk::Orientation::Vertical,
                    #[template]
                    Row {
                        set_widget_name: "setting:/sleep_timer/end_action",
                        #[template_child] title { set_label: "When it ends" },
                        #[template_child] desc { set_label: "After pausing the players: nothing more, suspend, or power off (your Session menu commands, if set)." },
                        #[name = "end_action_dd"]
                        gtk::DropDown::from_strings(&SleepEndAction::ALL.map(|a| a.label())) {
                            set_valign: gtk::Align::Center,
                            #[watch]
                            #[block_signal(end_action_handler)]
                            set_selected: model.end_action.index(),
                            connect_selected_notify[sender] => move |dd| {
                                sender.input(SleepTimerSettingsInput::EndActionChanged(
                                    SleepEndAction::from_index(dd.selected()),
                                ));
                            } @end_action_handler,
                        },
                    },
                    #[template]
                    Row {
                        set_widget_name: "setting:/sleep_timer/fade",
                        #[template_child] title { set_label: "Fade out" },
                        #[template_child] desc { set_label: "Lower the volume of playing players over the last 30 seconds (the default output when a player ignores MPRIS volume), and put it back after pausing." },
                        gtk::Switch {
                            set_valign: gtk::Align::Center,
                            #[watch]
                            #[block_signal(fade_handler)]
                            set_active: model.fade,
                            connect_state_set[sender] => move |_, v| {
                                sender.input(SleepTimerSettingsInput::FadeChanged(v));
                                glib::Propagation::Proceed
                            } @fade_handler,
                        },
                    },
                    #[template]
                    Row {
                        set_widget_name: "setting:/sleep_timer/warn",
                        #[template_child] title { set_label: "Warn a minute before" },
                        #[template_child] desc { set_label: "A notification one minute before the end, with a “+10 min” button." },
                        gtk::Switch {
                            set_valign: gtk::Align::Center,
                            #[watch]
                            #[block_signal(warn_handler)]
                            set_active: model.warn,
                            connect_state_set[sender] => move |_, v| {
                                sender.input(SleepTimerSettingsInput::WarnChanged(v));
                                glib::Propagation::Proceed
                            } @warn_handler,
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
        mshell_common::a11y::name(&widgets.end_action_dd, "Sleep timer end action");
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        self.apply_reactive(message);
    }
}
