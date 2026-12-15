//! Notes Hub → Kanban: boards of columns of cards, kept in
//! `$XDG_DATA_HOME/mshell/kanban.json` (beside `notes.json`, one
//! process-wide [`DocStore`] every monitor's menu shares).
//!
//! Pure: every edit is a function over [`KanbanDoc`] so the GTK tab
//! (`kanban_tab.rs`) only maps clicks to calls. Every board keeps at least
//! one column and the document at least one board.

use mshell_config::doc_store::DocStore;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock};

/// Longest board / column / card title kept (characters).
pub(crate) const MAX_NAME: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub(crate) struct SubTask {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub(crate) struct Card {
    pub id: String,
    pub title: String,
    /// Markdown details.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub details: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checklist: Vec<SubTask>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub(crate) struct Column {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub cards: Vec<Card>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub(crate) struct Board {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub columns: Vec<Column>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct KanbanDoc {
    #[serde(default)]
    pub boards: Vec<Board>,
    /// The board the tab shows (an unknown id falls back to the first).
    #[serde(default)]
    pub current: String,
}

impl Default for KanbanDoc {
    fn default() -> Self {
        let board = new_board("board-default", "Personal");
        Self {
            current: board.id.clone(),
            boards: vec![board],
        }
    }
}

fn new_board(id: &str, name: &str) -> Board {
    Board {
        id: id.to_string(),
        name: name.to_string(),
        columns: ["To do", "In progress", "Done"]
            .iter()
            .enumerate()
            .map(|(i, n)| Column {
                id: format!("{id}-c{i}"),
                name: (*n).to_string(),
                cards: Vec::new(),
            })
            .collect(),
    }
}

pub(crate) fn kanban_path() -> PathBuf {
    margo_fs::xdg::data_home()
        .join("mshell")
        .join("kanban.json")
}

/// The one Kanban document every monitor's Notes Hub shares.
pub(crate) fn kanban_store() -> &'static Arc<DocStore<KanbanDoc>> {
    static STORE: LazyLock<Arc<DocStore<KanbanDoc>>> =
        LazyLock::new(|| DocStore::new("Kanban", kanban_path()));
    &STORE
}

static SEQ: AtomicU64 = AtomicU64::new(0);

/// A fresh id: time + process counter, so two in one millisecond differ.
pub(crate) fn fresh_id(prefix: &str) -> String {
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("{prefix}{ms}-{}", SEQ.fetch_add(1, Ordering::Relaxed))
}

/// Single-line, trimmed, capped name; `None` when blank.
pub(crate) fn clean_name(raw: &str) -> Option<String> {
    let s: String = raw
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(MAX_NAME)
        .collect();
    (!s.is_empty()).then_some(s)
}

/// Direction for moving a card or column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dir {
    Left,
    Right,
}

impl KanbanDoc {
    /// The board shown (the current one, else the first).
    pub(crate) fn board(&self) -> Option<&Board> {
        self.boards
            .iter()
            .find(|b| b.id == self.current)
            .or_else(|| self.boards.first())
    }

    fn board_mut(&mut self, board: &str) -> Option<&mut Board> {
        self.boards.iter_mut().find(|b| b.id == board)
    }

    /// (column index, card index) of a card on a board.
    pub(crate) fn locate(&self, board: &str, card: &str) -> Option<(usize, usize)> {
        let b = self.boards.iter().find(|b| b.id == board)?;
        b.columns
            .iter()
            .enumerate()
            .find_map(|(ci, c)| c.cards.iter().position(|k| k.id == card).map(|ki| (ci, ki)))
    }

    pub(crate) fn card(&self, board: &str, card: &str) -> Option<&Card> {
        let (ci, ki) = self.locate(board, card)?;
        self.boards
            .iter()
            .find(|b| b.id == board)
            .map(|b| &b.columns[ci].cards[ki])
    }

    fn card_mut(&mut self, board: &str, card: &str) -> Option<&mut Card> {
        let (ci, ki) = self.locate(board, card)?;
        self.board_mut(board).map(|b| &mut b.columns[ci].cards[ki])
    }
}

pub(crate) fn select_board(doc: &mut KanbanDoc, board: &str) {
    if doc.boards.iter().any(|b| b.id == board) {
        doc.current = board.to_string();
    }
}

/// Add a board with the three default columns and show it.
pub(crate) fn add_board(doc: &mut KanbanDoc, name: &str, id: String) -> Option<String> {
    let name = clean_name(name)?;
    doc.boards.push(new_board(&id, &name));
    doc.current = id.clone();
    Some(id)
}

pub(crate) fn rename_board(doc: &mut KanbanDoc, board: &str, name: &str) {
    if let (Some(name), Some(b)) = (clean_name(name), doc.board_mut(board)) {
        b.name = name;
    }
}

/// Delete a board (never the last one). Shows a neighbour.
pub(crate) fn delete_board(doc: &mut KanbanDoc, board: &str) -> bool {
    if doc.boards.len() <= 1 {
        return false;
    }
    let Some(i) = doc.boards.iter().position(|b| b.id == board) else {
        return false;
    };
    doc.boards.remove(i);
    if doc.current == board {
        doc.current = doc.boards[i.min(doc.boards.len() - 1)].id.clone();
    }
    true
}

pub(crate) fn add_column(doc: &mut KanbanDoc, board: &str, name: &str, id: String) {
    if let (Some(name), Some(b)) = (clean_name(name), doc.board_mut(board)) {
        b.columns.push(Column {
            id,
            name,
            cards: Vec::new(),
        });
    }
}

pub(crate) fn rename_column(doc: &mut KanbanDoc, board: &str, column: &str, name: &str) {
    if let (Some(name), Some(b)) = (clean_name(name), doc.board_mut(board))
        && let Some(c) = b.columns.iter_mut().find(|c| c.id == column)
    {
        c.name = name;
    }
}

/// Delete a column (never the last one). Its cards move to the column on
/// its left (the new first column when it was first), so nothing is lost.
pub(crate) fn delete_column(doc: &mut KanbanDoc, board: &str, column: &str) -> bool {
    let Some(b) = doc.board_mut(board) else {
        return false;
    };
    if b.columns.len() <= 1 {
        return false;
    }
    let Some(i) = b.columns.iter().position(|c| c.id == column) else {
        return false;
    };
    let gone = b.columns.remove(i);
    let into = i.saturating_sub(1).min(b.columns.len() - 1);
    b.columns[into].cards.extend(gone.cards);
    true
}

pub(crate) fn move_column(doc: &mut KanbanDoc, board: &str, column: &str, dir: Dir) {
    let Some(b) = doc.board_mut(board) else {
        return;
    };
    let Some(i) = b.columns.iter().position(|c| c.id == column) else {
        return;
    };
    let j = match dir {
        Dir::Left if i > 0 => i - 1,
        Dir::Right if i + 1 < b.columns.len() => i + 1,
        _ => return,
    };
    b.columns.swap(i, j);
}

/// Add a card at the bottom of a column.
pub(crate) fn add_card(
    doc: &mut KanbanDoc,
    board: &str,
    column: &str,
    title: &str,
    id: String,
) -> Option<String> {
    let title = clean_name(title)?;
    let c = doc
        .board_mut(board)?
        .columns
        .iter_mut()
        .find(|c| c.id == column)?;
    c.cards.push(Card {
        id: id.clone(),
        title,
        details: String::new(),
        checklist: Vec::new(),
    });
    Some(id)
}

/// Update a card's title (ignored when blank) and details.
pub(crate) fn edit_card(doc: &mut KanbanDoc, board: &str, card: &str, title: &str, details: &str) {
    if let Some(c) = doc.card_mut(board, card) {
        if let Some(t) = clean_name(title) {
            c.title = t;
        }
        c.details = details.trim_end().to_string();
    }
}

pub(crate) fn delete_card(doc: &mut KanbanDoc, board: &str, card: &str) {
    if let Some((ci, ki)) = doc.locate(board, card)
        && let Some(b) = doc.board_mut(board)
    {
        b.columns[ci].cards.remove(ki);
    }
}

/// Move a card to the neighbouring column (appended at its bottom).
/// Returns false at the board's edge.
pub(crate) fn move_card(doc: &mut KanbanDoc, board: &str, card: &str, dir: Dir) -> bool {
    let Some((ci, ki)) = doc.locate(board, card) else {
        return false;
    };
    let Some(b) = doc.board_mut(board) else {
        return false;
    };
    let to = match dir {
        Dir::Left if ci > 0 => ci - 1,
        Dir::Right if ci + 1 < b.columns.len() => ci + 1,
        _ => return false,
    };
    let c = b.columns[ci].cards.remove(ki);
    b.columns[to].cards.push(c);
    true
}

/// Move a card up (`-1`) or down (`+1`) inside its column.
pub(crate) fn reorder_card(doc: &mut KanbanDoc, board: &str, card: &str, delta: i32) {
    let Some((ci, ki)) = doc.locate(board, card) else {
        return;
    };
    let Some(b) = doc.board_mut(board) else {
        return;
    };
    let cards = &mut b.columns[ci].cards;
    let j = ki as i64 + i64::from(delta);
    if j >= 0 && (j as usize) < cards.len() {
        cards.swap(ki, j as usize);
    }
}

pub(crate) fn add_subtask(doc: &mut KanbanDoc, board: &str, card: &str, text: &str, id: String) {
    if let (Some(text), Some(c)) = (clean_name(text), doc.card_mut(board, card)) {
        c.checklist.push(SubTask {
            id,
            text,
            done: false,
        });
    }
}

pub(crate) fn toggle_subtask(doc: &mut KanbanDoc, board: &str, card: &str, sub: &str) {
    if let Some(c) = doc.card_mut(board, card)
        && let Some(s) = c.checklist.iter_mut().find(|s| s.id == sub)
    {
        s.done = !s.done;
    }
}

pub(crate) fn delete_subtask(doc: &mut KanbanDoc, board: &str, card: &str, sub: &str) {
    if let Some(c) = doc.card_mut(board, card) {
        c.checklist.retain(|s| s.id != sub);
    }
}

/// `(done, total)` subtasks.
pub(crate) fn progress(card: &Card) -> (usize, usize) {
    (
        card.checklist.iter().filter(|s| s.done).count(),
        card.checklist.len(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc() -> (KanbanDoc, String) {
        let d = KanbanDoc::default();
        let b = d.board().unwrap().id.clone();
        (d, b)
    }

    fn col(d: &KanbanDoc, b: &str, i: usize) -> String {
        d.boards.iter().find(|x| x.id == b).unwrap().columns[i]
            .id
            .clone()
    }

    #[test]
    fn default_board_has_three_columns_and_round_trips() {
        let (d, _) = doc();
        let b = d.board().unwrap();
        let names: Vec<&str> = b.columns.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["To do", "In progress", "Done"]);
        let json = serde_json::to_string(&d).unwrap();
        assert_eq!(serde_json::from_str::<KanbanDoc>(&json).unwrap(), d);
        // A minimal hand-written file parses.
        let min: KanbanDoc =
            serde_json::from_str(r#"{"boards":[{"id":"b","name":"B","columns":[{"id":"c","name":"C","cards":[{"id":"k","title":"T"}]}]}]}"#)
                .unwrap();
        assert_eq!(min.board().unwrap().columns[0].cards[0].title, "T");
        assert!(
            min.board().unwrap().columns[0].cards[0]
                .checklist
                .is_empty()
        );
    }

    #[test]
    fn boards_add_rename_select_and_never_delete_the_last() {
        let (mut d, first) = doc();
        let id = add_board(&mut d, "  Work  ", "b2".into()).unwrap();
        assert_eq!(d.current, id);
        assert!(add_board(&mut d, "   ", "b3".into()).is_none());
        rename_board(&mut d, &id, "Office");
        assert_eq!(d.board().unwrap().name, "Office");
        select_board(&mut d, &first);
        assert_eq!(d.current, first);
        select_board(&mut d, "nope");
        assert_eq!(d.current, first);
        assert!(delete_board(&mut d, &first));
        assert_eq!(d.current, "b2");
        assert!(!delete_board(&mut d, "b2"));
        assert_eq!(d.boards.len(), 1);
        // A stale current id falls back to the first board.
        d.current = "gone".into();
        assert_eq!(d.board().unwrap().id, "b2");
    }

    #[test]
    fn cards_add_edit_move_and_delete() {
        let (mut d, b) = doc();
        let todo = col(&d, &b, 0);
        let k = add_card(&mut d, &b, &todo, "Write report", "k1".into()).unwrap();
        assert!(add_card(&mut d, &b, &todo, " ", "k2".into()).is_none());
        assert!(add_card(&mut d, &b, "nope", "x", "k3".into()).is_none());
        edit_card(&mut d, &b, &k, "  ", "## Notes\n- one\n\n");
        let c = d.card(&b, &k).unwrap();
        assert_eq!(c.title, "Write report", "blank title keeps the old one");
        assert_eq!(c.details, "## Notes\n- one");
        assert!(!move_card(&mut d, &b, &k, Dir::Left));
        assert!(move_card(&mut d, &b, &k, Dir::Right));
        assert!(move_card(&mut d, &b, &k, Dir::Right));
        assert_eq!(d.locate(&b, &k), Some((2, 0)));
        assert!(!move_card(&mut d, &b, &k, Dir::Right));
        delete_card(&mut d, &b, &k);
        assert_eq!(d.locate(&b, &k), None);
    }

    #[test]
    fn reorder_stays_in_bounds() {
        let (mut d, b) = doc();
        let todo = col(&d, &b, 0);
        for i in 0..3 {
            add_card(&mut d, &b, &todo, &format!("c{i}"), format!("k{i}"));
        }
        reorder_card(&mut d, &b, "k0", -1);
        reorder_card(&mut d, &b, "k0", 1);
        reorder_card(&mut d, &b, "k2", 1);
        let order: Vec<&str> = d.board().unwrap().columns[0]
            .cards
            .iter()
            .map(|c| c.id.as_str())
            .collect();
        assert_eq!(order, ["k1", "k0", "k2"]);
    }

    #[test]
    fn columns_add_rename_move_and_delete_keeps_cards() {
        let (mut d, b) = doc();
        add_column(&mut d, &b, "Review", "cr".into());
        add_column(&mut d, &b, "", "cx".into());
        assert_eq!(d.board().unwrap().columns.len(), 4);
        rename_column(&mut d, &b, "cr", "QA");
        move_column(&mut d, &b, "cr", Dir::Left);
        let names: Vec<&str> = d
            .board()
            .unwrap()
            .columns
            .iter()
            .map(|c| c.name.as_str())
            .collect();
        assert_eq!(names, ["To do", "In progress", "QA", "Done"]);
        let first = col(&d, &b, 0);
        move_column(&mut d, &b, &first, Dir::Left); // edge: no-op
        add_card(&mut d, &b, "cr", "check", "k".into());
        assert!(delete_column(&mut d, &b, "cr"));
        assert_eq!(d.locate(&b, "k"), Some((1, 0)), "cards move left");
        // The first column's cards go to the new first column.
        add_card(&mut d, &b, &first, "a", "ka".into());
        assert!(delete_column(&mut d, &b, &first));
        assert_eq!(d.locate(&b, "ka"), Some((0, 1)));
        while d.board().unwrap().columns.len() > 1 {
            let c = col(&d, &b, 0);
            assert!(delete_column(&mut d, &b, &c));
        }
        let last = col(&d, &b, 0);
        assert!(!delete_column(&mut d, &b, &last));
        assert_eq!(d.board().unwrap().columns[0].cards.len(), 2);
    }

    #[test]
    fn subtasks_drive_progress() {
        let (mut d, b) = doc();
        let todo = col(&d, &b, 0);
        add_card(&mut d, &b, &todo, "Card", "k".into());
        add_subtask(&mut d, &b, "k", "one", "s1".into());
        add_subtask(&mut d, &b, "k", "two", "s2".into());
        add_subtask(&mut d, &b, "k", "   ", "s3".into());
        assert_eq!(progress(d.card(&b, "k").unwrap()), (0, 2));
        toggle_subtask(&mut d, &b, "k", "s1");
        assert_eq!(progress(d.card(&b, "k").unwrap()), (1, 2));
        toggle_subtask(&mut d, &b, "k", "s1");
        toggle_subtask(&mut d, &b, "k", "s2");
        delete_subtask(&mut d, &b, "k", "s1");
        assert_eq!(progress(d.card(&b, "k").unwrap()), (1, 1));
    }

    #[test]
    fn ids_and_names() {
        assert_ne!(fresh_id("k"), fresh_id("k"));
        assert_eq!(clean_name(" a \n b "), Some("a b".into()));
        assert_eq!(clean_name("\t"), None);
        assert_eq!(clean_name(&"x".repeat(500)).unwrap().len(), MAX_NAME);
    }
}
