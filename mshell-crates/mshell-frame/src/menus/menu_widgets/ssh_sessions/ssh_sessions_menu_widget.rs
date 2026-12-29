//! SSH Sessions menu — the panel content for `MenuType::SshSessions`.
//!
//! Lists the hosts parsed from `~/.ssh/config` (see [`crate::ssh`]),
//! active connections first and tinted, with a search filter and a
//! live count. Clicking a row opens `kitty -e ssh <host>`. Active
//! sessions are re-polled while the panel is open. With hundreds of
//! hosts the rendered list is capped; the search narrows it.
//!
//! A **Hosts · Forwards** segmented control switches to the managed
//! `ssh -L` port forwards ([`super::forwards`]).

use super::forwards::{ForwardsInput, ForwardsModel};
use crate::common_widgets::segmented::{Segmented, SegmentedStyle};
use crate::menus::kit;
use crate::menus::reveal_poll::RevealGate;
use crate::ssh::{self, SshHost};
use mshell_config::schema::menu_widgets::MenuWidget;
use relm4::gtk::prelude::{BoxExt, ButtonExt, EditableExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};
use std::time::Duration;

/// Re-poll cadence for active sessions while the panel is open.
const POLL: Duration = Duration::from_secs(10);
/// Cap on rendered rows so a multi-hundred-host config stays snappy;
/// the search filter reaches the rest.
const MAX_ROWS: usize = 80;

pub(crate) struct SshSessionsMenuWidgetModel {
    hosts: Vec<SshHost>,
    active: Vec<String>,
    filter: String,
    content: gtk::Box,
    /// `true` once the active-session poll loop has been spawned (on
    /// first reveal), so a menu the user never opens runs no `pgrep`.
    poll_started: bool,
    /// Shared with the poll loop; gates the `pgrep` probe so it only
    /// runs while the panel is visible (it polled every 10 s on every
    /// monitor, forever, regardless of visibility — despite the
    /// "while the panel is open" comment).
    visible: RevealGate,
    /// `false` = Hosts, `true` = Forwards.
    show_forwards: bool,
    tabs: Segmented,
    forwards: Controller<ForwardsModel>,
}

#[derive(Debug)]
pub(crate) enum SshSessionsMenuWidgetInput {
    Search(String),
    /// Sent by the host menu on show/hide. Starts the active-session
    /// poll lazily on first reveal and gates the probe on visibility.
    ParentRevealChanged(bool),
    /// The Hosts (`false`) / Forwards (`true`) tab.
    ShowForwards(bool),
}

#[derive(Debug)]
pub(crate) enum SshSessionsMenuWidgetOutput {}

pub(crate) struct SshSessionsMenuWidgetInit {}

#[derive(Debug)]
pub(crate) enum SshSessionsMenuWidgetCommandOutput {
    Active(Vec<String>),
}

#[relm4::component(pub(crate))]
impl Component for SshSessionsMenuWidgetModel {
    type CommandOutput = SshSessionsMenuWidgetCommandOutput;
    type Input = SshSessionsMenuWidgetInput;
    type Output = SshSessionsMenuWidgetOutput;
    type Init = SshSessionsMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: kit::GAP,

            #[template]
            kit::Header {
                #[template_child]
                icon { set_icon_name: Some("utilities-terminal-symbolic") },
                #[template_child]
                title { set_label: MenuWidget::SshSessions.display_name() },
                #[template_child]
                status {
                    #[watch]
                    set_label: &if model.active.is_empty() {
                        String::new()
                    } else {
                        active_summary(&model.active)
                    },
                },
            },

            #[local_ref]
            tabs_root -> gtk::Box {},

            #[local_ref]
            forwards_root -> gtk::Box {
                #[watch]
                set_visible: model.show_forwards,
            },

            #[name = "search_entry"]
            gtk::SearchEntry {
                set_css_classes: &["menu-search", mshell_common::autofocus::CLASS],
                #[watch]
                set_visible: !model.show_forwards,
                set_placeholder_text: Some("Filter hosts…"),
                connect_changed[sender] => move |e| {
                    sender.input(SshSessionsMenuWidgetInput::Search(e.text().to_string()));
                },
            },

            gtk::ScrolledWindow {
                #[watch]
                set_visible: !model.show_forwards,
                set_vexpand: true,
                set_hscrollbar_policy: gtk::PolicyType::Never,
                set_min_content_height: 320,

                #[local_ref]
                content -> gtk::Box {
                    set_valign: gtk::Align::Start,
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        // The active-session poll loop is started lazily on first reveal
        // (see `ParentRevealChanged`), not here — so a menu the user never
        // opens forks no `pgrep`.
        let content = kit::list();
        let s = sender.clone();
        let tabs = Segmented::new(
            &["Hosts", "Forwards"],
            0,
            SegmentedStyle::Capsule,
            move |i| {
                s.input(SshSessionsMenuWidgetInput::ShowForwards(i == 1));
            },
        );
        let tabs_root = tabs.root().clone();
        let forwards = ForwardsModel::builder().launch(()).detach();
        let forwards_root = forwards.widget().clone();
        let model = SshSessionsMenuWidgetModel {
            hosts: ssh::load_hosts(),
            active: Vec::new(),
            filter: String::new(),
            content: content.clone(),
            poll_started: false,
            visible: RevealGate::new(false),
            show_forwards: false,
            tabs,
            forwards,
        };
        let widgets = view_output!();

        rebuild(&model.content, &model.hosts, &model.active, "");

        // The filter is focused on open by the frame
        // (`mshell_common::autofocus`) — not on `map`, which also fires when
        // the frame remaps for another menu and would steal its focus.

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            SshSessionsMenuWidgetInput::Search(term) => {
                self.filter = term;
                rebuild(&self.content, &self.hosts, &self.active, &self.filter);
            }
            SshSessionsMenuWidgetInput::ShowForwards(on) => {
                self.show_forwards = on;
                self.tabs.set_active(usize::from(on));
                self.forwards.emit(ForwardsInput::Reveal(on));
            }
            SshSessionsMenuWidgetInput::ParentRevealChanged(visible) => {
                self.visible.set(visible);
                self.forwards
                    .emit(ForwardsInput::Reveal(visible && self.show_forwards));
                if visible && !self.poll_started {
                    self.poll_started = true;
                    start_polling(&sender, self.visible.clone());
                }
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
            SshSessionsMenuWidgetCommandOutput::Active(active) => {
                if active != self.active {
                    self.active = active;
                    rebuild(&self.content, &self.hosts, &self.active, &self.filter);
                }
            }
        }
    }
}

/// Spawn the active-session poll loop (lazily, on first reveal). It waits
/// on the `visible` gate, so while the panel is hidden it arms no timer
/// and spawns no `pgrep`; a reveal re-probes at once.
fn start_polling(sender: &ComponentSender<SshSessionsMenuWidgetModel>, visible: RevealGate) {
    sender.command(move |out, shutdown| async move {
        let shutdown_fut = shutdown.wait();
        tokio::pin!(shutdown_fut);
        let mut first = true;
        loop {
            let delay = if first {
                Duration::from_millis(50)
            } else {
                POLL
            };
            first = false;
            tokio::select! {
                () = &mut shutdown_fut => break,
                _ = visible.tick(delay) => {}
            }
            let active = ssh::active_targets().await;
            let _ = out.send(SshSessionsMenuWidgetCommandOutput::Active(active));
        }
    });
}

fn active_summary(active: &[String]) -> String {
    match active.len() {
        0 => String::new(),
        1 => "1 active".to_string(),
        n => format!("{n} active"),
    }
}

fn matches_filter(h: &SshHost, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    h.name.to_ascii_lowercase().contains(needle)
        || h.hostname.to_ascii_lowercase().contains(needle)
        || h.user.to_ascii_lowercase().contains(needle)
}

/// (Re)build the host list: active hosts first, then inactive; filtered
/// and capped. Active connections not matching any config host are
/// surfaced as ad-hoc rows so a live session is never hidden.
fn rebuild(container: &gtk::Box, hosts: &[SshHost], active: &[String], filter: &str) {
    kit::clear(container);
    let needle = filter.trim().to_ascii_lowercase();

    let mut act: Vec<(SshHost, bool)> = Vec::new();
    let mut inact: Vec<(SshHost, bool)> = Vec::new();
    for h in hosts {
        if !matches_filter(h, &needle) {
            continue;
        }
        if ssh::host_is_active(h, active) {
            act.push((h.clone(), true));
        } else {
            inact.push((h.clone(), false));
        }
    }
    // Live targets with no matching config host (e.g. `ssh 1.2.3.4`).
    for target in active {
        let known = hosts
            .iter()
            .any(|h| ssh::host_is_active(h, std::slice::from_ref(target)));
        if !known && (needle.is_empty() || target.to_ascii_lowercase().contains(&needle)) {
            act.push((
                SshHost {
                    name: target.clone(),
                    hostname: String::new(),
                    user: String::new(),
                    port: String::new(),
                },
                true,
            ));
        }
    }

    let combined: Vec<(SshHost, bool)> = act.into_iter().chain(inact).collect();
    let total = combined.len();

    if total == 0 {
        container.append(&kit::note(if needle.is_empty() {
            "No hosts in ~/.ssh/config"
        } else {
            "No matching hosts"
        }));
        return;
    }

    for (host, is_active) in combined.iter().take(MAX_ROWS) {
        container.append(&make_row(host, *is_active));
    }
    if total > MAX_ROWS {
        container.append(&kit::note(&format!(
            "{} more. Type to narrow the list.",
            total - MAX_ROWS
        )));
    }
}

/// One host row. Click connects.
fn make_row(host: &SshHost, is_active: bool) -> gtk::Button {
    let sub = host.subtitle();
    let detail = if sub == host.name { "" } else { sub.as_str() };
    let content = kit::row("server-symbolic", &host.name, detail);
    let btn = kit::row_button(&content);
    btn.set_tooltip_text(Some(if is_active {
        "Connected. Click to open another session"
    } else {
        "Connect"
    }));
    kit::mark_active(&btn, &content, is_active);
    let name = host.name.clone();
    btn.connect_clicked(move |_| {
        ssh::connect(&name);
    });
    btn
}
