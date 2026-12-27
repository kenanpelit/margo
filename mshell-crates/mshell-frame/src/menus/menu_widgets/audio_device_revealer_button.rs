//! One audio device row in the audio-in / audio-out menus: the row is the
//! button (click = use this device, the one in use carries a check), and a
//! trailing "more" button holds what is needed once in a while: the display
//! name, skipping the device when cycling, disbanding a group. Generic over the device side ([`AudioDeviceKind`]) so the
//! sink and source lists share one row; the per-side bits live in
//! `audio_out::output_device_revealer_button` and
//! `audio_in::input_device_revealer_button`.

use crate::common_widgets::revealer_button::revealer_button_icon_label::{
    RevealerButtonIconLabelInit, RevealerButtonIconLabelInput, RevealerButtonIconLabelModel,
};
use mshell_common::WatcherToken;
use mshell_utils::audio_prefs::{display_alias, lock_prefs};
use relm4::gtk::prelude::*;
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, Controller, RelmWidgetExt, gtk,
};
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

/// The side of the audio graph a row belongs to (sinks or sources).
pub(crate) trait AudioDeviceKind: Sized + 'static {
    type Device: Send + Sync + 'static;

    /// The PipeWire/Pulse node name — the key for stored prefs.
    fn name(device: &Self::Device) -> String;
    fn description(device: &Self::Device) -> String;
    fn icon(device: &Arc<Self::Device>) -> &'static str;
    /// Whether `device` is the current default of its side.
    fn is_default(device: &Arc<Self::Device>) -> bool;
    /// Watch the side's default device; `token` cancels the watch.
    fn spawn_default_watcher(
        sender: &ComponentSender<DeviceRevealerButtonModel<Self>>,
        token: CancellationToken,
    );
    /// Make `device` the default (async; errors are dropped like any other
    /// click that the audio server refuses).
    fn make_default(device: Arc<Self::Device>);
    /// True for a margo-created combine-sink group (output side only).
    fn is_group(_name: &str) -> bool {
        false
    }
    /// Remove the group named `name` (only reachable when [`Self::is_group`]).
    fn disband(_name: String) {}
}

pub(crate) struct DeviceRevealerButtonModel<K: AudioDeviceKind> {
    device: Arc<K::Device>,
    content: Controller<RevealerButtonIconLabelModel>,
    watcher_token: WatcherToken,
    /// True for a margo-created `module-combine-sink` row — shows
    /// "Disband group" in the edit popover instead of just rename.
    is_group: bool,
    hidden: bool,
    is_default: bool,
}

#[derive(Debug)]
pub(crate) enum DeviceRevealerButtonInput {
    Clicked,
    DefaultDeviceChanged,
    Revealed,
    Hidden,
    /// The rename popover closed — read its entry and persist.
    EditCommitted(String),
    /// "Skip when cycling" switched.
    SetSkipped(bool),
    /// "Disband group" clicked — remove this combine-sink.
    Disband,
}

#[derive(Debug)]
pub(crate) enum DeviceRevealerButtonOutput {}

pub(crate) struct DeviceRevealerButtonInit<K: AudioDeviceKind> {
    pub device: Arc<K::Device>,
}

#[derive(Debug)]
pub(crate) enum DeviceRevealerButtonCommandOutput {
    DefaultDeviceChanged,
}

#[relm4::component(pub(crate))]
impl<K: AudioDeviceKind> Component for DeviceRevealerButtonModel<K> {
    type CommandOutput = DeviceRevealerButtonCommandOutput;
    type Input = DeviceRevealerButtonInput;
    type Output = DeviceRevealerButtonOutput;
    type Init = DeviceRevealerButtonInit<K>;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "audio-device",
            #[watch]
            set_class_active: ("active", model.is_default),

            #[name = "content_button"]
            gtk::Button {
                add_css_class: "audio-device-button",
                set_hexpand: true,
                set_vexpand: false,
                #[watch]
                set_tooltip_text: Some(&model.tooltip()),
                connect_clicked[sender] => move |_| {
                    sender.input(DeviceRevealerButtonInput::Clicked);
                },

                model.content.widget().clone() {},
            },

            #[name = "edit_button"]
            gtk::MenuButton {
                add_css_class: "ok-icon-button",
                set_icon_name: "view-more-horizontal-symbolic",
                set_valign: gtk::Align::Center,
                set_tooltip_text: Some("Name and cycling"),

                #[wrap(Some)]
                set_popover = &gtk::Popover {
                    // The menu ends at the screen's edge: open towards it.
                    set_halign: gtk::Align::End,
                    gtk::Box {
                        add_css_class: "audio-device-popover",
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-small", "dim-label"],
                            set_label: "Display name",
                            set_halign: gtk::Align::Start,
                        },

                        #[name = "alias_entry"]
                        gtk::Entry {
                            set_width_chars: 24,
                        },

                        gtk::Box {
                            set_spacing: 12,
                            gtk::Label {
                                add_css_class: "label-small",
                                set_label: "Skip when cycling",
                                set_xalign: 0.0,
                                set_hexpand: true,
                            },
                            #[name = "skip_switch"]
                            gtk::Switch {
                                set_valign: gtk::Align::Center,
                                set_active: model.hidden,
                                connect_active_notify[sender] => move |s| {
                                    sender.input(DeviceRevealerButtonInput::SetSkipped(s.is_active()));
                                },
                            },
                        },

                        gtk::Button {
                            add_css_class: "ok-button-error",
                            set_label: "Disband group",
                            set_visible: model.is_group,
                            connect_clicked[sender] => move |_| {
                                sender.input(DeviceRevealerButtonInput::Disband);
                            },
                        },
                    },
                },
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut watcher_token = WatcherToken::new();
        K::spawn_default_watcher(&sender, watcher_token.reset());

        let device_name = K::name(&params.device);
        let device_is_group = K::is_group(&device_name);
        let raw_description = K::description(&params.device);
        let prefs = lock_prefs().get(&device_name);
        let is_default = K::is_default(&params.device);
        let button_content = RevealerButtonIconLabelModel::builder()
            .launch(RevealerButtonIconLabelInit {
                label: display_alias(&device_name, &raw_description),
                icon_name: K::icon(&params.device).to_string(),
                secondary_icon_name: check_icon(is_default),
                subtitle: compute_subtitle(
                    device_is_group,
                    prefs.alias.is_some(),
                    prefs.hidden,
                    &raw_description,
                ),
            })
            .detach();

        let model = DeviceRevealerButtonModel {
            device: params.device,
            content: button_content,
            watcher_token,
            is_group: device_is_group,
            hidden: prefs.hidden,
            is_default,
        };

        let widgets = view_output!();

        // Pre-fill the popover from stored prefs each time it opens — it
        // isn't reactive (relm4 doesn't watch a plain gtk::Popover), so
        // this is the read side; `connect_closed` below is the write side.
        if let Some(popover) = widgets.edit_button.popover() {
            let entry = widgets.alias_entry.clone();
            let show_device_name = device_name.clone();
            popover.connect_show(move |_| {
                let prefs = lock_prefs().get(&show_device_name);
                entry.set_text(prefs.alias.as_deref().unwrap_or(""));
            });

            let entry = widgets.alias_entry.clone();
            let sender = sender.clone();
            popover.connect_closed(move |_| {
                sender.input(DeviceRevealerButtonInput::EditCommitted(
                    entry.text().to_string(),
                ));
            });
        }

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
            DeviceRevealerButtonInput::Clicked => {
                K::make_default(self.device.clone());
            }
            DeviceRevealerButtonInput::EditCommitted(alias) => {
                let device_name = K::name(&self.device);
                let alias = alias.trim();
                let alias = (!alias.is_empty()).then(|| alias.to_string());
                lock_prefs().set_alias(&device_name, alias);
                self.content
                    .emit(RevealerButtonIconLabelInput::SetLabel(display_alias(
                        &device_name,
                        &K::description(&self.device),
                    )));
                self.sync_subtitle();
            }
            DeviceRevealerButtonInput::SetSkipped(skipped) => {
                self.hidden = skipped;
                lock_prefs().set_hidden(&K::name(&self.device), skipped);
                self.sync_subtitle();
            }
            DeviceRevealerButtonInput::Disband => {
                if self.is_group {
                    K::disband(K::name(&self.device));
                }
            }
            DeviceRevealerButtonInput::DefaultDeviceChanged => {
                self.is_default = K::is_default(&self.device);
                self.content
                    .emit(RevealerButtonIconLabelInput::SetSecondaryIconName(
                        check_icon(self.is_default),
                    ));
            }
            DeviceRevealerButtonInput::Revealed => {
                K::spawn_default_watcher(&sender, self.watcher_token.reset());
            }
            DeviceRevealerButtonInput::Hidden => {
                self.watcher_token.reset();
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
            DeviceRevealerButtonCommandOutput::DefaultDeviceChanged => {
                sender.input(DeviceRevealerButtonInput::DefaultDeviceChanged);
            }
        }
    }
}

impl<K: AudioDeviceKind> DeviceRevealerButtonModel<K> {
    /// The whole name (the row cuts a long one in the middle) and what a
    /// click does.
    fn tooltip(&self) -> String {
        let name = display_alias(&K::name(&self.device), &K::description(&self.device));
        let action = if self.is_default {
            "In use"
        } else {
            "Use this device"
        };
        format!("{name}\n{action}")
    }

    fn sync_subtitle(&self) {
        let has_alias = lock_prefs().get(&K::name(&self.device)).alias.is_some();
        self.content
            .emit(RevealerButtonIconLabelInput::SetSubtitle(compute_subtitle(
                self.is_group,
                has_alias,
                self.hidden,
                &K::description(&self.device),
            )));
    }
}

/// The check of the device in use; no icon hides the slot.
fn check_icon(is_default: bool) -> String {
    if is_default {
        "object-select-symbolic".to_string()
    } else {
        String::new()
    }
}

/// What the name alone doesn't say: that a row is a group, what a renamed
/// device really is, that cycling skips it. Empty for a plain device (its
/// name is the title already); which one is in use is the check's to say.
fn compute_subtitle(
    is_group: bool,
    has_alias: bool,
    skipped: bool,
    raw_description: &str,
) -> String {
    let what = if is_group {
        Some("Combined output")
    } else if has_alias {
        Some(raw_description)
    } else {
        None
    };
    let skipped = skipped.then_some("Skipped when cycling");
    [what, skipped]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
}

#[cfg(test)]
mod tests {
    use super::compute_subtitle;

    #[test]
    fn a_group_row_is_labelled_as_combined_output() {
        assert_eq!(
            compute_subtitle(true, true, false, "Combined"),
            "Combined output"
        );
    }

    #[test]
    fn a_renamed_device_shows_its_real_name_underneath() {
        assert_eq!(compute_subtitle(false, true, false, "USB Mic"), "USB Mic");
    }

    #[test]
    fn a_plain_device_has_no_subtitle() {
        assert_eq!(compute_subtitle(false, false, false, "USB Mic"), "");
    }

    #[test]
    fn a_skipped_device_says_so() {
        assert_eq!(
            compute_subtitle(false, false, true, "USB Mic"),
            "Skipped when cycling"
        );
        assert_eq!(
            compute_subtitle(false, true, true, "USB Mic"),
            "USB Mic · Skipped when cycling"
        );
    }
}
