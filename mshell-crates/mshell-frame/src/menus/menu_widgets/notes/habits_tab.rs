//! Notes Hub → Habits tab: today's completion ring and ratio, then one row
//! per habit — a check that toggles today, the name, its streak and the
//! last seven days — with rename, reorder and delete, and an entry that
//! adds a habit. Plain widgets rebuilt from the shared [`habits_store`];
//! the rules are in [`super::habits_model`].

use super::habits_model::{
    self as hm, HabitsDoc, habits_store, is_done, recent, streak_line, today, today_ratio,
};
use super::habits_ring::HabitsRing;
use super::kanban_model::fresh_id;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::sync::Arc;

/// Days in each row's recent strip.
const STRIP_DAYS: i64 = 7;

#[derive(Debug, Clone)]
pub(crate) enum HabitsTabInput {
    /// The tab became visible: read the file once and re-check "today".
    Shown,
    Add(String),
    ToggleToday(String),
    BeginRename(String),
    CommitRename(String, String),
    CancelRename,
    Move(String, i32),
    Delete(String),
}

#[derive(Debug)]
pub(crate) enum HabitsTabCmd {
    Changed(Arc<HabitsDoc>, Option<String>),
}

pub(crate) struct HabitsTabModel {
    doc: Arc<HabitsDoc>,
    broken: Option<String>,
    renaming: Option<String>,
    confirm: Option<String>,
    ring: HabitsRing,
    summary: gtk::Label,
    status: gtk::Label,
    list: gtk::ListBox,
}

impl std::fmt::Debug for HabitsTabModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HabitsTabModel")
            .field("habits", &self.doc.habits.len())
            .finish()
    }
}

fn icon_button(icon: &str, name: &str) -> gtk::Button {
    let b = gtk::Button::from_icon_name(icon);
    b.add_css_class("ok-button-flat");
    b.add_css_class("kanban-btn");
    b.set_tooltip_text(Some(name));
    b.set_valign(gtk::Align::Center);
    mshell_common::a11y::name(&b, name);
    b
}

/// "2 of 3 done today" / "All done today" / "No habits yet".
pub(crate) fn summary_text(done: usize, total: usize) -> String {
    match (done, total) {
        (_, 0) => "No habits yet".to_string(),
        (d, t) if d == t => "All done today".to_string(),
        (d, t) => format!("{d} of {t} done today"),
    }
}

impl Component for HabitsTabModel {
    type CommandOutput = HabitsTabCmd;
    type Input = HabitsTabInput;
    type Output = ();
    type Init = ();
    type Root = gtk::Box;
    type Widgets = ();

    fn init_root() -> Self::Root {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 8);
        root.add_css_class("habits-tab");
        root
    }

    fn init(_: (), root: Self::Root, sender: ComponentSender<Self>) -> ComponentParts<Self> {
        let head = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        head.add_css_class("habits-head");
        let ring = HabitsRing::new(64);
        head.append(&ring.root);
        let text = gtk::Box::new(gtk::Orientation::Vertical, 2);
        text.set_valign(gtk::Align::Center);
        text.set_hexpand(true);
        let summary = gtk::Label::new(None);
        summary.add_css_class("label-medium-bold");
        summary.set_xalign(0.0);
        text.append(&summary);
        let hint = gtk::Label::new(Some("Tick a habit when you've done it today."));
        hint.set_css_classes(&["label-small", "dim-label"]);
        hint.set_xalign(0.0);
        text.append(&hint);
        head.append(&text);
        root.append(&head);

        let add = gtk::Entry::new();
        add.add_css_class("notes-add");
        add.set_placeholder_text(Some("New daily habit — Enter to add"));
        mshell_common::a11y::name(&add, "New habit");
        {
            let s = sender.clone();
            add.connect_activate(move |e| {
                let t = e.text().to_string();
                if !t.trim().is_empty() {
                    e.set_text("");
                    s.input(HabitsTabInput::Add(t));
                }
            });
        }
        root.append(&add);

        let status = gtk::Label::new(None);
        status.add_css_class("label-small-error");
        status.set_xalign(0.0);
        status.set_wrap(true);
        status.set_visible(false);
        root.append(&status);

        let scroller = gtk::ScrolledWindow::new();
        scroller.set_hscrollbar_policy(gtk::PolicyType::Never);
        scroller.set_propagate_natural_height(true);
        scroller.set_max_content_height(360);
        let list = gtk::ListBox::new();
        list.add_css_class("notes-list");
        list.set_selection_mode(gtk::SelectionMode::None);
        scroller.set_child(Some(&list));
        root.append(&scroller);

        sender.command(|out, shutdown| async move {
            let mut changes = habits_store().subscribe();
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            loop {
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    changed = changes.changed() => {
                        if changed.is_err() {
                            break;
                        }
                        let snap = changes.borrow_and_update().clone();
                        if out.send(HabitsTabCmd::Changed(snap.value, snap.broken)).is_err() {
                            break;
                        }
                    }
                }
            }
        });

        let model = HabitsTabModel {
            doc: habits_store().snapshot().value,
            broken: None,
            renaming: None,
            confirm: None,
            ring,
            summary,
            status,
            list,
        };
        model.render(&sender);
        ComponentParts { model, widgets: () }
    }

    fn update(&mut self, msg: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        let confirm = self.confirm.take();
        match msg {
            HabitsTabInput::Shown => {
                habits_store().ensure_loaded();
            }
            HabitsTabInput::Add(name) => edit(|d| {
                hm::add_habit(d, &name, fresh_id("h"));
            }),
            HabitsTabInput::ToggleToday(id) => edit(|d| hm::toggle_day(d, &id, today())),
            HabitsTabInput::BeginRename(id) => self.renaming = Some(id),
            HabitsTabInput::CommitRename(id, name) => {
                self.renaming = None;
                edit(|d| hm::rename_habit(d, &id, &name));
            }
            HabitsTabInput::CancelRename => self.renaming = None,
            HabitsTabInput::Move(id, delta) => edit(|d| hm::move_habit(d, &id, delta)),
            HabitsTabInput::Delete(id) => {
                if confirm.as_deref() == Some(id.as_str()) {
                    edit(|d| hm::delete_habit(d, &id));
                } else {
                    self.confirm = Some(id);
                }
            }
        }
        let snap = habits_store().snapshot();
        self.doc = snap.value;
        self.broken = snap.broken;
        self.render(&sender);
    }

    fn update_cmd(
        &mut self,
        msg: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match msg {
            HabitsTabCmd::Changed(doc, broken) => {
                if doc == self.doc && broken == self.broken {
                    return;
                }
                self.doc = doc;
                self.broken = broken;
                self.render(&sender);
            }
        }
    }
}

fn edit(f: impl FnOnce(&mut HabitsDoc)) {
    let _ = habits_store().update(f);
}

impl HabitsTabModel {
    fn render(&self, sender: &ComponentSender<Self>) {
        match &self.broken {
            Some(e) => {
                self.status.set_label(&format!(
                    "habits.json does not parse; edits are not saved ({e})."
                ));
                self.status.set_visible(true);
            }
            None => self.status.set_visible(false),
        }
        let day = today();
        let (done, total) = today_ratio(&self.doc, day);
        self.ring.set(done, total);
        self.summary.set_label(&summary_text(done, total));

        while let Some(c) = self.list.first_child() {
            self.list.remove(&c);
        }
        if self.doc.habits.is_empty() {
            let l = gtk::Label::new(Some("Add a habit above — water, a walk, reading…"));
            l.add_css_class("notes-empty");
            l.set_xalign(0.0);
            self.list.append(&l);
            return;
        }
        let n = self.doc.habits.len();
        for (i, h) in self.doc.habits.iter().enumerate() {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            row.add_css_class("habits-row");
            let check = gtk::CheckButton::new();
            check.set_active(is_done(h, day));
            check.set_valign(gtk::Align::Center);
            mshell_common::a11y::name(&check, &format!("{} done today", h.name));
            {
                let s = sender.clone();
                let id = h.id.clone();
                check.connect_toggled(move |_| s.input(HabitsTabInput::ToggleToday(id.clone())));
            }
            row.append(&check);

            let text = gtk::Box::new(gtk::Orientation::Vertical, 2);
            text.set_hexpand(true);
            if self.renaming.as_deref() == Some(h.id.as_str()) {
                let e = gtk::Entry::new();
                e.set_text(&h.name);
                mshell_common::a11y::name(&e, "Habit name");
                let s = sender.clone();
                let id = h.id.clone();
                e.connect_activate(move |e| {
                    s.input(HabitsTabInput::CommitRename(id.clone(), e.text().into()));
                });
                let keys = gtk::EventControllerKey::new();
                let s = sender.clone();
                keys.connect_key_pressed(move |_, key, _, _| {
                    if key == gtk::gdk::Key::Escape {
                        s.input(HabitsTabInput::CancelRename);
                        return gtk::glib::Propagation::Stop;
                    }
                    gtk::glib::Propagation::Proceed
                });
                e.add_controller(keys);
                text.append(&e);
                let focus = e.clone();
                gtk::glib::idle_add_local_once(move || {
                    focus.grab_focus();
                });
            } else {
                let name = gtk::Label::new(Some(&h.name));
                name.add_css_class("habits-name");
                if is_done(h, day) {
                    name.add_css_class("completed");
                }
                name.set_xalign(0.0);
                name.set_ellipsize(gtk::pango::EllipsizeMode::End);
                text.append(&name);
            }
            let meta = gtk::Box::new(gtk::Orientation::Horizontal, 6);
            let line = gtk::Label::new(Some(&streak_line(h, day)));
            line.add_css_class("notes-card-meta");
            line.set_xalign(0.0);
            meta.append(&line);
            let strip = gtk::Box::new(gtk::Orientation::Horizontal, 3);
            strip.set_valign(gtk::Align::Center);
            strip.set_tooltip_text(Some("Last 7 days"));
            for done in recent(h, day, STRIP_DAYS) {
                let dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
                dot.add_css_class("habits-day");
                if done {
                    dot.add_css_class("done");
                }
                strip.append(&dot);
            }
            meta.append(&strip);
            text.append(&meta);
            row.append(&text);

            let up = icon_button("go-up-symbolic", "Move up");
            up.set_sensitive(i > 0);
            let down = icon_button("go-down-symbolic", "Move down");
            down.set_sensitive(i + 1 < n);
            let rename = icon_button("document-edit-symbolic", "Rename");
            let armed = self.confirm.as_deref() == Some(h.id.as_str());
            let del = icon_button(
                if armed {
                    "dialog-warning-symbolic"
                } else {
                    "user-trash-symbolic"
                },
                if armed {
                    "Press again to delete the habit and its history"
                } else {
                    "Delete habit"
                },
            );
            if armed {
                del.add_css_class("danger");
            }
            for (b, m) in [
                (&up, HabitsTabInput::Move(h.id.clone(), -1)),
                (&down, HabitsTabInput::Move(h.id.clone(), 1)),
                (&rename, HabitsTabInput::BeginRename(h.id.clone())),
                (&del, HabitsTabInput::Delete(h.id.clone())),
            ] {
                let s = sender.clone();
                b.connect_clicked(move |_| s.input(m.clone()));
                row.append(b);
            }
            self.list.append(&row);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::summary_text;

    #[test]
    fn summary_reads_naturally() {
        assert_eq!(summary_text(0, 0), "No habits yet");
        assert_eq!(summary_text(3, 3), "All done today");
        assert_eq!(summary_text(1, 3), "1 of 3 done today");
    }
}
