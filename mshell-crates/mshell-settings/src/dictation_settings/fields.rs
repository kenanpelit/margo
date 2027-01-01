//! Rows that show one value of `mdikte.toml` and write it when it changes.

use mdikte::config::Config;
pub(super) use mshell_dictation::settings::{change, load, store};
use relm4::gtk;
use relm4::gtk::glib;
use relm4::gtk::prelude::*;

use crate::row;

pub(super) fn heading(page: &gtk::Box, text: &str) {
    let label = gtk::Label::new(Some(text));
    label.add_css_class("label-large-bold");
    label.set_halign(gtk::Align::Start);
    page.append(&label);
}

pub(super) fn switch(
    title: &str,
    desc: &str,
    value: bool,
    write: impl Fn(&mut Config, bool) + 'static,
) -> gtk::Box {
    let switch = gtk::Switch::new();
    switch.set_active(value);
    switch.connect_state_set(move |_, on| {
        change(|config| write(config, on));
        glib::Propagation::Proceed
    });
    row::with(title, desc, &switch)
}

/// Calls `done` with the text on Enter and when the field is left.
pub(super) fn on_done(entry: &impl IsA<gtk::Editable>, done: impl Fn(String) + Clone + 'static) {
    let entry = entry.upcast_ref::<gtk::Editable>();
    let leave = gtk::EventControllerFocus::new();
    let (field, left) = (entry.downgrade(), done.clone());
    leave.connect_leave(move |_| {
        if let Some(field) = field.upgrade() {
            left(field.text().trim().to_string());
        }
    });
    entry.add_controller(leave);
    if let Some(entry) = entry.downcast_ref::<gtk::Entry>() {
        entry.connect_activate(move |entry| done(entry.text().trim().to_string()));
    } else if let Some(entry) = entry.downcast_ref::<gtk::PasswordEntry>() {
        entry.connect_activate(move |entry| done(entry.text().trim().to_string()));
    }
}

pub(super) fn entry(
    title: &str,
    desc: &str,
    placeholder: &str,
    value: &str,
    write: impl Fn(&mut Config, String) + Clone + 'static,
) -> gtk::Box {
    let entry = gtk::Entry::new();
    entry.set_placeholder_text(Some(placeholder));
    entry.set_text(value);
    mshell_common::a11y::name(&entry, title);
    on_done(&entry, move |text| {
        let write = write.clone();
        change(move |config| write(config, text));
    });
    row::with(title, desc, &entry)
}

/// A list of `(value, name)`. A value that is not in it is added, so that one
/// written by hand is shown and kept.
pub(super) fn choice(
    title: &str,
    desc: &str,
    choices: &[(String, String)],
    value: &str,
    write: impl Fn(&mut Config, &str) + 'static,
) -> gtk::Box {
    let mut choices = choices.to_vec();
    if !choices.iter().any(|(own, _)| own == value) {
        choices.push((value.to_string(), value.to_string()));
    }
    let names: Vec<&str> = choices.iter().map(|(_, name)| name.as_str()).collect();
    let list = gtk::DropDown::from_strings(&names);
    let at = choices.iter().position(|(own, _)| own == value);
    list.set_selected(at.unwrap_or(0) as u32);
    mshell_common::a11y::name(&list, title);
    list.connect_selected_notify(move |list| {
        if let Some((value, _)) = choices.get(list.selected() as usize) {
            change(|config| write(config, value));
        }
    });
    row::with(title, desc, &list)
}

pub(super) fn named(choices: &[(&str, &str)]) -> Vec<(String, String)> {
    choices
        .iter()
        .map(|(value, name)| (value.to_string(), name.to_string()))
        .collect()
}

/// `range` is the least, the most and a step.
pub(super) fn number(
    title: &str,
    desc: &str,
    (least, most, step): (f64, f64, f64),
    value: f64,
    write: impl Fn(&mut Config, f64) + 'static,
) -> gtk::Box {
    let spin = gtk::SpinButton::with_range(least, most, step);
    spin.set_digits(if step < 1.0 { 1 } else { 0 });
    spin.set_value(value);
    mshell_common::a11y::name(&spin, title);
    spin.connect_value_changed(move |spin| change(|config| write(config, spin.value())));
    row::with(title, desc, &spin)
}
