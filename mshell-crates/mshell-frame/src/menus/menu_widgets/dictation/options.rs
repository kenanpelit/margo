//! The options of the Dictation menu: what is changed now and then, without a
//! way through Settings. Every row writes by itself.

use std::cell::OnceCell;
use std::rc::Rc;

use mdikte::config::Config;
use mdikte::profiles::LANGUAGES;
use mshell_dictation::link;
use mshell_dictation::settings::change;
use mshell_services::audio_service;
use relm4::gtk;
use relm4::gtk::glib;
use relm4::gtk::prelude::{BoxExt, ButtonExt, ObjectExt, WidgetExt};

use crate::common_widgets::segmented::{Segmented, SegmentedStyle, segment_classes};
use crate::menus::kit;

/// Fill `page` with the values of `config`.
pub(super) fn fill(page: &gtk::Box, config: &Config, model_loaded: bool) {
    kit::clear(page);

    let list = kit::list();
    let mut languages = vec![("auto".to_string(), "Found out by itself".to_string())];
    languages.extend(
        LANGUAGES
            .iter()
            .map(|(code, name, _)| (code.to_string(), name.to_string())),
    );
    list.append(&choice(
        "Language",
        languages,
        &config.language,
        |config, language| config.language = language.into(),
    ));
    let mut microphones = vec![(String::new(), "The one in use".to_string())];
    if let Some(audio) = audio_service() {
        let devices = audio.input_devices.get();
        microphones.extend(
            devices
                .iter()
                .map(|device| (device.name.get(), device.description.get())),
        );
    }
    list.append(&choice(
        "Microphone",
        microphones,
        &config.recording.source,
        |config, source| config.recording.source = source.into(),
    ));
    page.append(&list);

    // Both are asked of whoever edits the text.
    let style = &config.profiles.default.style;
    page.append(&kit::section("Length"));
    page.append(&picker(
        &[("concise", "Short"), ("", "Normal"), ("complete", "Full")],
        &style.brevity,
        "brevity",
    ));
    page.append(&kit::section("Formality"));
    page.append(&picker(
        &[
            ("", "As spoken"),
            ("casual", "Casual"),
            ("neutral", "Neutral"),
            ("formal", "Formal"),
        ],
        &style.formality,
        "formality",
    ));
    if !config.editing.enabled {
        page.append(&kit::note(
            "Length and formality need somebody who edits: choose one under Engines.",
        ));
    }

    let list = kit::list();
    for (title, detail, on, write) in switches(config) {
        list.append(&switch(title, detail, on, write));
    }
    if model_loaded {
        let row = kit::row("", "Free the memory", "The next text then takes longer");
        let button = kit::row_button(&row);
        button.connect_clicked(|button| {
            link::request("unload");
            button.set_sensitive(false);
        });
        list.append(&button);
    }
    page.append(&list);
}

type Write = fn(&mut Config, bool);

fn switches(config: &Config) -> [(&'static str, &'static str, bool, Write); 6] {
    [
        (
            "Spoken commands",
            "“New line”, “scratch that”",
            config.text.spoken_commands,
            |config, on| config.text.spoken_commands = on,
        ),
        (
            "A space at the end",
            "The next text goes on behind it",
            config.text.append_space,
            |config, on| config.text.append_space = on,
        ),
        (
            "Silence the speakers",
            "While something is recorded",
            config.recording.mute_output,
            |config, on| config.recording.mute_output = on,
        ),
        (
            "A tone at both ends",
            "When a recording begins and ends",
            config.recording.cues,
            |config, on| config.recording.cues = on,
        ),
        (
            "Choose the profile by program",
            "The window in front decides",
            config.profiles.by_app,
            |config, on| config.profiles.by_app = on,
        ),
        (
            "Learn names and terms",
            "From what the editing engine sets right",
            config.dictionary.learn,
            |config, on| config.dictionary.learn = on,
        ),
    ]
}

fn switch(title: &str, detail: &str, on: bool, write: Write) -> gtk::Box {
    let row = kit::row("", title, detail);
    let switch = gtk::Switch::new();
    switch.set_valign(gtk::Align::Center);
    switch.set_active(on);
    mshell_common::a11y::name(&switch, title);
    switch.connect_state_set(move |_, on| {
        change(|config| write(config, on));
        glib::Propagation::Proceed
    });
    row.append(&switch);
    row.as_ref().clone()
}

/// A list of `(value, name)`; a value that is not in it is added and kept.
fn choice(
    title: &str,
    mut choices: Vec<(String, String)>,
    value: &str,
    write: fn(&mut Config, &str),
) -> gtk::Box {
    if !choices.iter().any(|(own, _)| own == value) {
        choices.push((value.to_string(), value.to_string()));
    }
    let row = kit::row("", title, "");
    let names: Vec<&str> = choices.iter().map(|(_, name)| name.as_str()).collect();
    let list = gtk::DropDown::from_strings(&names);
    // A long name of a microphone must not widen the menu.
    list.set_size_request(210, -1);
    list.set_hexpand(false);
    list.set_valign(gtk::Align::Center);
    let at = choices.iter().position(|(own, _)| own == value);
    list.set_selected(at.unwrap_or(0) as u32);
    mshell_common::a11y::name(&list, title);
    list.connect_selected_notify(move |list| {
        if let Some((value, _)) = choices.get(list.selected() as usize) {
            change(|config| write(config, value));
        }
    });
    row.append(&list);
    row.as_ref().clone()
}

/// One preference of the Default profile's style.
fn picker(
    choices: &'static [(&'static str, &'static str)],
    value: &str,
    preference: &'static str,
) -> gtk::Box {
    let names: Vec<&str> = choices.iter().map(|(_, name)| *name).collect();
    let at = choices.iter().position(|(own, _)| *own == value);
    // Weak: what is clicked must not keep the row alive that it stands in.
    let row: Rc<OnceCell<glib::WeakRef<gtk::Box>>> = Rc::default();
    let own = row.clone();
    let root = Segmented::new(
        &names,
        at.unwrap_or(usize::MAX),
        SegmentedStyle::ButtonRow,
        move |picked| {
            change(|config| set_style(config, preference, choices[picked].0));
            let Some(row) = own.get().and_then(glib::WeakRef::upgrade) else {
                return;
            };
            let buttons = std::iter::successors(row.first_child(), |b| b.next_sibling());
            for (at, button) in buttons.enumerate() {
                let classes = segment_classes(SegmentedStyle::ButtonRow, at == picked);
                button.set_css_classes(classes);
            }
        },
    )
    .root()
    .clone();
    let _ = row.set(root.downgrade());
    root
}

fn set_style(config: &mut Config, preference: &str, value: &str) {
    config.profiles.default.style.set(preference, value);
    // Picked here it has to count, also where styles were switched off.
    config.profiles.style |= !value.is_empty();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_switch_writes_the_value_it_shows() {
        for at in 0..switches(&Config::default()).len() {
            for on in [true, false] {
                let mut config = Config::default();
                let (title, _, _, write) = switches(&config)[at];
                write(&mut config, on);
                assert_eq!(switches(&config)[at].2, on, "{title}");
            }
        }
    }

    #[test]
    fn a_style_picked_in_the_menu_counts() {
        let mut config = Config::default();
        config.profiles.style = false;
        set_style(&mut config, "formality", "formal");
        assert_eq!(config.profiles.default.style.formality, "formal");
        assert!(config.profiles.style);
    }
}
