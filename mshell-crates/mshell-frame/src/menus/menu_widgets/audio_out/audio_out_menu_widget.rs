//! Speaker section of the audio menus: ONE list card. Its first row is the
//! volume of the output in use (mute, slider, percent), then its ports, then
//! the outputs to choose from; the list marks the one in use, so its name
//! isn't repeated above.

use crate::common_widgets::revealer_row::revealer_row_slider::{
    RevealerRowSliderInit, RevealerRowSliderInput, RevealerRowSliderModel, RevealerRowSliderOutput,
};
use crate::menus::menu_widgets::audio_dashboard::port_switcher::{
    PortSwitcherInit, PortSwitcherModel,
};
use crate::menus::menu_widgets::audio_out::audio_out_revealed_content::{
    AudioOutRevealedContentInit, AudioOutRevealedContentInput, AudioOutRevealedContentModel,
};
use mshell_common::WatcherToken;
use mshell_services::audio_service;
use mshell_utils::audio::{
    get_audio_out_icon, spawn_default_output_watcher, spawn_output_device_volume_mute_watcher,
};
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};
use std::sync::Arc;
use wayle_audio::core::device::output::OutputDevice;
use wayle_audio::volume::types::Volume;

pub(crate) struct AudioOutMenuWidgetModel {
    slider: Controller<RevealerRowSliderModel>,
    ports: Controller<PortSwitcherModel>,
    devices: Controller<AudioOutRevealedContentModel>,
    active_device_watcher_token: WatcherToken,
    icon: &'static str,
    muted: bool,
}

#[derive(Debug)]
pub(crate) enum AudioOutMenuWidgetInput {
    MuteClicked,
    ParentRevealChanged(bool),
    UpdateDevice(Arc<OutputDevice>),
    SetVolume(f64),
}

#[derive(Debug)]
pub(crate) enum AudioOutMenuWidgetOutput {}

pub(crate) struct AudioOutMenuWidgetInit {}

#[derive(Debug)]
pub(crate) enum AudioOutMenuWidgetCommandOutput {
    DeviceChanged,
    VolumeChanged,
}

#[relm4::component(pub)]
impl Component for AudioOutMenuWidgetModel {
    type CommandOutput = AudioOutMenuWidgetCommandOutput;
    type Input = AudioOutMenuWidgetInput;
    type Output = AudioOutMenuWidgetOutput;
    type Init = AudioOutMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            set_css_classes: &["audio-out-menu-widget", "audio-list"],
            set_orientation: gtk::Orientation::Vertical,

            gtk::Box {
                add_css_class: "audio-volume-row",
                set_spacing: 4,

                gtk::Button {
                    add_css_class: "ok-icon-button",
                    set_valign: gtk::Align::Center,
                    #[watch]
                    set_icon_name: model.icon,
                    #[watch]
                    set_tooltip_text: Some(if model.muted { "Unmute" } else { "Mute" }),
                    connect_clicked => AudioOutMenuWidgetInput::MuteClicked,
                },

                model.slider.widget().clone() {},
            },

            // Route chips (Speakers ↔ Headphones …), only when the device in
            // use has at least two ports.
            model.ports.widget().clone() {},

            model.devices.widget().clone() {},
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_default_output_watcher(&sender, None, || {
            AudioOutMenuWidgetCommandOutput::DeviceChanged
        });

        let slider = RevealerRowSliderModel::builder()
            .launch(RevealerRowSliderInit {})
            .forward(sender.input_sender(), |msg| match msg {
                RevealerRowSliderOutput::ValueChanged(value) => {
                    AudioOutMenuWidgetInput::SetVolume(value)
                }
            });

        let devices = AudioOutRevealedContentModel::builder()
            .launch(AudioOutRevealedContentInit {})
            .detach();

        let ports = PortSwitcherModel::builder()
            .launch(PortSwitcherInit { recording: false })
            .detach();

        let model = AudioOutMenuWidgetModel {
            slider,
            ports,
            devices,
            active_device_watcher_token: WatcherToken::new(),
            icon: "audio-volume-medium-symbolic",
            muted: false,
        };

        model.devices.emit(AudioOutRevealedContentInput::Revealed);

        let widgets = view_output!();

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
            AudioOutMenuWidgetInput::MuteClicked => {
                if let Some(default_output) = audio_service().and_then(|a| a.default_output.get()) {
                    tokio::spawn(async move {
                        let mute = !default_output.muted.get();
                        let _ = default_output.set_mute(mute).await;
                    });
                }
            }
            AudioOutMenuWidgetInput::ParentRevealChanged(revealed) => {
                // The rows watch the default device only while on screen.
                self.devices.emit(if revealed {
                    AudioOutRevealedContentInput::Revealed
                } else {
                    AudioOutRevealedContentInput::Hidden
                });
            }
            AudioOutMenuWidgetInput::UpdateDevice(device) => {
                self.icon = get_audio_out_icon(&device);
                self.muted = device.muted.get();
                self.slider.emit(RevealerRowSliderInput::SetValue(
                    device.volume.get().average(),
                ));
            }
            AudioOutMenuWidgetInput::SetVolume(volume) => {
                if let Some(default_output) = audio_service().and_then(|a| a.default_output.get()) {
                    tokio::spawn(async move {
                        let _ = default_output
                            .set_volume(Volume::stereo(volume, volume))
                            .await;
                    });
                }
            }
        }

        self.update_view(widgets, sender);
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            AudioOutMenuWidgetCommandOutput::DeviceChanged => {
                let default_output = audio_service().and_then(|a| a.default_output.get());
                if let Some(audio_device) = default_output {
                    sender.input(AudioOutMenuWidgetInput::UpdateDevice(audio_device.clone()));

                    let token = self.active_device_watcher_token.reset();

                    spawn_output_device_volume_mute_watcher(&audio_device, token, &sender, || {
                        AudioOutMenuWidgetCommandOutput::VolumeChanged
                    });
                }
            }
            AudioOutMenuWidgetCommandOutput::VolumeChanged => {
                if let Some(default_output) = audio_service().and_then(|a| a.default_output.get()) {
                    sender.input(AudioOutMenuWidgetInput::UpdateDevice(default_output));
                }
            }
        }
    }
}
