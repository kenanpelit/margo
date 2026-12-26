//! Audio Dashboard menu widget — the right-pane content for
//! `MenuType::AudioDashboard`.
//!
//! A plain stack like the power and VPN menus: a section label, then one list
//! card, for each of output, input and the apps that play or record. The
//! output and input cards are the ready-made menu widgets, which own all the
//! wayle_audio plumbing (default-device tracking, volume / mute watchers,
//! device lists).

use crate::menus::menu_widgets::audio_dashboard::app_mixer::{AppMixerInit, AppMixerModel};
use crate::menus::menu_widgets::audio_in::audio_in_menu_widget::{
    AudioInMenuWidgetInit, AudioInMenuWidgetModel,
};
use crate::menus::menu_widgets::audio_out::audio_out_menu_widget::{
    AudioOutMenuWidgetInit, AudioOutMenuWidgetModel,
};
use crate::menus::menu_widgets::panel_header::PanelHeader;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};

pub(crate) struct AudioDashboardMenuWidgetModel {
    audio_out: Controller<AudioOutMenuWidgetModel>,
    audio_in: Controller<AudioInMenuWidgetModel>,
    app_mixer: Controller<AppMixerModel>,
    recording_mixer: Controller<AppMixerModel>,
}

impl std::fmt::Debug for AudioDashboardMenuWidgetModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AudioDashboardMenuWidgetModel").finish()
    }
}

#[derive(Debug)]
pub(crate) enum AudioDashboardMenuWidgetInput {}

#[derive(Debug)]
pub(crate) enum AudioDashboardMenuWidgetOutput {}

pub(crate) struct AudioDashboardMenuWidgetInit {}

#[relm4::component(pub(crate))]
impl Component for AudioDashboardMenuWidgetModel {
    type CommandOutput = ();
    type Input = AudioDashboardMenuWidgetInput;
    type Output = AudioDashboardMenuWidgetOutput;
    type Init = AudioDashboardMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "audio-dashboard-menu-widget",
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 10,

            #[local_ref]
            header -> gtk::Box {},

            gtk::Label {
                add_css_class: "audio-dashboard-section-label",
                set_label: "Output",
                set_xalign: 0.0,
            },
            model.audio_out.widget().clone() {},

            gtk::Label {
                add_css_class: "audio-dashboard-section-label",
                set_label: "Input",
                set_xalign: 0.0,
            },
            model.audio_in.widget().clone() {},

            // Per-app mixers (QSAP-style). Each hides itself when no
            // stream is active, so they add no chrome when idle.
            model.app_mixer.widget().clone() {},
            model.recording_mixer.widget().clone() {},
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let audio_out = AudioOutMenuWidgetModel::builder()
            .launch(AudioOutMenuWidgetInit {})
            .detach();
        let audio_in = AudioInMenuWidgetModel::builder()
            .launch(AudioInMenuWidgetInit {})
            .detach();
        let app_mixer = AppMixerModel::builder()
            .launch(AppMixerInit { recording: false })
            .detach();
        let recording_mixer = AppMixerModel::builder()
            .launch(AppMixerInit { recording: true })
            .detach();

        let model = AudioDashboardMenuWidgetModel {
            audio_out,
            audio_in,
            app_mixer,
            recording_mixer,
        };
        let header = PanelHeader::new("audio-volume-high-symbolic", "Audio")
            .action("settings-symbolic", "Sound settings", || {
                mshell_settings::open_settings_at_section("sound");
            })
            .root()
            .clone();
        let header = &header;
        let widgets = view_output!();
        let _ = (root, sender);
        ComponentParts { model, widgets }
    }
}
