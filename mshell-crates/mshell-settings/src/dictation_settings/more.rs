//! Settings → Dictation: the assistant, meetings, files, and the whisper models
//! there are to have.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use mdikte::config::Config;
use mdikte::download::{self, MODELS, Model};
use mdikte::engines::{ENGINES, Engine};
use mdikte::meeting::Shelf;
use mdikte::models::{self, Kind};
use mdikte::program::Stop;
use mdikte::store::default_dir;
use mshell_services::audio_service;
use relm4::gtk;
use relm4::gtk::prelude::*;
use relm4::gtk::{gio, glib};

use super::fields::{choice, entry, load, named, number, switch};
use crate::row;

const EFFORTS: &[(&str, &str)] = &[
    ("none", "Off"),
    ("", "The model's own"),
    ("low", "Low"),
    ("medium", "Medium"),
    ("high", "High"),
];

fn editors(without: Option<Engine>) -> Vec<(String, String)> {
    ENGINES
        .iter()
        .filter(|facts| facts.edits && Some(facts.engine) != without)
        .map(|facts| (facts.engine.id().to_string(), facts.name.to_string()))
        .collect()
}

pub(super) fn assistant(config: &Config) -> Vec<gtk::Box> {
    let assistant = &config.assistant;
    vec![
        choice(
            "Who answers",
            "mdikte command records something for it to do; mdikte question asks about the selected text, and only Claude or a service with a key gets that.",
            &editors(None),
            assistant.engine.id(),
            |config, id| {
                if let Some(engine) = Engine::from_id(id) {
                    config.assistant.engine = engine;
                }
            },
        ),
        entry(
            "Model",
            "Blank: the one shown, or what the program is set to.",
            assistant.model(),
            assistant
                .models
                .get(&assistant.engine)
                .map_or("", String::as_str),
            |config, model| {
                let engine = config.assistant.engine;
                if model.is_empty() {
                    config.assistant.models.remove(&engine);
                } else {
                    config.assistant.models.insert(engine, model);
                }
            },
        ),
        choice(
            "Thinking",
            "",
            &named(EFFORTS),
            &assistant.effort,
            |config, effort| config.assistant.effort = effort.into(),
        ),
        choice(
            "Claude may",
            "What it does without asking, as nobody is there to be asked.",
            &named(&[
                ("auto", "Decide by itself what is safe"),
                ("acceptEdits", "Change files"),
                ("dontAsk", "Only what its own rules allow"),
                ("plan", "Only read"),
            ]),
            &assistant.permissions,
            |config, mode| config.assistant.permissions = mode.into(),
        ),
        choice(
            "Codex may",
            "",
            &named(&[
                ("workspace-write", "Write in its folder"),
                ("read-only", "Only read"),
            ]),
            &assistant.sandbox,
            |config, sandbox| config.assistant.sandbox = sandbox.into(),
        ),
        entry(
            "Folder",
            "Where the programs work. Blank: your home folder.",
            "~",
            &assistant.folder,
            |config, folder| config.assistant.folder = folder,
        ),
        switch(
            "Type the answer",
            "Into the window in front. Otherwise it is copied.",
            assistant.type_answer,
            |config, on| config.assistant.type_answer = on,
        ),
        number(
            "A conversation goes on for",
            "Minutes after the last command; 0 begins a new one every time.",
            (0.0, 240.0, 5.0),
            f64::from(assistant.remember_minutes),
            |config, minutes| config.assistant.remember_minutes = minutes as u32,
        ),
        entry(
            "Instruction",
            "In place of the built-in one.",
            "",
            &assistant.prompt,
            |config, prompt| config.assistant.prompt = prompt,
        ),
    ]
}

pub(super) fn meetings(config: &Config) -> Vec<gtk::Box> {
    let meetings = &config.meetings;
    let mut outputs = named(&[("", "The one in use")]);
    if let Some(audio) = audio_service() {
        let devices = audio.output_devices.get();
        outputs.extend(
            devices
                .iter()
                .map(|device| (device.name.get(), device.description.get())),
        );
    }
    let folder = gtk::Button::with_label("Open the folder");
    folder.add_css_class("ok-button-surface");
    folder.connect_clicked(|_| {
        let dir = default_dir().join("meetings");
        let opened = std::fs::create_dir_all(&dir)
            .map_err(|why| why.to_string())
            .and_then(|()| mshell_process::desktop::open(&dir).map_err(|why| why.to_string()));
        if let Err(why) = opened {
            tracing::warn!("the meetings could not be shown: {why}");
        }
    });
    let count = Shelf::new(&default_dir()).list().len();
    vec![
        row::with(
            "Recorded meetings",
            &match count {
                0 => {
                    "None yet. Start one from the menu in the bar. Tell the others that you record."
                        .to_string()
                }
                count => format!("{count}, each with its minutes and the transcript."),
            },
            &folder,
        ),
        choice(
            "Who writes the minutes",
            "Gets the whole transcript.",
            &editors(Some(Engine::Antigravity)),
            meetings.engine.id(),
            |config, id| {
                if let Some(engine) = Engine::from_id(id) {
                    config.meetings.engine = engine;
                }
            },
        ),
        choice(
            "The others come out of",
            "What this output plays is recorded as their side.",
            &outputs,
            &meetings.output,
            |config, output| config.meetings.output = output.into(),
        ),
        entry("Your name", "", "Me", &meetings.my_name, |config, name| {
            config.meetings.my_name = name;
        }),
        entry(
            "The other side's name",
            "",
            "Other side",
            &meetings.their_name,
            |config, name| config.meetings.their_name = name,
        ),
        entry(
            "Who takes part",
            "Names with commas, so that they are written right.",
            "",
            &meetings.participants.join(", "),
            |config, names| {
                config.meetings.participants = names
                    .split(',')
                    .map(|name| name.trim().to_string())
                    .filter(|name| !name.is_empty())
                    .collect();
            },
        ),
        switch(
            "Put the transcript right first",
            "By the engine that edits dictations.",
            meetings.edit,
            |config, on| config.meetings.edit = on,
        ),
        switch(
            "Keep the recording",
            "Otherwise it is deleted once the minutes are written.",
            meetings.keep_audio,
            |config, on| config.meetings.keep_audio = on,
        ),
    ]
}

pub(super) fn files(config: &Config) -> Vec<gtk::Box> {
    let files = &config.files;
    vec![
        switch(
            "Subtitles",
            "An .srt beside the text. It needs an engine that gives times, like Whisper.",
            files.times,
            |config, on| config.files.times = on,
        ),
        number(
            "Longest line of a subtitle",
            "Characters; 0 does not break them.",
            (0.0, 120.0, 1.0),
            f64::from(files.wrap),
            |config, wrap| config.files.wrap = wrap as u32,
        ),
        switch(
            "Say who speaks",
            "OpenAI can tell, and some models on OpenRouter, like elevenlabs/scribe-v2.",
            files.speakers,
            |config, on| config.files.speakers = on,
        ),
        switch(
            "Put the text right",
            "By the engine that edits dictations.",
            files.edit,
            |config, on| config.files.edit = on,
        ),
    ]
}

/// Every whisper model, with a button for the ones that are not here.
pub(super) fn whisper_models() -> gtk::Box {
    let here = models::installed(Kind::Whisper, &load().local, &default_dir());
    let card = row::card();
    for model in MODELS {
        let about = format!("{} · {} MB", model.about, model.bytes / 1_000_000);
        let line = row::item("", download::short(model.name), &about);
        let side = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        side.set_valign(gtk::Align::Center);
        line.append(&side);
        if here.iter().any(|name| name == model.name) {
            side.append(&state("Here"));
        } else {
            side.append(&get_button(model, &side));
        }
        card.append(line.as_ref());
    }
    card
}

fn state(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.add_css_class("label-small");
    label
}

/// A download of this session. It goes on when its page is closed or built
/// anew, and the next page shows it again.
struct Fetch {
    bytes: Arc<AtomicU64>,
    failed: Option<String>,
}

thread_local! {
    /// By the name of the model; one that is done is taken out.
    static FETCHES: RefCell<HashMap<&'static str, Fetch>> = RefCell::default();
}

fn fetch(model: &'static Model) {
    let bytes = Arc::new(AtomicU64::new(0));
    let started = Fetch {
        bytes: bytes.clone(),
        failed: None,
    };
    FETCHES.with_borrow_mut(|all| all.insert(model.name, started));
    glib::spawn_future_local(async move {
        let done = gio::spawn_blocking(move || {
            let progress = |here| bytes.store(here, Ordering::Relaxed);
            download::fetch(model, &default_dir(), &Stop::default(), &progress)
        })
        .await;
        FETCHES.with_borrow_mut(|all| match done {
            Ok(Ok(_)) => {
                all.remove(model.name);
            }
            failed => {
                let why = match failed {
                    Ok(Err(why)) => why,
                    _ => "The download failed.".into(),
                };
                if let Some(fetch) = all.get_mut(model.name) {
                    fetch.failed = Some(why);
                }
            }
        });
    });
}

fn get_button(model: &'static Model, side: &gtk::Box) -> gtk::Button {
    let button = gtk::Button::with_label("Download");
    button.add_css_class("ok-button-surface");
    if FETCHES.with_borrow(|all| all.contains_key(model.name)) {
        follow(model, &button, side);
    }
    let side = side.downgrade();
    button.connect_clicked(move |button| {
        if let Some(side) = side.upgrade() {
            fetch(model);
            follow(model, button, &side);
        }
    });
    button
}

/// Show on `button` how far the download is, until it is over.
fn follow(model: &'static Model, button: &gtk::Button, side: &gtk::Box) {
    button.set_sensitive(false);
    let (button, side) = (button.downgrade(), side.downgrade());
    let show = move || {
        let (Some(button), Some(side)) = (button.upgrade(), side.upgrade()) else {
            return glib::ControlFlow::Break;
        };
        FETCHES.with_borrow(|all| match all.get(model.name) {
            None => {
                side.remove(&button);
                side.append(&state("Here"));
                glib::ControlFlow::Break
            }
            Some(Fetch {
                failed: Some(why), ..
            }) => {
                button.set_sensitive(true);
                button.set_label("Try again");
                button.set_tooltip_text(Some(why));
                glib::ControlFlow::Break
            }
            Some(fetch) => {
                let percent = fetch.bytes.load(Ordering::Relaxed) * 100 / model.bytes;
                button.set_label(&format!("{percent} %"));
                glib::ControlFlow::Continue
            }
        })
    };
    if show().is_continue() {
        glib::timeout_add_local(Duration::from_millis(300), show);
    }
}
