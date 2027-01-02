//! Settings → Dictation: everything in `~/.config/margo/mdikte.toml`, which
//! belongs to the mdikte service, a page for each part of it. The rows are
//! built in code and write on change; the service reads the file again when it
//! is told.

mod engines;
mod fields;
mod more;
mod pages;
mod profiles;

use std::hash::{DefaultHasher, Hash, Hasher};

use mdikte::config::Config;
use mdikte::models::{self, Kind};
use mdikte::store::default_dir;
use mshell_dictation::link::{self, Heard};
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use tokio::sync::broadcast::error::RecvError;

use crate::row::Note;
use fields::{load, store};

/// One page of the group.
pub(crate) struct Page {
    /// The last part of its route, `dictation/<name>`.
    pub name: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
    /// The line below its title.
    about: &'static str,
    fill: fn(&gtk::Box, &Config),
}

/// In the order a dictation goes through them, then what else the service does.
pub(crate) const PAGES: &[Page] = &[
    Page {
        name: "general",
        label: "General",
        icon: "settings-symbolic",
        about: "Hold a key, talk, and the text is typed into the window in front.",
        fill: pages::general,
    },
    Page {
        name: "recording",
        label: "Recording",
        icon: "media-record-symbolic",
        about: "The microphone, when a recording ends, and the sign on the screen.",
        fill: pages::recording,
    },
    Page {
        name: "listening",
        label: "Listening",
        icon: "audio-headphones-symbolic",
        about: "Who writes down what you say.",
        fill: pages::listening,
    },
    Page {
        name: "whisper",
        label: "Whisper",
        icon: "cpu-symbolic",
        about: "The engine on this computer: where it runs, and its models.",
        fill: pages::whisper,
    },
    Page {
        name: "editing",
        label: "Editing",
        icon: "document-edit-symbolic",
        about: "Who puts the text right before you get it.",
        fill: pages::editing,
    },
    Page {
        name: "text",
        label: "Text",
        icon: "insert-text-symbolic",
        about: "How the text gets into the window in front.",
        fill: pages::text,
    },
    Page {
        name: "dictionary",
        label: "Dictionary",
        icon: "accessories-dictionary-symbolic",
        about: "Names and terms, written as you write them.",
        fill: pages::dictionary,
    },
    Page {
        name: "profiles",
        label: "Profiles",
        icon: "window-symbolic",
        about: "How a text should read, for each program.",
        fill: pages::profiles,
    },
    Page {
        name: "assistant",
        label: "Assistant",
        icon: "ai-agents-symbolic",
        about: "Say what is to be done, or ask about the text you selected.",
        fill: pages::assistant,
    },
    Page {
        name: "meetings",
        label: "Meetings",
        icon: "system-users-symbolic",
        about: "Both sides recorded and written down, with minutes.",
        fill: pages::meetings,
    },
    Page {
        name: "files",
        label: "Files",
        icon: "audio-x-generic-symbolic",
        about: "Writes down audio and video files. File… in the menu of the bar starts one.",
        fill: pages::files,
    },
];

/// A number for what the pages show. Another page, the menu in the bar or a
/// hand in the file may have changed it since a page was built.
pub(crate) fn state() -> u64 {
    let mut state = DefaultHasher::new();
    std::fs::read(mdikte::config::path()).ok().hash(&mut state);
    for entry in store().dictionary().entries {
        (entry.term, entry.spelling).hash(&mut state);
    }
    let local = load().local;
    for kind in [Kind::Whisper, Kind::Llama] {
        models::installed(kind, &local, &default_dir()).hash(&mut state);
    }
    engines::keys_changed().hash(&mut state);
    state.finish()
}

pub(crate) struct DictationSettingsModel {
    page: &'static Page,
    running: bool,
    /// Why the settings file cannot be read.
    broken: String,
}

#[derive(Debug)]
pub(crate) enum DictationSettingsInput {
    Start,
}

#[derive(Debug)]
pub(crate) enum DictationSettingsOutput {}

pub(crate) struct DictationSettingsInit {
    pub page: &'static Page,
}

#[relm4::component(pub)]
impl Component for DictationSettingsModel {
    type CommandOutput = bool;
    type Input = DictationSettingsInput;
    type Output = DictationSettingsOutput;
    type Init = DictationSettingsInit;

    view! {
        #[root]
        gtk::ScrolledWindow {
            set_vscrollbar_policy: gtk::PolicyType::Automatic,
            set_hscrollbar_policy: gtk::PolicyType::Never,
            set_propagate_natural_height: false,
            set_propagate_natural_width: false,
            set_hexpand: true,
            set_vexpand: true,

            #[name = "page"]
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
                        set_icon_name: Some(model.page.icon),
                        set_valign: gtk::Align::Center,
                    },
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_valign: gtk::Align::Center,
                        gtk::Label {
                            add_css_class: "settings-hero-title",
                            set_label: model.page.label,
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            add_css_class: "settings-hero-subtitle",
                            set_label: model.page.about,
                            set_halign: gtk::Align::Start,
                            set_xalign: 0.0,
                            set_wrap: true,
                        },
                    },
                },

                gtk::Box {
                    add_css_class: "boxed-list",
                    set_orientation: gtk::Orientation::Vertical,
                    #[watch]
                    set_visible: !model.running || !model.broken.is_empty(),
                    #[template]
                    Note {
                        set_label: &model.broken,
                        set_visible: !model.broken.is_empty(),
                    },
                    #[template]
                    crate::row::Row {
                        #[watch]
                        set_visible: !model.running,
                        #[template_child] title { set_label: "The service is not running" },
                        #[template_child] desc { set_label: "Nothing is recorded until it does. It starts with the session by itself." },
                        gtk::Button {
                            add_css_class: "ok-button-surface",
                            set_valign: gtk::Align::Center,
                            set_label: "Start",
                            connect_clicked => DictationSettingsInput::Start,
                        },
                    },
                },
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = DictationSettingsModel {
            page: params.page,
            running: link::status().is_some(),
            broken: Config::load(&mdikte::config::path())
                .err()
                .map(|why| format!("The settings cannot be read, and are not changed here: {why}"))
                .unwrap_or_default(),
        };
        let widgets = view_output!();
        (model.page.fill)(&widgets.page, &load());
        sender.command(|out, shutdown| {
            shutdown
                .register(async move {
                    let mut heard = link::subscribe();
                    let mut running = link::status().is_some();
                    let _ = out.send(running);
                    loop {
                        let now = match heard.recv().await {
                            Ok(Heard::Status(status)) => status.is_some(),
                            Ok(_) => continue,
                            Err(RecvError::Lagged(_)) => link::status().is_some(),
                            Err(RecvError::Closed) => break,
                        };
                        if now != running {
                            running = now;
                            if out.send(now).is_err() {
                                break;
                            }
                        }
                    }
                })
                .drop_on_shutdown()
        });
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _: ComponentSender<Self>, _: &Self::Root) {
        match message {
            DictationSettingsInput::Start => {
                let started = std::process::Command::new("systemctl")
                    .args(["--user", "start", "--no-block", "mdikte.service"])
                    .spawn();
                match started {
                    Ok(mut child) => {
                        std::thread::spawn(move || child.wait());
                    }
                    Err(why) => tracing::warn!("mdikte was not started: {why}"),
                }
            }
        }
    }

    fn update_cmd(&mut self, running: bool, _: ComponentSender<Self>, _: &Self::Root) {
        self.running = running;
    }
}

#[cfg(test)]
mod tests {
    use super::PAGES;
    use std::collections::HashSet;

    #[test]
    fn every_page_has_a_name_and_an_icon_of_its_own() {
        let names: HashSet<_> = PAGES.iter().map(|page| page.name).collect();
        let icons: HashSet<_> = PAGES.iter().map(|page| page.icon).collect();
        assert_eq!((names.len(), icons.len()), (PAGES.len(), PAGES.len()));
    }
}
