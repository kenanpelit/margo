//! The order of the notification history: which lines the list has, and which of
//! them lie in one card. No widgets here ([`super::row`] draws a line).

use crate::menus::day::day_section;
use std::collections::{HashMap, HashSet};

/// What the order needs to know of a notification.
pub(super) struct Entry {
    pub app: String,
    /// When it came, unix seconds.
    pub at: i64,
}

/// Where a line lies in its card: the ends have the round corners, and the last
/// one no hairline under it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Edge {
    pub first: bool,
    pub last: bool,
}

/// One line of the list. `index` points into the entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Line {
    /// The name over a card: "Today · 3".
    Day { title: &'static str, count: usize },
    /// Several of one program, folded into one line until it is clicked.
    Group {
        app: String,
        count: usize,
        expanded: bool,
        edge: Edge,
    },
    /// A notification. `child`: under the line of its group.
    Item {
        index: usize,
        child: bool,
        edge: Edge,
    },
}

/// The lines for `entries` (newest first). Without grouping one card per day,
/// with it one card in which every program with more than one has a line.
pub(super) fn lines(
    entries: &[Entry],
    group: bool,
    expanded: &HashSet<String>,
    day_start: i64,
) -> Vec<Line> {
    if group {
        by_app(entries, expanded)
    } else {
        by_day(entries, day_start)
    }
}

fn by_day(entries: &[Entry], day_start: i64) -> Vec<Line> {
    let mut out = Vec::with_capacity(entries.len() + 4);
    let mut from = 0;
    while from < entries.len() {
        let section = day_section(entries[from].at, day_start);
        let count = entries[from..]
            .iter()
            .take_while(|e| day_section(e.at, day_start) == section)
            .count();
        out.push(Line::Day {
            title: section.title(),
            count,
        });
        out.extend((0..count).map(|i| Line::Item {
            index: from + i,
            child: false,
            edge: Edge {
                first: i == 0,
                last: i + 1 == count,
            },
        }));
        from += count;
    }
    out
}

fn by_app(entries: &[Entry], expanded: &HashSet<String>) -> Vec<Line> {
    // By program, in the order of the newest of each.
    let mut order: Vec<&str> = Vec::new();
    let mut groups: HashMap<&str, Vec<usize>> = HashMap::new();
    for (index, entry) in entries.iter().enumerate() {
        let group = groups.entry(&entry.app).or_default();
        if group.is_empty() {
            order.push(&entry.app);
        }
        group.push(index);
    }

    let mut out = Vec::with_capacity(entries.len());
    let item = |index, child| Line::Item {
        index,
        child,
        edge: Edge::default(),
    };
    for app in order {
        let members = &groups[app];
        if let [only] = members[..] {
            out.push(item(only, false));
            continue;
        }
        let open = expanded.contains(app);
        out.push(Line::Group {
            app: app.to_string(),
            count: members.len(),
            expanded: open,
            edge: Edge::default(),
        });
        if open {
            out.extend(members.iter().map(|i| item(*i, true)));
        }
    }
    if let Some(edge) = out.first_mut().and_then(edge_of) {
        edge.first = true;
    }
    if let Some(edge) = out.last_mut().and_then(edge_of) {
        edge.last = true;
    }
    out
}

fn edge_of(line: &mut Line) -> Option<&mut Edge> {
    match line {
        Line::Day { .. } => None,
        Line::Group { edge, .. } | Line::Item { edge, .. } => Some(edge),
    }
}

/// The small line under a notification: who sent it and when. A program that
/// puts its own name in the title is not named twice.
pub(super) fn meta(app: &str, title: &str, time: &str) -> String {
    let app = app.trim();
    if app.is_empty() || app.eq_ignore_ascii_case(title.trim()) {
        time.to_string()
    } else {
        format!("{app} · {time}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: i64 = 86_400;
    const MIDNIGHT: i64 = 1_000 * DAY;

    fn entry(app: &str, at: i64) -> Entry {
        Entry {
            app: app.to_string(),
            at,
        }
    }

    fn item(index: usize, child: bool, first: bool, last: bool) -> Line {
        Line::Item {
            index,
            child,
            edge: Edge { first, last },
        }
    }

    #[test]
    fn each_day_is_a_card_of_its_own() {
        let entries = [
            entry("Telegram", MIDNIGHT + 900),
            entry("Mail", MIDNIGHT + 60),
            entry("Telegram", MIDNIGHT - 60),
        ];
        assert_eq!(
            lines(&entries, false, &HashSet::new(), MIDNIGHT),
            [
                Line::Day {
                    title: "Today",
                    count: 2
                },
                item(0, false, true, false),
                item(1, false, false, true),
                Line::Day {
                    title: "Yesterday",
                    count: 1
                },
                item(2, false, true, true),
            ]
        );
        assert!(lines(&[], false, &HashSet::new(), MIDNIGHT).is_empty());
    }

    #[test]
    fn a_program_with_several_folds_into_one_line() {
        let entries = [
            entry("Telegram", MIDNIGHT + 900),
            entry("Mail", MIDNIGHT + 60),
            entry("Telegram", MIDNIGHT - 60),
        ];
        let group = |expanded, last| Line::Group {
            app: "Telegram".into(),
            count: 2,
            expanded,
            edge: Edge { first: true, last },
        };
        assert_eq!(
            lines(&entries, true, &HashSet::new(), MIDNIGHT),
            [group(false, false), item(1, false, false, true)]
        );
        let open = HashSet::from(["Telegram".to_string()]);
        assert_eq!(
            lines(&entries, true, &open, MIDNIGHT),
            [
                group(true, false),
                item(0, true, false, false),
                item(2, true, false, false),
                item(1, false, false, true),
            ]
        );
        assert!(lines(&[], true, &open, MIDNIGHT).is_empty());
    }

    #[test]
    fn the_sender_is_named_once() {
        assert_eq!(meta("Telegram", "Ayşe Yılmaz", "14:16"), "Telegram · 14:16");
        assert_eq!(meta("Spotify", "spotify ", "14:16"), "14:16");
        assert_eq!(meta("", "Hello", "14:16"), "14:16");
    }
}
