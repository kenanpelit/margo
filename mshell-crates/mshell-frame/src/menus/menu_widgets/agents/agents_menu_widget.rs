//! AI agents menu — the panel for `MenuType::Agents`, three tabs:
//!
//! Usage ([`super::usage_page`]): whether the plans last, one row per limit,
//! and what today, 7 or 30 days went into, over Claude Code and Hermes.
//!
//! Sessions ([`super::sessions_page`]): the Claude Code sessions that wait for
//! you, work or idle — click one to jump to its terminal — then the last
//! conversations of either agent to go on with, a search over every prompt
//! typed, and every saved session on disk ([`super::library_section`]).
//! (header +) starts a new one in a recent project.
//!
//! Setup: what Claude Code reads and loads, every CLAUDE.md
//! ([`super::memory_page`]) and the plugins and skills
//! ([`super::plugins_page`]).
//!
//! The menu subscribes to the shared polls only while revealed, to those of the
//! Sessions tab only while it shows.

use crate::agents::hermes::{self, HermesSession};
use crate::agents::library::leftovers::Leftover;
use crate::agents::library::{self, LIBRARY_POLL, LibrarySnapshot};
use crate::agents::memory::MemoryFile;
use crate::agents::plugins::Inventory;
use crate::agents::sessions;
use crate::agents::sessions::{SavedSession, SessionStatus};
use crate::agents::spending::Range;
use crate::agents::{
    HERMES_POLL, HISTORY_POLL, HistorySnapshot, SESSIONS_POLL, SessionsSnapshot, USAGE_POLL,
    UsageSnapshot, request_refresh,
};
use crate::common_widgets::segmented::{Segmented, SegmentedStyle};
use crate::menus::kit;
use crate::menus::menu_widgets::agents::library_section::LibUi;
use crate::menus::menu_widgets::agents::memory_page::rebuild_memory;
use crate::menus::menu_widgets::agents::plugins_page::rebuild_plugins;
use crate::menus::menu_widgets::agents::sessions_page::{SessionAction, SessionsPage};
use crate::menus::menu_widgets::agents::usage_page::UsagePage;
use crate::menus::menu_widgets::panel_header::PanelHeader;
use mshell_config::schema::menu_widgets::MenuWidget;
use mshell_utils::shared_poll::PollSubscription;
use relm4::gtk::prelude::{BoxExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

pub(crate) struct AgentsMenuWidgetModel {
    usage_page: UsagePage,
    /// Built once; updated in place so focus and scroll survive a poll.
    sessions_page: SessionsPage,
    /// Built once (the label and active state change).
    tabs: Segmented,
    /// Under the title: what the sessions are doing.
    status: gtk::Label,
    snapshot: Option<UsageSnapshot>,
    sessions: Option<SessionsSnapshot>,
    history: Option<HistorySnapshot>,
    memory_box: gtk::Box,
    plugins_box: gtk::Box,
    /// [`USAGE`], [`SESSIONS`] or [`SETUP`].
    tab: u8,
    /// Bumped per search; an older search's result is dropped.
    search_gen: u64,
    /// Result of the last jump / resume, shown atop the Sessions page.
    notice: Option<String>,
    poll: PollSubscription<UsageSnapshot>,
    sessions_poll: PollSubscription<SessionsSnapshot>,
    history_poll: PollSubscription<HistorySnapshot>,
    library_poll: PollSubscription<LibrarySnapshot>,
    hermes_poll: PollSubscription<Vec<HermesSession>>,
    /// The menu is shown (the last two polls also need the Sessions tab).
    revealed: bool,
    _settings: mshell_common::scoped_effects::EffectScope,
}

const USAGE: u8 = 0;
const SESSIONS: u8 = 1;
const SETUP: u8 = 2;

#[derive(Debug)]
pub(crate) enum AgentsMenuWidgetInput {
    SelectTab(u8),
    Session(SessionAction),
    /// The Sessions page's search entry changed.
    Search(String),
    /// Header +: show / hide "New session in…".
    ToggleNew,
    /// The session manager's own controls (sort, filter, confirms).
    Library(LibUi),
    /// The period the spending is shown for.
    Range(Range),
    Refresh,
    /// Sent by the host menu on show/hide; gates the shared poll.
    ParentRevealChanged(bool),
}

#[derive(Debug)]
pub(crate) enum AgentsMenuWidgetOutput {}

pub(crate) struct AgentsMenuWidgetInit {}

#[derive(Debug)]
pub(crate) enum AgentsMenuWidgetCommandOutput {
    Usage(UsageSnapshot),
    Sessions(SessionsSnapshot),
    History(HistorySnapshot),
    /// The last Hermes conversations.
    Hermes(Vec<HermesSession>),
    /// `(generation, query, hits)` of a full-text search.
    SearchDone(u64, String, Vec<SavedSession>),
    Memory(Vec<MemoryFile>),
    Plugins(Inventory),
    /// A jump / resume finished; `Some` = what went wrong.
    ActionDone(Option<String>),
    /// A fresh scan of every saved session.
    Library(LibrarySnapshot),
    /// A rename / delete / repair / lock / cleanup finished.
    LibraryDone(Result<String, String>),
    /// The leftovers of deleted sessions, for the confirm.
    Leftovers(Vec<Leftover>),
}

#[relm4::component(pub(crate))]
impl Component for AgentsMenuWidgetModel {
    type CommandOutput = AgentsMenuWidgetCommandOutput;
    type Input = AgentsMenuWidgetInput;
    type Output = AgentsMenuWidgetOutput;
    type Init = AgentsMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "agents-menu-widget",
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: kit::GAP,

            // ── §12 panel header ──
            #[local_ref]
            header_root -> gtk::Box {},

            #[local_ref]
            tabs_root -> gtk::Box {},

            #[name = "usage_scroll"]
            gtk::ScrolledWindow {
                set_hscrollbar_policy: gtk::PolicyType::Never,
                set_min_content_height: 0,
                set_max_content_height: 560,
                set_propagate_natural_height: true,

                #[local_ref]
                usage_box -> gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: kit::GAP,
                },
            },

            #[name = "sessions_scroll"]
            gtk::ScrolledWindow {
                set_hscrollbar_policy: gtk::PolicyType::Never,
                set_min_content_height: 0,
                set_max_content_height: 560,
                set_propagate_natural_height: true,
                set_visible: false,

                #[local_ref]
                sessions_box -> gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: kit::GAP,
                },
            },

            #[name = "setup_scroll"]
            gtk::ScrolledWindow {
                set_hscrollbar_policy: gtk::PolicyType::Never,
                set_min_content_height: 0,
                set_propagate_natural_height: true,
                set_visible: false,

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: kit::GAP,
                    #[local_ref]
                    memory_box -> gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: kit::GAP,
                    },
                    #[local_ref]
                    plugins_box -> gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: kit::GAP,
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
        let poll = USAGE_POLL.subscribe();
        let mut rx = poll.receiver();
        sender.command(|out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            loop {
                let snap = rx.borrow_and_update().clone();
                if let Some(s) = snap {
                    let _ = out.send(AgentsMenuWidgetCommandOutput::Usage(s));
                }
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    changed = rx.changed() => if changed.is_err() { break },
                }
            }
        });

        let sessions_poll = SESSIONS_POLL.subscribe();
        let mut srx = sessions_poll.receiver();
        sender.command(|out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            loop {
                let snap = srx.borrow_and_update().clone();
                if let Some(s) = snap {
                    let _ = out.send(AgentsMenuWidgetCommandOutput::Sessions(s));
                }
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    changed = srx.changed() => if changed.is_err() { break },
                }
            }
        });

        let history_poll = HISTORY_POLL.subscribe();
        let mut hrx = history_poll.receiver();
        sender.command(|out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            loop {
                let snap = hrx.borrow_and_update().clone();
                if let Some(s) = snap {
                    let _ = out.send(AgentsMenuWidgetCommandOutput::History(s));
                }
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    changed = hrx.changed() => if changed.is_err() { break },
                }
            }
        });

        let library_poll = LIBRARY_POLL.subscribe();
        let mut lrx = library_poll.receiver();
        sender.command(|out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            loop {
                let snap = lrx.borrow_and_update().clone();
                if let Some(s) = snap {
                    let _ = out.send(AgentsMenuWidgetCommandOutput::Library(s));
                }
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    changed = lrx.changed() => if changed.is_err() { break },
                }
            }
        });

        let hermes_poll = HERMES_POLL.subscribe();
        let mut mrx = hermes_poll.receiver();
        sender.command(|out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            loop {
                let snap = mrx.borrow_and_update().clone();
                if let Some(s) = snap {
                    let _ = out.send(AgentsMenuWidgetCommandOutput::Hermes(s));
                }
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    changed = mrx.changed() => if changed.is_err() { break },
                }
            }
        });

        let usage_box = gtk::Box::new(gtk::Orientation::Vertical, kit::GAP);
        let sessions_box = gtk::Box::new(gtk::Orientation::Vertical, kit::GAP);
        let memory_box = gtk::Box::new(gtk::Orientation::Vertical, kit::GAP);
        let plugins_box = gtk::Box::new(gtk::Orientation::Vertical, kit::GAP);
        let s = sender.clone();
        let tabs = Segmented::new(
            &["Usage", "Sessions", "Setup"],
            0,
            SegmentedStyle::Capsule,
            move |i| {
                s.input(AgentsMenuWidgetInput::SelectTab(i as u8));
            },
        );
        let tabs_root = tabs.root().clone();
        let s = sender.clone();
        let header = PanelHeader::new("ai-agents-symbolic", MenuWidget::Agents.display_name())
            .action("list-add-symbolic", "New Claude Code session", {
                let s = sender.clone();
                move || s.input(AgentsMenuWidgetInput::ToggleNew)
            })
            .refresh("Refresh", move || {
                s.input(AgentsMenuWidgetInput::Refresh);
            });
        let header_root = header.root().clone();
        let status = header.subtitle().clone();
        let s = sender.clone();
        let s2 = sender.clone();
        let s3 = sender.clone();
        let sessions_page = SessionsPage::new(
            &sessions_box,
            move |a| s.input(AgentsMenuWidgetInput::Session(a)),
            move |q| s2.input(AgentsMenuWidgetInput::Search(q)),
            move |m| s3.input(AgentsMenuWidgetInput::Library(m)),
        );
        let s = sender.clone();
        let usage_page = UsagePage::new(&usage_box, move |r| {
            s.input(AgentsMenuWidgetInput::Range(r))
        });
        let mut model = AgentsMenuWidgetModel {
            usage_page,
            sessions_page,
            tabs,
            status,
            snapshot: None,
            sessions: None,
            history: None,
            memory_box: memory_box.clone(),
            plugins_box: plugins_box.clone(),
            tab: 0,
            search_gen: 0,
            notice: None,
            poll,
            sessions_poll,
            history_poll,
            library_poll,
            hermes_poll,
            revealed: false,
            _settings: crate::agents::settings::watch_settings(),
        };
        let widgets = view_output!();
        for page in [
            &widgets.usage_scroll,
            &widgets.sessions_scroll,
            &widgets.setup_scroll,
        ] {
            crate::menus::list_fit::mark_menu_page(page, 560);
        }
        model.update_sessions();
        model.update_tabs();
        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            AgentsMenuWidgetInput::SelectTab(tab) => {
                self.tab = tab;
                widgets.usage_scroll.set_visible(tab == USAGE);
                widgets.sessions_scroll.set_visible(tab == SESSIONS);
                widgets.setup_scroll.set_visible(tab == SETUP);
                self.update_tabs();
                self.show_sessions_polls(self.revealed && tab == SESSIONS);
                if tab == SETUP {
                    self.load_setup(&sender);
                }
            }
            AgentsMenuWidgetInput::Search(q) => {
                self.search_gen += 1;
                let generation = self.search_gen;
                if q.is_empty() {
                    let now = chrono::Utc::now().timestamp_millis();
                    self.sessions_page.set_matches("", &[], now);
                } else {
                    sender.oneshot_command(async move {
                        let query = q.clone();
                        let hits = tokio::task::spawn_blocking(move || {
                            crate::agents::search_saved(&query, SEARCH_LIMIT)
                        })
                        .await
                        .unwrap_or_default();
                        AgentsMenuWidgetCommandOutput::SearchDone(generation, q, hits)
                    });
                }
            }
            AgentsMenuWidgetInput::ToggleNew => {
                if self.tab != SESSIONS {
                    sender.input(AgentsMenuWidgetInput::SelectTab(SESSIONS));
                }
                self.sessions_page.toggle_new();
            }
            AgentsMenuWidgetInput::Library(msg) => {
                let now = chrono::Utc::now().timestamp_millis();
                self.sessions_page.library_ui(msg, now);
            }
            AgentsMenuWidgetInput::Session(SessionAction::Library(action)) => {
                self.notice = None;
                sender.oneshot_command(async move {
                    let result = tokio::task::spawn_blocking(move || library::run(action))
                        .await
                        .unwrap_or_else(|_| Err("The action failed".into()));
                    AgentsMenuWidgetCommandOutput::LibraryDone(result)
                });
            }
            AgentsMenuWidgetInput::Session(SessionAction::FindLeftovers) => {
                sender.oneshot_command(async move {
                    let items = tokio::task::spawn_blocking(library::find_leftovers)
                        .await
                        .unwrap_or_default();
                    AgentsMenuWidgetCommandOutput::Leftovers(items)
                });
            }
            AgentsMenuWidgetInput::Session(action) => {
                self.notice = None;
                sender.oneshot_command(async move {
                    let result = tokio::task::spawn_blocking(move || run_session_action(action))
                        .await
                        .unwrap_or_else(|_| Some("The action failed".into()));
                    AgentsMenuWidgetCommandOutput::ActionDone(result)
                });
            }
            AgentsMenuWidgetInput::Refresh => {
                request_refresh();
                SESSIONS_POLL.refresh_now();
                HISTORY_POLL.refresh_now();
                LIBRARY_POLL.refresh_now();
                HERMES_POLL.refresh_now();
                if self.tab == SETUP {
                    self.load_setup(&sender);
                }
            }
            AgentsMenuWidgetInput::Range(range) => self.usage_page.set_range(range),
            AgentsMenuWidgetInput::ParentRevealChanged(visible) => {
                self.poll.set_active(visible);
                self.sessions_poll.set_active(visible);
                self.history_poll.set_active(visible);
                self.revealed = visible;
                self.show_sessions_polls(visible && self.tab == SESSIONS);
                if !visible {
                    self.notice = None;
                }
            }
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            AgentsMenuWidgetCommandOutput::Usage(s) => {
                if self.snapshot.as_ref() != Some(&s) {
                    self.usage_page.set_usage(&s);
                    self.snapshot = Some(s);
                }
            }
            AgentsMenuWidgetCommandOutput::History(h) => {
                if self.history.as_ref() != Some(&h) {
                    self.usage_page.set_history(h.clone());
                    self.history = Some(h);
                }
            }
            AgentsMenuWidgetCommandOutput::Hermes(sessions) => {
                let now = chrono::Utc::now().timestamp_millis();
                self.sessions_page.set_hermes(sessions, now);
            }
            AgentsMenuWidgetCommandOutput::SearchDone(generation, q, hits) => {
                if generation == self.search_gen {
                    let now = chrono::Utc::now().timestamp_millis();
                    self.sessions_page.set_matches(&q, &hits, now);
                }
            }
            AgentsMenuWidgetCommandOutput::Memory(files) => {
                rebuild_memory(&self.memory_box, Some(&files), self.open_handler(&sender));
            }
            AgentsMenuWidgetCommandOutput::Plugins(inv) => {
                rebuild_plugins(&self.plugins_box, Some(&inv), self.open_handler(&sender));
            }
            AgentsMenuWidgetCommandOutput::Sessions(s) => {
                if self.sessions.as_ref() != Some(&s) {
                    self.sessions = Some(s);
                    self.update_sessions();
                    self.update_tabs();
                }
            }
            AgentsMenuWidgetCommandOutput::ActionDone(notice) => {
                self.notice = notice;
                self.update_sessions();
            }
            AgentsMenuWidgetCommandOutput::Library(snap) => {
                let now = chrono::Utc::now().timestamp_millis();
                self.sessions_page.set_library(snap, now);
            }
            AgentsMenuWidgetCommandOutput::LibraryDone(result) => {
                self.notice = Some(match result {
                    Ok(done) => done,
                    Err(why) => why,
                });
                self.update_sessions();
                SESSIONS_POLL.refresh_now();
            }
            AgentsMenuWidgetCommandOutput::Leftovers(items) => {
                let now = chrono::Utc::now().timestamp_millis();
                self.sessions_page.library_ui(LibUi::Leftovers(items), now);
            }
        }
    }
}

/// Most full-text search hits listed.
const SEARCH_LIMIT: usize = 30;

impl AgentsMenuWidgetModel {
    /// The polls only the Sessions tab needs.
    fn show_sessions_polls(&self, on: bool) {
        self.library_poll.set_active(on);
        self.hermes_poll.set_active(on);
    }

    fn load_setup(&self, sender: &ComponentSender<Self>) {
        self.load_memory(sender);
        self.load_plugins(sender);
    }

    /// Read the CLAUDE.md list off the GTK thread.
    fn load_memory(&self, sender: &ComponentSender<Self>) {
        rebuild_memory(&self.memory_box, None, self.open_handler(sender));
        sender.oneshot_command(async {
            let files = tokio::task::spawn_blocking(crate::agents::memory_files_now)
                .await
                .unwrap_or_default();
            AgentsMenuWidgetCommandOutput::Memory(files)
        });
    }

    /// Read the plugin / skill inventory off the GTK thread.
    fn load_plugins(&self, sender: &ComponentSender<Self>) {
        rebuild_plugins(&self.plugins_box, None, self.open_handler(sender));
        sender.oneshot_command(async {
            let inv = tokio::task::spawn_blocking(crate::agents::plugins_now)
                .await
                .unwrap_or_default();
            AgentsMenuWidgetCommandOutput::Plugins(inv)
        });
    }

    fn open_handler(&self, sender: &ComponentSender<Self>) -> std::rc::Rc<dyn Fn(String)> {
        let s = sender.clone();
        std::rc::Rc::new(move |path| {
            s.input(AgentsMenuWidgetInput::Session(SessionAction::Open(path)));
        })
    }

    fn update_sessions(&mut self) {
        self.sessions_page.update(
            self.sessions.as_ref(),
            self.notice.as_deref(),
            chrono::Utc::now().timestamp_millis(),
        );
    }

    /// The tabs, with the number of running sessions, and what those are doing
    /// under the title.
    fn update_tabs(&self) {
        let live = self.sessions.as_ref().map_or(0, |s| s.live.len());
        let label = match live {
            0 => "Sessions".to_string(),
            n => format!("Sessions · {n}"),
        };
        self.tabs.set_label(usize::from(SESSIONS), &label);
        self.tabs.set_active(usize::from(self.tab));
        let count = |st| self.sessions.as_ref().map_or(0, |s| s.count(st));
        self.status.set_label(&status_line(
            count(SessionStatus::Waiting),
            count(SessionStatus::Busy),
        ));
    }
}

/// "1 session needs you", "2 sessions working"; empty when nothing runs.
fn status_line(waiting: usize, busy: usize) -> String {
    let sessions = |n: usize| if n == 1 { "session" } else { "sessions" };
    match (waiting, busy) {
        (0, 0) => String::new(),
        (0, b) => format!("{b} {} working", sessions(b)),
        (w, _) => format!(
            "{w} {} {} you",
            sessions(w),
            if w == 1 { "needs" } else { "need" }
        ),
    }
}

/// Run a row's action (blocking: tmux / kitty / margo IPC); `Some` is the
/// reason it didn't work.
fn run_session_action(action: SessionAction) -> Option<String> {
    match action {
        SessionAction::Focus(pid) => (!sessions::focus_session(pid))
            .then(|| "Couldn't find that session's terminal window".to_string()),
        SessionAction::Resume {
            session_id,
            cwd,
            config_dir,
        } => {
            let dir = (!config_dir.as_os_str().is_empty()).then_some(config_dir);
            sessions::resume(&session_id, &cwd, dir.as_deref()).err()
        }
        SessionAction::ResumeHermes { session_id, cwd } => hermes::resume(&session_id, &cwd).err(),
        SessionAction::New { cwd, config_dir } => {
            let dir = (!config_dir.as_os_str().is_empty()).then_some(config_dir);
            sessions::resume("", &cwd, dir.as_deref()).err()
        }
        SessionAction::Open(target) => mshell_process::desktop::open(&target)
            .err()
            .map(|e| format!("Couldn't open it: {e}")),
        // Routed to `library` by the menu before it gets here.
        SessionAction::Library(_) | SessionAction::FindLeftovers => None,
    }
}

pub(crate) fn open_url(url: &str) {
    if let Err(e) = mshell_process::desktop::open(url) {
        tracing::warn!(error = %e, url, "open failed");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_status_puts_a_waiting_session_first() {
        assert_eq!(status_line(0, 0), "");
        assert_eq!(status_line(0, 2), "2 sessions working");
        assert_eq!(status_line(1, 2), "1 session needs you");
        assert_eq!(status_line(2, 0), "2 sessions need you");
    }
}
