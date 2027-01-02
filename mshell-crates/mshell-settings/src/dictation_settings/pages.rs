//! What stands on each page of Settings → Dictation.

use mdikte::config::{Config, Corner, Deliver};
use mdikte::dictionary;
use mshell_services::{audio_service, margo_service};
use relm4::gtk;
use relm4::gtk::prelude::*;

use super::engines::{self, Role};
use super::fields::{choice, entry, heading, named, number, store, switch};
use super::{more, profiles};
use crate::row;

fn card(page: &gtk::Box, title: &str, rows: &[gtk::Box]) {
    heading(page, title);
    untitled(page, rows);
}

/// The one card of a page, or its first: the title of the page says what it is.
fn untitled(page: &gtk::Box, rows: &[gtk::Box]) {
    let card = row::card();
    for row in rows {
        card.append(row);
    }
    page.append(&card);
}

pub(super) fn general(page: &gtk::Box, config: &Config) {
    card(page, "Language", &languages(config));
    card(page, "Keys", &keys(config));
    card(page, "History", &history(config));
}

pub(super) fn recording(page: &gtk::Box, config: &Config) {
    card(page, "Microphone", &microphone(config));
    card(page, "Indicator", &indicator(config));
}

pub(super) fn listening(page: &gtk::Box, _: &Config) {
    page.append(&engines::section(Role::Listens));
}

pub(super) fn whisper(page: &gtk::Box, config: &Config) {
    untitled(page, &local(config));
    heading(page, "Models");
    page.append(&more::whisper_models());
}

pub(super) fn editing(page: &gtk::Box, config: &Config) {
    untitled(
        page,
        &[
            switch(
                "Put the text right",
                "A second engine takes out fillers and slips of the tongue and sets the punctuation. Without it you get what was heard.",
                config.editing.enabled,
                |config, on| config.editing.enabled = on,
            ),
            entry(
                "Rules of your own",
                "In place of the built-in ones. Blank: the built-in ones.",
                "",
                &config.editing.prompt,
                |config, prompt| config.editing.prompt = prompt,
            ),
        ],
    );
    heading(page, "Who edits");
    page.append(&engines::section(Role::Edits));
}

pub(super) fn text(page: &gtk::Box, config: &Config) {
    untitled(page, &delivery(config));
}

pub(super) fn dictionary(page: &gtk::Box, config: &Config) {
    page.append(&terms(config));
}

pub(super) fn profiles(page: &gtk::Box, config: &Config) {
    untitled(page, &profile_switches(config));
    page.append(&profiles::section());
}

pub(super) fn assistant(page: &gtk::Box, config: &Config) {
    untitled(page, &more::assistant(config));
}

pub(super) fn meetings(page: &gtk::Box, config: &Config) {
    untitled(page, &more::meetings(config));
}

pub(super) fn files(page: &gtk::Box, config: &Config) {
    untitled(page, &more::files(config));
}

fn languages(config: &Config) -> Vec<gtk::Box> {
    let languages = profiles::languages(("auto", "Found out by itself"));
    vec![
        choice(
            "Language",
            "What you speak.",
            &languages,
            &config.language,
            |config, language| config.language = language.into(),
        ),
        choice(
            "Second language",
            "What the second key listens for.",
            &languages,
            &config.second_language,
            |config, language| config.second_language = language.into(),
        ),
    ]
}

fn keys(config: &Config) -> Vec<gtk::Box> {
    let keys = named(&[
        ("", "None"),
        ("RightAlt", "Right Alt (AltGr)"),
        ("RightCtrl", "Right Ctrl"),
        ("RightShift", "Right Shift"),
        ("RightMeta", "Right Super"),
        ("CapsLock", "Caps Lock"),
        ("ScrollLock", "Scroll Lock"),
        ("Menu", "Menu"),
        ("F13", "F13"),
    ]);
    let keybinds = gtk::Button::with_label("Keybinds");
    keybinds.add_css_class("ok-button-surface");
    keybinds.connect_clicked(|_| crate::open_settings_at_section("keybinds"));
    vec![
        choice(
            "Hold to talk",
            "It records while the key is down; tapped twice, until it is tapped again. AltGr still types its characters.",
            &keys,
            &config.keys.hold,
            |config, key| config.keys.hold = key.into(),
        ),
        choice(
            "Hold for the second language",
            "",
            &keys,
            &config.keys.second_hold,
            |config, key| config.keys.second_hold = key.into(),
        ),
        row::with(
            "Other shortcuts",
            "A keybind of margo that runs mdikte toggle, cancel, pause, command, question or meeting toggle.",
            &keybinds,
        ),
    ]
}

fn delivery(config: &Config) -> Vec<gtk::Box> {
    let text = &config.text;
    let way = match text.deliver {
        Deliver::Auto => "auto",
        Deliver::Type => "type",
        Deliver::Paste => "paste",
        Deliver::Copy => "copy",
    };
    vec![
        choice(
            "How it gets into the window",
            "Typing leaves the clipboard alone. A text with line breaks is always pasted.",
            &named(&[
                ("auto", "Typed, a long one pasted"),
                ("type", "Typed"),
                ("paste", "Pasted"),
                ("copy", "Only copied"),
            ]),
            way,
            |config, way| {
                config.text.deliver = match way {
                    "type" => Deliver::Type,
                    "paste" => Deliver::Paste,
                    "copy" => Deliver::Copy,
                    _ => Deliver::Auto,
                }
            },
        ),
        choice(
            "Paste with",
            "",
            &named(&[
                ("auto", "What the program takes"),
                ("ctrl+v", "Ctrl+V"),
                ("ctrl+shift+v", "Ctrl+Shift+V"),
                ("shift+insert", "Shift+Insert"),
            ]),
            &text.paste_shortcut,
            |config, keys| config.text.paste_shortcut = keys.into(),
        ),
        switch(
            "Put the clipboard back",
            "After pasting, what was on it before is there again.",
            text.restore_clipboard,
            |config, on| config.text.restore_clipboard = on,
        ),
        switch(
            "A space at the end",
            "The next dictation then goes on behind this one.",
            text.append_space,
            |config, on| config.text.append_space = on,
        ),
        switch(
            "Spoken commands",
            "“New line”, “new paragraph” and “scratch that” do what they say, also in Turkish.",
            text.spoken_commands,
            |config, on| config.text.spoken_commands = on,
        ),
        entry(
            "Program for every text",
            "Gets it on its input, and what it prints is used. Blank: none.",
            "",
            &text.script,
            |config, script| config.text.script = script,
        ),
    ]
}

fn microphone(config: &Config) -> Vec<gtk::Box> {
    let recording = &config.recording;
    let mut microphones = named(&[("", "The one in use")]);
    if let Some(audio) = audio_service() {
        let devices = audio.input_devices.get();
        microphones.extend(
            devices
                .iter()
                .map(|device| (device.name.get(), device.description.get())),
        );
    }
    vec![
        choice(
            "Microphone",
            "",
            &microphones,
            &recording.source,
            |config, source| config.recording.source = source.into(),
        ),
        number(
            "Longest recording",
            "Minutes. In the last half minute the clock counts down.",
            (1.0, 59.0, 1.0),
            f64::from(recording.max_seconds) / 60.0,
            |config, minutes| config.recording.max_seconds = (minutes * 60.0) as u32,
        ),
        number(
            "Stop after silence",
            "Seconds without a word until it stops by itself; 0 never. Not while a key is held.",
            (0.0, 30.0, 0.5),
            recording.stop_after_silence,
            |config, seconds| config.recording.stop_after_silence = seconds,
        ),
        switch(
            "Leave out silence",
            "A recording in which nobody speaks is not sent to anybody.",
            recording.skip_silent,
            |config, on| config.recording.skip_silent = on,
        ),
        switch(
            "Drop invented phrases",
            "Whisper makes up “Thanks for watching” and the like for near silence.",
            recording.drop_invented,
            |config, on| config.recording.drop_invented = on,
        ),
        switch("A tone at both ends", "", recording.cues, |config, on| {
            config.recording.cues = on
        }),
        switch(
            "Silence the speakers",
            "While you speak, so that what they play is not written down too.",
            recording.mute_output,
            |config, on| config.recording.mute_output = on,
        ),
    ]
}

fn indicator(config: &Config) -> Vec<gtk::Box> {
    let indicator = &config.indicator;
    let corner = match indicator.corner {
        Corner::BottomLeft => "bottom-left",
        Corner::BottomRight => "bottom-right",
        Corner::TopLeft => "top-left",
        Corner::TopRight => "top-right",
    };
    let mut monitors = named(&[("", "The one in use")]);
    monitors.extend(margo_service().monitors.get().iter().map(|monitor| {
        let name = monitor.name.get();
        (name.clone(), name)
    }));
    vec![
        choice(
            "Corner",
            "",
            &named(&[
                ("bottom-left", "Bottom left"),
                ("bottom-right", "Bottom right"),
                ("top-left", "Top left"),
                ("top-right", "Top right"),
            ]),
            corner,
            |config, corner| {
                config.indicator.corner = match corner {
                    "bottom-right" => Corner::BottomRight,
                    "top-left" => Corner::TopLeft,
                    "top-right" => Corner::TopRight,
                    _ => Corner::BottomLeft,
                }
            },
        ),
        choice(
            "Screen",
            "",
            &monitors,
            &indicator.monitor,
            |config, monitor| config.indicator.monitor = monitor.into(),
        ),
        switch(
            "Follow to another screen",
            "While it is up, it moves along when you go to another one.",
            indicator.follow_pointer,
            |config, on| config.indicator.follow_pointer = on,
        ),
        switch(
            "Offer length and formality",
            "To click while you speak. Shown when a second engine edits the text.",
            indicator.choices,
            |config, on| config.indicator.choices = on,
        ),
    ]
}

fn local(config: &Config) -> Vec<gtk::Box> {
    let local = &config.local;
    vec![
        choice(
            "Runs on",
            "",
            &named(&[
                ("auto", "The graphics chip, if there is one"),
                ("cpu", "The processor"),
                ("0", "Graphics chip 0"),
                ("1", "Graphics chip 1"),
            ]),
            &local.device,
            |config, device| config.local.device = device.into(),
        ),
        switch(
            "Quicker for short recordings",
            "Up to 15 seconds of speech take about 40 % less time.",
            local.short_audio,
            |config, on| config.local.short_audio = on,
        ),
        switch(
            "Load the model at the start",
            "The first dictation does not wait for it then.",
            local.preload,
            |config, on| config.local.preload = on,
        ),
        number(
            "Free the memory after",
            "Minutes without a dictation; 0 never.",
            (0.0, 240.0, 5.0),
            f64::from(local.unload_minutes),
            |config, minutes| config.local.unload_minutes = minutes as u32,
        ),
        number(
            "Threads",
            "0 leaves it to the program.",
            (0.0, 64.0, 1.0),
            f64::from(local.threads),
            |config, threads| config.local.threads = threads as u32,
        ),
    ]
}

fn profile_switches(config: &Config) -> Vec<gtk::Box> {
    let profiles = &config.profiles;
    vec![
        switch(
            "Choose by program",
            "The window in front decides which of the profiles below counts.",
            profiles.by_app,
            |config, on| config.profiles.by_app = on,
        ),
        switch(
            "Apply the style",
            "Length, formality, sentences and punctuation.",
            profiles.style,
            |config, on| config.profiles.style = on,
        ),
        switch(
            "Translate",
            "Where a profile asks for it.",
            profiles.translation,
            |config, on| config.profiles.translation = on,
        ),
    ]
}

/// The dictionary as text, a line for each entry.
fn terms(config: &Config) -> gtk::Box {
    let card = row::card();
    card.append(&switch(
        "Learn from the dictations",
        "Names and terms that the editing engine sets right are kept after a few times.",
        config.dictionary.learn,
        |config, on| config.dictionary.learn = on,
    ));
    let line = row::stacked();
    let about = row::empty(
        "One in a line, so that they are written as you write them: Slurm. For a word that is misheard: bekap -> backup",
    );
    about.remove_css_class(row::CLASS);
    line.append(&about);
    let loaded = store().dictionary().entries;
    let words = gtk::TextView::new();
    words.add_css_class("settings-textview");
    words.set_wrap_mode(gtk::WrapMode::WordChar);
    words.set_top_margin(8);
    words.set_bottom_margin(8);
    words.set_left_margin(8);
    words.set_right_margin(8);
    mshell_common::a11y::name(&words, "Names and terms");
    let text: Vec<String> = loaded
        .iter()
        .map(|entry| match entry.spelling.as_str() {
            "" => entry.term.clone(),
            spelling => format!("{} -> {spelling}", entry.term),
        })
        .collect();
    words.buffer().set_text(&text.join("\n"));
    let leave = gtk::EventControllerFocus::new();
    let (view, known) = (words.downgrade(), std::cell::RefCell::new(loaded));
    leave.connect_leave(move |_| {
        let Some(buffer) = view.upgrade().map(|view| view.buffer()) else {
            return;
        };
        let (start, end) = buffer.bounds();
        let typed = dictionary::parse(&buffer.text(&start, &end, false));
        let written = store().change_dictionary(|dictionary| {
            let before = dictionary.entries.clone();
            dictionary.edit(typed, &known.borrow());
            known.replace(dictionary.entries.clone());
            dictionary.entries != before
        });
        if let Err(why) = written {
            tracing::warn!("the dictionary was not written: {why}");
        }
    });
    words.add_controller(leave);
    let scroller = gtk::ScrolledWindow::new();
    scroller.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    scroller.set_min_content_height(360);
    scroller.set_child(Some(&words));
    line.append(&scroller);
    card.append(&line);
    card
}

fn history(config: &Config) -> Vec<gtk::Box> {
    vec![
        number(
            "Dictations kept",
            "0 keeps all of them. They stay on this computer.",
            (0.0, 5000.0, 50.0),
            f64::from(config.history.limit),
            |config, limit| config.history.limit = limit as u32,
        ),
        switch(
            "Keep the recordings too",
            "Of one that failed it is always kept, so that it can be tried again.",
            config.history.keep_audio,
            |config, on| config.history.keep_audio = on,
        ),
    ]
}
