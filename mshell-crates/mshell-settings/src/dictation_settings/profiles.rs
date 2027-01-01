//! Profiles: how a text should read, for everything and for the programs and
//! sites that have one of their own.

use mdikte::config::Config;
use mdikte::profiles::{LANGUAGES, Profile};
use relm4::gtk;
use relm4::gtk::glib;
use relm4::gtk::prelude::*;

use super::fields::{change, choice, entry, load, named};
use crate::row;

/// The Default profile has no id.
fn find<'a>(config: &'a mut Config, id: &str) -> Option<&'a mut Profile> {
    if id.is_empty() {
        return Some(&mut config.profiles.default);
    }
    config.profiles.named.iter_mut().find(|p| p.id == id)
}

fn listed(text: &str) -> Vec<String> {
    text.split(',')
        .map(|word| word.trim().to_string())
        .filter(|word| !word.is_empty())
        .collect()
}

pub(super) fn languages(first: (&str, &str)) -> Vec<(String, String)> {
    let mut languages = named(&[first]);
    languages.extend(
        LANGUAGES
            .iter()
            .map(|(code, name, _)| (code.to_string(), name.to_string())),
    );
    languages
}

/// All profiles and a button for a new one; built anew when one comes or goes.
pub(super) fn section() -> gtk::Box {
    let section = gtk::Box::new(gtk::Orientation::Vertical, 16);
    fill(&section);
    section
}

fn fill(section: &gtk::Box) {
    while let Some(child) = section.first_child() {
        section.remove(&child);
    }
    let profiles = load().profiles;
    section.append(&card(&profiles.default, section));
    for profile in &profiles.named {
        section.append(&card(profile, section));
    }
    let add = gtk::Button::with_label("Add a profile");
    add.add_css_class("ok-button-surface");
    add.set_halign(gtk::Align::Start);
    let page = section.downgrade();
    add.connect_clicked(move |_| {
        let now = glib::real_time();
        change(|config| {
            config.profiles.named.push(Profile {
                id: format!("{now:x}"),
                name: "New profile".into(),
                ..Profile::default()
            });
        });
        refill(&page);
    });
    section.append(&add);
}

/// Not at once: the button that was clicked is among what goes.
fn refill(section: &glib::WeakRef<gtk::Box>) {
    let section = section.clone();
    glib::idle_add_local_once(move || {
        if let Some(section) = section.upgrade() {
            fill(&section);
        }
    });
}

fn card(profile: &Profile, section: &gtk::Box) -> gtk::Box {
    let card = row::card();
    let id = profile.id.clone();
    // Writes one value of this profile.
    let text =
        |title: &str, desc: &str, hint: &str, value: &str, write: fn(&mut Profile, String)| {
            let id = id.clone();
            entry(title, desc, hint, value, move |config, value| {
                if let Some(profile) = find(config, &id) {
                    write(profile, value);
                }
            })
        };
    let pick = |title: &str,
                desc: &str,
                choices: &[(String, String)],
                value: &str,
                write: fn(&mut Profile, &str)| {
        let id = id.clone();
        choice(title, desc, choices, value, move |config, value| {
            if let Some(profile) = find(config, &id) {
                write(profile, value);
            }
        })
    };
    if id.is_empty() {
        card.append(&row::with(
            "Everywhere else",
            "For every program without a profile of its own.",
            &gtk::Box::new(gtk::Orientation::Horizontal, 0),
        ));
    } else {
        let name = text("Name", "", "", &profile.name, |p, name| p.name = name);
        let delete = gtk::Button::from_icon_name("user-trash-symbolic");
        delete.add_css_class("ok-button-flat");
        delete.set_valign(gtk::Align::Center);
        delete.set_tooltip_text(Some("Delete this profile"));
        mshell_common::a11y::name(&delete, "Delete this profile");
        let (gone, page) = (id.clone(), section.downgrade());
        delete.connect_clicked(move |_| {
            change(|config| config.profiles.named.retain(|p| p.id != gone));
            refill(&page);
        });
        name.append(&delete);
        card.append(&name);
        card.append(&text(
            "Programs",
            "Application ids or short names, with commas: kitty, org.telegram.desktop",
            "kitty, code",
            &profile.apps.join(", "),
            |p, apps| p.apps = listed(&apps),
        ));
        card.append(&text(
            "Sites",
            "Words in the title of a browser's tab, with commas.",
            "gmail, github",
            &profile.sites.join(", "),
            |p, sites| p.sites = listed(&sites),
        ));
    }
    card.append(&pick(
        "Translate into",
        "Needs an engine that edits.",
        &languages(("", "Nothing")),
        &profile.translate_to,
        |p, language| p.translate_to = language.into(),
    ));
    card.append(&pick(
        "Formality",
        "",
        &named(&[
            ("", "As spoken"),
            ("casual", "Casual"),
            ("neutral", "Neutral"),
            ("formal", "Formal"),
        ]),
        &profile.style.formality,
        |p, value| p.style.set("formality", value),
    ));
    card.append(&pick(
        "Length",
        "",
        &named(&[("concise", "Short"), ("", "Normal"), ("complete", "Full")]),
        &profile.style.brevity,
        |p, value| p.style.set("brevity", value),
    ));
    card.append(&pick(
        "Sentences",
        "",
        &named(&[("", "As spoken"), ("short", "Short"), ("long", "Long")]),
        &profile.style.sentences,
        |p, value| p.style.set("sentences", value),
    ));
    card.append(&pick(
        "Punctuation",
        "",
        &named(&[
            ("", "As it comes"),
            ("minimal", "Light"),
            ("expressive", "Expressive"),
        ]),
        &profile.style.punctuation,
        |p, value| p.style.set("punctuation", value),
    ));
    card.append(&text(
        "Instruction",
        "One sentence for the engine that edits.",
        "Keep command names in backticks.",
        &profile.instruction,
        |p, instruction| p.instruction = instruction,
    ));
    card
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_typed_with_commas() {
        assert_eq!(listed(" kitty, , code ,"), ["kitty", "code"]);
        assert!(listed(" ").is_empty());
    }

    #[test]
    fn the_default_profile_is_the_one_without_an_id() {
        let mut config = Config::default();
        config.profiles.named.push(Profile {
            id: "1".into(),
            ..Profile::default()
        });
        find(&mut config, "").unwrap().name = "a".into();
        find(&mut config, "1").unwrap().name = "b".into();
        assert!(find(&mut config, "2").is_none());
        assert_eq!(config.profiles.default.name, "a");
        assert_eq!(config.profiles.named[0].name, "b");
    }
}
