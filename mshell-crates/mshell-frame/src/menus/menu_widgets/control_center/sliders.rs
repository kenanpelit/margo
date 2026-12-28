//! Control Center sliders row — Volume + Mic + Brightness.
//!
//! Three horizontal rows stacked in a vertical box:
//!
//!   🔊 ──────━━━━━━────── 42%
//!   🎤 ──────━━━━━━────── 60%
//!   ☀  ──────━━━━━────── 65%
//!
//! The brightness row is hidden when no backlight device is present.
//! Volume and Mic use the 0.0–1.0 scale from compact_audio (mirrors
//! that widget's math exactly).  Brightness uses 0.0–1.0 fraction
//! of the Percentage.

use mshell_services::{audio_service, brightness_service};
use mshell_utils::audio::{
    get_audio_in_icon, get_audio_out_icon, spawn_default_input_watcher,
    spawn_default_output_watcher,
};
use mshell_utils::brightness::{get_brightness_icon, spawn_brightness_watcher};
use relm4::gtk::glib;
use relm4::gtk::prelude::{BoxExt, ButtonExt, OrientableExt, RangeExt, ScaleExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::sync::Arc;
use wayle_audio::core::device::input::InputDevice;
use wayle_audio::core::device::output::OutputDevice;
use wayle_audio::volume::types::Volume;
use wayle_brightness::BacklightDevice;
use wayle_brightness::types::Percentage;

// ── Model ─────────────────────────────────────────────────────────────────────

pub(crate) struct ControlCenterSlidersModel {
    // Volume (output) state
    output_device: Option<Arc<OutputDevice>>,
    output_percent: f64, // 0.0–1.0
    output_icon: String,
    output_name: String,
    suppress_output_signal: bool,

    // Mic (input) state
    input_device: Option<Arc<InputDevice>>,
    input_percent: f64, // 0.0–1.0
    input_icon: String,
    input_name: String,
    suppress_input_signal: bool,

    // Brightness state
    brightness_device: Option<Arc<BacklightDevice>>,
    brightness_fraction: f64, // 0.0–1.0
    brightness_icon: String,
    suppress_brightness_signal: bool,
    has_backlight: bool,
    /// mdash's Controls layout (see [`ControlCenterSlidersInit`]).
    dashboard: bool,
}

// ── Messages ──────────────────────────────────────────────────────────────────

#[derive(Debug)]
pub(crate) enum ControlCenterSlidersInput {
    Refresh,
    SetOutputVolume(f64),
    ToggleMute,
    SetInputVolume(f64),
    ToggleInputMute,
    SetBrightness(f64),
    /// Chevron clicked — ask the parent to open the device picker.
    OpenOutputDevices,
    OpenInputDevices,
    /// Render fixture: (volume, mic, brightness or no backlight) fractions.
    #[cfg(test)]
    Fixture(f64, f64, Option<f64>),
}

#[derive(Debug)]
pub(crate) enum ControlCenterSlidersOutput {
    /// Open the output (speakers) device list detail page.
    OpenAudioOut,
    /// Open the input (microphone) device list detail page.
    OpenMic,
}

pub(crate) struct ControlCenterSlidersInit {
    /// mdash's Controls tab: three bare rows (no device-name lines) whose
    /// tracks are the same length — the brightness row, which has no
    /// device picker, keeps an empty slot as wide as the chevrons.
    pub(crate) dashboard: bool,
}

#[derive(Debug)]
pub(crate) enum ControlCenterSlidersCommandOutput {
    OutputChanged,
    InputChanged,
    BrightnessChanged,
}

// ── Component ─────────────────────────────────────────────────────────────────

#[relm4::component(pub(crate))]
impl Component for ControlCenterSlidersModel {
    type CommandOutput = ControlCenterSlidersCommandOutput;
    type Input = ControlCenterSlidersInput;
    type Output = ControlCenterSlidersOutput;
    type Init = ControlCenterSlidersInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "control-center-sliders",
            set_orientation: gtk::Orientation::Vertical,
            set_hexpand: true,
            set_spacing: 8,

            // ── Volume row ────────────────────────────────────────
            gtk::Box {
                add_css_class: "control-center-slider-row",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 10,

                #[name = "vol_icon"]
                gtk::Image {
                    add_css_class: "control-center-slider-icon",
                    #[watch]
                    set_icon_name: Some(model.output_icon.as_str()),
                },
                // The mute-toggle GestureClick is attached to vol_icon in init().

                #[name = "vol_scale"]
                gtk::Scale {
                    add_css_class: "control-center-slider",
                    set_hexpand: true,
                    set_range: (0.0, 1.0),
                    // Scroll over the slider steps 5% (page 10%) — without an
                    // explicit increment GtkScale scrolls in tiny default steps.
                    set_increments: (0.05, 0.1),
                    set_draw_value: false,
                    connect_value_changed[sender] => move |scale| {
                        let v = scale.value();
                        sender.input(ControlCenterSlidersInput::SetOutputVolume(v));
                    },
                },
                gtk::Label {
                    add_css_class: "control-center-slider-value",
                    #[watch]
                    set_label: &format!("{}%", (model.output_percent * 100.0).round() as i32),
                    set_width_chars: 4,
                    set_xalign: 1.0,
                },

                // Chevron → open the output device list.
                gtk::Button {
                    add_css_class: "control-center-slider-chevron",
                    set_valign: gtk::Align::Center,
                    set_icon_name: "go-next-symbolic",
                    set_tooltip_text: Some("Choose output device"),
                    connect_clicked[sender] => move |_| {
                        sender.input(ControlCenterSlidersInput::OpenOutputDevices);
                    },
                },
            },

            // Active output device name — visible without opening the
            // picker. Indented to align under the slider.
            gtk::Label {
                add_css_class: "control-center-device-name",
                #[watch]
                set_label: &model.output_name,
                #[watch]
                set_visible: !model.dashboard && !model.output_name.is_empty(),
                set_halign: gtk::Align::Start,
                set_ellipsize: gtk::pango::EllipsizeMode::End,
            },

            // ── Mic row ───────────────────────────────────────────
            gtk::Box {
                add_css_class: "control-center-slider-row",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 10,

                #[name = "mic_icon"]
                gtk::Image {
                    add_css_class: "control-center-slider-icon",
                    #[watch]
                    set_icon_name: Some(model.input_icon.as_str()),
                },
                // The mute-toggle GestureClick is attached to mic_icon in init().

                #[name = "mic_scale"]
                gtk::Scale {
                    add_css_class: "control-center-slider",
                    set_hexpand: true,
                    set_range: (0.0, 1.0),
                    // Scroll over the slider steps 5% (page 10%) — without an
                    // explicit increment GtkScale scrolls in tiny default steps.
                    set_increments: (0.05, 0.1),
                    set_draw_value: false,
                    connect_value_changed[sender] => move |scale| {
                        let v = scale.value();
                        sender.input(ControlCenterSlidersInput::SetInputVolume(v));
                    },
                },
                gtk::Label {
                    add_css_class: "control-center-slider-value",
                    #[watch]
                    set_label: &format!("{}%", (model.input_percent * 100.0).round() as i32),
                    set_width_chars: 4,
                    set_xalign: 1.0,
                },

                // Chevron → open the input device list.
                gtk::Button {
                    add_css_class: "control-center-slider-chevron",
                    set_valign: gtk::Align::Center,
                    set_icon_name: "go-next-symbolic",
                    set_tooltip_text: Some("Choose input device"),
                    connect_clicked[sender] => move |_| {
                        sender.input(ControlCenterSlidersInput::OpenInputDevices);
                    },
                },
            },

            // Active input (mic) device name.
            gtk::Label {
                add_css_class: "control-center-device-name",
                #[watch]
                set_label: &model.input_name,
                #[watch]
                set_visible: !model.dashboard && !model.input_name.is_empty(),
                set_halign: gtk::Align::Start,
                set_ellipsize: gtk::pango::EllipsizeMode::End,
            },

            // ── Brightness row ────────────────────────────────────
            #[name = "brightness_row"]
            gtk::Box {
                add_css_class: "control-center-slider-row",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 10,
                #[watch]
                set_visible: model.has_backlight,

                gtk::Image {
                    add_css_class: "control-center-slider-icon",
                    #[watch]
                    set_icon_name: Some(model.brightness_icon.as_str()),
                },

                #[name = "bright_scale"]
                gtk::Scale {
                    add_css_class: "control-center-slider",
                    set_hexpand: true,
                    set_range: (0.0, 1.0),
                    // Scroll over the slider steps 5% (page 10%) — without an
                    // explicit increment GtkScale scrolls in tiny default steps.
                    set_increments: (0.05, 0.1),
                    set_draw_value: false,
                    connect_value_changed[sender] => move |scale| {
                        let v = scale.value();
                        sender.input(ControlCenterSlidersInput::SetBrightness(v));
                    },
                },
                gtk::Label {
                    add_css_class: "control-center-slider-value",
                    #[watch]
                    set_label: &format!("{}%", (model.brightness_fraction * 100.0).round() as i32),
                    set_width_chars: 4,
                    set_xalign: 1.0,
                },
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        // Spawn watchers for default audio output, input, and brightness.
        spawn_default_output_watcher(&sender, None, || {
            ControlCenterSlidersCommandOutput::OutputChanged
        });
        spawn_default_input_watcher(&sender, None, || {
            ControlCenterSlidersCommandOutput::InputChanged
        });
        spawn_brightness_watcher(&sender, || {
            ControlCenterSlidersCommandOutput::BrightnessChanged
        });

        // Snapshot initial state.
        let output_device = audio_service().and_then(|a| a.default_output.get());
        let output_percent = output_device
            .as_ref()
            .map(|d| d.volume.get().average())
            .unwrap_or(0.0);
        let output_icon = output_device
            .as_ref()
            .map(|d| get_audio_out_icon(d).to_string())
            .unwrap_or_else(|| "audio-volume-muted-symbolic".to_string());

        let input_device = audio_service().and_then(|a| a.default_input.get());
        let input_percent = input_device
            .as_ref()
            .map(|d| d.volume.get().average())
            .unwrap_or(0.0);
        let input_icon = input_device
            .as_ref()
            .map(|d| get_audio_in_icon(d).to_string())
            .unwrap_or_else(|| "audio-input-microphone-symbolic".to_string());

        let has_backlight = brightness_service().is_some();
        let brightness_device = brightness_service().as_ref().and_then(|s| s.primary.get());
        let brightness_fraction = brightness_device
            .as_ref()
            .map(|d| d.percentage().fraction())
            .unwrap_or(0.0);
        let brightness_icon = get_brightness_icon(brightness_fraction * 100.0).to_string();

        let output_name = output_device
            .as_ref()
            .map(device_name_out)
            .unwrap_or_default();
        let input_name = input_device
            .as_ref()
            .map(device_name_in)
            .unwrap_or_default();

        let model = ControlCenterSlidersModel {
            output_device,
            output_percent,
            output_icon,
            output_name,
            suppress_output_signal: false,
            input_device,
            input_percent,
            input_icon,
            input_name,
            suppress_input_signal: false,
            brightness_device,
            brightness_fraction,
            brightness_icon,
            suppress_brightness_signal: false,
            has_backlight,
            dashboard: params.dashboard,
        };

        let widgets = view_output!();

        if model.dashboard {
            root.add_css_class("mdash-sliders");
            // An empty slot as wide as the chevrons keeps the brightness
            // track as long as the two above it (`.mdash-slider-slot`).
            let slot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            slot.add_css_class("mdash-slider-slot");
            widgets.brightness_row.append(&slot);
        }

        // Prime sliders without triggering change callbacks.
        widgets.vol_scale.set_value(model.output_percent);
        widgets.mic_scale.set_value(model.input_percent);
        widgets.bright_scale.set_value(model.brightness_fraction);

        // Attach click gesture to volume icon for mute toggle.
        let vol_click = gtk::GestureClick::new();
        let mute_sender = sender.clone();
        vol_click.connect_released(move |_, _, _, _| {
            mute_sender.input(ControlCenterSlidersInput::ToggleMute);
        });
        widgets.vol_icon.add_controller(vol_click);

        // Attach click gesture to mic icon for input mute toggle.
        let mic_click = gtk::GestureClick::new();
        let mic_mute_sender = sender.clone();
        mic_click.connect_released(move |_, _, _, _| {
            mic_mute_sender.input(ControlCenterSlidersInput::ToggleInputMute);
        });
        widgets.mic_icon.add_controller(mic_click);

        let _ = root;
        ComponentParts { model, widgets }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            ControlCenterSlidersCommandOutput::OutputChanged => {
                sender.input(ControlCenterSlidersInput::Refresh);
            }
            ControlCenterSlidersCommandOutput::InputChanged => {
                sender.input(ControlCenterSlidersInput::Refresh);
            }
            ControlCenterSlidersCommandOutput::BrightnessChanged => {
                sender.input(ControlCenterSlidersInput::Refresh);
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
            #[cfg(test)]
            ControlCenterSlidersInput::Fixture(out, mic, bright) => {
                self.output_percent = out;
                self.output_icon = "audio-volume-medium-symbolic".into();
                self.input_percent = mic;
                self.input_icon = "audio-input-microphone-symbolic".into();
                self.has_backlight = bright.is_some();
                self.brightness_fraction = bright.unwrap_or(0.0);
                self.suppress_output_signal = true;
                self.suppress_input_signal = true;
                self.suppress_brightness_signal = true;
                widgets.vol_scale.set_value(out);
                widgets.mic_scale.set_value(mic);
                widgets.bright_scale.set_value(self.brightness_fraction);
                self.suppress_output_signal = false;
                self.suppress_input_signal = false;
                self.suppress_brightness_signal = false;
            }
            ControlCenterSlidersInput::Refresh => {
                // Refresh output volume.
                self.output_device = audio_service().and_then(|a| a.default_output.get());
                if let Some(d) = &self.output_device {
                    self.output_percent = d.volume.get().average();
                    self.output_icon = get_audio_out_icon(d).to_string();
                    self.output_name = device_name_out(d);
                    self.suppress_output_signal = true;
                    widgets.vol_scale.set_value(self.output_percent);
                    self.suppress_output_signal = false;
                } else {
                    self.output_name = String::new();
                }

                // Refresh input (mic) volume.
                self.input_device = audio_service().and_then(|a| a.default_input.get());
                if let Some(d) = &self.input_device {
                    self.input_percent = d.volume.get().average();
                    self.input_icon = get_audio_in_icon(d).to_string();
                    self.input_name = device_name_in(d);
                    self.suppress_input_signal = true;
                    widgets.mic_scale.set_value(self.input_percent);
                    self.suppress_input_signal = false;
                } else {
                    self.input_name = String::new();
                }

                // Refresh brightness.
                self.brightness_device =
                    brightness_service().as_ref().and_then(|s| s.primary.get());
                if let Some(d) = &self.brightness_device {
                    self.brightness_fraction = d.percentage().fraction();
                    self.brightness_icon =
                        get_brightness_icon(self.brightness_fraction * 100.0).to_string();
                    self.suppress_brightness_signal = true;
                    widgets.bright_scale.set_value(self.brightness_fraction);
                    self.suppress_brightness_signal = false;
                }
            }
            ControlCenterSlidersInput::SetOutputVolume(v) => {
                if self.suppress_output_signal {
                    return;
                }
                // Optimistic update so the label tracks the drag immediately.
                self.output_percent = v;
                if let Some(d) = &self.output_device {
                    let d = d.clone();
                    glib::spawn_future_local(async move {
                        let _ = d.set_volume(Volume::stereo(v, v)).await;
                    });
                }
            }
            ControlCenterSlidersInput::ToggleMute => {
                if let Some(d) = &self.output_device {
                    let d = d.clone();
                    let currently_muted = d.muted.get();
                    glib::spawn_future_local(async move {
                        let _ = d.set_mute(!currently_muted).await;
                    });
                }
            }
            ControlCenterSlidersInput::SetInputVolume(v) => {
                if self.suppress_input_signal {
                    return;
                }
                // Optimistic update.
                self.input_percent = v;
                if let Some(d) = &self.input_device {
                    let d = d.clone();
                    glib::spawn_future_local(async move {
                        let _ = d.set_volume(Volume::stereo(v, v)).await;
                    });
                }
            }
            ControlCenterSlidersInput::ToggleInputMute => {
                if let Some(d) = &self.input_device {
                    let d = d.clone();
                    let currently_muted = d.muted.get();
                    glib::spawn_future_local(async move {
                        let _ = d.set_mute(!currently_muted).await;
                    });
                }
            }
            ControlCenterSlidersInput::OpenOutputDevices => {
                let _ = sender.output(ControlCenterSlidersOutput::OpenAudioOut);
            }
            ControlCenterSlidersInput::OpenInputDevices => {
                let _ = sender.output(ControlCenterSlidersOutput::OpenMic);
            }
            ControlCenterSlidersInput::SetBrightness(v) => {
                if self.suppress_brightness_signal {
                    return;
                }
                // Optimistic update.
                self.brightness_fraction = v;
                self.brightness_icon =
                    get_brightness_icon(self.brightness_fraction * 100.0).to_string();
                if let Some(d) = &self.brightness_device {
                    let d = d.clone();
                    glib::spawn_future_local(async move {
                        let _ = d.set_percentage(Percentage::from_fraction(v)).await;
                    });
                }
            }
        }

        self.update_view(widgets, sender);
    }
}

/// USB devices pad their names (" Logitech Z205   Analog Stereo").
fn one_spaced(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Human-readable name for an output device — its description, falling
/// back to the PipeWire node name.
fn device_name_out(d: &Arc<OutputDevice>) -> String {
    let desc = one_spaced(&d.description.get());
    if desc.is_empty() { d.name.get() } else { desc }
}

/// Human-readable name for an input device.
fn device_name_in(d: &Arc<InputDevice>) -> String {
    let desc = one_spaced(&d.description.get());
    if desc.is_empty() { d.name.get() } else { desc }
}
