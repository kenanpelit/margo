use relm4::gtk;
use relm4::gtk::pango;
use relm4::gtk::prelude::*;
use relm4::prelude::*;
use std::ops::Not;

pub struct RevealerButtonIconLabelModel {
    pub label: String,
    pub icon_name: String,
    pub secondary_icon_name: String,
    /// Small dim line under the label — device port, group member
    /// summary, etc. Empty hides the line entirely, so callers that
    /// don't need it (network rows) render exactly as before.
    pub subtitle: String,
}

#[derive(Debug)]
pub enum RevealerButtonIconLabelInput {
    #[allow(dead_code)]
    SetSecondaryIconName(String),
    #[allow(dead_code)]
    SetLabel(String),
    #[allow(dead_code)]
    SetSubtitle(String),
}

pub struct RevealerButtonIconLabelInit {
    pub label: String,
    pub icon_name: String,
    pub secondary_icon_name: String,
    pub subtitle: String,
}

#[relm4::component(pub)]
impl SimpleComponent for RevealerButtonIconLabelModel {
    type Init = RevealerButtonIconLabelInit;
    type Input = RevealerButtonIconLabelInput;
    type Output = ();

    view! {
        gtk::Box{
            #[name = "image"]
            gtk::Image {
                add_css_class: "revealer-button-icon-label-icon",
                set_margin_end: 12,
                #[watch]
                set_icon_name: Some(model.icon_name.as_str()),
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_hexpand: true,
                set_valign: gtk::Align::Center,
                set_spacing: 0,

                #[name = "label"]
                gtk::Label {
                    add_css_class: "label-medium",
                    add_css_class: "revealer-button-title",
                    // The whole width, text at the start: an ellipsized label
                    // that is only as wide as its text ends up indented.
                    set_xalign: 0.0,
                    set_hexpand: true,
                    // Device names differ at the end ("… Digital Microphone" /
                    // "… Stereo Microphone"), so the middle gives way.
                    set_ellipsize: pango::EllipsizeMode::Middle,
                    #[watch]
                    set_label: model.label.as_str(),
                },

                #[name = "subtitle_label"]
                gtk::Label {
                    add_css_class: "revealer-button-subtitle",
                    set_xalign: 0.0,
                    set_hexpand: true,
                    set_ellipsize: pango::EllipsizeMode::End,
                    #[watch]
                    set_visible: !model.subtitle.is_empty(),
                    #[watch]
                    set_label: model.subtitle.as_str(),
                },
            },

            #[name = "secondary_image"]
            gtk::Image {
                #[watch]
                set_visible: model.secondary_icon_name.is_empty().not(),
                add_css_class: "revealer-button-icon-label-icon",
                set_margin_start: 12,
                #[watch]
                set_icon_name: Some(model.secondary_icon_name.as_str()),
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        _sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = RevealerButtonIconLabelModel {
            label: params.label,
            icon_name: params.icon_name,
            secondary_icon_name: params.secondary_icon_name,
            subtitle: params.subtitle,
        };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Self::Input, _sender: ComponentSender<Self>) {
        match msg {
            RevealerButtonIconLabelInput::SetSecondaryIconName(icon_name) => {
                self.secondary_icon_name = icon_name;
            }
            RevealerButtonIconLabelInput::SetLabel(label) => {
                self.label = label;
            }
            RevealerButtonIconLabelInput::SetSubtitle(subtitle) => {
                self.subtitle = subtitle;
            }
        }
    }
}
