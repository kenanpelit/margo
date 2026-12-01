//! AI agents bar pill — plan usage of Claude Code (and Codex when signed
//! in), replacing the `model-usage` WASM plugin.
//!
//! Shows the window closest to its limit as a percentage, tinted on the
//! DESIGN.md §2 ladder by where the current burn rate takes it (warn when
//! on course for the limit, danger when it is minutes/hours away or hit).
//! Beside it, one lamp per running Claude Code session (needs-you in the
//! error tint, working in primary, idle dim; `+N` past eight). Data comes
//! from the shared [`USAGE_POLL`] and [`SESSIONS_POLL`], which run only
//! while a pill or the menu is mapped. While a session waits for you the
//! icon turns into a red bell. Click opens `MenuType::Agents`; right-click
//! asks for fresh limits.

use crate::agents::limits::{self, Pace, PaceStatus};
use crate::agents::local_stats::compact_count;
use crate::agents::sessions::SessionStatus;
use crate::agents::{SESSIONS_POLL, SessionsSnapshot, USAGE_POLL, UsageSnapshot, request_refresh};
use mshell_utils::shared_poll::PollSubscription;
use relm4::gtk::prelude::{BoxExt, ButtonExt, GestureSingleExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::rc::Rc;

pub(crate) struct AgentsModel {
    snapshot: Option<UsageSnapshot>,
    /// `bars.widgets.agents.pill_pace`.
    pace: bool,
    sessions: Option<SessionsSnapshot>,
    _poll: Rc<PollSubscription<UsageSnapshot>>,
    _sessions_poll: Rc<PollSubscription<SessionsSnapshot>>,
    _settings: mshell_common::scoped_effects::EffectScope,
    _pace_effect: mshell_common::scoped_effects::EffectScope,
}

#[derive(Debug)]
pub(crate) enum AgentsInput {
    Clicked,
    Refresh,
}

/// Config changes the pill shows at once.
#[derive(Debug)]
pub(crate) enum AgentsConfigChange {
    Pace(bool),
}

#[derive(Debug)]
pub(crate) enum AgentsOutput {
    Clicked,
}

pub(crate) struct AgentsInit {}

#[derive(Debug)]
pub(crate) enum AgentsCommandOutput {
    Usage(UsageSnapshot),
    Sessions(SessionsSnapshot),
    Config(AgentsConfigChange),
}

#[relm4::component(pub)]
impl Component for AgentsModel {
    type CommandOutput = AgentsCommandOutput;
    type Input = AgentsInput;
    type Output = AgentsOutput;
    type Init = AgentsInit;

    view! {
        #[root]
        gtk::Box {
            set_css_classes: &["ok-button-surface", "ok-bar-widget", "agents-bar-widget"],
            set_hexpand: false,
            set_vexpand: false,
            set_has_tooltip: true,

            #[name = "button"]
            gtk::Button {
                set_css_classes: &["ok-button-flat"],
                set_hexpand: true,
                set_vexpand: true,
                connect_clicked[sender] => move |_| {
                    sender.input(AgentsInput::Clicked);
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,

                    // The cluster carries the severity class so icon + label
                    // tint together (DESIGN.md §4.4).
                    #[name = "cluster"]
                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 4,
                        set_halign: gtk::Align::Center,
                        set_valign: gtk::Align::Center,
                        add_css_class: "agents-bar-cluster",

                        #[name = "icon"]
                        gtk::Image {
                            set_icon_name: Some("ai-agents-symbolic"),
                            add_css_class: "agents-bar-icon",
                        },
                        #[name = "label"]
                        gtk::Label {
                            add_css_class: "agents-bar-label",
                            set_visible: false,
                        },
                    },
                    // Session lamps sit outside the severity cluster so a
                    // limit warning never recolours them.
                    #[name = "lamps"]
                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 3,
                        set_valign: gtk::Align::Center,
                        set_margin_start: 6,
                        set_visible: false,
                        add_css_class: "agents-bar-lamps",
                    },
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let poll = Rc::new(USAGE_POLL.subscribe());
        {
            let p = poll.clone();
            root.connect_map(move |_| p.set_active(true));
            let p = poll.clone();
            root.connect_unmap(move |_| p.set_active(false));
        }
        let mut rx = poll.receiver();
        sender.command(|out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            loop {
                let snap = rx.borrow_and_update().clone();
                if let Some(s) = snap {
                    let _ = out.send(AgentsCommandOutput::Usage(s));
                }
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    changed = rx.changed() => if changed.is_err() { break },
                }
            }
        });

        let sessions_poll = Rc::new(SESSIONS_POLL.subscribe());
        {
            let p = sessions_poll.clone();
            root.connect_map(move |_| p.set_active(true));
            let p = sessions_poll.clone();
            root.connect_unmap(move |_| p.set_active(false));
        }
        let mut srx = sessions_poll.receiver();
        sender.command(|out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            loop {
                let snap = srx.borrow_and_update().clone();
                if let Some(s) = snap {
                    let _ = out.send(AgentsCommandOutput::Sessions(s));
                }
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    changed = srx.changed() => if changed.is_err() { break },
                }
            }
        });

        let right = gtk::GestureClick::new();
        right.set_button(gtk::gdk::BUTTON_SECONDARY);
        {
            let s = sender.clone();
            right.connect_released(move |_, _, _, _| s.input(AgentsInput::Refresh));
        }
        root.add_controller(right);

        let mut pace_effect = mshell_common::scoped_effects::EffectScope::new();
        {
            use mshell_config::config_manager::config_manager;
            use mshell_config::schema::config::{
                AgentsConfigStoreFields, BarWidgetsStoreFields, BarsStoreFields, ConfigStoreFields,
            };
            use reactive_graph::prelude::Get;
            let cs = sender.clone();
            pace_effect.push(move |_| {
                let v = config_manager()
                    .config()
                    .bars()
                    .widgets()
                    .agents()
                    .pill_pace()
                    .get();
                let _ = cs
                    .command_sender()
                    .send(AgentsCommandOutput::Config(AgentsConfigChange::Pace(v)));
            });
        }
        let model = AgentsModel {
            snapshot: None,
            pace: false,
            sessions: None,
            _poll: poll,
            _sessions_poll: sessions_poll,
            _settings: crate::agents::settings::watch_settings(),
            _pace_effect: pace_effect,
        };
        let widgets = view_output!();
        apply_visual(&widgets, &root, None, None, false);
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            AgentsInput::Clicked => {
                let _ = sender.output(AgentsOutput::Clicked);
            }
            AgentsInput::Refresh => request_refresh(),
        }
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            AgentsCommandOutput::Usage(s) => {
                if self.snapshot.as_ref() != Some(&s) {
                    self.snapshot = Some(s);
                    apply_visual(
                        widgets,
                        root,
                        self.snapshot.as_ref(),
                        self.sessions.as_ref(),
                        self.pace,
                    );
                }
            }
            AgentsCommandOutput::Config(AgentsConfigChange::Pace(v)) => {
                self.pace = v;
                apply_visual(
                    widgets,
                    root,
                    self.snapshot.as_ref(),
                    self.sessions.as_ref(),
                    self.pace,
                );
            }
            AgentsCommandOutput::Sessions(s) => {
                if self.sessions.as_ref() != Some(&s) {
                    self.sessions = Some(s);
                    apply_lamps(&widgets.lamps, self.sessions.as_ref());
                    apply_bell(&widgets.icon, self.sessions.as_ref());
                    root.set_tooltip_text(Some(&tooltip(
                        self.snapshot.as_ref(),
                        self.sessions.as_ref(),
                    )));
                }
            }
        }
    }
}

/// Points `w` is over (+) or under (−) the share of it that has elapsed:
/// 60 % used half way through is `+10`. `None` without an active window.
pub(crate) fn pace_points(w: &limits::LimitWindow, now_ms: i64) -> Option<i64> {
    let reset = w.resets_at.filter(|r| *r > now_ms)?;
    if w.period_ms <= 0 {
        return None;
    }
    let elapsed = (w.period_ms - (reset - now_ms)).clamp(0, w.period_ms);
    let expected = elapsed as f64 / w.period_ms as f64 * 100.0;
    Some((w.percent - expected).round() as i64)
}

/// `↑12` / `↓8`; empty when on pace.
pub(crate) fn pace_text(points: Option<i64>) -> String {
    match points {
        Some(p) if p >= 1 => format!(" ↑{p}"),
        Some(p) if p <= -1 => format!(" ↓{}", -p),
        _ => String::new(),
    }
}

/// The pill's percentage (with the pace when `with_pace`) and severity
/// class, from the headline window.
pub(crate) fn headline_text(s: &UsageSnapshot, with_pace: bool) -> Option<(String, &'static str)> {
    let (text, class) = headline(s)?;
    if !with_pace {
        return Some((text, class));
    }
    let (_, w) = s.headline()?;
    Some((
        format!("{text}{}", pace_text(pace_points(w, s.now_ms))),
        class,
    ))
}

/// The pill's percentage and severity class, from the headline window.
pub(crate) fn headline(s: &UsageSnapshot) -> Option<(String, &'static str)> {
    let (p, w) = s.headline()?;
    let rate = (std::ptr::eq(p, &s.claude) && w.kind == limits::WindowKind::Session)
        .then_some(s.session_rate)
        .flatten();
    let pace = limits::pace(w, s.now_ms, rate);
    Some((format!("{:.0}%", w.percent), pace.status.severity_class()))
}

/// Most lamps drawn; the rest collapse into a `+N` label.
const MAX_LAMPS: usize = 8;

/// One CSS state class per lamp (sessions are already needs-you first),
/// and how many didn't fit.
pub(crate) fn lamps(s: &SessionsSnapshot) -> (Vec<&'static str>, usize) {
    let classes: Vec<_> = s
        .live
        .iter()
        .take(MAX_LAMPS)
        .map(|x| x.status.css_class())
        .collect();
    (classes, s.live.len().saturating_sub(MAX_LAMPS))
}

fn apply_lamps(container: &gtk::Box, s: Option<&SessionsSnapshot>) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
    let Some(s) = s.filter(|s| !s.live.is_empty()) else {
        container.set_visible(false);
        return;
    };
    let (classes, more) = lamps(s);
    for class in classes {
        let lamp = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        lamp.set_css_classes(&["agents-lamp", class]);
        lamp.set_valign(gtk::Align::Center);
        container.append(&lamp);
    }
    if more > 0 {
        let l = gtk::Label::new(Some(&format!("+{more}")));
        l.add_css_class("agents-bar-label");
        container.append(&l);
    }
    container.set_visible(true);
}

/// The icon becomes a red bell while any session needs you.
pub(crate) fn needs_you(s: Option<&SessionsSnapshot>) -> bool {
    s.is_some_and(|s| s.count(SessionStatus::Waiting) > 0)
}

fn apply_bell(icon: &gtk::Image, s: Option<&SessionsSnapshot>) {
    if needs_you(s) {
        icon.set_icon_name(Some("notification-alert-symbolic"));
        icon.add_css_class("waiting");
    } else {
        icon.set_icon_name(Some("ai-agents-symbolic"));
        icon.remove_css_class("waiting");
    }
}

fn apply_visual(
    widgets: &AgentsModelWidgets,
    root: &gtk::Box,
    s: Option<&UsageSnapshot>,
    sessions: Option<&SessionsSnapshot>,
    with_pace: bool,
) {
    let cluster = &widgets.cluster;
    for c in ["calm", "warn", "danger", "stale"] {
        cluster.remove_css_class(c);
    }
    match s.and_then(|s| headline_text(s, with_pace).map(|h| (s, h))) {
        Some((s, (text, severity))) => {
            widgets.label.set_label(&text);
            widgets.label.set_visible(true);
            cluster.add_css_class(severity);
            if s.claude.error.is_some() {
                cluster.add_css_class("stale");
            }
        }
        None => {
            widgets.label.set_visible(false);
            cluster.add_css_class("calm");
        }
    }
    root.set_tooltip_text(Some(&tooltip(s, sessions)));
}

fn tooltip(s: Option<&UsageSnapshot>, sessions: Option<&SessionsSnapshot>) -> String {
    let mut lines = Vec::new();
    if let Some(ss) = sessions.filter(|ss| !ss.live.is_empty()) {
        let (w, b, i) = (
            ss.count(SessionStatus::Waiting),
            ss.count(SessionStatus::Busy),
            ss.count(SessionStatus::Idle),
        );
        lines.push(format!(
            "Claude Code sessions: {w} need you · {b} working · {i} idle"
        ));
        for x in ss
            .live
            .iter()
            .filter(|x| x.status == SessionStatus::Waiting)
        {
            lines.push(format!("  {} needs you", x.name));
        }
    }
    match s {
        None => lines.push("AI agents: loading…".to_string()),
        Some(s) => {
            let accounts = std::iter::once((&s.claude, s.claude_label.as_deref()))
                .chain(s.others.iter().map(|a| (&a.limits, Some(a.label.as_str()))))
                .chain(s.codex.as_ref().map(|c| (c, None)))
                .chain(s.antigravity.as_ref().map(|c| (c, None)));
            for (p, account) in accounts {
                let primary = std::ptr::eq(p, &s.claude);
                match &p.usage {
                    Some(u) => {
                        lines.push(match account {
                            Some(a) => format!("{} · {a}", u.plan),
                            None => u.plan.clone(),
                        });
                        for w in &u.windows {
                            let rate = (primary && w.kind == limits::WindowKind::Session)
                                .then_some(s.session_rate)
                                .flatten();
                            let pace: Pace = limits::pace(w, s.now_ms, rate);
                            let mut line = format!("  {} {:.0}%", w.label, w.percent);
                            if let Some(rem) = pace.remaining_ms
                                && pace.status != PaceStatus::Idle
                            {
                                line.push_str(&format!(" · resets in {}", limits::span(rem)));
                            }
                            lines.push(line);
                        }
                    }
                    None => lines.push(p.provider.name().to_string()),
                }
                if let Some(e) = &p.error {
                    lines.push(format!("  {}", e.message(p.provider)));
                }
            }
            let l = &s.local;
            lines.push(format!(
                "Today: {} prompts · {} tokens",
                l.prompts,
                compact_count(l.tokens.total())
            ));
        }
    }
    lines.push("Click: open AI agents  ·  Right-click: refresh limits".into());
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::ProviderLimits;
    use crate::agents::limits::{LimitWindow, PlanUsage, Provider, Severity, WindowKind};
    use crate::agents::local_stats::LocalStats;

    fn snap(windows: Vec<(WindowKind, f64)>) -> UsageSnapshot {
        UsageSnapshot {
            claude: ProviderLimits {
                provider: Provider::Claude,
                usage: Some(PlanUsage {
                    provider: Provider::Claude,
                    plan: "Claude Max 5x".into(),
                    windows: windows
                        .into_iter()
                        .map(|(kind, percent)| LimitWindow {
                            kind,
                            label: String::new(),
                            percent,
                            resets_at: None,
                            period_ms: limits::HOUR_MS,
                            severity: Severity::Normal,
                        })
                        .collect(),
                }),
                error: None,
                fetched_at: Some(0),
            },
            claude_label: None,
            others: Vec::new(),
            codex: None,
            antigravity: None,
            local: LocalStats::default(),
            session_rate: None,
            now_ms: 0,
        }
    }

    #[test]
    fn pill_shows_the_window_closest_to_its_limit() {
        let s = snap(vec![
            (WindowKind::Session, 12.0),
            (WindowKind::Weekly, 64.4),
            (WindowKind::Other, 99.0),
        ]);
        assert_eq!(headline(&s), Some(("64%".to_string(), "calm")));
        let s = snap(vec![(WindowKind::Session, 100.0)]);
        assert_eq!(headline(&s), Some(("100%".to_string(), "danger")));
        assert_eq!(headline(&snap(vec![])), None);
    }

    #[test]
    fn pace_is_points_over_the_elapsed_share() {
        let w = |percent: f64, remaining: i64| LimitWindow {
            kind: WindowKind::Session,
            label: String::new(),
            percent,
            resets_at: Some(1_000 + remaining),
            period_ms: 5 * limits::HOUR_MS,
            severity: Severity::Normal,
        };
        // Half way through the 5-hour window.
        let half = 150 * 60_000;
        assert_eq!(pace_points(&w(60.0, half), 1_000), Some(10));
        assert_eq!(pace_points(&w(42.0, half), 1_000), Some(-8));
        assert_eq!(pace_points(&w(42.0, -1), 1_000), None, "reset passed");
        assert_eq!(pace_text(Some(10)), " ↑10");
        assert_eq!(pace_text(Some(-8)), " ↓8");
        assert_eq!(pace_text(Some(0)), "");
        let mut s = snap(vec![(WindowKind::Session, 60.0)]);
        if let Some(u) = s.claude.usage.as_mut() {
            u.windows[0].resets_at = Some(half);
            u.windows[0].period_ms = 5 * limits::HOUR_MS;
        }
        assert_eq!(headline_text(&s, true).unwrap().0, "60% ↑10");
        assert_eq!(headline_text(&s, false).unwrap().0, "60%");
    }

    #[test]
    fn one_lamp_per_session_then_overflow() {
        use crate::agents::sessions::{SessionStatus, test_session};
        let mut s = SessionsSnapshot {
            live: vec![
                test_session(SessionStatus::Waiting, 0),
                test_session(SessionStatus::Busy, 0),
            ],
            ..SessionsSnapshot::default()
        };
        assert_eq!(lamps(&s), (vec!["waiting", "busy"], 0));
        s.live = (0..11)
            .map(|_| test_session(SessionStatus::Idle, 0))
            .collect();
        let (l, more) = lamps(&s);
        assert_eq!((l.len(), more), (8, 3));
    }

    #[test]
    fn the_bell_rings_while_a_session_needs_you() {
        use crate::agents::sessions::{SessionStatus, test_session};
        let mut s = SessionsSnapshot {
            live: vec![test_session(SessionStatus::Busy, 0)],
            ..SessionsSnapshot::default()
        };
        assert!(!needs_you(Some(&s)));
        s.live.push(test_session(SessionStatus::Waiting, 0));
        assert!(needs_you(Some(&s)));
        assert!(!needs_you(None));
    }
}
