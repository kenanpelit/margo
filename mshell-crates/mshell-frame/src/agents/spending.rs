//! What the tokens of a period went into. Every agent's usage comes as one
//! [`DayRow`] per day and folder; [`spending`] sums them up for the period the
//! Usage page shows, so its chart, totals, agents and projects always speak of
//! the same days.

use super::history::{DayUsage, Totals};
use chrono::{Duration, NaiveDate};
use std::collections::BTreeMap;

/// The agent that used the tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Source {
    ClaudeCode,
    Hermes,
}

impl Source {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Source::ClaudeCode => "Claude Code",
            Source::Hermes => "Hermes",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DayRow {
    pub(crate) source: Source,
    pub(crate) day: NaiveDate,
    /// The folder worked in; empty = not recorded.
    pub(crate) project: String,
    pub(crate) usage: DayUsage,
}

/// The period shown, today included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Range {
    Today,
    #[default]
    Week,
    Month,
}

impl Range {
    pub(crate) const ALL: [Range; 3] = [Range::Today, Range::Week, Range::Month];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Range::Today => "Today",
            Range::Week => "7 days",
            Range::Month => "30 days",
        }
    }

    pub(crate) fn days(self) -> i64 {
        match self {
            Range::Today => 1,
            Range::Week => 7,
            Range::Month => 30,
        }
    }
}

/// One bar of the chart: an hour of today, or a day.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Bar {
    /// Under the bar; empty where there is no room for one.
    pub(crate) label: String,
    /// In full, for the tooltip.
    pub(crate) name: String,
    pub(crate) tokens: u64,
    /// The current hour or today.
    pub(crate) now: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Spending {
    pub(crate) total: Totals,
    /// Per agent, most tokens first; one that used nothing is left out.
    pub(crate) sources: Vec<(Source, Totals)>,
    /// Per folder over all agents, most tokens first.
    pub(crate) projects: Vec<(String, Totals)>,
    pub(crate) bars: Vec<Bar>,
}

fn by_tokens<K>(m: BTreeMap<K, Totals>) -> Vec<(K, Totals)> {
    let mut v: Vec<_> = m.into_iter().filter(|(_, t)| t.tokens() > 0).collect();
    v.sort_by_key(|(_, t)| std::cmp::Reverse(t.tokens()));
    v
}

/// Sum `rows` up for `range`, which ends at `hour` o'clock on `today`.
pub(crate) fn spending(rows: &[DayRow], today: NaiveDate, hour: usize, range: Range) -> Spending {
    let from = today - Duration::days(range.days() - 1);
    let mut out = Spending::default();
    let mut sources: BTreeMap<Source, Totals> = BTreeMap::new();
    let mut projects: BTreeMap<String, Totals> = BTreeMap::new();
    let mut days: BTreeMap<NaiveDate, u64> = BTreeMap::new();
    let mut hours = [0u64; 24];
    for r in rows.iter().filter(|r| r.day >= from && r.day <= today) {
        out.total.add(&r.usage.totals);
        sources.entry(r.source).or_default().add(&r.usage.totals);
        projects
            .entry(r.project.clone())
            .or_default()
            .add(&r.usage.totals);
        *days.entry(r.day).or_default() += r.usage.totals.tokens();
        for (sum, n) in hours.iter_mut().zip(&r.usage.hours) {
            *sum += n;
        }
    }
    out.sources = by_tokens(sources);
    out.projects = by_tokens(projects);
    out.bars = match range {
        Range::Today => (0..24)
            .map(|h| Bar {
                label: if h % 6 == 0 {
                    format!("{h:02}")
                } else {
                    String::new()
                },
                name: format!("{h:02}:00"),
                tokens: hours[h],
                now: h == hour,
            })
            .collect(),
        Range::Week | Range::Month => (0..range.days())
            .rev()
            .map(|ago| {
                let d = today - Duration::days(ago);
                Bar {
                    label: match range {
                        Range::Week => d.format("%a").to_string(),
                        // One a week, counted back from today.
                        _ if ago % 7 == 0 => d.format("%-d").to_string(),
                        _ => String::new(),
                    },
                    name: d.format("%a %-d %b").to_string(),
                    tokens: days.get(&d).copied().unwrap_or(0),
                    now: ago == 0,
                }
            })
            .collect(),
    };
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::pricing::BilledTokens;

    fn date(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    fn row(source: Source, day: u32, project: &str, hour: usize, output: u64) -> DayRow {
        let mut usage = DayUsage::default();
        usage.count(
            "claude-opus-5-6",
            hour,
            &BilledTokens {
                output,
                ..BilledTokens::default()
            },
        );
        DayRow {
            source,
            day: date(day),
            project: project.into(),
            usage,
        }
    }

    fn rows() -> Vec<DayRow> {
        vec![
            row(Source::ClaudeCode, 28, "/a", 9, 10),
            row(Source::Hermes, 28, "/b", 9, 50),
            row(Source::Hermes, 27, "/a", 22, 100),
            row(Source::ClaudeCode, 20, "/a", 1, 1000),
        ]
    }

    #[test]
    fn every_part_speaks_of_the_same_days() {
        for (range, sum) in [(Range::Today, 60), (Range::Week, 160), (Range::Month, 1160)] {
            let s = spending(&rows(), date(28), 9, range);
            assert_eq!(s.total.tokens(), sum, "{range:?}");
            assert_eq!(s.bars.iter().map(|b| b.tokens).sum::<u64>(), sum);
            for parts in [
                s.sources.iter().map(|(_, t)| t.tokens()).sum::<u64>(),
                s.projects.iter().map(|(_, t)| t.tokens()).sum(),
            ] {
                assert_eq!(parts, sum, "{range:?}");
            }
        }
    }

    #[test]
    fn projects_add_up_over_agents_and_the_largest_leads() {
        let s = spending(&rows(), date(28), 9, Range::Week);
        let names: Vec<_> = s
            .projects
            .iter()
            .map(|(p, t)| (p.as_str(), t.tokens()))
            .collect();
        assert_eq!(names, [("/a", 110), ("/b", 50)]);
        assert_eq!(s.sources[0].0, Source::Hermes);
        // An agent that did nothing in the period isn't listed.
        let only = spending(&rows()[..1], date(28), 9, Range::Week);
        assert_eq!(only.sources.len(), 1);
    }

    #[test]
    fn bars_are_hours_today_and_days_otherwise() {
        let s = spending(&rows(), date(28), 9, Range::Today);
        assert_eq!(s.bars.len(), 24);
        assert_eq!((s.bars[9].tokens, s.bars[9].now), (60, true));
        assert_eq!(
            (s.bars[6].label.as_str(), s.bars[7].label.as_str()),
            ("06", "")
        );
        let s = spending(&rows(), date(28), 9, Range::Week);
        assert_eq!((s.bars.len(), s.bars[6].label.as_str()), (7, "Mon"));
        assert_eq!(s.bars[6].name, "Mon 28 Dec");
        let s = spending(&rows(), date(28), 9, Range::Month);
        assert_eq!(s.bars.len(), 30);
        assert_eq!(s.bars.iter().filter(|b| b.now).count(), 1);
        assert_eq!(
            (s.bars[29].label.as_str(), s.bars[22].label.as_str()),
            ("28", "21")
        );
    }
}
