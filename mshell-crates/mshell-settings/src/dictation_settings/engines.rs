//! Who listens and who edits: every engine with where the words go, how long
//! it took here, and what it still needs. Below the list stands what the one
//! in use can be set to.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use mdikte::config::Config;
use mdikte::engines::{ENGINES, Engine, Facts, Needs};
use mdikte::models::{self, Kind};
use mdikte::store::{Row, default_dir};
use mdikte::{keys, ready};
use relm4::gtk;
use relm4::gtk::prelude::*;
use relm4::gtk::{gio, glib};

use super::fields::{self, change, choice, entry, load, named, on_done};
use crate::row;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Role {
    Listens,
    Edits,
}

impl Role {
    fn can(self, facts: &Facts) -> bool {
        match self {
            Role::Listens => facts.hears,
            Role::Edits => facts.edits,
        }
    }

    fn engine(self, config: &Config) -> Engine {
        match self {
            Role::Listens => config.hearing.engine,
            Role::Edits => config.editing.engine,
        }
    }

    fn choose(self, config: &mut Config, engine: Engine) {
        match self {
            Role::Listens => {
                config.hearing.engine = engine;
                // One that failed is not asked a second time as its own backup.
                config.hearing.backup = config.hearing.backup.filter(|backup| *backup != engine);
            }
            Role::Edits => config.editing.engine = engine,
        }
    }

    fn model(self, config: &Config, engine: Engine) -> String {
        let models = match self {
            Role::Listens => &config.hearing.models,
            Role::Edits => &config.editing.models,
        };
        models.get(&engine).cloned().unwrap_or_default()
    }

    fn set_model(self, config: &mut Config, engine: Engine, model: &str) {
        let models = match self {
            Role::Listens => &mut config.hearing.models,
            Role::Edits => &mut config.editing.models,
        };
        if model.is_empty() {
            models.remove(&engine);
        } else {
            models.insert(engine, model.to_string());
        }
    }

    fn own_model(self, facts: &Facts) -> &'static str {
        match self {
            Role::Listens => facts.hearing_model,
            Role::Edits => facts.editing_model,
        }
    }
}

thread_local! {
    static KEYS_CHANGED: Cell<u64> = const { Cell::new(0) };
}

/// Another number after every key that was stored here.
pub(super) fn keys_changed() -> u64 {
    KEYS_CHANGED.get()
}

/// How long the last dictations took with `engine`, the middle one of them.
fn usual_seconds(role: Role, engine: Engine, rows: &[Row]) -> Option<f64> {
    let by = |who: &str| who.split('/').next() == Some(engine.id());
    let mut times: Vec<f64> = rows
        .iter()
        .rev()
        .filter(|row| row.error.is_empty() && row.elapsed > 0.0)
        .filter(|row| match role {
            // Alone: with an edit after it the time says little about it.
            Role::Listens => by(&row.heard_by) && row.edited_by.is_empty(),
            Role::Edits => by(&row.edited_by),
        })
        .take(20)
        .map(|row| row.elapsed)
        .collect();
    times.sort_by(f64::total_cmp);
    times.get(times.len() / 2).copied()
}

fn about(role: Role, facts: &Facts, rows: &[Row]) -> String {
    let mut about = match (facts.goes_to, role) {
        (None, _) => "Stays on this computer".to_string(),
        (Some(who), Role::Listens) => format!("The recording goes to {who}"),
        (Some(who), Role::Edits) => format!("The text goes to {who}"),
    };
    if facts.needs == Needs::Login {
        about += ", with the login you have";
    }
    if let Some(seconds) = usual_seconds(role, facts.engine, rows) {
        about += &format!(" · about {seconds:.1} s here");
    }
    about
}

/// What each line of the list says at its end.
type States = Rc<RefCell<Vec<(Engine, gtk::Label)>>>;

fn show_states(role: Role, states: &States) {
    for (engine, label) in states.borrow().iter() {
        show_state(role, *engine, label);
    }
}

/// The list and the options below it, which are built anew when another engine
/// is chosen.
pub(super) fn section(role: Role) -> gtk::Box {
    let section = gtk::Box::new(gtk::Orientation::Vertical, 16);
    let options = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let config = load();
    let rows = fields::store().history();
    let card = row::card();
    let mut first: Option<gtk::CheckButton> = None;
    let states: States = Rc::default();
    for facts in ENGINES.iter().filter(|facts| role.can(facts)) {
        let line = row::item("", facts.name, &about(role, facts, &rows));
        let state = gtk::Label::new(None);
        state.add_css_class("label-small");
        state.set_valign(gtk::Align::Center);
        line.append(&state);
        states.borrow_mut().push((facts.engine, state));
        let pick = gtk::CheckButton::new();
        pick.set_valign(gtk::Align::Center);
        pick.set_group(first.as_ref());
        pick.set_active(role.engine(&config) == facts.engine);
        mshell_common::a11y::name(&pick, facts.name);
        let (engine, below, lines) = (facts.engine, options.clone(), states.clone());
        pick.connect_toggled(move |pick| {
            if pick.is_active() {
                change(|config| role.choose(config, engine));
                show_options(role, &below, &lines);
            }
        });
        line.append(&pick);
        first.get_or_insert(pick);
        card.append(line.as_ref());
    }
    section.append(&card);
    show_states(role, &states);
    show_options(role, &options, &states);
    section.append(&options);
    section
}

/// "Ready", or what is missing. Asks the keyring, so it is filled in later.
fn show_state(role: Role, engine: Engine, label: &gtk::Label) {
    let label = label.downgrade();
    glib::spawn_future_local(async move {
        let missing = gio::spawn_blocking(move || {
            ready::missing(engine, role == Role::Listens, &load(), &default_dir())
        })
        .await;
        if let (Ok(missing), Some(label)) = (missing, label.upgrade()) {
            label.set_label(match (&missing, engine.facts().needs) {
                (None, _) => "Ready",
                (Some(_), Needs::Key) => "Needs a key",
                (Some(_), Needs::Address) => "Needs an address",
                (Some(_), Needs::Model | Needs::Login) => "Not installed",
            });
            label.set_tooltip_text(missing.as_deref());
        }
    });
}

fn show_options(role: Role, options: &gtk::Box, states: &States) {
    while let Some(child) = options.first_child() {
        options.remove(&child);
    }
    let config = load();
    let engine = role.engine(&config);
    let facts = engine.facts();
    let card = row::card();
    card.append(&model_row(role, engine, &config));
    if (role, engine) == (Role::Listens, Engine::Whisper) {
        let more = gtk::Button::with_label("Whisper");
        more.add_css_class("ok-button-surface");
        more.connect_clicked(|_| crate::open_settings_at_section("dictation/whisper"));
        card.append(&row::with(
            "More models",
            "To download, and where they run.",
            &more,
        ));
    }
    if matches!(facts.needs, Needs::Key | Needs::Address) {
        card.append(&key_row(role, engine, states));
        let own = config.addresses.get(&engine).cloned().unwrap_or_default();
        card.append(&entry(
            "Address",
            "Up to the part before /chat/completions. Blank: the service's own.",
            engine.address(),
            &own,
            move |config, address| {
                if address.is_empty() {
                    config.addresses.remove(&engine);
                } else {
                    config.addresses.insert(engine, address);
                }
            },
        ));
    }
    match role {
        Role::Listens => card.append(&backup_row(engine, &config)),
        Role::Edits => card.append(&choice(
            "Thinking",
            "How long the model may think first. Off is right for punctuation and fillers.",
            &named(&[
                ("none", "Off"),
                ("", "The model's own"),
                ("low", "Low"),
                ("medium", "Medium"),
                ("high", "High"),
            ]),
            &config.editing.effort,
            |config, effort| config.editing.effort = effort.into(),
        )),
    }
    options.append(&card);
}

fn model_row(role: Role, engine: Engine, config: &Config) -> gtk::Box {
    let own = role.own_model(engine.facts());
    let chosen = role.model(config, engine);
    let write = move |config: &mut Config, model: &str| role.set_model(config, engine, model);
    let kind = match engine {
        Engine::Whisper => Kind::Whisper,
        Engine::Llama => Kind::Llama,
        _ => {
            let desc = if own.is_empty() {
                "Blank: what the program or the server is set to."
            } else {
                "Blank: the one shown."
            };
            return entry("Model", desc, own, &chosen, move |config, model| {
                write(config, &model);
            });
        }
    };
    let models: Vec<(String, String)> = models::installed(kind, &config.local, &default_dir())
        .into_iter()
        .map(|name| {
            let short = name
                .trim_start_matches("ggml-")
                .trim_end_matches(".bin")
                .trim_end_matches(".gguf");
            (name.clone(), short.to_string())
        })
        .collect();
    let chosen = if chosen.is_empty() {
        own.to_string()
    } else {
        chosen
    };
    choice(
        "Model",
        "The ones on this computer. Others go into ~/.local/share/margo/mdikte/models.",
        &models,
        &chosen,
        write,
    )
}

fn key_row(role: Role, engine: Engine, states: &States) -> gtk::Box {
    let field = gtk::PasswordEntry::new();
    field.set_show_peek_icon(true);
    mshell_common::a11y::name(&field, "API key");
    let stored = Rc::new(Cell::new(false));
    let show = {
        let (field, stored) = (field.downgrade(), stored.clone());
        move || {
            let (field, stored) = (field.clone(), stored.clone());
            glib::spawn_future_local(async move {
                let has = gio::spawn_blocking(move || !keys::get(engine).is_empty()).await;
                if let (Ok(has), Some(field)) = (has, field.upgrade()) {
                    stored.set(has);
                    let text = if has { "Stored" } else { "" };
                    field.set_property("placeholder-text", text);
                }
            });
        }
    };
    show();
    // The list holds the options below it, so this one is not to hold the list.
    let (target, states) = (field.downgrade(), Rc::downgrade(states));
    on_done(&field, move |key| {
        // An empty field says nothing about a key that is stored; it is taken
        // away with `mdikte key`, as the description says.
        if key.is_empty() {
            return;
        }
        let (target, show, states) = (target.clone(), show.clone(), states.clone());
        glib::spawn_future_local(async move {
            let done = gio::spawn_blocking(move || keys::set(engine, &key)).await;
            match done {
                Ok(Ok(())) => {
                    if let Some(field) = target.upgrade() {
                        field.set_text("");
                    }
                    show();
                    KEYS_CHANGED.set(KEYS_CHANGED.get() + 1);
                    if let Some(states) = states.upgrade() {
                        show_states(role, &states);
                    }
                    mshell_dictation::link::reload();
                }
                Ok(Err(why)) => tracing::warn!("the key was not stored: {why}"),
                Err(_) => {}
            }
        });
    });
    let desc = format!(
        "Kept in the keyring, not in a file. To delete it: mdikte key {} < /dev/null",
        engine.id()
    );
    row::with("API key", &desc, &field)
}

fn backup_row(engine: Engine, config: &Config) -> gtk::Box {
    let mut others = named(&[("", "None")]);
    others.extend(
        ENGINES
            .iter()
            .filter(|facts| facts.hears && facts.engine != engine)
            .map(|facts| (facts.engine.id().to_string(), facts.name.to_string())),
    );
    choice(
        "Backup",
        "Asked when the one above fails. The recording then goes to whom it says there.",
        &others,
        config.hearing.backup.map_or("", Engine::id),
        |config, id| config.hearing.backup = Engine::from_id(id),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(heard: &str, edited: &str, elapsed: f64) -> Row {
        Row {
            heard_by: heard.into(),
            edited_by: edited.into(),
            elapsed,
            ..Row::default()
        }
    }

    #[test]
    fn the_time_shown_is_the_usual_one_of_that_engine_alone() {
        let rows = [
            row("whisper/a.bin", "", 2.0),
            row("whisper/a.bin", "", 90.0),
            row("whisper/b.bin", "", 3.0),
            row("whisper/b.bin", "claude/haiku", 8.0),
        ];
        let usual = |role, engine| usual_seconds(role, engine, &rows);
        assert_eq!(usual(Role::Listens, Engine::Whisper), Some(3.0));
        assert_eq!(usual(Role::Edits, Engine::Claude), Some(8.0));
        assert_eq!(usual(Role::Listens, Engine::Groq), None);
    }

    #[test]
    fn every_line_says_where_the_words_go() {
        let text = |role, engine: Engine| about(role, engine.facts(), &[]);
        assert_eq!(
            text(Role::Listens, Engine::Whisper),
            "Stays on this computer"
        );
        assert_eq!(
            text(Role::Edits, Engine::Claude),
            "The text goes to Anthropic, with the login you have"
        );
    }
}
