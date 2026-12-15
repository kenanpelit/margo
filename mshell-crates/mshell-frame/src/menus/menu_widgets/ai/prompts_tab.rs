//! The AI menu's "Prompts" page: category chips, search, the prompt rows
//! (Send / Insert / Copy / Paste, pin, edit, delete) and an inline editor.
//! Plain widgets rebuilt from the shared [`prompt_store`]; the data rules
//! are in [`super::prompts_model`].

use super::prompts_model::{
    Draft, PromptDoc, categories, delete, draft_of, filter, mark_used, preview, prompt_store,
    toggle_pin, upsert,
};
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::sync::Arc;

/// What a row button does with its prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PromptAction {
    /// Put it in the chat composer and send it.
    Send,
    /// Put it in the chat composer to finish typing.
    Insert,
    Copy,
    /// Copy, close the menu, paste into the focused window.
    Paste,
}

#[derive(Debug)]
pub(crate) enum PromptLibraryInput {
    /// The page became visible: read the file the first time.
    Shown,
    Query(String),
    Category(Option<String>),
    Add,
    Edit(String),
    Save,
    Cancel,
    Delete(String),
    Pin(String),
    Use(String, PromptAction),
    /// Enter in the search box: insert the first match.
    UseFirst,
}

#[derive(Debug)]
pub(crate) enum PromptLibraryOutput {
    Send(String),
    Insert(String),
    Paste(String),
}

#[derive(Debug)]
pub(crate) enum PromptLibraryCommandOutput {
    Changed(Arc<PromptDoc>, Option<String>),
}

pub(crate) struct PromptLibraryModel {
    doc: Arc<PromptDoc>,
    broken: Option<String>,
    query: String,
    category: Option<String>,
    /// The draft open in the editor (`None` = the list is shown).
    editing: Option<Draft>,
    /// Id whose Delete was pressed once (the second press deletes).
    confirm_delete: Option<String>,
    stack: gtk::Stack,
    chips: gtk::Box,
    list: gtk::ListBox,
    status: gtk::Label,
    editor_heading: gtk::Label,
    title_entry: gtk::Entry,
    category_entry: gtk::Entry,
    text_view: gtk::TextView,
    editor_error: gtk::Label,
}

impl std::fmt::Debug for PromptLibraryModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PromptLibraryModel")
            .field("prompts", &self.doc.prompts.len())
            .finish()
    }
}

fn icon_button(icon: &str, name: &str) -> gtk::Button {
    let b = gtk::Button::from_icon_name(icon);
    b.add_css_class("ok-button-flat");
    b.add_css_class("ai-prompt-btn");
    b.set_tooltip_text(Some(name));
    mshell_common::a11y::name(&b, name);
    b
}

fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

impl Component for PromptLibraryModel {
    type CommandOutput = PromptLibraryCommandOutput;
    type Input = PromptLibraryInput;
    type Output = PromptLibraryOutput;
    type Init = ();
    type Root = gtk::Box;
    type Widgets = ();

    fn init_root() -> Self::Root {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 8);
        root.add_css_class("ai-prompts");
        root.set_vexpand(true);
        root
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let stack = gtk::Stack::new();
        stack.set_vexpand(true);
        // Pages differ in height: size to the visible one.
        stack.set_vhomogeneous(false);
        stack.set_hhomogeneous(false);

        // ── List page ────────────────────────────────────────────
        let list_page = gtk::Box::new(gtk::Orientation::Vertical, 6);
        let top = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let search = gtk::Entry::new();
        search.add_css_class("menu-search");
        search.set_hexpand(true);
        search.set_placeholder_text(Some("Search prompts…"));
        search.set_primary_icon_name(Some("system-search-symbolic"));
        {
            let s = sender.clone();
            search.connect_changed(move |e| s.input(PromptLibraryInput::Query(e.text().into())));
            let s = sender.clone();
            search.connect_activate(move |_| s.input(PromptLibraryInput::UseFirst));
        }
        top.append(&search);
        let add = icon_button("list-add-symbolic", "Add a prompt");
        {
            let s = sender.clone();
            add.connect_clicked(move |_| s.input(PromptLibraryInput::Add));
        }
        top.append(&add);
        list_page.append(&top);

        let chips_scroll = gtk::ScrolledWindow::new();
        chips_scroll.set_vscrollbar_policy(gtk::PolicyType::Never);
        chips_scroll.set_hscrollbar_policy(gtk::PolicyType::Automatic);
        let chips = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        chips.add_css_class("ai-prompt-chips");
        chips_scroll.set_child(Some(&chips));
        list_page.append(&chips_scroll);

        let status = gtk::Label::new(None);
        status.add_css_class("label-small-error");
        status.set_xalign(0.0);
        status.set_wrap(true);
        status.set_visible(false);
        list_page.append(&status);

        let scroller = gtk::ScrolledWindow::new();
        scroller.set_vexpand(true);
        scroller.set_hscrollbar_policy(gtk::PolicyType::Never);
        scroller.set_min_content_height(120);
        let list = gtk::ListBox::new();
        list.add_css_class("ai-prompt-list");
        list.set_selection_mode(gtk::SelectionMode::None);
        scroller.set_child(Some(&list));
        list_page.append(&scroller);
        stack.add_named(&list_page, Some("list"));

        // ── Editor page ──────────────────────────────────────────
        let editor = gtk::Box::new(gtk::Orientation::Vertical, 6);
        let editor_heading = gtk::Label::new(Some("New prompt"));
        editor_heading.add_css_class("label-medium-bold");
        editor_heading.set_xalign(0.0);
        editor.append(&editor_heading);
        let title_entry = gtk::Entry::new();
        title_entry.set_placeholder_text(Some("Title"));
        mshell_common::a11y::name(&title_entry, "Prompt title");
        editor.append(&title_entry);
        let category_entry = gtk::Entry::new();
        category_entry.set_placeholder_text(Some("Category (blank = General)"));
        mshell_common::a11y::name(&category_entry, "Prompt category");
        editor.append(&category_entry);
        let text_scroll = gtk::ScrolledWindow::new();
        text_scroll.add_css_class("ai-prompt-text");
        text_scroll.set_vexpand(true);
        text_scroll.set_min_content_height(140);
        text_scroll.set_hscrollbar_policy(gtk::PolicyType::Never);
        let text_view = gtk::TextView::new();
        text_view.set_wrap_mode(gtk::WrapMode::WordChar);
        text_view.set_left_margin(6);
        text_view.set_right_margin(6);
        text_view.set_top_margin(6);
        text_view.set_bottom_margin(6);
        mshell_common::a11y::name(&text_view, "Prompt text");
        text_scroll.set_child(Some(&text_view));
        editor.append(&text_scroll);
        let editor_error = gtk::Label::new(None);
        editor_error.add_css_class("label-small-error");
        editor_error.set_xalign(0.0);
        editor_error.set_visible(false);
        editor.append(&editor_error);
        let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        buttons.set_homogeneous(true);
        let save = gtk::Button::with_label("Save");
        save.set_css_classes(&["ok-button-primary"]);
        {
            let s = sender.clone();
            save.connect_clicked(move |_| s.input(PromptLibraryInput::Save));
        }
        let cancel = gtk::Button::with_label("Cancel");
        cancel.set_css_classes(&["ok-button-surface"]);
        {
            let s = sender.clone();
            cancel.connect_clicked(move |_| s.input(PromptLibraryInput::Cancel));
        }
        buttons.append(&cancel);
        buttons.append(&save);
        editor.append(&buttons);
        stack.add_named(&editor, Some("edit"));
        stack.set_visible_child_name("list");
        root.append(&stack);

        // Follow the shared library (edits from other monitors' menus).
        sender.command(|out, shutdown| async move {
            let mut changes = prompt_store().subscribe();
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
                        if out
                            .send(PromptLibraryCommandOutput::Changed(snap.value, snap.broken))
                            .is_err()
                        {
                            break;
                        }
                    }
                }
            }
        });

        let model = PromptLibraryModel {
            doc: prompt_store().snapshot().value,
            broken: None,
            query: String::new(),
            category: None,
            editing: None,
            confirm_delete: None,
            stack,
            chips,
            list,
            status,
            editor_heading,
            title_entry,
            category_entry,
            text_view,
            editor_error,
        };
        model.render(&sender);
        ComponentParts { model, widgets: () }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            PromptLibraryInput::Shown => {
                prompt_store().ensure_loaded();
                return;
            }
            PromptLibraryInput::Query(q) => self.query = q,
            PromptLibraryInput::Category(c) => {
                if self.category == c {
                    return;
                }
                self.category = c;
            }
            PromptLibraryInput::Add => {
                let draft = Draft {
                    category: self.category.clone().unwrap_or_default(),
                    ..Draft::default()
                };
                self.open_editor(draft);
                return;
            }
            PromptLibraryInput::Edit(id) => {
                if let Some(p) = self.doc.prompts.iter().find(|p| p.id == id) {
                    let d = draft_of(p);
                    self.open_editor(d);
                }
                return;
            }
            PromptLibraryInput::Save => {
                let Some(mut draft) = self.editing.clone() else {
                    return;
                };
                draft.title = self.title_entry.text().into();
                draft.category = self.category_entry.text().into();
                let buf = self.text_view.buffer();
                draft.text = buf.text(&buf.start_iter(), &buf.end_iter(), false).into();
                let mut result = Ok(String::new());
                let _ = prompt_store().update(|d| result = upsert(d, &draft, now_ms()));
                match result {
                    Ok(_) => {
                        self.editing = None;
                        self.stack.set_visible_child_name("list");
                    }
                    Err(e) => {
                        self.editor_error.set_label(e);
                        self.editor_error.set_visible(true);
                    }
                }
                return;
            }
            PromptLibraryInput::Cancel => {
                self.editing = None;
                self.stack.set_visible_child_name("list");
                return;
            }
            PromptLibraryInput::Delete(id) => {
                if self.confirm_delete.as_deref() == Some(id.as_str()) {
                    self.confirm_delete = None;
                    let _ = prompt_store().update(|d| delete(d, &id));
                    return;
                }
                self.confirm_delete = Some(id);
            }
            PromptLibraryInput::Pin(id) => {
                let _ = prompt_store().update(|d| toggle_pin(d, &id));
                return;
            }
            PromptLibraryInput::UseFirst => {
                let first = filter(&self.doc, &self.query, self.category.as_deref())
                    .first()
                    .map(|p| p.id.clone());
                if let Some(id) = first {
                    self.use_prompt(&id, PromptAction::Insert, &sender);
                }
                return;
            }
            PromptLibraryInput::Use(id, action) => {
                self.use_prompt(&id, action, &sender);
                return;
            }
        }
        self.render(&sender);
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            PromptLibraryCommandOutput::Changed(doc, broken) => {
                self.doc = doc;
                self.broken = broken;
                self.render(&sender);
            }
        }
    }
}

impl PromptLibraryModel {
    fn open_editor(&mut self, draft: Draft) {
        self.editor_heading.set_label(if draft.id.is_some() {
            "Edit prompt"
        } else {
            "New prompt"
        });
        self.title_entry.set_text(&draft.title);
        self.category_entry.set_text(&draft.category);
        self.text_view.buffer().set_text(&draft.text);
        self.editor_error.set_visible(false);
        self.editing = Some(draft);
        self.stack.set_visible_child_name("edit");
        self.title_entry.grab_focus();
    }

    fn use_prompt(&self, id: &str, action: PromptAction, sender: &ComponentSender<Self>) {
        let Some(p) = self.doc.prompts.iter().find(|p| p.id == id) else {
            return;
        };
        let text = p.text.clone();
        let id = id.to_string();
        let now = (now_ms() / 1000) as u64;
        let _ = prompt_store().update(|d| mark_used(d, &id, now));
        match action {
            PromptAction::Send => {
                let _ = sender.output(PromptLibraryOutput::Send(text));
            }
            PromptAction::Insert => {
                let _ = sender.output(PromptLibraryOutput::Insert(text));
            }
            PromptAction::Copy => self.list.clipboard().set_text(&text),
            PromptAction::Paste => {
                let _ = sender.output(PromptLibraryOutput::Paste(text));
            }
        }
    }

    fn render(&self, sender: &ComponentSender<Self>) {
        match &self.broken {
            Some(e) => {
                self.status.set_label(&format!(
                    "prompts.json does not parse; edits are not saved ({e})."
                ));
                self.status.set_visible(true);
            }
            None => self.status.set_visible(false),
        }

        // Category chips: All + each category in use.
        while let Some(c) = self.chips.first_child() {
            self.chips.remove(&c);
        }
        let cats = categories(&self.doc);
        let active = self
            .category
            .as_ref()
            .filter(|c| cats.iter().any(|x| x.eq_ignore_ascii_case(c)));
        let mut first: Option<gtk::ToggleButton> = None;
        for cat in std::iter::once(None).chain(cats.iter().map(Some)) {
            let chip = gtk::ToggleButton::with_label(cat.map_or("All", String::as_str));
            chip.add_css_class("ai-prompt-chip");
            match &first {
                Some(f) => chip.set_group(Some(f)),
                None => first = Some(chip.clone()),
            }
            let is_active = match (cat, active) {
                (None, None) => true,
                (Some(c), Some(a)) => c.eq_ignore_ascii_case(a),
                _ => false,
            };
            chip.set_active(is_active);
            let s = sender.clone();
            let value = cat.cloned();
            chip.connect_toggled(move |b| {
                if b.is_active() {
                    s.input(PromptLibraryInput::Category(value.clone()));
                }
            });
            self.chips.append(&chip);
        }

        // Rows.
        while let Some(c) = self.list.first_child() {
            self.list.remove(&c);
        }
        let shown = filter(&self.doc, &self.query, active.map(String::as_str));
        if shown.is_empty() {
            let row = gtk::ListBoxRow::new();
            row.set_activatable(false);
            let lbl = gtk::Label::new(Some(if self.doc.prompts.is_empty() {
                "No prompts yet — add one with +."
            } else {
                "No prompt matches."
            }));
            lbl.add_css_class("ai-prompt-empty");
            lbl.set_xalign(0.0);
            row.set_child(Some(&lbl));
            self.list.append(&row);
            return;
        }
        for p in shown {
            let row = gtk::ListBoxRow::new();
            row.set_activatable(false);
            let card = gtk::Box::new(gtk::Orientation::Vertical, 2);
            card.add_css_class("ai-prompt-row");

            let head = gtk::Box::new(gtk::Orientation::Horizontal, 6);
            let title = gtk::Label::new(Some(&p.title));
            title.add_css_class("ai-prompt-title");
            title.set_xalign(0.0);
            title.set_hexpand(true);
            title.set_ellipsize(gtk::pango::EllipsizeMode::End);
            head.append(&title);
            let cat = gtk::Label::new(Some(&super::prompts_model::normalize_category(&p.category)));
            cat.add_css_class("ai-prompt-category");
            head.append(&cat);
            let pin = icon_button(
                if p.pinned {
                    "starred-symbolic"
                } else {
                    "non-starred-symbolic"
                },
                if p.pinned { "Unpin" } else { "Pin to the top" },
            );
            if p.pinned {
                pin.add_css_class("pinned");
            }
            {
                let s = sender.clone();
                let id = p.id.clone();
                pin.connect_clicked(move |_| s.input(PromptLibraryInput::Pin(id.clone())));
            }
            head.append(&pin);
            card.append(&head);

            let body = gtk::Label::new(Some(&preview(&p.text, 90)));
            body.add_css_class("ai-prompt-preview");
            body.set_xalign(0.0);
            body.set_ellipsize(gtk::pango::EllipsizeMode::End);
            body.set_tooltip_text(Some(&preview(&p.text, 600)));
            card.append(&body);

            let actions = gtk::Box::new(gtk::Orientation::Horizontal, 2);
            for (icon, name, action) in [
                (
                    "mail-send-symbolic",
                    "Send to the AI chat",
                    PromptAction::Send,
                ),
                (
                    "insert-text-symbolic",
                    "Insert into the chat box",
                    PromptAction::Insert,
                ),
                (
                    "edit-copy-symbolic",
                    "Copy to the clipboard",
                    PromptAction::Copy,
                ),
                (
                    "edit-paste-symbolic",
                    "Paste into the focused window",
                    PromptAction::Paste,
                ),
            ] {
                let b = icon_button(icon, name);
                let s = sender.clone();
                let id = p.id.clone();
                b.connect_clicked(move |_| s.input(PromptLibraryInput::Use(id.clone(), action)));
                actions.append(&b);
            }
            let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            spacer.set_hexpand(true);
            actions.append(&spacer);
            let edit = icon_button("document-edit-symbolic", "Edit");
            {
                let s = sender.clone();
                let id = p.id.clone();
                edit.connect_clicked(move |_| s.input(PromptLibraryInput::Edit(id.clone())));
            }
            actions.append(&edit);
            let del = if self.confirm_delete.as_deref() == Some(p.id.as_str()) {
                let b = gtk::Button::with_label("Delete?");
                b.add_css_class("ok-button-flat");
                b.add_css_class("danger");
                b
            } else {
                icon_button("user-trash-symbolic", "Delete")
            };
            {
                let s = sender.clone();
                let id = p.id.clone();
                del.connect_clicked(move |_| s.input(PromptLibraryInput::Delete(id.clone())));
            }
            actions.append(&del);
            card.append(&actions);

            row.set_child(Some(&card));
            self.list.append(&row);
        }
    }
}
