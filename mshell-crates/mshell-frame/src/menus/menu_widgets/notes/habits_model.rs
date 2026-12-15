//! Daily habits: the Notes Hub "Habits" tab and the mdash Habits card
//! share `$XDG_DATA_HOME/mshell/habits.json` (beside `notes.json`) through
//! one process-wide [`DocStore`].
//!
//! Pure: days are local calendar dates (`YYYY-MM-DD`), a habit's history is
//! the set of days it was done, and streaks / today's ratio / the recent
//! strip are computed from that set for a given "today".

use chrono::{Duration, NaiveDate};
use mshell_config::doc_store::DocStore;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock};

/// Longest habit name kept (characters).
pub(crate) const MAX_NAME: usize = 80;
/// History older than this many days is dropped on the next toggle.
pub(crate) const KEEP_DAYS: i64 = 730;
const DATE_FMT: &str = "%Y-%m-%d";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub(crate) struct Habit {
    pub id: String,
    pub name: String,
    /// Days it was done (`YYYY-MM-DD`, local).
    #[serde(default)]
    pub done: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub(crate) struct HabitsDoc {
    #[serde(default)]
    pub habits: Vec<Habit>,
}

pub(crate) fn habits_path() -> PathBuf {
    margo_fs::xdg::data_home()
        .join("mshell")
        .join("habits.json")
}

/// The one habits document the Notes Hub tab and the mdash card share.
pub(crate) fn habits_store() -> &'static Arc<DocStore<HabitsDoc>> {
    static STORE: LazyLock<Arc<DocStore<HabitsDoc>>> =
        LazyLock::new(|| DocStore::new("Habits", habits_path()));
    &STORE
}

/// Today's local date.
pub(crate) fn today() -> NaiveDate {
    chrono::Local::now().date_naive()
}

pub(crate) fn day_key(d: NaiveDate) -> String {
    d.format(DATE_FMT).to_string()
}

fn clean_name(raw: &str) -> Option<String> {
    let s: String = raw
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(MAX_NAME)
        .collect();
    (!s.is_empty()).then_some(s)
}

pub(crate) fn add_habit(doc: &mut HabitsDoc, name: &str, id: String) -> Option<String> {
    let name = clean_name(name)?;
    doc.habits.push(Habit {
        id: id.clone(),
        name,
        done: BTreeSet::new(),
    });
    Some(id)
}

pub(crate) fn rename_habit(doc: &mut HabitsDoc, id: &str, name: &str) {
    if let (Some(name), Some(h)) = (clean_name(name), doc.habits.iter_mut().find(|h| h.id == id)) {
        h.name = name;
    }
}

pub(crate) fn delete_habit(doc: &mut HabitsDoc, id: &str) {
    doc.habits.retain(|h| h.id != id);
}

/// Move a habit up (`-1`) or down (`+1`).
pub(crate) fn move_habit(doc: &mut HabitsDoc, id: &str, delta: i32) {
    let Some(i) = doc.habits.iter().position(|h| h.id == id) else {
        return;
    };
    let j = i as i64 + i64::from(delta);
    if j >= 0 && (j as usize) < doc.habits.len() {
        doc.habits.swap(i, j as usize);
    }
}

/// Flip `day` for a habit, and drop history older than [`KEEP_DAYS`].
pub(crate) fn toggle_day(doc: &mut HabitsDoc, id: &str, day: NaiveDate) {
    let Some(h) = doc.habits.iter_mut().find(|h| h.id == id) else {
        return;
    };
    let key = day_key(day);
    if !h.done.remove(&key) {
        h.done.insert(key);
    }
    let oldest = day_key(day - Duration::days(KEEP_DAYS));
    h.done.retain(|d| d.as_str() >= oldest.as_str());
}

pub(crate) fn is_done(h: &Habit, day: NaiveDate) -> bool {
    h.done.contains(&day_key(day))
}

/// Days in a row ending today — or ending yesterday while today is still
/// open, so a streak doesn't read 0 before you got to it.
pub(crate) fn streak(h: &Habit, today: NaiveDate) -> u32 {
    let mut day = if is_done(h, today) {
        today
    } else {
        today - Duration::days(1)
    };
    let mut n = 0;
    while is_done(h, day) {
        n += 1;
        day -= Duration::days(1);
    }
    n
}

/// Longest run ever recorded.
pub(crate) fn best_streak(h: &Habit) -> u32 {
    let mut best = 0;
    let mut run = 0;
    let mut prev: Option<NaiveDate> = None;
    for d in h
        .done
        .iter()
        .filter_map(|s| NaiveDate::parse_from_str(s, DATE_FMT).ok())
    {
        run = match prev {
            Some(p) if d - p == Duration::days(1) => run + 1,
            _ => 1,
        };
        best = best.max(run);
        prev = Some(d);
    }
    best
}

/// `(done today, habits)`.
pub(crate) fn today_ratio(doc: &HabitsDoc, today: NaiveDate) -> (usize, usize) {
    (
        doc.habits.iter().filter(|h| is_done(h, today)).count(),
        doc.habits.len(),
    )
}

/// The last `n` days, oldest first, ending today.
pub(crate) fn recent(h: &Habit, today: NaiveDate, n: i64) -> Vec<bool> {
    (0..n)
        .rev()
        .map(|i| is_done(h, today - Duration::days(i)))
        .collect()
}

/// "5-day streak" / "best 12" line under a habit.
pub(crate) fn streak_line(h: &Habit, today: NaiveDate) -> String {
    let s = streak(h, today);
    let best = best_streak(h);
    match (s, best) {
        (0, 0) => "No streak yet".to_string(),
        (0, b) => format!("No streak · best {b}"),
        (s, b) if s >= b => format!("{s}-day streak · best"),
        (s, b) => format!("{s}-day streak · best {b}"),
    }
}

/// Fraction for the completion ring.
pub(crate) fn fraction((done, total): (usize, usize)) -> f64 {
    if total == 0 {
        0.0
    } else {
        done as f64 / total as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, DATE_FMT).unwrap()
    }

    fn doc_with(days: &[&str]) -> (HabitsDoc, String) {
        let mut doc = HabitsDoc::default();
        let id = add_habit(&mut doc, "Read", "h1".into()).unwrap();
        for day in days {
            toggle_day(&mut doc, &id, d(day));
        }
        (doc, id)
    }

    #[test]
    fn add_rename_move_delete() {
        let mut doc = HabitsDoc::default();
        assert!(add_habit(&mut doc, "  ", "x".into()).is_none());
        add_habit(&mut doc, " Drink   water ", "a".into());
        add_habit(&mut doc, "Walk", "b".into());
        assert_eq!(doc.habits[0].name, "Drink water");
        rename_habit(&mut doc, "a", "Water");
        rename_habit(&mut doc, "a", "");
        assert_eq!(doc.habits[0].name, "Water");
        move_habit(&mut doc, "a", 1);
        move_habit(&mut doc, "a", 1);
        assert_eq!(doc.habits[1].id, "a");
        delete_habit(&mut doc, "a");
        assert_eq!(doc.habits.len(), 1);
        assert_eq!(
            add_habit(&mut doc, &"n".repeat(200), "c".into()).map(|_| doc.habits[1].name.len()),
            Some(MAX_NAME)
        );
    }

    #[test]
    fn toggle_flips_and_prunes_old_history() {
        let (mut doc, id) = doc_with(&["2024-01-01", "2026-12-14"]);
        let h = &doc.habits[0];
        assert!(!is_done(h, d("2024-01-01")), "older than KEEP_DAYS dropped");
        assert!(is_done(h, d("2026-12-14")));
        toggle_day(&mut doc, &id, d("2026-12-14"));
        assert!(!is_done(&doc.habits[0], d("2026-12-14")));
        toggle_day(&mut doc, "missing", d("2026-12-14"));
    }

    #[test]
    fn streak_counts_through_today_or_yesterday() {
        let (doc, _) = doc_with(&["2026-12-12", "2026-12-13", "2026-12-14"]);
        let h = &doc.habits[0];
        // Today (15th) not done yet: the run up to yesterday still counts.
        assert_eq!(streak(h, d("2026-12-15")), 3);
        // A missed day breaks it.
        assert_eq!(streak(h, d("2026-12-16")), 0);
        let (doc, _) = doc_with(&["2026-12-14", "2026-12-15"]);
        assert_eq!(streak(&doc.habits[0], d("2026-12-15")), 2);
    }

    #[test]
    fn best_streak_and_line() {
        let (doc, _) = doc_with(&[
            "2026-11-01",
            "2026-11-02",
            "2026-11-03",
            "2026-11-04",
            "2026-12-14",
            "2026-12-15",
        ]);
        let h = &doc.habits[0];
        assert_eq!(best_streak(h), 4);
        assert_eq!(streak_line(h, d("2026-12-15")), "2-day streak · best 4");
        let (doc, _) = doc_with(&["2026-12-15"]);
        assert_eq!(
            streak_line(&doc.habits[0], d("2026-12-15")),
            "1-day streak · best"
        );
        let (doc, _) = doc_with(&[]);
        assert_eq!(
            streak_line(&doc.habits[0], d("2026-12-15")),
            "No streak yet"
        );
        let (doc, _) = doc_with(&["2026-12-01"]);
        assert_eq!(
            streak_line(&doc.habits[0], d("2026-12-15")),
            "No streak · best 1"
        );
        // Month and year boundaries are consecutive days.
        let (doc, _) = doc_with(&["2025-12-31", "2026-01-01"]);
        assert_eq!(best_streak(&doc.habits[0]), 2);
    }

    #[test]
    fn today_ratio_recent_strip_and_ring_fraction() {
        let mut doc = HabitsDoc::default();
        add_habit(&mut doc, "A", "a".into());
        add_habit(&mut doc, "B", "b".into());
        add_habit(&mut doc, "C", "c".into());
        let today = d("2026-12-15");
        toggle_day(&mut doc, "a", today);
        toggle_day(&mut doc, "c", today);
        toggle_day(&mut doc, "c", d("2026-12-13"));
        assert_eq!(today_ratio(&doc, today), (2, 3));
        assert!((fraction((2, 3)) - 2.0 / 3.0).abs() < 1e-9);
        assert_eq!(fraction((0, 0)), 0.0);
        assert_eq!(recent(&doc.habits[2], today, 4), [false, true, false, true]);
    }

    #[test]
    fn json_round_trip_and_partial_files() {
        let (doc, _) = doc_with(&["2026-12-15"]);
        let json = serde_json::to_string(&doc).unwrap();
        assert_eq!(serde_json::from_str::<HabitsDoc>(&json).unwrap(), doc);
        let partial: HabitsDoc =
            serde_json::from_str(r#"{"habits":[{"id":"x","name":"Y"}]}"#).unwrap();
        assert!(partial.habits[0].done.is_empty());
        assert!(
            serde_json::from_str::<HabitsDoc>("{}")
                .unwrap()
                .habits
                .is_empty()
        );
    }
}
