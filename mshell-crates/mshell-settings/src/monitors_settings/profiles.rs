//! Settings → Monitors → Display profiles: the saved layouts per set of
//! connected outputs, and the two `display_profiles.*` switches. The pure
//! half is [`crate::display_profiles`].

use super::{MonitorsInput, MonitorsModel};
use crate::display_profiles::{capture, now_secs, restore, setup_key, setup_label, store};
use mshell_config::config_manager::config_manager;
use relm4::gtk::prelude::*;
use relm4::{ComponentSender, gtk};

impl MonitorsModel {
    /// Remember the live layout for the live setup (Keep and Save do this).
    pub(super) fn save_profile(&mut self) -> Result<(), String> {
        if self.live.is_empty() {
            return Err("No displays read yet.".into());
        }
        let key = setup_key(&self.live);
        let profile = capture(&self.live, now_secs());
        store()
            .update(|d| {
                d.profiles.insert(key, profile);
            })
            .map_err(|e| format!("Profile not saved: {} does not parse.", e.path.display()))
    }

    pub(super) fn forget_profile(&mut self, key: &str) {
        let key = key.to_string();
        let _ = store().update(|d| {
            d.profiles.remove(&key);
        });
    }

    /// Load the saved layout for the live setup into the editor (Apply
    /// then previews it with the usual countdown).
    pub(super) fn load_profile(&mut self) -> bool {
        let key = setup_key(&self.live);
        let doc = store().snapshot().value;
        match doc.profiles.get(&key) {
            Some(p) => {
                self.heads = restore(p, &self.live);
                true
            }
            None => false,
        }
    }

    pub(super) fn set_auto_restore(&mut self, on: bool) {
        self.auto_restore = on;
        config_manager().update_config(|c| c.display_profiles.auto_restore = on);
    }

    pub(super) fn set_auto_configure(&mut self, on: bool) {
        self.auto_configure_new = on;
        config_manager().update_config(|c| c.display_profiles.auto_configure_new = on);
    }
}

fn switch_row(
    title: &str,
    desc: &str,
    active: bool,
    on_change: impl Fn(bool) + 'static,
) -> gtk::ListBoxRow {
    let row = gtk::ListBoxRow::new();
    row.set_selectable(false);
    row.set_activatable(false);
    let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    hbox.set_margin_top(8);
    hbox.set_margin_bottom(8);
    hbox.set_margin_start(8);
    hbox.set_margin_end(8);
    let text = gtk::Box::new(gtk::Orientation::Vertical, 2);
    text.set_hexpand(true);
    let t = gtk::Label::new(Some(title));
    t.add_css_class("label-medium-bold");
    t.set_halign(gtk::Align::Start);
    let d = gtk::Label::new(Some(desc));
    d.add_css_class("label-small");
    d.set_halign(gtk::Align::Start);
    d.set_xalign(0.0);
    d.set_wrap(true);
    d.set_natural_wrap_mode(gtk::NaturalWrapMode::None);
    text.append(&t);
    text.append(&d);
    hbox.append(&text);
    let sw = gtk::Switch::new();
    sw.set_valign(gtk::Align::Center);
    sw.set_active(active);
    mshell_common::a11y::name(&sw, title);
    sw.connect_state_set(move |_, v| {
        on_change(v);
        gtk::glib::Propagation::Proceed
    });
    hbox.append(&sw);
    row.set_child(Some(&hbox));
    row
}

/// Rebuild the profiles list (switches, current setup, saved setups).
pub(super) fn rebuild_profiles(model: &MonitorsModel, sender: &ComponentSender<MonitorsModel>) {
    let list = &model.profiles_box;
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
    let s = sender.clone();
    list.append(&switch_row(
        "Restore saved layouts",
        "When monitors are plugged in or out, put back the layout saved for that exact set of monitors.",
        model.auto_restore,
        move |v| s.input(MonitorsInput::SetAutoRestore(v)),
    ));
    let s = sender.clone();
    list.append(&switch_row(
        "Set up new monitors automatically",
        "A monitor never seen before gets its native resolution at the highest refresh rate and a scale from its pixel density (only when the new set has no saved layout).",
        model.auto_configure_new,
        move |v| s.input(MonitorsInput::SetAutoConfigure(v)),
    ));

    let current = (!model.live.is_empty()).then(|| setup_key(&model.live));
    let doc = store().snapshot().value;

    // The live setup, with Save (and Load when one is saved).
    if let Some(key) = &current {
        let saved = doc.profiles.contains_key(key);
        let row = gtk::ListBoxRow::new();
        row.set_selectable(false);
        row.set_activatable(false);
        let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        hbox.set_margin_top(8);
        hbox.set_margin_bottom(8);
        hbox.set_margin_start(8);
        hbox.set_margin_end(8);
        let text = gtk::Box::new(gtk::Orientation::Vertical, 2);
        text.set_hexpand(true);
        let t = gtk::Label::new(Some(if saved {
            "This setup (saved)"
        } else {
            "This setup (not saved)"
        }));
        t.add_css_class("label-medium-bold");
        t.set_halign(gtk::Align::Start);
        let d = gtk::Label::new(Some(&setup_label(key)));
        d.add_css_class("label-small");
        d.set_halign(gtk::Align::Start);
        d.set_xalign(0.0);
        d.set_wrap(true);
        d.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        d.set_natural_wrap_mode(gtk::NaturalWrapMode::None);
        text.append(&t);
        text.append(&d);
        hbox.append(&text);
        if saved {
            let load = gtk::Button::with_label("Preview saved");
            load.add_css_class("ok-button-surface");
            load.set_valign(gtk::Align::Center);
            load.set_tooltip_text(Some(
                "Apply the saved layout with the 15-second keep-or-revert countdown.",
            ));
            load.set_sensitive(!model.busy && model.flow.seconds_left().is_none());
            let s = sender.clone();
            load.connect_clicked(move |_| s.input(MonitorsInput::LoadProfile));
            hbox.append(&load);
        }
        let save = gtk::Button::with_label("Save layout");
        save.add_css_class("ok-button-surface");
        save.set_valign(gtk::Align::Center);
        save.set_tooltip_text(Some(
            "Remember the live layout (not unapplied edits) for this set of monitors.",
        ));
        save.set_sensitive(!model.busy);
        let s = sender.clone();
        save.connect_clicked(move |_| s.input(MonitorsInput::SaveProfile));
        hbox.append(&save);
        row.set_child(Some(&hbox));
        list.append(&row);
    }

    for key in doc.profiles.keys() {
        if current.as_ref() == Some(key) {
            continue;
        }
        let row = gtk::ListBoxRow::new();
        row.set_selectable(false);
        row.set_activatable(false);
        let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        hbox.set_margin_top(6);
        hbox.set_margin_bottom(6);
        hbox.set_margin_start(8);
        hbox.set_margin_end(8);
        let lbl = gtk::Label::new(Some(&setup_label(key)));
        lbl.add_css_class("label-medium");
        lbl.set_halign(gtk::Align::Start);
        lbl.set_hexpand(true);
        lbl.set_xalign(0.0);
        lbl.set_wrap(true);
        lbl.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        lbl.set_natural_wrap_mode(gtk::NaturalWrapMode::None);
        hbox.append(&lbl);
        let del = gtk::Button::from_icon_name("user-trash-symbolic");
        del.add_css_class("ok-button-flat");
        del.set_valign(gtk::Align::Center);
        mshell_common::a11y::name(&del, "Forget this saved layout");
        let s = sender.clone();
        let k = key.clone();
        del.connect_clicked(move |_| s.input(MonitorsInput::ForgetProfile(k.clone())));
        hbox.append(&del);
        row.set_child(Some(&hbox));
        list.append(&row);
    }

    if let Some(key) = current.filter(|k| doc.profiles.contains_key(k)) {
        let row = gtk::ListBoxRow::new();
        row.set_selectable(false);
        row.set_activatable(false);
        let forget = gtk::Button::with_label("Forget this setup's layout");
        forget.add_css_class("ok-button-error");
        forget.set_halign(gtk::Align::Start);
        forget.set_margin_top(6);
        forget.set_margin_bottom(6);
        forget.set_margin_start(8);
        let s = sender.clone();
        forget.connect_clicked(move |_| s.input(MonitorsInput::ForgetProfile(key.clone())));
        row.set_child(Some(&forget));
        list.append(&row);
    }
}
