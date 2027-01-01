//! Dictation — bar pill for the mdikte service: a microphone, the clock while
//! something is recorded, and a sign while a text is made. Click opens the
//! Dictation menu, a middle click starts and stops a recording.

use mdikte::service::{State, Status};
use mshell_dictation::link::{self, Heard};
use relm4::gtk::prelude::{BoxExt, ButtonExt, GestureSingleExt, OrientableExt, WidgetExt};
use relm4::gtk::{Orientation, gdk};
use relm4::{Component, ComponentParts, ComponentSender, RelmWidgetExt, gtk};
use tokio::sync::broadcast::error::RecvError;

pub(crate) struct DictationModel {
    status: Option<Box<Status>>,
    seconds: u64,
    orientation: Orientation,
}

#[derive(Debug)]
pub(crate) enum DictationInput {
    Clicked,
    Toggle,
}

#[derive(Debug)]
pub(crate) enum DictationOutput {
    Clicked,
}

pub(crate) struct DictationInit {
    pub(crate) orientation: Orientation,
}

#[derive(Debug)]
pub(crate) enum DictationCommandOutput {
    Status(Option<Box<Status>>),
    Seconds(u64),
}

/// The next thing the service says. What was missed is made up for by asking
/// for the state again.
pub(crate) async fn next_event(
    heard: &mut tokio::sync::broadcast::Receiver<Heard>,
) -> Option<Heard> {
    match heard.recv().await {
        Ok(event) => Some(event),
        Err(RecvError::Lagged(_)) => Some(Heard::Status(link::status())),
        Err(RecvError::Closed) => None,
    }
}

fn label(status: Option<&Status>, seconds: u64) -> String {
    let clock = |seconds: u64| match seconds / 3600 {
        0 => format!("{}:{:02}", seconds / 60, seconds % 60),
        hours => format!("{hours}:{:02}:{:02}", seconds / 60 % 60, seconds % 60),
    };
    if status.is_some_and(|status| status.meeting) {
        return clock(seconds);
    }
    match status.map(|status| status.state) {
        Some(State::Recording) => clock(seconds),
        Some(State::Busy) => "…".into(),
        _ => String::new(),
    }
}

fn tooltip(status: Option<&Status>) -> String {
    let Some(status) = status else {
        return "Dictation: the service is not running".into();
    };
    let state = match status.state {
        _ if status.meeting => "recording a meeting",
        State::Recording if status.paused => "paused",
        State::Recording => "recording",
        State::Busy => status.stage.as_str(),
        State::Idle => "ready",
    };
    let mut text = format!(
        "Dictation: {state}\nListens: {}",
        status.hearing.facts().name
    );
    if let Some(editor) = status.editing {
        text += &format!("\nEdits: {}", editor.facts().name);
    }
    text + "\n\nClick: engines and the last texts · middle click: record"
}

#[relm4::component(pub)]
impl Component for DictationModel {
    type CommandOutput = DictationCommandOutput;
    type Input = DictationInput;
    type Output = DictationOutput;
    type Init = DictationInit;

    view! {
        #[root]
        gtk::Box {
            set_css_classes: &["dictation-bar-widget", "ok-button-surface", "ok-bar-widget"],
            #[watch]
            set_class_active: ("recording", model.records()),
            #[watch]
            set_class_active: ("active", model.is(State::Busy)),
            set_hexpand: model.orientation == Orientation::Vertical,
            set_vexpand: model.orientation == Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,
            set_has_tooltip: true,
            #[watch]
            set_tooltip_text: Some(&tooltip(model.status.as_deref())),

            gtk::Button {
                set_css_classes: &["ok-button-flat"],
                set_hexpand: false,
                set_vexpand: false,
                connect_clicked => DictationInput::Clicked,
                add_controller = gtk::GestureClick {
                    set_button: gdk::BUTTON_MIDDLE,
                    connect_pressed[sender] => move |_, _, _, _| {
                        sender.input(DictationInput::Toggle);
                    },
                },

                gtk::Box {
                    set_orientation: Orientation::Horizontal,
                    set_spacing: 4,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,

                    gtk::Image {
                        #[watch]
                        set_icon_name: Some(if model.status.is_some() {
                            "microphone-sensitivity-high-symbolic"
                        } else {
                            "microphone-sensitivity-muted-symbolic"
                        }),
                    },
                    gtk::Label {
                        add_css_class: "dictation-bar-label",
                        #[watch]
                        set_label: &label(model.status.as_deref(), model.seconds),
                        #[watch]
                        set_visible: model.orientation == Orientation::Horizontal
                            && !label(model.status.as_deref(), model.seconds).is_empty(),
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
        sender.command(|out, shutdown| {
            shutdown
                .register(async move {
                    let mut heard = link::subscribe();
                    let _ = out.send(DictationCommandOutput::Status(link::status()));
                    let mut shown = 0;
                    while let Some(event) = next_event(&mut heard).await {
                        let news = match event {
                            Heard::Status(status) => DictationCommandOutput::Status(status),
                            // Sixteen of them a second, of which one is news.
                            Heard::Level { seconds, .. } | Heard::Levels { seconds, .. }
                                if seconds as u64 != shown =>
                            {
                                shown = seconds as u64;
                                DictationCommandOutput::Seconds(shown)
                            }
                            _ => continue,
                        };
                        if out.send(news).is_err() {
                            break;
                        }
                    }
                })
                .drop_on_shutdown()
        });
        let model = DictationModel {
            status: link::status(),
            seconds: 0,
            orientation: params.orientation,
        };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            DictationInput::Clicked => {
                let _ = sender.output(DictationOutput::Clicked);
            }
            DictationInput::Toggle => link::request("toggle"),
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            DictationCommandOutput::Status(status) => {
                self.status = status;
                if !self.records() {
                    self.seconds = 0;
                }
            }
            DictationCommandOutput::Seconds(seconds) => self.seconds = seconds,
        }
    }
}

impl DictationModel {
    /// A microphone is open.
    fn records(&self) -> bool {
        self.is(State::Recording) || self.status.as_ref().is_some_and(|s| s.meeting)
    }

    fn is(&self, state: State) -> bool {
        self.status.as_ref().is_some_and(|s| s.state == state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pill_says_what_is_going_on() {
        let status = |state| Status {
            state,
            stage: "Transcribing…".into(),
            ..Status::default()
        };
        assert_eq!(label(None, 0), "");
        assert_eq!(label(Some(&status(State::Idle)), 9), "");
        assert_eq!(label(Some(&status(State::Recording)), 67), "1:07");
        assert!(tooltip(None).contains("not running"));
        assert!(tooltip(Some(&status(State::Busy))).contains("Transcribing…"));
        assert!(tooltip(Some(&status(State::Idle))).contains("Listens: Whisper"));
    }
}
