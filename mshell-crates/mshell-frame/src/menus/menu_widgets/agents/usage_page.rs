//! The Agents menu's Usage page. On top one sentence that answers what the page
//! is opened for ([`verdict`]): do the plans last, and if not, which one runs
//! out when. Then one row per plan limit (its forecast unfolds under it), the
//! limits nobody touched in one line, and the spending of today, 7 or 30 days
//! over every agent ([`crate::agents::spending`]).

use crate::agents::limits::{self, LimitWindow, Pace, PaceStatus, Provider, WindowKind};
use crate::agents::local_stats::compact_count;
use crate::agents::spending::{Bar, Range, Source, Spending, spending};
use crate::agents::{HistorySnapshot, ProviderLimits, UsageSnapshot, history, pricing, sessions};
use crate::common_widgets::segmented::{Segmented, SegmentedStyle};
use crate::menus::kit;
use relm4::gtk;
use relm4::gtk::pango::EllipsizeMode;
use relm4::gtk::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// ── The sentence on top ────────────────────────────────────────────────

/// One plan limit of one provider (or Claude account).
struct Entry<'a> {
    who: String,
    window: &'a LimitWindow,
    pace: Pace,
}

impl Entry<'_> {
    /// "Claude weekly", "Codex 5-hour".
    fn subject(&self) -> String {
        format!(
            "{} {}",
            self.who,
            self.window.label.replace("Weekly", "weekly")
        )
    }
}

/// Every provider with the name it goes by here.
fn providers(s: &UsageSnapshot) -> Vec<(String, &ProviderLimits)> {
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
fn pace_of(s: &UsageSnapshot, p: &ProviderLimits, w: &LimitWindow) -> Pace {
    let sampled = std::ptr::eq(p, &s.claude) && w.kind == WindowKind::Session;
    limits::pace(w, s.now_ms, s.session_rate.filter(|_| sampled))
}

fn entries(s: &UsageSnapshot) -> Vec<Entry<'_>> {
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

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Verdict {
    /// The severity class: `calm`, `warn`, `danger`.
    pub(crate) level: &'static str,
    pub(crate) title: String,
    pub(crate) detail: String,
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
            let mut open: Vec<&str> = Vec::new();
            for e in &all {
                let used_up = all
                    .iter()
                    .any(|o| o.who == e.who && o.pace.status == PaceStatus::Limit);
                if !used_up && !open.contains(&e.who.as_str()) {
                    open.push(&e.who);
                }
            }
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
    Some(Verdict {
        level: pace.status.severity_class(),
        title,
        detail: detail.trim().to_string(),
    })
}

/// `14:00` today, `Tue 02:00` this week, `9 Jan 02:00` later.
fn when<Tz: chrono::TimeZone>(at_ms: i64, now_ms: i64, tz: &Tz) -> String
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

/// The provider's mark from the shell icon theme, the generic agents icon
/// when the installed theme doesn't have it yet.
fn provider_icon(p: Provider) -> &'static str {
    let name = match p {
        Provider::Claude => "claude-ai-symbolic",
        Provider::Codex => "openai-codex-symbolic",
        Provider::Antigravity => "google-antigravity-symbolic",
    };
    let has = gtk::gdk::Display::default()
        .map(|d| gtk::IconTheme::for_display(&d).has_icon(name))
        .unwrap_or(false);
    if has { name } else { "ai-agents-symbolic" }
}

/// "Claude · Max 5x" from the plan "Claude Max 5x"; the name alone when the plan
/// says nothing more.
fn heading(who: &str, provider: Provider, plan: &str) -> String {
    let rest = plan.strip_prefix(provider.name()).unwrap_or(plan).trim();
    if rest.is_empty() || rest.contains(provider.name()) {
        who.to_string()
    } else {
        format!("{who} · {rest}")
    }
}

/// Folders by their last name; two that share it get the one above as well.
fn short_names(paths: &[&str]) -> Vec<String> {
    let last = |p: &str, n: usize| -> String {
        let t = sessions::tilde(p);
        let parts: Vec<&str> = t.split('/').filter(|x| !x.is_empty()).collect();
        parts[parts.len().saturating_sub(n)..].join("/")
    };
    paths
        .iter()
        .map(|p| {
            if p.is_empty() {
                return "No folder".to_string();
            }
            let twice = paths.iter().filter(|o| last(o, 1) == last(p, 1)).count() > 1;
            last(p, if twice { 2 } else { 1 })
        })
        .collect()
}

// ── Pieces ─────────────────────────────────────────────────────────────

/// A bar: the used share in the severity colour over a faint track, and for a
/// limit a marker where an even pace would be now (the share of the
/// window gone by): a fill past it burns faster than the window lasts.
fn pace_bar(fraction: f64, marker: Option<f64>, class: &str) -> gtk::DrawingArea {
    let fraction = fraction.clamp(0.0, 1.0);
    let area = gtk::DrawingArea::new();
    area.set_content_height(10);
    area.set_hexpand(true);
    area.set_css_classes(&["agents-pace-bar", class]);
    area.set_draw_func(move |a, cr, w, h| {
        let c = a.color();
        let (r, g, b) = (c.red() as f64, c.green() as f64, c.blue() as f64);
        let (w, h) = (w as f64, h as f64);
        let bar = 6.0_f64.min(h);
        let y = (h - bar) / 2.0;
        let rounded = |x: f64, width: f64| {
            let rad = bar / 2.0;
            let width = width.max(bar);
            cr.new_sub_path();
            cr.arc(
                x + width - rad,
                y + rad,
                rad,
                -std::f64::consts::FRAC_PI_2,
                std::f64::consts::FRAC_PI_2,
            );
            cr.arc(
                x + rad,
                y + rad,
                rad,
                std::f64::consts::FRAC_PI_2,
                3.0 * std::f64::consts::FRAC_PI_2,
            );
            cr.close_path();
        };
        cr.set_source_rgba(r, g, b, 0.16);
        rounded(0.0, w);
        let _ = cr.fill();
        if fraction > 0.0 {
            cr.set_source_rgba(r, g, b, 1.0);
            rounded(0.0, w * fraction);
            let _ = cr.fill();
        }
        if let Some(m) = marker {
            let x = (w * m.clamp(0.0, 1.0)).clamp(1.0, w - 1.0);
            cr.set_source_rgba(r, g, b, 0.95);
            cr.set_line_width(2.0);
            cr.move_to(x, 0.0);
            cr.line_to(x, h);
            let _ = cr.stroke();
        }
    });
    area
}

/// The columns of the rows with a bar: all of them line up over the page.
struct Columns {
    name: gtk::SizeGroup,
    figure: gtk::SizeGroup,
    end: gtk::SizeGroup,
}

impl Columns {
    fn new() -> Self {
        let g = || gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal);
        Columns {
            name: g(),
            figure: g(),
            end: g(),
        }
    }

    /// `name ▬▬▬ figure end`.
    fn line(&self, name: &str, bar: &gtk::DrawingArea, figure: &gtk::Label, end: &str) -> gtk::Box {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, kit::GAP);
        let n = gtk::Label::new(Some(name));
        n.add_css_class("ok-row-title");
        n.set_xalign(0.0);
        n.set_ellipsize(EllipsizeMode::Middle);
        n.set_max_width_chars(22);
        self.name.add_widget(&n);
        row.append(&n);
        bar.set_valign(gtk::Align::Center);
        row.append(bar);
        figure.set_xalign(1.0);
        self.figure.add_widget(figure);
        row.append(figure);
        if !end.is_empty() {
            let e = gtk::Label::new(Some(end));
            e.set_css_classes(&["ok-row-detail", "numeric"]);
            e.set_xalign(1.0);
            self.end.add_widget(&e);
            row.append(&e);
        }
        row
    }
}

fn hint(text: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(text));
    l.add_css_class("ok-hint");
    l.set_xalign(0.0);
    l.set_wrap(true);
    l
}

/// Whether a row stands open, by its name; without an entry the ones in trouble
/// do. Kept over the rebuild of every poll.
type Unfolded = Rc<RefCell<HashMap<String, bool>>>;

// ── The page ───────────────────────────────────────────────────────────

pub(crate) struct UsagePage {
    verdict: gtk::Box,
    limits: gtk::Box,
    range_row: Segmented,
    spending: gtk::Box,
    range: Range,
    unfolded: Unfolded,
    history: Option<HistorySnapshot>,
}

impl UsagePage {
    pub(crate) fn new(container: &gtk::Box, on_range: impl Fn(Range) + 'static) -> Self {
        let block = || {
            let b = gtk::Box::new(gtk::Orientation::Vertical, kit::GAP);
            container.append(&b);
            b
        };
        let verdict = block();
        verdict.set_visible(false);
        let limits = block();
        limits.append(&kit::note("Loading…"));

        let head = gtk::Box::new(gtk::Orientation::Horizontal, kit::GAP);
        head.add_css_class("agents-head");
        let title = kit::section("Spending");
        title.set_hexpand(true);
        head.append(&title);
        let range = Range::default();
        let labels = Range::ALL.map(Range::label);
        let active = Range::ALL.iter().position(|r| *r == range).unwrap_or(0);
        let range_row = Segmented::new(&labels, active, SegmentedStyle::ButtonRow, move |i| {
            on_range(Range::ALL[i])
        });
        head.append(range_row.root());
        container.append(&head);
        let spending = block();
        spending.append(&kit::note("Reading the usage history…"));
        UsagePage {
            verdict,
            limits,
            range_row,
            spending,
            range,
            unfolded: Unfolded::default(),
            history: None,
        }
    }

    pub(crate) fn set_usage(&self, s: &UsageSnapshot) {
        let clock = |ms: i64| when(ms, s.now_ms, &chrono::Local);
        kit::clear(&self.verdict);
        let v = verdict(s, &clock);
        self.verdict.set_visible(v.is_some());
        if let Some(v) = v {
            self.verdict.append(&verdict_card(&v));
        }
        kit::clear(&self.limits);
        let cols = Columns::new();
        let (unused, used): (Vec<_>, Vec<_>) = providers(s).into_iter().partition(|(_, p)| idle(p));
        for (who, p) in used {
            self.provider(&who, p, s, &cols, &clock);
        }
        if !unused.is_empty() {
            self.limits.append(&idle_plans(&unused));
        }
    }

    pub(crate) fn set_history(&mut self, h: HistorySnapshot) {
        self.history = Some(h);
        self.show_spending();
    }

    pub(crate) fn set_range(&mut self, range: Range) {
        self.range = range;
        let active = Range::ALL.iter().position(|r| *r == range);
        self.range_row.set_active(active.unwrap_or(0));
        self.show_spending();
    }

    /// The heading of one plan and the card of its limits.
    fn provider(
        &self,
        who: &str,
        p: &ProviderLimits,
        s: &UsageSnapshot,
        cols: &Columns,
        clock: &dyn Fn(i64) -> String,
    ) {
        let block = gtk::Box::new(gtk::Orientation::Vertical, kit::TILE_GAP);
        let head = gtk::Box::new(gtk::Orientation::Horizontal, kit::TILE_GAP);
        head.add_css_class("agents-head");
        let mark = gtk::Image::from_icon_name(provider_icon(p.provider));
        mark.add_css_class("agents-provider-mark");
        head.append(&mark);
        let plan = p.usage.as_ref().map_or("", |u| u.plan.as_str());
        let title = kit::section(&heading(who, p.provider, plan));
        title.set_hexpand(true);
        head.append(&title);
        if let Some(open) = usage_link(p.provider) {
            head.append(&open);
        }
        block.append(&head);

        let list = kit::list();
        list.set_overflow(gtk::Overflow::Hidden);
        let windows = p.usage.as_ref().map_or(&[][..], |u| u.windows.as_slice());
        let (unused, used): (Vec<_>, Vec<_>) = windows.iter().partition(|w| w.percent <= 0.0);
        for w in used {
            list.append(&self.limit_row(who, w, &pace_of(s, p, w), cols, clock));
        }
        if !unused.is_empty() {
            let names: Vec<&str> = unused.iter().map(|w| w.label.as_str()).collect();
            list.append(&kit::note(&format!("Not used: {}", names.join(", "))));
        }
        match &p.error {
            Some(e) => {
                let note = kit::note(&e.message(p.provider));
                note.add_css_class("agents-limit-error");
                list.append(&note);
            }
            None if windows.is_empty() => list.append(&kit::note("Loading…")),
            None => {}
        }
        block.append(&list);
        self.limits.append(&block);
    }

    /// One limit: name, bar, share, reset. A click unfolds its forecast.
    fn limit_row(
        &self,
        who: &str,
        w: &LimitWindow,
        pace: &Pace,
        cols: &Columns,
        clock: &dyn Fn(i64) -> String,
    ) -> gtk::Box {
        let level = pace.status.severity_class();
        // Where an even pace would be now: the share of the time gone by.
        let marker = pace
            .remaining_ms
            .filter(|_| w.period_ms > 0 && pace.status != PaceStatus::Idle)
            .map(|rem| 1.0 - rem as f64 / w.period_ms as f64);
        let bar = pace_bar(w.percent / 100.0, marker, level);
        if marker.is_some() {
            bar.set_tooltip_text(Some("The mark is where an even pace would be now"));
        }
        let figure = gtk::Label::new(Some(&format!("{:.0}%", w.percent)));
        figure.set_css_classes(&["agents-window-pct", level]);
        let reset = pace.remaining_ms.map(|ms| clock(w.resets_at.unwrap_or(ms)));
        let line = cols.line(&w.label, &bar, &figure, reset.as_deref().unwrap_or("—"));
        let arrow = gtk::Image::new();
        arrow.add_css_class("agents-session-go");
        line.append(&arrow);
        let button = gtk::Button::new();
        button.add_css_class("ok-row-main");
        button.set_child(Some(&line));
        mshell_common::a11y::name(
            &button,
            &format!(
                "{who} {}: {:.0}% used{}",
                w.label,
                w.percent,
                reset.map_or_else(String::new, |r| format!(", resets {r}"))
            ),
        );

        let mut text = limits::detail_text(w, pace);
        if let Some(rem) = pace.remaining_ms {
            text = format!("Resets in {}. {text}", limits::span(rem));
        }
        let detail = gtk::Label::new(Some(&text));
        detail.set_css_classes(&["ok-row-detail", "agents-limit-detail"]);
        detail.set_xalign(0.0);
        detail.set_wrap(true);
        let revealer = gtk::Revealer::new();
        revealer.set_child(Some(&detail));
        kit::closed_revealer(&revealer);

        let key = format!("{who} {}", w.label);
        let open = self.unfolded.borrow().get(&key).copied();
        let open = open.unwrap_or(level != "calm");
        let show = move |arrow: &gtk::Image, open: bool| {
            arrow.set_icon_name(Some(if open {
                "pan-up-symbolic"
            } else {
                "pan-down-symbolic"
            }));
        };
        show(&arrow, open);
        if open {
            // Built open: the page must not unfold anew on every poll.
            revealer.set_transition_type(gtk::RevealerTransitionType::None);
            kit::reveal(&revealer, true);
        }
        let (r, unfolded) = (revealer.clone(), self.unfolded.clone());
        button.connect_clicked(move |_| {
            let open = !r.reveals_child();
            r.set_transition_type(gtk::RevealerTransitionType::SlideDown);
            kit::reveal(&r, open);
            show(&arrow, open);
            unfolded.borrow_mut().insert(key.clone(), open);
        });
        let row = gtk::Box::new(gtk::Orientation::Vertical, 0);
        row.add_css_class("agents-limit-row");
        row.append(&button);
        row.append(&revealer);
        row
    }

    fn show_spending(&self) {
        use chrono::Timelike;
        let Some(h) = &self.history else { return };
        kit::clear(&self.spending);
        let now = chrono::Local::now();
        let s = spending(&h.rows, now.date_naive(), now.hour() as usize, self.range);
        spending_cards(&self.spending, &s);
        if h.hermes_failed {
            self.spending.append(&kit::note(
                "Hermes' session store couldn't be read: its usage is missing here.",
            ));
        }
    }
}

/// A plan that was read and has nothing used on any limit.
fn idle(p: &ProviderLimits) -> bool {
    let unused = |w: &LimitWindow| w.percent <= 0.0;
    let windows = p.usage.as_ref().map(|u| &u.windows);
    p.error.is_none() && windows.is_some_and(|w| !w.is_empty() && w.iter().all(unused))
}

/// The plans nobody touched, one row each.
fn idle_plans(plans: &[(String, &ProviderLimits)]) -> gtk::Box {
    let list = kit::list();
    for (who, p) in plans {
        let plan = p.usage.as_ref().map_or("", |u| u.plan.as_str());
        let row = kit::row(
            provider_icon(p.provider),
            &heading(who, p.provider, plan),
            "",
        );
        row.value.set_label("Not used");
        if let Some(open) = usage_link(p.provider) {
            row.append(&open);
        }
        list.append(row.as_ref());
    }
    list
}

/// The button that opens the vendor's own usage page.
fn usage_link(provider: Provider) -> Option<gtk::Button> {
    let url = provider.usage_url()?;
    let open = gtk::Button::from_icon_name("open-in-new-symbolic");
    open.add_css_class("ok-icon-button");
    open.set_valign(gtk::Align::Center);
    open.set_tooltip_text(Some("Open the usage page"));
    mshell_common::a11y::name(&open, &format!("Open the {} usage page", provider.name()));
    open.connect_clicked(move |_| super::agents_menu_widget::open_url(url));
    Some(open)
}

fn verdict_card(v: &Verdict) -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Horizontal, kit::GAP);
    card.set_css_classes(&["ok-card", "agents-verdict", v.level]);
    let icon = gtk::Image::from_icon_name(if v.level == "calm" {
        "object-select-symbolic"
    } else {
        "dialog-warning-symbolic"
    });
    icon.set_valign(gtk::Align::Center);
    card.append(&icon);
    let text = gtk::Box::new(gtk::Orientation::Vertical, 2);
    text.set_hexpand(true);
    text.set_valign(gtk::Align::Center);
    for (words, class) in [
        (&v.title, "agents-verdict-title"),
        (&v.detail, "agents-verdict-detail"),
    ] {
        if words.is_empty() {
            continue;
        }
        let l = gtk::Label::new(Some(words));
        l.add_css_class(class);
        l.set_xalign(0.0);
        l.set_wrap(true);
        text.append(&l);
    }
    card.append(&text);
    card
}

/// Most folders listed by name.
const TOP_PROJECTS: usize = 5;

/// The sum with its chart, then who used it and where.
fn spending_cards(container: &gtk::Box, s: &Spending) {
    let prices = pricing::current();
    let currency = crate::agents::settings::currency();
    let cost = |t: &history::Totals| {
        t.cost(&prices)
            .and_then(|c| pricing::money(c, currency, prices.eur))
            .map(|c| format!("~{c}"))
    };
    let value = |t: &history::Totals| {
        let tokens = compact_count(t.tokens());
        cost(t).map_or_else(|| tokens.clone(), |c| format!("{tokens} · {c}"))
    };
    if s.total.tokens() == 0 {
        container.append(&kit::note("No tokens used in this time."));
        return;
    }

    let card = gtk::Box::new(gtk::Orientation::Vertical, kit::TILE_GAP);
    card.add_css_class("ok-card");
    let sum = gtk::Box::new(gtk::Orientation::Horizontal, kit::GAP);
    let tokens = gtk::Label::new(Some(&format!("{} tokens", compact_count(s.total.tokens()))));
    tokens.add_css_class("agents-spending-sum");
    tokens.set_xalign(0.0);
    tokens.set_hexpand(true);
    sum.append(&tokens);
    if let Some(c) = cost(&s.total) {
        let l = gtk::Label::new(Some(&c));
        l.add_css_class("agents-spending-sum");
        sum.append(&l);
    }
    card.append(&sum);
    card.append(&bar_chart(&s.bars));
    container.append(&card);

    let hermes = s.sources.iter().any(|(a, _)| *a == Source::Hermes);
    let agents = kit::list();
    for (agent, t) in &s.sources {
        let mut models: Vec<(&str, u64)> = t
            .billed
            .iter()
            .map(|(m, b)| (m.strip_prefix("claude-").unwrap_or(m), b.total()))
            .filter(|(_, n)| *n > 0)
            .collect();
        models.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        let names: Vec<&str> = models.iter().take(3).map(|(m, _)| *m).collect();
        let row = kit::row("", agent.name(), &names.join(", "));
        // Alone it used all of it, and that is said above.
        if s.sources.len() > 1 {
            row.value.add_css_class("numeric");
            row.value.set_label(&value(t));
        }
        agents.append(row.as_ref());
    }
    container.append(&agents);

    container.append(&kit::section("Projects"));
    let list = kit::list();
    let max = s.projects.first().map_or(1, |(_, t)| t.tokens().max(1)) as f64;
    let shown = &s.projects[..s.projects.len().min(TOP_PROJECTS)];
    let paths: Vec<&str> = shown.iter().map(|(p, _)| p.as_str()).collect();
    let cols = Columns::new();
    for ((path, t), name) in shown.iter().zip(short_names(&paths)) {
        let bar = pace_bar(t.tokens() as f64 / max, None, "calm");
        let figure = gtk::Label::new(Some(&value(t)));
        figure.set_css_classes(&["ok-row-detail", "numeric"]);
        let row = cols.line(&name, &bar, &figure, "");
        row.set_tooltip_text(
            Some(&sessions::tilde(path))
                .filter(|p| !p.is_empty())
                .map(|p| p.as_str()),
        );
        list.append(&row);
    }
    let rest = &s.projects[shown.len()..];
    if !rest.is_empty() {
        let mut t = history::Totals::default();
        rest.iter().for_each(|(_, o)| t.add(o));
        list.append(&kit::note(&format!("{} more: {}", rest.len(), value(&t))));
    }
    container.append(&list);
    container.append(&hint(if hermes {
        "Costs are API prices, not your bill. Hermes counts per session: its share of a day is an estimate."
    } else {
        "Costs are API prices, not your bill."
    }));
}

/// One bar per hour or day, scaled to the largest; the current one stands out.
fn bar_chart(bars: &[Bar]) -> gtk::Box {
    let max = bars.iter().map(|b| b.tokens).max().unwrap_or(0).max(1) as f64;
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 3);
    row.add_css_class("agents-chart");
    row.set_homogeneous(true);
    for b in bars {
        let col = gtk::Box::new(gtk::Orientation::Vertical, 2);
        let bar = gtk::ProgressBar::new();
        bar.set_orientation(gtk::Orientation::Vertical);
        bar.set_inverted(true);
        bar.add_css_class("agents-chart-bar");
        bar.set_fraction(b.tokens as f64 / max);
        bar.set_halign(gtk::Align::Center);
        col.set_tooltip_text(Some(&format!("{} · {}", b.name, compact_count(b.tokens))));
        col.append(&bar);
        let l = gtk::Label::new(Some(&b.label));
        l.add_css_class("agents-chart-label");
        if b.tokens == 0 {
            bar.add_css_class("empty");
        }
        if b.now {
            bar.add_css_class("now");
            l.add_css_class("now");
        }
        col.append(&l);
        row.append(&col);
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::limits::{LimitsError, PlanUsage, Severity};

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
    fn a_plan_is_idle_only_when_it_was_read_and_nothing_is_used() {
        let mut p = plan(Provider::Codex, vec![window(WindowKind::Weekly, 0.0, 9)]);
        assert!(idle(&p));
        p.error = Some(LimitsError::Expired);
        assert!(!idle(&p), "its problem has to show");
        let used = [0.0, 1.0].map(|n| window(WindowKind::Weekly, n, 9));
        assert!(!idle(&plan(Provider::Codex, used.to_vec())));
        assert!(!idle(&plan(Provider::Codex, Vec::new())));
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

    #[test]
    fn headings_dont_repeat_the_name() {
        let h = |who, p, plan| heading(who, p, plan);
        assert_eq!(
            h("Claude", Provider::Claude, "Claude Max 5x"),
            "Claude · Max 5x"
        );
        assert_eq!(
            h("Antigravity", Provider::Antigravity, "Google Antigravity"),
            "Antigravity"
        );
        assert_eq!(h("Codex", Provider::Codex, ""), "Codex");
    }

    #[test]
    fn folders_go_by_their_last_name_unless_two_share_it() {
        assert_eq!(
            short_names(&["/r/kod/margo", "/r/eng", ""]),
            ["margo", "eng", "No folder"]
        );
        assert_eq!(short_names(&["/r/a/app", "/r/b/app"]), ["a/app", "b/app"]);
    }
}
