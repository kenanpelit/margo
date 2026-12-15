//! Notes Hub → Kanban tab: a board picker (add / rename / delete boards),
//! the board's columns side by side (rename, move, delete, add a card)
//! with cards that move left / right, and a card page (title, Markdown
//! details, subtasks with progress, move, delete). Plain widgets rebuilt
//! from the shared [`kanban_store`]; the edits are the pure functions in
//! [`super::kanban_model`].

use super::kanban_model::{self as km, Dir, KanbanDoc, fresh_id, kanban_store, progress};
use relm4::gtk::prelude::*;
use relm4::gtk::{gdk, glib};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

/// Column width on the board (the menu scrolls sideways past it).
const COLUMN_WIDTH: i32 = 210;

/// What the inline name bar is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NameFor {
    NewBoard,
    RenameBoard,
    NewColumn,
    RenameColumn(String),
}

#[derive(Debug, Clone)]
pub(crate) enum KanbanTabInput {
    /// The tab became visible: read the file the first time.
    Shown,
    SelectBoard(String),
    AskName(NameFor),
    CommitName(String),
    CancelName,
    DeleteBoard,
    MoveColumn(String, Dir),
    DeleteColumn(String),
    AddCard(String, String),
    OpenCard(String),
    CloseCard,
    /// Debounced save of the open card's title / details while typing.
    SaveCard,
    MoveCard(String, Dir),
    ReorderCard(String, i32),
    DeleteCard(String),
    AddSubtask(String),
    ToggleSubtask(String),
    DeleteSubtask(String),
}

#[derive(Debug)]
pub(crate) enum KanbanTabCmd {
    Changed(Arc<KanbanDoc>, Option<String>),
}

pub(crate) struct KanbanTabModel {
    doc: Arc<KanbanDoc>,
    broken: Option<String>,
    naming: Option<NameFor>,
    /// Card open on the card page.
    open_card: Option<String>,
    /// What the card page was last built from (id, column, subtasks): a
    /// store echo of our own title/details save does not rebuild it, so
    /// typing keeps focus.
    shown_card: Option<(String, usize, Vec<km::SubTask>, bool)>,
    /// Debounce token for [`KanbanTabInput::SaveCard`].
    save_token: Rc<Cell<u64>>,
    /// Second press deletes (board / column / card id).
    confirm: Option<String>,
    boards: gtk::StringList,
    board_ids: Rc<RefCell<Vec<String>>>,
    board_drop: gtk::DropDown,
    board_quiet: Rc<Cell<bool>>,
    delete_board: gtk::Button,
    name_revealer: gtk::Revealer,
    name_entry: gtk::Entry,
    status: gtk::Label,
    stack: gtk::Stack,
    columns: gtk::Box,
    card_page: gtk::Box,
    /// The details buffer of the open card (saved on Done / leave).
    details: gtk::TextBuffer,
    title_entry: gtk::Entry,
}

impl std::fmt::Debug for KanbanTabModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KanbanTabModel")
            .field("boards", &self.doc.boards.len())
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

fn label(text: &str, class: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(text));
    l.add_css_class(class);
    l.set_xalign(0.0);
    l
}

impl Component for KanbanTabModel {
    type CommandOutput = KanbanTabCmd;
    type Input = KanbanTabInput;
    type Output = ();
    type Init = ();
    type Root = gtk::Box;
    type Widgets = ();

    fn init_root() -> Self::Root {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 8);
        root.add_css_class("kanban-tab");
        root
    }

    fn init(_: (), root: Self::Root, sender: ComponentSender<Self>) -> ComponentParts<Self> {
        // ── Board toolbar ────────────────────────────────────────
        let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        toolbar.add_css_class("notes-toolbar");
        let boards = gtk::StringList::new(&[]);
        let board_drop = gtk::DropDown::new(Some(boards.clone()), None::<gtk::Expression>);
        board_drop.set_hexpand(true);
        board_drop.set_tooltip_text(Some("Board"));
        board_drop.update_property(&[gtk::accessible::Property::Label("Board")]);
        let board_ids: Rc<RefCell<Vec<String>>> = Rc::default();
        let board_quiet = Rc::new(Cell::new(false));
        {
            let ids = board_ids.clone();
            let quiet = board_quiet.clone();
            let s = sender.clone();
            board_drop.connect_selected_notify(move |d| {
                if quiet.get() {
                    return;
                }
                if let Some(id) = ids.borrow().get(d.selected() as usize) {
                    s.input(KanbanTabInput::SelectBoard(id.clone()));
                }
            });
        }
        toolbar.append(&board_drop);
        let add_board = icon_button("list-add-symbolic", "New board");
        let rename_board = icon_button("document-edit-symbolic", "Rename board");
        let add_column = icon_button("insert-object-symbolic", "Add a column");
        let delete_board = icon_button("user-trash-symbolic", "Delete board");
        for (b, msg) in [
            (&add_board, NameFor::NewBoard),
            (&rename_board, NameFor::RenameBoard),
            (&add_column, NameFor::NewColumn),
        ] {
            let s = sender.clone();
            b.connect_clicked(move |_| s.input(KanbanTabInput::AskName(msg.clone())));
        }
        {
            let s = sender.clone();
            delete_board.connect_clicked(move |_| s.input(KanbanTabInput::DeleteBoard));
        }
        for b in [&add_board, &rename_board, &add_column, &delete_board] {
            toolbar.append(b);
        }
        root.append(&toolbar);

        // ── Inline name bar ──────────────────────────────────────
        let name_entry = gtk::Entry::new();
        name_entry.add_css_class("notes-add");
        let name_revealer = gtk::Revealer::new();
        name_revealer.set_transition_type(gtk::RevealerTransitionType::SlideDown);
        name_revealer.set_child(Some(&name_entry));
        {
            let s = sender.clone();
            name_entry
                .connect_activate(move |e| s.input(KanbanTabInput::CommitName(e.text().into())));
            let keys = gtk::EventControllerKey::new();
            let s = sender.clone();
            keys.connect_key_pressed(move |_, key, _, _| {
                if key == gdk::Key::Escape {
                    s.input(KanbanTabInput::CancelName);
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            });
            name_entry.add_controller(keys);
        }
        root.append(&name_revealer);

        let status = gtk::Label::new(None);
        status.add_css_class("label-small-error");
        status.set_xalign(0.0);
        status.set_wrap(true);
        status.set_visible(false);
        root.append(&status);

        // ── Board page / card page ───────────────────────────────
        let stack = gtk::Stack::new();
        stack.set_vhomogeneous(false);
        stack.set_hhomogeneous(false);
        let board_scroll = gtk::ScrolledWindow::new();
        board_scroll.set_hscrollbar_policy(gtk::PolicyType::Automatic);
        board_scroll.set_vscrollbar_policy(gtk::PolicyType::Never);
        board_scroll.set_propagate_natural_height(true);
        let columns = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        columns.add_css_class("kanban-board");
        board_scroll.set_child(Some(&columns));
        stack.add_named(&board_scroll, Some("board"));
        let card_page = gtk::Box::new(gtk::Orientation::Vertical, 6);
        card_page.add_css_class("kanban-card-page");
        stack.add_named(&card_page, Some("card"));
        stack.set_visible_child_name("board");
        root.append(&stack);

        sender.command(|out, shutdown| async move {
            let mut changes = kanban_store().subscribe();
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
                        if out.send(KanbanTabCmd::Changed(snap.value, snap.broken)).is_err() {
                            break;
                        }
                    }
                }
            }
        });

        let mut model = KanbanTabModel {
            doc: kanban_store().snapshot().value,
            broken: None,
            naming: None,
            open_card: None,
            shown_card: None,
            save_token: Rc::new(Cell::new(0)),
            confirm: None,
            boards,
            board_ids,
            board_drop,
            board_quiet,
            delete_board,
            name_revealer,
            name_entry,
            status,
            stack,
            columns,
            card_page,
            details: gtk::TextBuffer::new(None),
            title_entry: gtk::Entry::new(),
        };
        model.render(&sender);
        ComponentParts { model, widgets: () }
    }

    fn update(&mut self, msg: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        let board = self.doc.board().map(|b| b.id.clone()).unwrap_or_default();
        // Any action but a repeated delete disarms a pending delete.
        let confirm = self.confirm.take();
        match msg {
            KanbanTabInput::Shown => {
                kanban_store().ensure_loaded();
                return;
            }
            KanbanTabInput::SelectBoard(id) => {
                self.save_open_card();
                self.open_card = None;
                edit(|d| km::select_board(d, &id));
            }
            KanbanTabInput::AskName(what) => {
                let (placeholder, text) = match &what {
                    NameFor::NewBoard => ("New board name", String::new()),
                    NameFor::RenameBoard => (
                        "Board name",
                        self.doc.board().map(|b| b.name.clone()).unwrap_or_default(),
                    ),
                    NameFor::NewColumn => ("New column name", String::new()),
                    NameFor::RenameColumn(c) => (
                        "Column name",
                        self.doc
                            .board()
                            .and_then(|b| b.columns.iter().find(|x| &x.id == c))
                            .map(|c| c.name.clone())
                            .unwrap_or_default(),
                    ),
                };
                self.name_entry.set_placeholder_text(Some(&format!(
                    "{placeholder} — Enter to save, Esc to cancel"
                )));
                self.name_entry.set_text(&text);
                self.naming = Some(what);
                self.name_revealer.set_reveal_child(true);
                self.name_entry.grab_focus();
                return;
            }
            KanbanTabInput::CommitName(text) => {
                let Some(what) = self.naming.take() else {
                    return;
                };
                self.name_revealer.set_reveal_child(false);
                match what {
                    NameFor::NewBoard => edit(|d| {
                        km::add_board(d, &text, fresh_id("b"));
                    }),
                    NameFor::RenameBoard => edit(|d| km::rename_board(d, &board, &text)),
                    NameFor::NewColumn => edit(|d| km::add_column(d, &board, &text, fresh_id("c"))),
                    NameFor::RenameColumn(c) => edit(|d| km::rename_column(d, &board, &c, &text)),
                }
            }
            KanbanTabInput::CancelName => {
                self.naming = None;
                self.name_revealer.set_reveal_child(false);
                return;
            }
            KanbanTabInput::DeleteBoard => {
                if self.doc.boards.len() <= 1 {
                    self.show_status(Some("The last board cannot be deleted."));
                    return;
                }
                if confirm.as_deref() == Some(board.as_str()) {
                    self.open_card = None;
                    edit(|d| {
                        km::delete_board(d, &board);
                    });
                } else {
                    self.confirm = Some(board.clone());
                    self.show_status(Some(
                        "Press delete again to delete this board and its cards.",
                    ));
                    return;
                }
            }
            KanbanTabInput::MoveColumn(c, dir) => edit(|d| km::move_column(d, &board, &c, dir)),
            KanbanTabInput::DeleteColumn(c) => {
                if confirm.as_deref() == Some(c.as_str()) {
                    edit(|d| {
                        km::delete_column(d, &board, &c);
                    });
                } else {
                    self.confirm = Some(c);
                }
            }
            KanbanTabInput::AddCard(c, title) => edit(|d| {
                km::add_card(d, &board, &c, &title, fresh_id("k"));
            }),
            KanbanTabInput::OpenCard(k) => {
                self.save_open_card();
                self.open_card = Some(k);
            }
            KanbanTabInput::CloseCard => {
                self.save_open_card();
                self.open_card = None;
            }
            KanbanTabInput::SaveCard => {
                self.confirm = confirm;
                self.save_open_card();
                return;
            }
            KanbanTabInput::MoveCard(k, dir) => {
                self.save_open_card();
                edit(|d| {
                    km::move_card(d, &board, &k, dir);
                });
            }
            KanbanTabInput::ReorderCard(k, delta) => {
                edit(|d| km::reorder_card(d, &board, &k, delta))
            }
            KanbanTabInput::DeleteCard(k) => {
                if confirm.as_deref() == Some(k.as_str()) {
                    self.open_card = None;
                    edit(|d| km::delete_card(d, &board, &k));
                } else {
                    self.confirm = Some(k);
                }
            }
            KanbanTabInput::AddSubtask(text) => {
                if let Some(k) = self.open_card.clone() {
                    self.save_open_card();
                    edit(|d| km::add_subtask(d, &board, &k, &text, fresh_id("s")));
                }
            }
            KanbanTabInput::ToggleSubtask(s) => {
                if let Some(k) = self.open_card.clone() {
                    self.save_open_card();
                    edit(|d| km::toggle_subtask(d, &board, &k, &s));
                }
            }
            KanbanTabInput::DeleteSubtask(s) => {
                if let Some(k) = self.open_card.clone() {
                    self.save_open_card();
                    edit(|d| km::delete_subtask(d, &board, &k, &s));
                }
            }
        }
        // The store applied the edit in memory already: show it now (the
        // change notification that follows is then a no-op).
        let snap = kanban_store().snapshot();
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
            KanbanTabCmd::Changed(doc, broken) => {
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

/// Apply an edit to the shared document (an unparseable file refuses the
/// save and raises one toast; the change stays in memory).
fn edit(f: impl FnOnce(&mut KanbanDoc)) {
    let _ = kanban_store().update(f);
}

impl KanbanTabModel {
    fn show_status(&self, text: Option<&str>) {
        match text {
            Some(t) => {
                self.status.set_label(t);
                self.status.set_visible(true);
            }
            None => self.status.set_visible(false),
        }
    }

    /// Write the open card's title / details back (no-op when unchanged).
    fn save_open_card(&self) {
        let Some(k) = &self.open_card else { return };
        let Some(board) = self.doc.board().map(|b| b.id.clone()) else {
            return;
        };
        let Some(card) = self.doc.card(&board, k) else {
            return;
        };
        let title = self.title_entry.text().to_string();
        let details = self
            .details
            .text(&self.details.start_iter(), &self.details.end_iter(), false)
            .to_string();
        if km::clean_name(&title).as_deref().unwrap_or(&card.title) == card.title
            && details.trim_end() == card.details
        {
            return;
        }
        let k = k.clone();
        edit(|d| km::edit_card(d, &board, &k, &title, &details));
    }

    fn render(&mut self, sender: &ComponentSender<Self>) {
        match (&self.broken, self.confirm.is_some()) {
            (Some(e), _) => self.show_status(Some(&format!(
                "kanban.json does not parse; edits are not saved ({e})."
            ))),
            (None, true) => {}
            (None, false) => self.show_status(None),
        }
        self.render_boards();
        let Some(board) = self.doc.board().cloned() else {
            return;
        };
        self.delete_board.set_sensitive(self.doc.boards.len() > 1);
        if let Some(k) = self.open_card.clone()
            && let Some((ci, _)) = self.doc.locate(&board.id, &k)
        {
            let key = (
                k.clone(),
                ci,
                self.doc
                    .card(&board.id, &k)
                    .map(|c| c.checklist.clone())
                    .unwrap_or_default(),
                self.confirm.as_deref() == Some(k.as_str()),
            );
            if self.shown_card.as_ref() != Some(&key) {
                self.render_card(&board, &k, sender);
                self.shown_card = Some(key);
            }
            self.stack.set_visible_child_name("card");
        } else {
            self.open_card = None;
            self.shown_card = None;
            self.stack.set_visible_child_name("board");
        }
        self.render_columns(&board, sender);
    }

    fn render_boards(&self) {
        let names: Vec<String> = self.doc.boards.iter().map(|b| b.name.clone()).collect();
        let ids: Vec<String> = self.doc.boards.iter().map(|b| b.id.clone()).collect();
        let current = self.doc.board().map(|b| b.id.clone());
        let selected = current
            .and_then(|c| ids.iter().position(|i| *i == c))
            .unwrap_or(0) as u32;
        self.board_quiet.set(true);
        if *self.board_ids.borrow() != ids
            || (0..self.boards.n_items())
                .filter_map(|i| self.boards.string(i))
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
                != names
        {
            let refs: Vec<&str> = names.iter().map(String::as_str).collect();
            self.boards.splice(0, self.boards.n_items(), &refs);
            *self.board_ids.borrow_mut() = ids;
        }
        if self.board_drop.selected() != selected {
            self.board_drop.set_selected(selected);
        }
        self.board_quiet.set(false);
    }

    fn render_columns(&self, board: &km::Board, sender: &ComponentSender<Self>) {
        while let Some(c) = self.columns.first_child() {
            self.columns.remove(&c);
        }
        let n = board.columns.len();
        for (ci, col) in board.columns.iter().enumerate() {
            let column = gtk::Box::new(gtk::Orientation::Vertical, 6);
            column.add_css_class("kanban-column");
            column.set_width_request(COLUMN_WIDTH);

            let head = gtk::Box::new(gtk::Orientation::Horizontal, 2);
            let name = label(
                &format!("{} ({})", col.name, col.cards.len()),
                "kanban-column-title",
            );
            name.set_hexpand(true);
            name.set_ellipsize(gtk::pango::EllipsizeMode::End);
            name.set_tooltip_text(Some(&col.name));
            head.append(&name);
            let left = icon_button("go-previous-symbolic", "Move column left");
            left.set_sensitive(ci > 0);
            let right = icon_button("go-next-symbolic", "Move column right");
            right.set_sensitive(ci + 1 < n);
            let rename = icon_button("document-edit-symbolic", "Rename column");
            let armed = self.confirm.as_deref() == Some(col.id.as_str());
            let del = icon_button(
                if armed {
                    "dialog-warning-symbolic"
                } else {
                    "user-trash-symbolic"
                },
                if armed {
                    "Press again: delete (its cards move to the left column)"
                } else {
                    "Delete column (its cards move to the left column)"
                },
            );
            if armed {
                del.add_css_class("danger");
            }
            del.set_sensitive(n > 1);
            for (b, m) in [
                (&left, KanbanTabInput::MoveColumn(col.id.clone(), Dir::Left)),
                (
                    &right,
                    KanbanTabInput::MoveColumn(col.id.clone(), Dir::Right),
                ),
                (
                    &rename,
                    KanbanTabInput::AskName(NameFor::RenameColumn(col.id.clone())),
                ),
                (&del, KanbanTabInput::DeleteColumn(col.id.clone())),
            ] {
                let s = sender.clone();
                b.connect_clicked(move |_| s.input(m.clone()));
                head.append(b);
            }
            column.append(&head);

            let cards_scroll = gtk::ScrolledWindow::new();
            cards_scroll.set_hscrollbar_policy(gtk::PolicyType::Never);
            cards_scroll.set_max_content_height(300);
            cards_scroll.set_propagate_natural_height(true);
            let cards = gtk::Box::new(gtk::Orientation::Vertical, 4);
            for (ki, card) in col.cards.iter().enumerate() {
                cards.append(&self.card_tile(card, ci, n, ki, col.cards.len(), sender));
            }
            if col.cards.is_empty() {
                cards.append(&label("No cards", "notes-empty"));
            }
            cards_scroll.set_child(Some(&cards));
            column.append(&cards_scroll);

            let add = gtk::Entry::new();
            add.add_css_class("notes-add");
            add.set_placeholder_text(Some("Add a card…"));
            mshell_common::a11y::name(&add, &format!("Add a card to {}", col.name));
            let s = sender.clone();
            let cid = col.id.clone();
            add.connect_activate(move |e| {
                let t = e.text().to_string();
                if !t.trim().is_empty() {
                    s.input(KanbanTabInput::AddCard(cid.clone(), t));
                }
            });
            column.append(&add);
            self.columns.append(&column);
        }
    }

    fn card_tile(
        &self,
        card: &km::Card,
        ci: usize,
        ncols: usize,
        ki: usize,
        ncards: usize,
        sender: &ComponentSender<Self>,
    ) -> gtk::Box {
        let tile = gtk::Box::new(gtk::Orientation::Vertical, 4);
        tile.add_css_class("kanban-card");
        let title = gtk::Label::new(Some(&card.title));
        title.add_css_class("kanban-card-title");
        title.set_xalign(0.0);
        title.set_wrap(true);
        title.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        title.set_lines(2);
        title.set_ellipsize(gtk::pango::EllipsizeMode::End);
        tile.append(&title);

        let meta = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        let (done, total) = progress(card);
        if total > 0 {
            let bar = gtk::LevelBar::for_interval(0.0, total as f64);
            bar.set_value(done as f64);
            bar.set_hexpand(true);
            bar.set_valign(gtk::Align::Center);
            bar.add_css_class("kanban-progress");
            meta.append(&bar);
            meta.append(&label(&format!("{done}/{total}"), "notes-card-meta"));
        } else {
            let sp = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            sp.set_hexpand(true);
            meta.append(&sp);
        }
        if !card.details.is_empty() {
            let i = gtk::Image::from_icon_name("text-x-generic-symbolic");
            i.add_css_class("dim-label");
            i.set_tooltip_text(Some("Has details"));
            meta.append(&i);
        }
        for (icon, name, ok, m) in [
            (
                "go-up-symbolic",
                "Move up",
                ki > 0,
                KanbanTabInput::ReorderCard(card.id.clone(), -1),
            ),
            (
                "go-down-symbolic",
                "Move down",
                ki + 1 < ncards,
                KanbanTabInput::ReorderCard(card.id.clone(), 1),
            ),
            (
                "go-previous-symbolic",
                "Move to the left column",
                ci > 0,
                KanbanTabInput::MoveCard(card.id.clone(), Dir::Left),
            ),
            (
                "go-next-symbolic",
                "Move to the right column",
                ci + 1 < ncols,
                KanbanTabInput::MoveCard(card.id.clone(), Dir::Right),
            ),
        ] {
            let b = icon_button(icon, name);
            b.set_sensitive(ok);
            let s = sender.clone();
            b.connect_clicked(move |_| s.input(m.clone()));
            meta.append(&b);
        }
        tile.append(&meta);

        let click = gtk::GestureClick::new();
        let s = sender.clone();
        let id = card.id.clone();
        click.connect_released(move |_, _, _, _| s.input(KanbanTabInput::OpenCard(id.clone())));
        title.add_controller(click);
        title.set_tooltip_text(Some("Open the card"));
        title.set_cursor_from_name(Some("pointer"));
        tile
    }

    /// Save the open card ~600 ms after typing stops in `buffer`
    /// (a `GtkEntryBuffer` or `GtkTextBuffer`), so closing the menu
    /// mid-edit loses nothing.
    fn debounce_save(&self, buffer: &glib::Object, sender: &ComponentSender<Self>) {
        let token = self.save_token.clone();
        let s = sender.clone();
        let signal = if buffer.is::<gtk::TextBuffer>() {
            "changed"
        } else {
            "inserted-text"
        };
        let handler = move || {
            let next = token.get().wrapping_add(1);
            token.set(next);
            let token = token.clone();
            let s = s.clone();
            glib::timeout_add_local_once(super::notes_menu_widget::SAVE_DEBOUNCE, move || {
                if token.get() == next {
                    // Fallible: the menu can be gone by now.
                    let _ = s.input_sender().send(KanbanTabInput::SaveCard);
                }
            });
        };
        let h = Rc::new(handler);
        let h2 = h.clone();
        buffer.connect_local(signal, false, move |_| {
            h();
            None
        });
        if signal == "inserted-text" {
            buffer.connect_local("deleted-text", false, move |_| {
                h2();
                None
            });
        }
    }

    fn render_card(&mut self, board: &km::Board, k: &str, sender: &ComponentSender<Self>) {
        let Some(card) = self.doc.card(&board.id, k).cloned() else {
            return;
        };
        let Some((ci, _)) = self.doc.locate(&board.id, k) else {
            return;
        };
        while let Some(c) = self.card_page.first_child() {
            self.card_page.remove(&c);
        }
        let n = board.columns.len();

        let head = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        let back = icon_button("go-previous-symbolic", "Back to the board (saves)");
        {
            let s = sender.clone();
            back.connect_clicked(move |_| s.input(KanbanTabInput::CloseCard));
        }
        head.append(&back);
        let col_label = label(&format!("in {}", board.columns[ci].name), "notes-card-meta");
        col_label.set_hexpand(true);
        head.append(&col_label);
        for (icon, name, ok, dir) in [
            (
                "go-previous-symbolic",
                "Move to the left column",
                ci > 0,
                Dir::Left,
            ),
            (
                "go-next-symbolic",
                "Move to the right column",
                ci + 1 < n,
                Dir::Right,
            ),
        ] {
            let b = icon_button(icon, name);
            b.set_sensitive(ok);
            let s = sender.clone();
            let id = card.id.clone();
            b.connect_clicked(move |_| s.input(KanbanTabInput::MoveCard(id.clone(), dir)));
            head.append(&b);
        }
        let armed = self.confirm.as_deref() == Some(card.id.as_str());
        let del = icon_button(
            if armed {
                "dialog-warning-symbolic"
            } else {
                "user-trash-symbolic"
            },
            if armed {
                "Press again to delete the card"
            } else {
                "Delete card"
            },
        );
        if armed {
            del.add_css_class("danger");
        }
        {
            let s = sender.clone();
            let id = card.id.clone();
            del.connect_clicked(move |_| s.input(KanbanTabInput::DeleteCard(id.clone())));
        }
        head.append(&del);
        self.card_page.append(&head);

        let title = gtk::Entry::new();
        title.add_css_class("kanban-card-title-entry");
        title.set_text(&card.title);
        mshell_common::a11y::name(&title, "Card title");
        {
            let s = sender.clone();
            title.connect_activate(move |_| s.input(KanbanTabInput::CloseCard));
        }
        self.debounce_save(title.buffer().upcast_ref(), sender);
        self.card_page.append(&title);
        self.title_entry = title;

        self.card_page
            .append(&label("Details (Markdown)", "notes-card-meta"));
        let details_scroll = gtk::ScrolledWindow::new();
        details_scroll.add_css_class("kanban-details");
        details_scroll.set_min_content_height(110);
        details_scroll.set_max_content_height(220);
        details_scroll.set_propagate_natural_height(true);
        details_scroll.set_hscrollbar_policy(gtk::PolicyType::Never);
        let view = gtk::TextView::new();
        view.set_monospace(true);
        view.set_wrap_mode(gtk::WrapMode::WordChar);
        view.set_top_margin(6);
        view.set_bottom_margin(6);
        view.set_left_margin(6);
        view.set_right_margin(6);
        view.buffer().set_text(&card.details);
        mshell_common::a11y::name(&view, "Card details");
        details_scroll.set_child(Some(&view));
        self.card_page.append(&details_scroll);
        self.details = view.buffer();
        let buf = self.details.clone();
        self.debounce_save(buf.upcast_ref(), sender);

        let (done, total) = progress(&card);
        let sub_head = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let sub_label = label(
            &if total > 0 {
                format!("Subtasks {done}/{total}")
            } else {
                "Subtasks".to_string()
            },
            "notes-card-meta",
        );
        sub_label.set_hexpand(true);
        sub_head.append(&sub_label);
        if total > 0 {
            let bar = gtk::LevelBar::for_interval(0.0, total as f64);
            bar.set_value(done as f64);
            bar.set_hexpand(true);
            bar.set_valign(gtk::Align::Center);
            bar.add_css_class("kanban-progress");
            sub_head.append(&bar);
        }
        self.card_page.append(&sub_head);

        for st in &card.checklist {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
            row.add_css_class("notes-check-row");
            let check = gtk::CheckButton::with_label(&st.text);
            check.set_active(st.done);
            check.set_hexpand(true);
            if st.done {
                check.add_css_class("completed");
            }
            let s = sender.clone();
            let id = st.id.clone();
            check.connect_toggled(move |_| s.input(KanbanTabInput::ToggleSubtask(id.clone())));
            row.append(&check);
            let rm = icon_button("list-remove-symbolic", "Remove subtask");
            let s = sender.clone();
            let id = st.id.clone();
            rm.connect_clicked(move |_| s.input(KanbanTabInput::DeleteSubtask(id.clone())));
            row.append(&rm);
            self.card_page.append(&row);
        }
        let add = gtk::Entry::new();
        add.add_css_class("notes-check-add");
        add.set_placeholder_text(Some("Add a subtask…"));
        mshell_common::a11y::name(&add, "Add a subtask");
        let s = sender.clone();
        add.connect_activate(move |e| {
            let t = e.text().to_string();
            if !t.trim().is_empty() {
                s.input(KanbanTabInput::AddSubtask(t));
            }
        });
        self.card_page.append(&add);

        let done_btn = gtk::Button::with_label("Done");
        done_btn.set_css_classes(&["ok-button-primary"]);
        done_btn.set_halign(gtk::Align::End);
        let s = sender.clone();
        done_btn.connect_clicked(move |_| s.input(KanbanTabInput::CloseCard));
        self.card_page.append(&done_btn);
    }
}
