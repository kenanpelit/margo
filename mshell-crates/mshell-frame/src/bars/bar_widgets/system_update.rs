//! SystemUpdate — bar pill showing the count of pending updates
//! across the enabled sources (official repo / AUR / Flatpak).
//!
//! Polls every N minutes (default 180; configurable in Settings →
//! System Updates, alongside the per-source toggles). Left click
//! opens the System Updates panel listing every pending package;
//! right click forces an immediate re-probe. The actual probing +
//! upgrade logic lives in [`crate::system_update`] so the pill, the
//! panel, and the launcher all share one implementation.

use crate::bars::pill_classes::PillClasses;
use crate::system_update::{self, ProbeConfig, Source, UpdateReport};
use mshell_common::scoped_effects::EffectScope;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{
    BarWidgetsStoreFields, BarsStoreFields, ConfigStoreFields, SystemUpdateBarWidgetStoreFields,
};
use reactive_graph::traits::{Get, GetUntracked};
use relm4::gtk::Orientation;
use relm4::gtk::prelude::{BoxExt, ButtonExt, GestureSingleExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::time::Duration;
use tokio::sync::Notify;

/// First probe lands shortly after launch — long enough not to fight
/// cold-boot CPU, short enough to be meaningful by the time the user
/// looks at the bar.
const STARTUP_DELAY: Duration = Duration::from_secs(10);
/// Defensive floor on the configured interval so we never hammer the
/// repo mirrors.
const MIN_INTERVAL: Duration = Duration::from_secs(60);

pub(crate) struct SystemUpdateModel {
    /// `None` until the first probe completes (rendered as
    /// "checking…"); then the latest report.
    report: Option<UpdateReport>,
    _orientation: Orientation,
    /// Wakes the polling task for an immediate re-probe (right-click).
    refresh_notify: std::sync::Arc<Notify>,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum SystemUpdateInput {
    /// Left click → open the System Updates panel.
    Clicked,
    /// Right click → immediate manual re-probe.
    ManualRefresh,
}

#[derive(Debug)]
pub(crate) enum SystemUpdateOutput {
    /// Left click — the frame opens the System Updates panel.
    Clicked,
}

pub(crate) struct SystemUpdateInit {
    pub(crate) orientation: Orientation,
}

#[derive(Debug)]
pub(crate) enum SystemUpdateCommandOutput {
    /// Background poll landed a fresh report.
    Refreshed(UpdateReport),
    /// Right-click hit — drop to "checking…" while the probe re-runs.
    Checking,
}

#[relm4::component(pub)]
impl Component for SystemUpdateModel {
    type CommandOutput = SystemUpdateCommandOutput;
    type Input = SystemUpdateInput;
    type Output = SystemUpdateOutput;
    type Init = SystemUpdateInit;

    view! {
        #[root]
        #[name = "root"]
        gtk::Box {
            set_css_classes: &["ok-button-surface", "ok-bar-widget", "system-update-bar-widget"],
            #[watch]
            set_state_classes: (STATE_CLASSES, state_classes(model.report.as_ref())),
            set_hexpand: model._orientation == Orientation::Vertical,
            set_vexpand: model._orientation == Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,
            set_has_tooltip: true,
            #[watch]
            set_tooltip_text: Some(&tooltip(model.report.as_ref())),

            gtk::Button {
                set_css_classes: &["ok-button-flat", "ok-bar-widget"],
                set_hexpand: false,
                set_vexpand: false,
                connect_clicked[sender] => move |_| {
                    sender.input(SystemUpdateInput::Clicked);
                },

                gtk::Box {
                    set_orientation: Orientation::Horizontal,
                    set_spacing: 4,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,

                    gtk::Image {
                        #[watch]
                        set_icon_name: Some(icon_for(model.report.as_ref())),
                    },
                    gtk::Label {
                        add_css_class: "system-update-bar-label",
                        #[watch]
                        set_label: &label_for(model.report.as_ref()),
                        #[watch]
                        set_visible: count_of(model.report.as_ref()) > 0,
                    },

                    // arch-audit badge: advisories affecting installed
                    // packages, tinted by the worst severity (§2).
                    gtk::Box {
                        set_spacing: 2,
                        #[watch]
                        set_css_classes: &audit_classes(model.report.as_ref()),
                        #[watch]
                        set_visible: audit_count(model.report.as_ref()) > 0,
                        gtk::Image { set_icon_name: Some("security-low-symbolic") },
                        gtk::Label {
                            add_css_class: "system-update-bar-label",
                            #[watch]
                            set_label: &audit_count(model.report.as_ref()).to_string(),
                        },
                    },
                },
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let refresh_notify = std::sync::Arc::new(Notify::new());

        // Restore the last probe from disk so a restart *inside* the
        // configured interval shows the cached count immediately and
        // does NOT re-probe (which would re-trigger the AUR helper's
        // sudo) until the interval is actually due. A stale cache
        // (older than the interval) is still shown, but a fresh probe
        // is scheduled right after launch.
        let cached = system_update::load_cache();
        if let Some((ts, _)) = &cached {
            // Every monitor's task agrees on when the last check was made,
            // across this restart.
            system_update::resume_checks(*ts);
        }
        let initial_report = cached.map(|(_, report)| report);

        let notify_for_task = refresh_notify.clone();
        sender.command(move |out, shutdown| {
            let notify = notify_for_task;
            async move {
                let shutdown_fut = shutdown.wait();
                tokio::pin!(shutdown_fut);
                let mut least = STARTUP_DELAY;
                // Every finished check, whoever ran it.
                let mut fresh = system_update::subscribe_reports();
                loop {
                    let manual;
                    let next_delay = system_update::next_look(configured_interval()).max(least);
                    least = Duration::ZERO;
                    tokio::select! {
                        () = &mut shutdown_fut => break,
                        _ = tokio::time::sleep(next_delay) => { manual = false; }
                        _ = notify.notified() => { manual = true; }
                        Ok(()) = fresh.changed() => {
                            let report = fresh.borrow_and_update().clone();
                            if let Some(report) = report {
                                let _ = out.send(SystemUpdateCommandOutput::Refreshed(report));
                            }
                            continue;
                        }
                    }

                    // A timed wake only probes when a check is due and no
                    // other monitor's task took it. A manual (right-click)
                    // refresh always probes.
                    if manual {
                        system_update::start_check();
                    } else if !system_update::claim_check(configured_interval()) {
                        continue;
                    }

                    let report = system_update::probe_with_audit(ProbeConfig::from_config()).await;
                    // Every monitor (including this one) receives the winner's
                    // report through subscribe_reports, not only its own pill.
                    system_update::publish_report(report);
                }
            }
        });

        // Subscribe so a future "wake on config change" can plug in
        // without restructuring (interval + per-source toggles).
        let mut effects = EffectScope::new();
        effects.push(|_| {
            // Subscribe to the interval (a future migration can wake
            // the loop on change). Each reactive accessor consumes
            // the chain, so just track the one field.
            let _ = config_manager()
                .config()
                .bars()
                .widgets()
                .system_update()
                .check_interval_minutes()
                .get();
        });

        let model = SystemUpdateModel {
            report: initial_report,
            _orientation: params.orientation,
            refresh_notify,
            _effects: effects,
        };
        let widgets = view_output!();

        // Right-click → manual probe, wired on the root so the whole
        // pill area responds (the Button eats left clicks).
        let gesture = gtk::GestureClick::new();
        gesture.set_button(gtk::gdk::BUTTON_SECONDARY);
        let refresh_sender = sender.clone();
        gesture.connect_pressed(move |_, _, _, _| {
            refresh_sender.input(SystemUpdateInput::ManualRefresh);
        });
        widgets.root.add_controller(gesture);

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            SystemUpdateInput::Clicked => {
                // Open the System Updates panel; the panel's Update
                // button runs the upgrade.
                let _ = sender.output(SystemUpdateOutput::Clicked);
            }
            SystemUpdateInput::ManualRefresh => {
                let cmd_sender = sender.command_sender().clone();
                let _ = cmd_sender.send(SystemUpdateCommandOutput::Checking);
                self.refresh_notify.notify_one();
            }
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            SystemUpdateCommandOutput::Refreshed(report) => self.report = Some(report),
            SystemUpdateCommandOutput::Checking => self.report = None,
        }
    }
}

// ── Config helper ───────────────────────────────────────────────

fn configured_interval() -> Duration {
    let minutes = config_manager()
        .config()
        .bars()
        .widgets()
        .system_update()
        .check_interval_minutes()
        .get_untracked();
    let dur = Duration::from_secs((minutes as u64).saturating_mul(60));
    if dur < MIN_INTERVAL {
        MIN_INTERVAL
    } else {
        dur
    }
}

// ── View helpers ────────────────────────────────────────────────

fn count_of(report: Option<&UpdateReport>) -> usize {
    report.map(|r| r.total()).unwrap_or(0)
}

/// The root's state classes (toggled with `set_state_classes`, so the
/// `.bar-pill-std` class `bar.rs` adds survives a state change).
const STATE_CLASSES: &[&str] = &["error", "has-updates"];

fn state_classes(report: Option<&UpdateReport>) -> &'static [&'static str] {
    match report {
        Some(r) if r.total() > 0 => &["has-updates"],
        Some(r) if r.error.is_some() => &["error"],
        _ => &[],
    }
}

fn icon_for(report: Option<&UpdateReport>) -> &'static str {
    match report {
        Some(r) if r.total() > 0 => "software-update-available-symbolic",
        Some(r) if r.error.is_some() => "software-update-urgent-symbolic",
        _ => "package-symbolic",
    }
}

fn label_for(report: Option<&UpdateReport>) -> String {
    match count_of(report) {
        n if n > 0 => n.to_string(),
        _ => String::new(),
    }
}

fn audit_count(report: Option<&UpdateReport>) -> usize {
    report.map_or(0, |r| r.audit.advisories().len())
}

fn audit_classes(report: Option<&UpdateReport>) -> Vec<&'static str> {
    let sev = report.and_then(|r| system_update::audit::worst(r.audit.advisories()));
    match sev {
        Some(s) => vec!["system-update-audit", s.css_class()],
        None => vec!["system-update-audit"],
    }
}

fn tooltip(report: Option<&UpdateReport>) -> String {
    let footer = "\n\nClick: open panel · Right-click: re-check";
    let Some(r) = report else {
        return format!("Updates: checking…{footer}");
    };
    // A failed check that still has the last good list shows that list, and
    // why it isn't a new one.
    let failed = match (&r.error, r.listed_when()) {
        (None, _) => String::new(),
        (Some(err), Some(when)) => format!("\n\nList from {when}. {err}"),
        (Some(err), None) => return format!("Updates: {err}{footer}"),
    };
    let advisories = r.audit.advisories();
    let audit_line = system_update::audit::worst(advisories).map(|w| {
        format!(
            "\n{} security advisor{} (worst: {})",
            advisories.len(),
            if advisories.len() == 1 { "y" } else { "ies" },
            w.label()
        )
    });
    let audit_line = audit_line.unwrap_or_default();
    if r.is_empty() {
        return format!("System is up to date{audit_line}{footer}");
    }
    let mut lines = vec![format!("{} update(s) pending", r.total())];
    for src in [Source::Repo, Source::Aur, Source::Flatpak] {
        let c = r.count(src);
        if c > 0 {
            lines.push(format!("  {}: {c}", src.label()));
        }
    }
    if !r.hidden.is_empty() {
        lines.push(format!("  ({} hidden)", r.hidden.len()));
    }
    if let Some(bytes) = r.download_bytes.filter(|b| *b > 0) {
        lines.push(format!(
            "  ~{} to download",
            mshell_utils::units::bytes(bytes)
        ));
    }
    format!("{}{audit_line}{failed}{footer}", lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system_update::UpdateEntry;

    fn failed(entries: Vec<UpdateEntry>) -> UpdateReport {
        UpdateReport {
            listed_at: (!entries.is_empty()).then_some(1_800_014_400),
            entries,
            error: Some("No network.".into()),
            ..Default::default()
        }
    }

    #[test]
    fn a_failed_check_shows_the_list_it_still_has() {
        let r = failed(vec![UpdateEntry {
            source: Source::Repo,
            name: "linux".into(),
            old_version: None,
            new_version: None,
        }]);
        assert_eq!(state_classes(Some(&r)), ["has-updates"]);
        assert_eq!(label_for(Some(&r)), "1");
        let tip = tooltip(Some(&r));
        assert!(tip.starts_with("1 update(s) pending"), "{tip}");
        assert!(tip.contains("List from 15 Jan"), "{tip}");
        assert!(tip.contains("No network."), "{tip}");
    }

    #[test]
    fn a_failed_check_without_a_list_says_why() {
        let r = failed(Vec::new());
        assert_eq!(state_classes(Some(&r)), ["error"]);
        assert!(tooltip(Some(&r)).starts_with("Updates: No network."));
    }
}
