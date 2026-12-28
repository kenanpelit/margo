//! Whether the plans last: one sentence over every limit of every provider
//! ([`verdict`]), for the AI Agents menu and mdash alike.

use super::limits::{self, LimitWindow, Pace, PaceStatus, WindowKind};
use super::{ProviderLimits, UsageSnapshot};

/// One plan limit of one provider (or Claude account).
pub(crate) struct Entry<'a> {
    pub(crate) who: String,
    pub(crate) window: &'a LimitWindow,
    pub(crate) pace: Pace,
}

impl Entry<'_> {
    /// "Claude weekly", "Codex 5-hour".
    pub(crate) fn subject(&self) -> String {
        format!(
            "{} {}",
            self.who,
            self.window.label.replace("Weekly", "weekly")
        )
    }
}

/// Every provider with the name it goes by here.
pub(crate) fn providers(s: &UsageSnapshot) -> Vec<(String, &ProviderLimits)> {
    let claude = |label: Option<&str>| match label {
        Some(l) => format!("Claude ({l})"),
        None => "Claude".to_string(),
    };
    let mut v = vec![(claude(s.claude_label.as_deref()), &s.claude)];
    v.extend(s.others.iter().map(|a| (claude(Some(&a.label)), &a.limits)));
    for p in [&s.codex, &s.antigravity].into_iter().flatten() {
        v.push((p.provider.name().to_string(), p));
    }
    v
}

/// The burn rate is sampled for the primary account's 5-hour limit only.
pub(crate) fn pace_of(s: &UsageSnapshot, p: &ProviderLimits, w: &LimitWindow) -> Pace {
    let sampled = std::ptr::eq(p, &s.claude) && w.kind == WindowKind::Session;
    limits::pace(w, s.now_ms, s.session_rate.filter(|_| sampled))
}

pub(crate) fn entries(s: &UsageSnapshot) -> Vec<Entry<'_>> {
    providers(s)
        .into_iter()
        .filter_map(|(who, p)| p.usage.as_ref().map(|u| (who, p, u)))
        .flat_map(|(who, p, u)| {
            u.windows
                .iter()
                .filter(|w| w.kind != WindowKind::Other)
                .map(move |w| Entry {
                    who: who.clone(),
                    window: w,
                    pace: pace_of(s, p, w),
                })
        })
        .collect()
}

/// How the closest limit ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Outcome {
    Lasts,
    /// Full before it resets.
    RunsOut,
    UsedUp,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Verdict {
    /// The limit the sentence is about ("Claude weekly") and how it ends.
    pub(crate) subject: String,
    pub(crate) outcome: Outcome,
    /// The severity class: `calm`, `warn`, `danger`.
    pub(crate) level: &'static str,
    pub(crate) title: String,
    pub(crate) detail: String,
    /// Which agent to take next ([`best_now`]), where there is a choice.
    pub(crate) pick: Option<String>,
}

/// The agents without a limit that is used up.
fn still_open<'a>(all: &'a [Entry]) -> Vec<&'a str> {
    let mut open: Vec<&str> = Vec::new();
    for e in all {
        let used_up = all
            .iter()
            .any(|o| o.who == e.who && o.pace.status == PaceStatus::Limit);
        if !used_up && !open.contains(&e.who.as_str()) {
            open.push(&e.who);
        }
    }
    open
}

/// Less to spare than this is no recommendation.
const WORTH_PICKING: f64 = 15.0;

/// The agent with the most room: "Best now: Codex, nothing used yet." An agent
/// is as good as its closest limit, by where that ends and not by where it
/// stands. `None` with one agent, or when no agent has room worth the name.
fn best_now(all: &[Entry]) -> Option<String> {
    let mut agents: Vec<(&str, f64, bool, i64)> = Vec::new();
    for e in all {
        let room = match e.pace.status {
            PaceStatus::Limit | PaceStatus::Soon | PaceStatus::Hit => 0.0,
            _ => 100.0 - e.pace.projected.unwrap_or(e.window.percent).min(100.0),
        };
        let unused = e.window.percent <= 0.0;
        // Two with the same room: first the one whose week ends sooner.
        let ends = match e.window.kind {
            WindowKind::Session => i64::MAX,
            _ => e.pace.remaining_ms.unwrap_or(i64::MAX),
        };
        match agents.iter_mut().find(|(who, ..)| *who == e.who) {
            Some(agent) => {
                *agent = (
                    agent.0,
                    agent.1.min(room),
                    agent.2 && unused,
                    agent.3.min(ends),
                )
            }
            None => agents.push((&e.who, room, unused, ends)),
        }
    }
    if agents.len() < 2 {
        return None;
    }
    let (who, room, unused, _) = agents
        .into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1).then(b.3.cmp(&a.3)))?;
    if room < WORTH_PICKING {
        return None;
    }
    Some(if unused {
        format!("Best now: {who}, nothing used yet.")
    } else {
        format!("Best now: {who}, about {room:.0}% to spare at its closest limit.")
    })
}

/// What the limits come down to; `None` without any reading. `clock` writes a
/// unix-ms moment the way the page does.
pub(crate) fn verdict(s: &UsageSnapshot, clock: &dyn Fn(i64) -> String) -> Option<Verdict> {
    let all = entries(s);
    let worst = all.iter().max_by(|a, b| {
        let key = |e: &Entry| (e.pace.status.rank(), e.pace.projected.unwrap_or(0.0));
        let ((ra, pa), (rb, pb)) = (key(a), key(b));
        ra.cmp(&rb)
            .then(pa.total_cmp(&pb))
            .then(a.window.percent.total_cmp(&b.window.percent))
    })?;
    let (subject, pace) = (worst.subject(), &worst.pace);
    let reset = pace.remaining_ms.map(|ms| clock(s.now_ms + ms));
    let budget = pace
        .budget
        .map(|b| format!("Up to {} lasts.", limits::rate_text(worst.window.kind, b)));
    let (title, mut detail) = match (pace.status, pace.eta_ms) {
        (PaceStatus::Limit, _) => {
            let open = still_open(&all);
            let mut d = reset.map_or_else(String::new, |r| format!("Back {r}."));
            if !open.is_empty() {
                d.push_str(&format!(" Still open: {}.", open.join(", ")));
            }
            (format!("{subject} is used up"), d)
        }
        (PaceStatus::Hit | PaceStatus::Soon, Some(eta)) => {
            let early = pace.remaining_ms.unwrap_or(eta) - eta;
            (
                format!("{subject} runs out {}", clock(s.now_ms + eta)),
                format!(
                    "{} before it resets. {}",
                    limits::span(early),
                    budget.unwrap_or_default()
                ),
            )
        }
        (PaceStatus::Hit | PaceStatus::Soon | PaceStatus::Tight, _) => (
            format!("{subject} gets close to its limit"),
            match (pace.projected, reset) {
                (Some(p), Some(r)) => format!(
                    "About {:.0}% when it resets, {r}. {}",
                    p.min(100.0),
                    budget.unwrap_or_default()
                ),
                _ => format!("{:.0}% used.", worst.window.percent),
            },
        ),
        _ => {
            let one = all.iter().all(|e| e.who == worst.who);
            match (pace.projected, reset) {
                _ if all.iter().all(|e| e.window.percent <= 0.0) => {
                    ("Nothing used yet".to_string(), String::new())
                }
                (Some(p), Some(r)) => (
                    if one {
                        format!("{} lasts at this rate", worst.who)
                    } else {
                        "Every plan lasts at this rate".to_string()
                    },
                    format!("Closest is {subject}: about {p:.0}% when it resets, {r}."),
                ),
                _ => (
                    "Too early to tell".to_string(),
                    format!("{subject} is at {:.0}%.", worst.window.percent),
                ),
            }
        }
    };
    for (who, p) in providers(s) {
        if let (Some(_), Some(_), Some(at)) = (&p.error, &p.usage, p.fetched_at) {
            detail.push_str(&format!(
                " {who}: numbers from {} ago.",
                limits::span(s.now_ms - at)
            ));
        }
    }
    // "Still open: Codex." has said it when only one is left.
    let named = matches!(pace.status, PaceStatus::Limit) && still_open(&all).len() < 2;
    let untouched = all.iter().all(|e| e.window.percent <= 0.0);
    let pick = best_now(&all).filter(|_| !named && !untouched);
    let outcome = match (pace.status, pace.eta_ms) {
        (PaceStatus::Limit, _) => Outcome::UsedUp,
        (PaceStatus::Hit | PaceStatus::Soon, Some(_)) => Outcome::RunsOut,
        _ => Outcome::Lasts,
    };
    Some(Verdict {
        subject,
        outcome,
        level: pace.status.severity_class(),
        title,
        detail: detail.trim().to_string(),
        pick,
    })
}

/// `14:00` today, `Tue 02:00` this week, `9 Jan 02:00` later.
pub(crate) fn when<Tz: chrono::TimeZone>(at_ms: i64, now_ms: i64, tz: &Tz) -> String
where
    Tz::Offset: std::fmt::Display,
{
    // The servers send 01:59:59.9 and 02:00:00.4 for the same reset.
    let at = tz.timestamp_millis_opt(at_ms + 30_000).single();
    let (Some(at), Some(now)) = (at, tz.timestamp_millis_opt(now_ms).single()) else {
        return String::new();
    };
    let format = match (at.date_naive() - now.date_naive()).num_days() {
        0 => "%H:%M",
        1..=6 => "%a %H:%M",
        _ => "%-d %b %H:%M",
    };
    at.format(format).to_string()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::agents::limits::{LimitsError, PlanUsage, Provider, Severity};

    const H: i64 = 3_600_000;
    const NOW: i64 = 1_000 * H;

    fn window(kind: WindowKind, percent: f64, resets_in: i64) -> LimitWindow {
        let (label, hours) = match kind {
            WindowKind::Session => ("5-hour", 5),
            _ => ("Weekly", 168),
        };
        LimitWindow {
            kind,
            label: label.into(),
            percent,
            resets_at: Some(NOW + resets_in * H),
            period_ms: hours * H,
            severity: Severity::Normal,
        }
    }

    fn plan(provider: Provider, windows: Vec<LimitWindow>) -> ProviderLimits {
        ProviderLimits {
            provider,
            usage: Some(PlanUsage {
                provider,
                plan: format!("{} Plan", provider.name()),
                windows,
            }),
            error: None,
            fetched_at: Some(NOW),
        }
    }

    fn snapshot(claude: Vec<LimitWindow>, codex: Option<Vec<LimitWindow>>) -> UsageSnapshot {
        UsageSnapshot {
            claude: plan(Provider::Claude, claude),
            claude_label: None,
            others: Vec::new(),
            codex: codex.map(|w| plan(Provider::Codex, w)),
            antigravity: None,
            local: Default::default(),
            session_rate: None,
            now_ms: NOW,
        }
    }

    /// Moments as hours from now.
    fn say(s: &UsageSnapshot) -> (&'static str, String, String) {
        let v = verdict(s, &|ms| format!("+{}h", (ms - NOW) / H)).unwrap();
        (v.level, v.title, v.detail)
    }

    #[test]
    fn a_calm_verdict_names_the_closest_limit() {
        // 70 % after 144 of 168 hours: 82 % by the reset.
        let weekly = || window(WindowKind::Weekly, 70.0, 24);
        let s = snapshot(
            vec![window(WindowKind::Session, 1.0, 4), weekly()],
            Some(vec![window(WindowKind::Weekly, 5.0, 100)]),
        );
        let (level, title, detail) = say(&s);
        assert_eq!(
            (level, title.as_str()),
            ("calm", "Every plan lasts at this rate")
        );
        assert_eq!(
            detail,
            "Closest is Claude weekly: about 82% when it resets, +24h."
        );
        assert_eq!(
            say(&snapshot(vec![weekly()], None)).1,
            "Claude lasts at this rate"
        );
    }

    #[test]
    fn a_limit_that_runs_out_is_named_with_its_time_and_what_would_last() {
        // 60 % after 84 of 168 hours: full in 56 h, 28 h too early.
        let s = snapshot(
            vec![window(WindowKind::Weekly, 60.0, 84)],
            Some(vec![window(WindowKind::Weekly, 5.0, 100)]),
        );
        let (level, title, detail) = say(&s);
        assert_eq!(
            (level, title.as_str()),
            ("warn", "Claude weekly runs out +56h")
        );
        assert_eq!(detail, "1d 4h before it resets. Up to 11%/day lasts.");
        let v = verdict(&s, &|_| String::new()).unwrap();
        assert_eq!(
            (v.subject.as_str(), v.outcome),
            ("Claude weekly", Outcome::RunsOut)
        );
    }

    #[test]
    fn a_used_up_limit_says_when_it_is_back_and_what_is_still_open() {
        let s = snapshot(
            vec![window(WindowKind::Session, 100.0, 2)],
            Some(vec![window(WindowKind::Weekly, 5.0, 100)]),
        );
        let (level, title, detail) = say(&s);
        assert_eq!(
            (level, title.as_str()),
            ("danger", "Claude 5-hour is used up")
        );
        assert_eq!(detail, "Back +2h. Still open: Codex.");
    }

    #[test]
    fn the_pick_is_the_agent_whose_closest_limit_has_the_most_room() {
        let pick = |s: &UsageSnapshot| verdict(s, &|_| String::new()).unwrap().pick;
        // Claude's week ends at 82 %, Codex' at 12 %.
        let claude = || vec![window(WindowKind::Weekly, 70.0, 24)];
        let used = |percent| Some(vec![window(WindowKind::Weekly, percent, 100)]);
        assert_eq!(
            pick(&snapshot(claude(), used(5.0))).as_deref(),
            Some("Best now: Codex, about 88% to spare at its closest limit.")
        );
        assert_eq!(
            pick(&snapshot(claude(), used(0.0))).as_deref(),
            Some("Best now: Codex, nothing used yet.")
        );
        // An empty week doesn't help while the 5 hours are gone.
        let blocked = Some(vec![
            window(WindowKind::Session, 100.0, 2),
            window(WindowKind::Weekly, 0.0, 100),
        ]);
        assert_eq!(pick(&snapshot(claude(), blocked)), None, "already named");
        // No choice, no room, nothing to compare.
        assert_eq!(pick(&snapshot(claude(), None)), None);
        let tight = || vec![window(WindowKind::Weekly, 90.0, 12)];
        assert_eq!(pick(&snapshot(tight(), Some(tight()))), None);
        let fresh = || vec![window(WindowKind::Weekly, 0.0, 100)];
        assert_eq!(pick(&snapshot(fresh(), Some(fresh()))), None);
        // The same room: the week that ends first.
        let s = snapshot(
            vec![
                window(WindowKind::Weekly, 0.0, 100),
                window(WindowKind::Session, 2.0, 5),
            ],
            Some(vec![
                window(WindowKind::Weekly, 0.0, 20),
                window(WindowKind::Session, 2.0, 5),
            ]),
        );
        assert!(pick(&s).unwrap().starts_with("Best now: Codex"));
    }

    #[test]
    fn a_limit_has_a_word_only_when_there_is_news() {
        let word = |kind, percent, resets_in| {
            let w = window(kind, percent, resets_in);
            limits::state_word(&w, &limits::pace(&w, NOW, None))
        };
        use WindowKind::{Session, Weekly};
        assert_eq!(word(Weekly, 100.0, 24), "Used up");
        assert_eq!(word(Weekly, 98.0, 60), "Nearly out");
        assert_eq!(word(Weekly, 60.0, 84), "Too fast");
        assert_eq!(word(Weekly, 80.0, 20), "Tight");
        assert_eq!(word(Weekly, 40.0, 20), "Room left");
        assert_eq!(word(Weekly, 40.0, 60), "", "the week still has days");
        assert_eq!(word(Session, 10.0, 1), "", "the next five hours come soon");
        assert_eq!(word(Weekly, 1.0, 167), "");
    }

    #[test]
    fn nothing_used_early_and_old_numbers_are_said_plainly() {
        let mut s = snapshot(vec![window(WindowKind::Weekly, 0.0, 100)], None);
        assert_eq!(say(&s).1, "Nothing used yet");
        // One hour into the week: no projection yet.
        s = snapshot(vec![window(WindowKind::Weekly, 2.0, 167)], None);
        assert_eq!(say(&s).1, "Too early to tell");
        s.claude.error = Some(LimitsError::Http(500));
        s.claude.fetched_at = Some(NOW - 2 * H);
        assert_eq!(
            say(&s).2,
            "Claude weekly is at 2%. Claude: numbers from 2h 0m ago."
        );
        s.claude.usage = None;
        assert_eq!(verdict(&s, &|_| String::new()), None);
    }

    #[test]
    fn reset_times_say_no_more_than_needed() {
        // 1970-02-11 16:00 UTC, a Wednesday.
        let at = |h: i64| when(NOW + h * H, NOW, &chrono::Utc);
        assert_eq!(at(2), "18:00");
        assert_eq!(at(10), "Thu 02:00");
        assert_eq!(at(24 * 9), "20 Feb 16:00");
        assert_eq!(when(NOW + H - 100, NOW, &chrono::Utc), "17:00", "rounded");
    }
}
