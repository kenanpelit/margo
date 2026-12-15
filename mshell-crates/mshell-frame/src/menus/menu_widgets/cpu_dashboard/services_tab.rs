//! Services tab of the CPU dashboard: the systemd units pinned in
//! `service_toggles.units`, each with a live state dot (running / changing
//! / stopped / failed / not installed) and Start-or-Stop + Restart + unpin.
//! System units act through `pkexec systemctl <verb> <unit>`, user units
//! through `systemctl --user <verb> <unit>`; every name passes
//! [`validate_unit`] first and every call is a fixed argv (no shell).
//! States poll every 3 s only while the menu is revealed and this tab is
//! visible.

use super::services::{
    Health, Scope, UnitState, Verb, action_argv, parse_show, show_argv, states_for, validate_unit,
};
use super::ui;
use crate::common_widgets::segmented::{Segmented, SegmentedStyle};
use crate::menus::reveal_poll::RevealPoll;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{ConfigStoreFields, PinnedUnit};
use reactive_graph::traits::GetUntracked;
use relm4::gtk::prelude::{BoxExt, ButtonExt, EditableExt, EntryExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::collections::HashSet;
use std::time::Duration;

const POLL_INTERVAL: Duration = Duration::from_secs(3);

/// One pinned unit as shown.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Row {
    /// Validated, normalised name (`Err`: why the configured name is bad).
    unit: Result<String, String>,
    /// As written in the config (for unpinning).
    configured: String,
    scope: Scope,
    state: Option<UnitState>,
}

pub(crate) struct ServicesTabModel {
    poll: RevealPoll,
    in_flight: bool,
    rows: Vec<Row>,
    /// `(scope, unit)` with a start/stop/restart running.
    busy: HashSet<(bool, String)>,
    add_user: bool,
    status: String,
    list: gtk::ListBox,
    add_entry: gtk::Entry,
    scope_row: Segmented,
}

impl std::fmt::Debug for ServicesTabModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ServicesTabModel")
            .field("rows", &self.rows.len())
            .finish()
    }
}

#[derive(Debug)]
pub(crate) enum ServicesTabInput {
    SetActive(bool),
    Poll,
    /// Add-row scope: user (true) or system.
    AddScope(bool),
    Add,
    Remove(String, bool),
    Act(String, bool, Verb),
}

#[derive(Debug)]
pub(crate) enum ServicesTabCmd {
    /// States for the units asked about (system, user).
    Scanned(Vec<UnitState>, Vec<UnitState>),
    Acted(String, bool, Verb, Result<(), String>),
}

fn scope_of(user: bool) -> Scope {
    if user { Scope::User } else { Scope::System }
}

fn configured_rows() -> Vec<Row> {
    config_manager()
        .config()
        .service_toggles()
        .get_untracked()
        .units
        .into_iter()
        .map(|p| Row {
            unit: validate_unit(&p.unit).map_err(str::to_string),
            configured: p.unit,
            scope: scope_of(p.user),
            state: None,
        })
        .collect()
}

async fn show(scope: Scope, units: Vec<String>) -> Vec<UnitState> {
    if units.is_empty() {
        return Vec::new();
    }
    let argv = show_argv(scope, &units);
    let Ok(out) = tokio::process::Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(std::process::Stdio::null())
        .output()
        .await
    else {
        return Vec::new();
    };
    // `show` exits 0 even for unknown units (LoadState=not-found).
    states_for(&units, &parse_show(&String::from_utf8_lossy(&out.stdout)))
}

async fn act(scope: Scope, verb: Verb, unit: String) -> Result<(), String> {
    let argv = action_argv(scope, verb, &unit);
    let out = tokio::process::Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(std::process::Stdio::null())
        .output()
        .await
        .map_err(|e| format!("{}: {e}", argv[0]))?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    match scope {
        Scope::System => super::pkexec_outcome(out.status.code(), &stderr),
        Scope::User if out.status.success() => Ok(()),
        Scope::User => Err(stderr
            .lines()
            .last()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .unwrap_or("systemctl --user failed")
            .to_string()),
    }
}

#[relm4::component(pub(crate))]
impl Component for ServicesTabModel {
    type CommandOutput = ServicesTabCmd;
    type Input = ServicesTabInput;
    type Output = ();
    type Init = ();

    view! {
        #[root]
        gtk::Box {
            add_css_class: "cpu-dashboard-tab",
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 10,

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 6,
                #[local_ref]
                add_entry -> gtk::Entry {
                    set_hexpand: true,
                    set_placeholder_text: Some("Pin a unit, e.g. sshd.service"),
                    connect_activate => ServicesTabInput::Add,
                },
                #[local_ref]
                scope_widget -> gtk::Box {},
                gtk::Button {
                    set_css_classes: &["ok-button-surface", "label-small"],
                    set_icon_name: "list-add-symbolic",
                    set_tooltip_text: Some("Pin this unit"),
                    connect_clicked => ServicesTabInput::Add,
                },
            },

            gtk::Label {
                set_css_classes: &["label-small", "dim-label"],
                set_xalign: 0.0,
                set_wrap: true,
                #[watch]
                set_visible: !model.status.is_empty(),
                #[watch]
                set_label: &model.status,
            },

            #[name = "fill_list"]
            gtk::ScrolledWindow {
                set_min_content_height: 0,
                set_max_content_height: 380,
                set_hscrollbar_policy: gtk::PolicyType::Never,
                set_propagate_natural_height: true,
                #[local_ref]
                list -> gtk::ListBox {
                    set_css_classes: &["ok-boxed-list", "compact", "cpu-dashboard-list"],
                    set_selection_mode: gtk::SelectionMode::None,
                },
            },
        }
    }

    fn init(_: (), root: Self::Root, sender: ComponentSender<Self>) -> ComponentParts<Self> {
        let s = sender.clone();
        let poll = RevealPoll::new(POLL_INTERVAL, move || {
            s.input_sender().send(ServicesTabInput::Poll).is_ok()
        });
        poll.set_revealed(false);
        let s = sender.clone();
        let scope_row = Segmented::new(
            &["System", "User"],
            0,
            SegmentedStyle::ButtonRow,
            move |i| s.input(ServicesTabInput::AddScope(i == 1)),
        );
        let scope_widget = scope_row.root().clone();
        let list = gtk::ListBox::new();
        let add_entry = gtk::Entry::new();
        let model = ServicesTabModel {
            poll,
            in_flight: false,
            rows: configured_rows(),
            busy: HashSet::new(),
            add_user: false,
            status: String::new(),
            list: list.clone(),
            add_entry: add_entry.clone(),
            scope_row,
        };
        let widgets = view_output!();
        crate::menus::list_fit::mark_menu_list(&widgets.fill_list, 380);
        model.render(&sender);
        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match msg {
            ServicesTabInput::SetActive(on) => {
                self.poll.set_revealed(on);
                if on {
                    sender.input(ServicesTabInput::Poll);
                }
            }
            ServicesTabInput::Poll => {
                // Pick up edits made in the YAML / another monitor.
                let fresh = configured_rows();
                let same = fresh.len() == self.rows.len()
                    && fresh
                        .iter()
                        .zip(&self.rows)
                        .all(|(a, b)| a.configured == b.configured && a.scope == b.scope);
                if !same {
                    self.rows = fresh;
                    self.render(&sender);
                }
                if self.in_flight {
                    return;
                }
                self.in_flight = true;
                let pick = |scope| -> Vec<String> {
                    self.rows
                        .iter()
                        .filter(|r| r.scope == scope)
                        .filter_map(|r| r.unit.clone().ok())
                        .collect()
                };
                let (sys, user) = (pick(Scope::System), pick(Scope::User));
                sender.oneshot_command(async move {
                    let (a, b) = tokio::join!(show(Scope::System, sys), show(Scope::User, user));
                    ServicesTabCmd::Scanned(a, b)
                });
            }
            ServicesTabInput::AddScope(user) => {
                self.add_user = user;
                self.scope_row.set_active(usize::from(user));
            }
            ServicesTabInput::Add => {
                let raw = self.add_entry.text().to_string();
                match validate_unit(&raw) {
                    Err(e) => self.status = e.to_string(),
                    Ok(unit) => {
                        let user = self.add_user;
                        let dup = self
                            .rows
                            .iter()
                            .any(|r| r.unit.as_deref() == Ok(&unit) && r.scope == scope_of(user));
                        if dup {
                            self.status = format!("{unit} is already pinned.");
                            return;
                        }
                        let pinned = PinnedUnit {
                            unit: unit.clone(),
                            user,
                        };
                        config_manager().update_config(|c| c.service_toggles.units.push(pinned));
                        self.add_entry.set_text("");
                        self.status.clear();
                        sender.input(ServicesTabInput::Poll);
                    }
                }
            }
            ServicesTabInput::Remove(configured, user) => {
                config_manager().update_config(|c| {
                    c.service_toggles
                        .units
                        .retain(|p| !(p.unit == configured && p.user == user));
                });
                self.status.clear();
                sender.input(ServicesTabInput::Poll);
            }
            ServicesTabInput::Act(unit, user, verb) => {
                // Only units that are pinned and valid (the row's own name).
                let pinned = self
                    .rows
                    .iter()
                    .any(|r| r.unit.as_deref() == Ok(&unit) && r.scope == scope_of(user));
                if !pinned || validate_unit(&unit).as_deref() != Ok(&unit) {
                    return;
                }
                if !self.busy.insert((user, unit.clone())) {
                    return;
                }
                self.status = format!(
                    "{}ing {unit}…",
                    match verb {
                        Verb::Start => "Start",
                        Verb::Stop => "Stopp",
                        Verb::Restart => "Restart",
                    }
                );
                self.render(&sender);
                sender.oneshot_command(async move {
                    let r = act(scope_of(user), verb, unit.clone()).await;
                    ServicesTabCmd::Acted(unit, user, verb, r)
                });
            }
        }
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        msg: Self::CommandOutput,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match msg {
            ServicesTabCmd::Scanned(sys, user) => {
                self.in_flight = false;
                let mut changed = false;
                for row in &mut self.rows {
                    let found = match &row.unit {
                        Ok(u) => match row.scope {
                            Scope::System => sys.iter().find(|s| &s.id == u),
                            Scope::User => user.iter().find(|s| &s.id == u),
                        }
                        .cloned(),
                        Err(_) => None,
                    };
                    changed |= ui::replace_if_changed(&mut row.state, found);
                }
                if changed {
                    self.render(&sender);
                }
            }
            ServicesTabCmd::Acted(unit, user, verb, result) => {
                self.busy.remove(&(user, unit.clone()));
                self.status = match result {
                    Ok(()) => format!("{unit}: {} done.", verb.as_str()),
                    Err(e) => format!("{unit}: {e}"),
                };
                self.render(&sender);
                sender.input(ServicesTabInput::Poll);
            }
        }
        self.update_view(widgets, sender);
        let _ = root;
    }
}

impl ServicesTabModel {
    fn render(&self, sender: &ComponentSender<Self>) {
        while let Some(c) = self.list.first_child() {
            self.list.remove(&c);
        }
        if self.rows.is_empty() {
            self.list.append(&ui::placeholder_row(
                "No units pinned. Add one above (System units ask for authorization).",
            ));
            return;
        }
        for r in &self.rows {
            self.list.append(&self.unit_row(r, sender));
        }
    }

    fn unit_row(&self, r: &Row, sender: &ComponentSender<Self>) -> gtk::ListBoxRow {
        let user = r.scope == Scope::User;
        let scope_label = if user { "user" } else { "system" };
        let body = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        let dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        dot.set_valign(gtk::Align::Center);
        dot.add_css_class("service-state-dot");
        body.append(&dot);

        let (title, subtitle, health) = match (&r.unit, &r.state) {
            (Err(e), _) => (r.configured.clone(), e.clone(), Some(Health::NotFound)),
            (Ok(u), None) => (u.clone(), format!("{scope_label} · …"), None),
            (Ok(u), Some(s)) => {
                let h = s.health();
                let desc = if s.description.is_empty() || s.description == *u {
                    String::new()
                } else {
                    format!("{} · ", s.description)
                };
                let sub = if s.sub.is_empty() || h == Health::NotFound {
                    h.label().to_string()
                } else {
                    format!("{} ({})", h.label(), s.sub)
                };
                (u.clone(), format!("{desc}{sub} · {scope_label}"), Some(h))
            }
        };
        if let Some(h) = health {
            dot.add_css_class(h.css());
        }
        let text = ui::title_block(&title, &subtitle);
        text.set_tooltip_text(Some(&subtitle));
        body.append(&text);

        if let Ok(unit) = &r.unit {
            let busy = self.busy.contains(&(user, unit.clone()));
            let installed = health.is_some_and(|h| h != Health::NotFound);
            let start = health.is_some_and(Health::offers_start);
            let (label, verb) = if start {
                ("Start", Verb::Start)
            } else {
                ("Stop", Verb::Stop)
            };
            let main = gtk::Button::with_label(label);
            main.set_css_classes(&["ok-button-surface", "label-small"]);
            main.set_valign(gtk::Align::Center);
            main.set_sensitive(installed && !busy);
            let s = sender.clone();
            let u = unit.clone();
            main.connect_clicked(move |_| s.input(ServicesTabInput::Act(u.clone(), user, verb)));
            body.append(&main);

            let restart = ui::icon_button("view-refresh-symbolic", "Restart");
            restart.set_tooltip_text(Some("Restart"));
            restart.set_sensitive(installed && !busy);
            let s = sender.clone();
            let u = unit.clone();
            restart.connect_clicked(move |_| {
                s.input(ServicesTabInput::Act(u.clone(), user, Verb::Restart));
            });
            body.append(&restart);
        }

        let unpin = ui::icon_button("list-remove-symbolic", "Unpin");
        unpin.set_tooltip_text(Some("Unpin (the unit itself is not touched)"));
        let s = sender.clone();
        let configured = r.configured.clone();
        unpin.connect_clicked(move |_| {
            s.input(ServicesTabInput::Remove(configured.clone(), user));
        });
        body.append(&unpin);
        ui::plain_row(&body)
    }
}
