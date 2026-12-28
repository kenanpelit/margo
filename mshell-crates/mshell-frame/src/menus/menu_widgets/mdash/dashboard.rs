//! The mdash dashboard component (`MenuWidget::Dashboard`).
//!
//! One header (with the chips of what wants something), a segmented tab
//! switch and a `gtk::Stack` of the tabs: the width is fixed, the height follows the active tab (its
//! natural height) and eases on a switch. Each page sits in its own
//! scroller (marked with `list_fit`) so a too-small screen or a configured
//! `maximum_height` scrolls inside the tab, never the header.
//!
//! Live data only flows while it is visible: the clock tick and what the
//! chips are made from run while the menu is open, the media and calendar feeds while Today is
//! shown, the system streams + limits poll while System is shown, and the
//! tile watchers while Controls is shown.

use super::card::GAP;
use super::controls::ControlsTab;
use super::header::{Header, HeaderEvent, datetime_line};
use super::strip::{AiAlert, Strip, StripState};
use super::system::{AiRow, AiView, Source as PowerSource, SystemTab, UpdatesView};
use super::tab_state::{self, TabRequest};
use super::today::TodayTab;
use super::today::media::{Idle, MediaEvent, MediaView, NowPlaying, pick_player};
use super::today::timers::{alarm_line, next_alarm};
use super::today::today_card::{NoteLine, TodayEvent, note_time, one_line};
use super::tools::ToolsTab;
use crate::common_widgets::segmented::{Segmented, SegmentedStyle};
use crate::frame::MenuId;
use crate::menus::list_fit::mark_menu_list;
use crate::menus::menu_widgets::calendar_data;
use crate::menus::menu_widgets::panel_header::greeting_text;
use crate::menus::reveal_poll::{RevealGate, watch_stream};
use chrono::{Local, NaiveDateTime};
use futures::StreamExt;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{
    AlarmConfigStoreFields, ConfigStoreFields, GeneralStoreFields,
};
use mshell_config::schema::dashboard::{DashboardConfig, DashboardTab};
use mshell_utils::session::run_session_action;
use reactive_graph::traits::GetUntracked;
use relm4::gtk::glib;
use relm4::gtk::prelude::{BoxExt, WidgetExt};
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, gtk};
use std::sync::Arc;
use std::time::Duration;
use wayle_media::core::player::Player;
use wayle_media::types::PlaybackState;

pub(crate) struct DashboardInit {
    pub(crate) config: DashboardConfig,
    /// `false` only in render fixtures: no service is touched.
    pub(crate) live: bool,
}

#[derive(Debug)]
pub(crate) enum DashboardInput {
    ParentRevealChanged(bool),
    /// A segment / key picked tab `i` (index into the shown tabs).
    Select(usize),
    Key(tab_state::TabKey),
    /// `mshellctl menu mdash <tab>`; `was_open` = mdash was on screen.
    Request {
        tab: DashboardTab,
        was_open: bool,
    },
    /// The 1 s clock tick while open.
    Tick,
    Header(HeaderEvent),
    Media(MediaEvent),
    /// A click on the Today card (more events / notifications, mark read).
    Today(TodayEvent),
    OpenMenu(MenuId),
    #[cfg(test)]
    Fixture(Box<super::render_tests::DashboardFixture>),
}

#[derive(Debug)]
pub(crate) enum DashboardOutput {
    /// Close mdash and open this menu.
    OpenMenu(MenuId),
    /// Close mdash.
    CloseMenu,
}

#[derive(Debug)]
pub(crate) enum DashboardCommand {
    Events(Vec<mcal::Event>),
    WeatherChanged,
    Media(MediaView, Option<Arc<Player>>),
    Updates(UpdatesView),
    Ai(AiView, Option<AiAlert>),
    /// Agent sessions waiting for an answer.
    Waiting(usize),
    /// The watched disk that is low.
    LowDisk(Option<(String, u64)>),
    Cpu(f64, Option<u64>, Option<f64>),
    Memory(u64, u64, f64),
    Net(u64, u64),
    Disk(String, u64, u64),
}

pub(crate) struct DashboardModel {
    tabs: Vec<DashboardTab>,
    current: usize,
    revealed: bool,
    live: bool,
    stack: gtk::Stack,
    segmented: Segmented,
    header: Header,
    strip: Strip,
    strip_state: StripState,
    today: Option<TodayTab>,
    controls: Option<ControlsTab>,
    system: Option<SystemTab>,
    /// Kept alive with the page it built.
    _tools: Option<ToolsTab>,
    clock: Option<glib::SourceId>,
    ticks: u32,
    /// Open and on Today / on System.
    today_gate: RevealGate,
    system_gate: RevealGate,
    ai_poll: Option<mshell_utils::shared_poll::PollSubscription<crate::agents::UsageSnapshot>>,
    sessions_poll:
        Option<mshell_utils::shared_poll::PollSubscription<crate::agents::SessionsSnapshot>>,
    /// The player the media card shows (transport target).
    player: Option<Arc<Player>>,
    /// A player picked with the switch buttons (by bus name).
    picked_player: Arc<std::sync::Mutex<Option<String>>>,
    /// Render fixtures freeze the clock.
    frozen_now: Option<NaiveDateTime>,
}

impl DashboardModel {
    fn now(&self) -> NaiveDateTime {
        self.frozen_now
            .unwrap_or_else(|| Local::now().naive_local())
    }

    fn current_tab(&self) -> DashboardTab {
        self.tabs[self.current]
    }

    /// Re-gate the per-tab feeds after a reveal or tab change.
    fn sync_gates(&mut self) {
        let tab = self.current_tab();
        let open = self.revealed;
        self.today_gate.set(open && tab == DashboardTab::Today);
        self.system_gate.set(open && tab == DashboardTab::System);
        if let Some(controls) = &self.controls {
            controls.set_visible(open && tab == DashboardTab::Controls);
        }
        if let Some(poll) = &self.ai_poll {
            poll.set_active(open);
        }
        if let Some(poll) = &self.sessions_poll {
            poll.set_active(open);
        }
        if open
            && tab == DashboardTab::System
            && let Some(system) = &self.system
        {
            system.power_profile.emit(
                crate::menus::menu_widgets::control_center::power_profile::ControlCenterPowerProfileInput::Refresh,
            );
        }
    }

    fn select(&mut self, i: usize, sender: &ComponentSender<Self>) {
        if i >= self.tabs.len() {
            return;
        }
        let changed = i != self.current;
        self.current = i;
        self.segmented.set_active(i);
        self.stack.set_visible_child_name(self.tabs[i].token());
        if changed && self.live {
            tab_state::remember(self.tabs[i]);
        }
        self.sync_gates();
        if self.revealed && self.tabs[i] == DashboardTab::Today {
            self.refresh_today(sender);
        }
    }

    fn refresh_header(&self) {
        let now = self.now();
        let h24 = if self.live {
            config_manager()
                .config()
                .general()
                .clock_format_24_h()
                .get_untracked()
        } else {
            true
        };
        let greeting = if self.frozen_now.is_some() {
            crate::menus::menu_widgets::panel_header::greeting_for(
                chrono::Timelike::hour(&now) as u8,
                Some("kenan"),
            )
        } else {
            greeting_text()
        };
        self.header.set_time(&greeting, &datetime_line(now, h24));
    }

    fn refresh_timers(&self) {
        let Some(today) = &self.today else {
            return;
        };
        let now = self.now();
        let alarms = if self.live {
            config_manager().config().alarm().alarms().get_untracked()
        } else {
            Vec::new()
        };
        let line = alarm_line(next_alarm(&alarms, now).as_ref(), now);
        let unix = if self.frozen_now.is_some() {
            now.and_utc().timestamp()
        } else {
            crate::timers::now_unix()
        };
        today.timers.apply(&crate::timers::list(), unix, &line);
    }

    /// Today on screen: reload events + weather and follow the date.
    fn refresh_today(&self, sender: &ComponentSender<Self>) {
        let Some(today) = &self.today else {
            return;
        };
        today.calendar.follow_today(self.now());
        self.refresh_timers();
        if !self.live {
            return;
        }
        apply_weather(today, self.now());
        let config = calendar_data::shell_calendar_config();
        let window = calendar_data::load_window();
        sender.oneshot_command(async move {
            DashboardCommand::Events(calendar_data::fetch(config, window).await)
        });
    }

    fn refresh_strip(&mut self) {
        if !self.live {
            self.strip.apply(&self.strip_state);
            return;
        }
        use wayle_battery::types::DeviceState;
        let s = &mut self.strip_state;
        let battery = mshell_services::battery_reading();
        let percent = battery.percentage.round().clamp(0.0, 100.0) as u8;
        let source = match battery.state {
            DeviceState::Charging => PowerSource::Charging,
            DeviceState::Discharging | DeviceState::Empty => PowerSource::Battery,
            _ => PowerSource::Mains,
        };
        s.on_battery = (battery.present && source == PowerSource::Battery).then_some(percent);
        s.offline = mshell_services::network_service().is_some_and(|n| {
            let wifi = n.wifi.get().and_then(|w| w.ssid.get()).is_some();
            let wired = matches!(
                n.wired.get().map(|w| w.connectivity.get()),
                Some(wayle_network::types::states::NetworkStatus::Connected)
            );
            // A phone's tether or a tunnel is a network too.
            !wifi && !wired && !has_default_route()
        });
        s.unread = crate::notification_unread::unread();
        self.strip.apply(&self.strip_state);
        if let Some(today) = &self.today {
            let (unread, earlier) = notes(self.strip_state.unread);
            today.calendar.set_notes(unread, earlier);
        }
        if let Some(system) = &self.system {
            let label = battery_state_label(battery.state);
            let (to_empty, to_full) = mshell_services::battery_service()
                .map(|b| (b.device.time_to_empty.get(), b.device.time_to_full.get()))
                .unwrap_or_default();
            system.apply_battery(battery.present.then(|| {
                (
                    percent,
                    label,
                    super::system::battery_time_line(source, to_empty, to_full),
                )
            }));
        }
    }

    fn start_clock(&mut self, sender: &ComponentSender<Self>) {
        if self.clock.is_none() {
            let s = sender.clone();
            self.clock = Some(glib::timeout_add_local(Duration::from_secs(1), move || {
                s.input(DashboardInput::Tick);
                glib::ControlFlow::Continue
            }));
        }
    }

    fn stop_clock(&mut self) {
        if let Some(id) = self.clock.take() {
            id.remove();
        }
    }
}

/// A widget that takes typed text (an entry's inner text, a text view):
/// Tab and digits belong to it.
fn is_text_entry(w: &gtk::Widget) -> bool {
    use gtk::prelude::Cast;
    w.downcast_ref::<gtk::Text>().is_some()
        || w.downcast_ref::<gtk::TextView>().is_some()
        || w.downcast_ref::<gtk::Entry>().is_some()
}

/// The Today card's notification rows: the `unread` newest (the service
/// keeps the history newest first) and, as filler, the read ones before
/// them (a dozen at most — the card shows whole rows only).
fn notes(unread: usize) -> (Vec<NoteLine>, Vec<NoteLine>) {
    let Some(service) = mshell_services::notification_service() else {
        return (Vec::new(), Vec::new());
    };
    let h24 = config_manager()
        .config()
        .general()
        .clock_format_24_h()
        .get_untracked();
    let now = Local::now();
    let line = |n: &Arc<wayle_notification::core::notification::Notification>| NoteLine {
        id: n.id,
        icon: n.app_icon.get(),
        app: n.app_name.get().unwrap_or_default(),
        summary: n.summary.get(),
        body: one_line(&n.body.get().unwrap_or_default()),
        time: note_time(n.timestamp.get().with_timezone(&Local), now, h24),
    };
    let history = service.notifications.get();
    let unread_rows = history.iter().take(unread).map(line).collect();
    let earlier = history.iter().skip(unread).take(12).map(line).collect();
    (unread_rows, earlier)
}

/// A default route in the kernel's IPv4 table: some network is there, even
/// one that is neither Wi-Fi nor a cable.
fn has_default_route() -> bool {
    std::fs::read_to_string("/proc/net/route").is_ok_and(|t| default_route_in(&t))
}

fn default_route_in(table: &str) -> bool {
    table
        .lines()
        .skip(1)
        .any(|l| l.split_whitespace().nth(1) == Some("00000000"))
}

fn battery_state_label(state: wayle_battery::types::DeviceState) -> &'static str {
    use wayle_battery::types::DeviceState as S;
    match state {
        S::Charging => "Charging",
        S::Discharging => "On battery",
        S::FullyCharged => "Fully charged",
        S::Empty => "Empty",
        S::PendingCharge | S::PendingDischarge => "Not charging",
        S::Unknown => "",
    }
}

fn apply_weather(today: &TodayTab, now: NaiveDateTime) {
    let weather = mshell_services::weather_service()
        .weather
        .get()
        .map(|arc| (*arc).clone())
        .or_else(mshell_utils::weather::load_weather_cache);
    let config = config_manager().config();
    let unit = wayle_weather::TemperatureUnit::from(
        config.clone().general().temperature_unit().get_untracked(),
    );
    let h24 = config.general().clock_format_24_h().get_untracked();
    today.weather.apply(weather.as_ref(), &unit, h24, now);
}

/// One pass over the MPRIS players (off the GTK thread): what the media
/// card shows and the player its buttons drive.
async fn media_snapshot(picked: Option<String>) -> (MediaView, Option<Arc<Player>>) {
    let players = mshell_services::media_service()
        .map(|m| (m.players(), m.active_player.get()))
        .unwrap_or_default();
    let (players, active) = players;
    let playing: Vec<bool> = players
        .iter()
        .map(|p| p.playback_state.get() == PlaybackState::Playing)
        .collect();
    let stopped: Vec<bool> = players
        .iter()
        .map(|p| p.playback_state.get() == PlaybackState::Stopped)
        .collect();
    let picked_index = picked
        .as_deref()
        .and_then(|id| players.iter().position(|p| p.id.bus_name() == id))
        .filter(|i| !stopped[*i]);
    let active_index = active
        .as_ref()
        .and_then(|a| players.iter().position(|p| p.id == a.id));
    let index = picked_index.or_else(|| pick_player(&playing, &stopped, active_index));
    let Some(i) = index else {
        return (MediaView::Idle(idle_offers()), None);
    };
    let p = players[i].clone();
    let meta = &p.metadata;
    let art = meta
        .cover_art
        .get()
        .or_else(|| meta.art_url.get())
        .map(|a| a.strip_prefix("file://").map(str::to_string).unwrap_or(a));
    let position = p.position().await.unwrap_or_else(|_| p.position.get());
    let view = NowPlaying {
        player: p.identity.get(),
        title: meta.title.get(),
        artist: meta.artist.get(),
        art,
        position,
        length: meta.length.get(),
        playing: playing[i],
        can_prev: p.can_go_previous.get(),
        can_next: p.can_go_next.get(),
        players: stopped.iter().filter(|s| !**s).count(),
    };
    (MediaView::Playing(view), Some(p))
}

/// Nothing plays: the last Tune track to resume and the saved stations.
fn idle_offers() -> Idle {
    let tune = &mshell_services::mtune::mtune_service().player;
    let resume =
        (tune.running.get() && tune.has_song.get() && !tune.title.get().is_empty()).then(|| {
            let (title, artist) = (tune.title.get(), tune.artist.get());
            if artist.is_empty() {
                title
            } else {
                format!("{title} — {artist}")
            }
        });
    Idle {
        resume,
        stations: tune
            .radio_stations
            .get()
            .into_iter()
            .map(|(key, name, _, _)| (key, name))
            .collect(),
    }
}

/// Limit rows on the System tab's AI card: with the sentence above them it
/// is as tall as the Updates card beside it.
const AI_ROWS: usize = 2;

/// The AI card and the header's chip: the sentence of the AI Agents menu,
/// and the limits in use, the ones that don't last first. A limit nobody
/// touched has no row.
fn ai_view(snap: &crate::agents::UsageSnapshot) -> (AiView, Option<AiAlert>) {
    use crate::agents::limits::Provider;
    use crate::agents::verdict::{self, Outcome};
    let clock = |ms: i64| verdict::when(ms, snap.now_ms, &Local);
    let sentence = verdict::verdict(snap, &clock);
    let mut used = verdict::entries(snap);
    used.retain(|e| e.window.percent > 0.0);
    used.sort_by(|a, b| {
        (b.pace.status.rank().cmp(&a.pace.status.rank()))
            .then(b.window.percent.total_cmp(&a.window.percent))
    });
    let rows = used
        .iter()
        .take(AI_ROWS)
        .map(|e| AiRow {
            // Antigravity's limits carry the model group's name already.
            label: if e.who == Provider::Antigravity.name() {
                e.window.label.replace("Weekly", "weekly")
            } else {
                e.subject()
            },
            percent: e.window.percent,
            level: e.pace.status.severity_class(),
        })
        .collect();
    let alert = sentence
        .as_ref()
        .filter(|v| v.outcome != Outcome::Lasts)
        .map(|v| AiAlert {
            used_up: v.outcome == Outcome::UsedUp,
            subject: v.subject.clone(),
            sentence: v.title.clone(),
        });
    (
        AiView {
            verdict: sentence,
            rows,
        },
        alert,
    )
}

fn updates_view(report: &crate::system_update::UpdateReport) -> UpdatesView {
    use crate::system_update::Source;
    let parts: Vec<String> = [Source::Repo, Source::Aur, Source::Flatpak]
        .into_iter()
        .filter_map(|s| {
            let n = report.count(s);
            (n > 0).then(|| format!("{n} {}", s.label()))
        })
        .collect();
    UpdatesView {
        total: report.total(),
        detail: if parts.is_empty() {
            "Nothing to install".to_string()
        } else {
            parts.join(" · ")
        },
        download: report.download_bytes,
    }
}

/// Wrap a tab page in its own scroller: the page scrolls inside the tab
/// when the screen (or `maximum_height`) is too small.
fn page(child: &impl gtk::prelude::IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    let sw = gtk::ScrolledWindow::new();
    sw.add_css_class("mdash-page");
    sw.set_hscrollbar_policy(gtk::PolicyType::Never);
    sw.set_vscrollbar_policy(gtk::PolicyType::Automatic);
    sw.set_propagate_natural_height(true);
    sw.set_child(Some(child));
    // No built-in cap: the page is as tall as its content until the
    // menu's height setting (or the screen) bounds it.
    mark_menu_list(&sw, 4000);
    sw
}

impl Component for DashboardModel {
    type CommandOutput = DashboardCommand;
    type Input = DashboardInput;
    type Output = DashboardOutput;
    type Init = DashboardInit;
    type Root = gtk::Box;
    type Widgets = ();

    fn init_root() -> Self::Root {
        let root = gtk::Box::new(gtk::Orientation::Vertical, GAP);
        root.add_css_class("mdash-dashboard");
        root
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let live = params.live;
        let shown = params.config.visible_tabs();
        let tabs: Vec<DashboardTab> = shown.iter().map(|t| t.tab).collect();
        let remembered = if live {
            tab_state::read_remembered(&tab_state::state_path())
        } else {
            None
        };
        let current = tab_state::initial_index(&tabs, remembered);

        let s = sender.clone();
        let strip = Strip::new(move |id| s.input(DashboardInput::OpenMenu(id)));
        let s = sender.clone();
        let header = Header::new(&strip.root, move |e| s.input(DashboardInput::Header(e)));
        root.append(&header.root);

        let labels: Vec<&str> = tabs.iter().map(|t| t.label()).collect();
        let s = sender.clone();
        let segmented = Segmented::new(&labels, current, SegmentedStyle::Capsule, move |i| {
            s.input(DashboardInput::Select(i))
        });
        segmented.root().add_css_class("mdash-tabs");
        for (b, tab) in segmented.buttons().iter().zip(&tabs) {
            b.set_tooltip_text(Some(&format!(
                "{} ({})",
                tab.label(),
                tabs.iter().position(|t| t == tab).map_or(0, |i| i + 1)
            )));
        }
        segmented.root().set_visible(tabs.len() > 1);
        root.append(segmented.root());

        // Width is shared; height follows the active tab (each tab at its
        // natural height — nothing stretched to match a taller one), and
        // the switch eases the panel to the new height under a short
        // crossfade.
        let stack = gtk::Stack::new();
        stack.add_css_class("mdash-stack");
        stack.set_hhomogeneous(true);
        stack.set_vhomogeneous(false);
        stack.set_interpolate_size(true);
        stack.set_transition_type(gtk::StackTransitionType::Crossfade);
        // Crossfade + height interpolation.
        stack.set_transition_duration(mshell_common::motion::MEDIUM_MS);

        let open = {
            let s = sender.clone();
            move |id: MenuId| s.input(DashboardInput::OpenMenu(id))
        };
        let (mut today, mut controls, mut system, mut tools) = (None, None, None, None);
        for cfg in &shown {
            let widget: gtk::Widget = match cfg.tab {
                DashboardTab::Today => {
                    let (s, s2) = (sender.clone(), sender.clone());
                    let t = TodayTab::new(
                        cfg,
                        move |e| s.input(DashboardInput::Media(e)),
                        move |e| s2.input(DashboardInput::Today(e)),
                        open.clone(),
                    );
                    let w = t.root.clone().into();
                    today = Some(t);
                    w
                }
                DashboardTab::Controls => {
                    let t = ControlsTab::new(cfg, live, open.clone());
                    let w = t.root.clone().into();
                    controls = Some(t);
                    w
                }
                DashboardTab::System => {
                    let t = SystemTab::new(cfg, open.clone());
                    let w = t.root.clone().into();
                    system = Some(t);
                    w
                }
                DashboardTab::Tools => {
                    let t = ToolsTab::new(open.clone());
                    let w = t.root.clone().into();
                    tools = Some(t);
                    w
                }
            };
            stack.add_named(&page(&widget), Some(cfg.tab.token()));
        }
        stack.set_visible_child_name(tabs[current].token());
        root.append(&stack);

        // Tab / Shift+Tab, 1–9, Ctrl+Tab / Ctrl+Shift+Tab. Capture phase,
        // so a focused button or tile can't swallow Tab; a focused text
        // entry keeps Tab and its digits (see `tab_state::key_action`).
        let keys = gtk::EventControllerKey::new();
        gtk::prelude::EventControllerExt::set_propagation_phase(
            &keys,
            gtk::PropagationPhase::Capture,
        );
        let s = sender.clone();
        let dash = root.clone();
        keys.connect_key_pressed(move |_, key, _, state| {
            let Some(window) = dash.root() else {
                return glib::Propagation::Proceed;
            };
            let focus = gtk::prelude::RootExt::focus(&window);
            let in_text = focus.as_ref().is_some_and(is_text_entry);
            match tab_state::key_action(key, state, in_text) {
                tab_state::KeyAction::Tab(k) => {
                    s.input(DashboardInput::Key(k));
                    glib::Propagation::Stop
                }
                tab_state::KeyAction::LeaveEntry => {
                    // Focus the dashboard's first control (the header):
                    // keys reach this controller again, Tab cycles tabs.
                    gtk::prelude::RootExt::set_focus(&window, None::<&gtk::Widget>);
                    dash.child_focus(gtk::DirectionType::TabForward);
                    glib::Propagation::Stop
                }
                tab_state::KeyAction::Pass => glib::Propagation::Proceed,
            }
        });
        root.add_controller(keys);
        // The dashboard itself takes the focus when it opens: without one
        // the keys go to the window only and never reach the controller.
        root.set_focusable(true);
        mshell_common::autofocus::mark(&root);

        let today_gate = RevealGate::new(false);
        let system_gate = RevealGate::new(false);
        let picked_player: Arc<std::sync::Mutex<Option<String>>> = Arc::default();

        let mut ai_poll = None;
        let mut sessions_poll = None;
        if live {
            spawn_live_feeds(&sender, &today_gate, &system_gate, &picked_player);
            // Both polls are shared with the bar's agents pill.
            let poll = crate::agents::USAGE_POLL.subscribe();
            let rx = poll.receiver();
            sender.command(move |out, shutdown| {
                shutdown
                    .register(async move {
                        let mut stream = Box::pin(watch_stream(rx));
                        while let Some(snap) = stream.next().await {
                            let Some(snap) = snap else { continue };
                            let (view, alert) = ai_view(&snap);
                            if out.send(DashboardCommand::Ai(view, alert)).is_err() {
                                break;
                            }
                        }
                    })
                    .drop_on_shutdown()
            });
            ai_poll = Some(poll);
            let poll = crate::agents::SESSIONS_POLL.subscribe();
            let rx = poll.receiver();
            sender.command(move |out, shutdown| {
                shutdown
                    .register(async move {
                        let mut stream = Box::pin(watch_stream(rx));
                        while let Some(snap) = stream.next().await {
                            let Some(snap) = snap else { continue };
                            let n = snap.count(crate::agents::sessions::SessionStatus::Waiting);
                            if out.send(DashboardCommand::Waiting(n)).is_err() {
                                break;
                            }
                        }
                    })
                    .drop_on_shutdown()
            });
            sessions_poll = Some(poll);
        }

        let model = DashboardModel {
            tabs,
            current,
            revealed: false,
            live,
            stack,
            segmented,
            header,
            strip,
            strip_state: StripState::default(),
            today,
            controls,
            system,
            _tools: tools,
            clock: None,
            ticks: 0,
            today_gate,
            system_gate,
            ai_poll,
            sessions_poll,
            player: None,
            picked_player,
            frozen_now: None,
        };
        model.refresh_header();
        model.refresh_timers();
        ComponentParts { model, widgets: () }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            DashboardInput::ParentRevealChanged(open) => {
                self.revealed = open;
                if open {
                    self.start_clock(&sender);
                    self.refresh_header();
                    self.refresh_strip();
                    if self.live {
                        let s = sender.clone();
                        relm4::spawn(async move {
                            if let Some(report) = crate::system_update::glance_report().await {
                                s.command_sender()
                                    .emit(DashboardCommand::Updates(updates_view(&report)));
                            }
                        });
                        sender.oneshot_command(async {
                            let low = tokio::task::spawn_blocking(crate::storage::low_mount)
                                .await
                                .ok()
                                .flatten();
                            DashboardCommand::LowDisk(low.map(|(mount, free, _)| (mount, free)))
                        });
                    }
                    if self.current_tab() == DashboardTab::Today {
                        self.refresh_today(&sender);
                    }
                } else {
                    self.stop_clock();
                }
                self.sync_gates();
            }
            DashboardInput::Select(i) => self.select(i, &sender),
            DashboardInput::Key(k) => {
                if let Some(i) = tab_state::apply_key(k, self.tabs.len(), self.current) {
                    self.select(i, &sender);
                }
            }
            DashboardInput::Request { tab, was_open } => {
                match tab_state::request(&self.tabs, self.current, tab, was_open) {
                    TabRequest::Show(i) => self.select(i, &sender),
                    TabRequest::Close => {
                        let _ = sender.output(DashboardOutput::CloseMenu);
                    }
                    TabRequest::Ignore => {}
                }
            }
            DashboardInput::Tick => {
                self.ticks = self.ticks.wrapping_add(1);
                self.refresh_header();
                if self.current_tab() == DashboardTab::Today {
                    self.refresh_timers();
                    if let Some(today) = &self.today {
                        today.calendar.tick(self.now());
                    }
                }
                if self.ticks.is_multiple_of(5) {
                    self.refresh_strip();
                }
            }
            DashboardInput::Header(HeaderEvent::Settings) => mshell_settings::open_settings(),
            DashboardInput::Header(HeaderEvent::Session(action)) => {
                // Close first so a lock screen / logout isn't drawn over
                // an open dashboard.
                let _ = sender.output(DashboardOutput::CloseMenu);
                if self.live {
                    glib::idle_add_local_once(move || run_session_action(action));
                }
            }
            DashboardInput::OpenMenu(id) => {
                let _ = sender.output(DashboardOutput::OpenMenu(id));
            }
            DashboardInput::Media(event) => self.media_event(event, &sender),
            DashboardInput::Today(TodayEvent::OpenCalendar) => {
                let _ = sender.output(DashboardOutput::OpenMenu(MenuId::Clock));
            }
            DashboardInput::Today(TodayEvent::OpenNotifications) => {
                let _ = sender.output(DashboardOutput::OpenMenu(MenuId::Notification));
            }
            DashboardInput::Today(TodayEvent::MarkAllRead) => {
                if self.live {
                    crate::notification_unread::mark_all_read();
                    self.refresh_strip();
                }
            }
            #[cfg(test)]
            DashboardInput::Fixture(f) => f.apply(self),
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            DashboardCommand::Events(events) => {
                if let Some(today) = &self.today {
                    today.calendar.set_events(events);
                }
            }
            DashboardCommand::WeatherChanged => {
                if let Some(today) = &self.today
                    && self.revealed
                {
                    apply_weather(today, self.now());
                }
            }
            DashboardCommand::Media(view, player) => {
                self.player = player;
                if let Some(today) = &self.today {
                    today.apply_media(&view);
                }
            }
            DashboardCommand::Updates(view) => {
                self.strip_state.updates = view.total;
                self.strip.apply(&self.strip_state);
                if let Some(system) = &self.system {
                    system.apply_updates(Some(&view));
                }
            }
            DashboardCommand::Ai(view, alert) => {
                self.strip_state.ai = alert;
                self.strip.apply(&self.strip_state);
                if let Some(system) = &self.system {
                    system.apply_ai(&view);
                }
            }
            DashboardCommand::Waiting(n) => {
                self.strip_state.waiting = n;
                self.strip.apply(&self.strip_state);
            }
            DashboardCommand::LowDisk(low) => {
                self.strip_state.disk = low;
                self.strip.apply(&self.strip_state);
            }
            DashboardCommand::Cpu(pct, freq, temp) => {
                if let Some(system) = &self.system {
                    system.apply_cpu(pct, freq);
                    system.apply_temp(temp);
                }
            }
            DashboardCommand::Memory(used, total, pct) => {
                if let Some(system) = &self.system {
                    system.apply_memory(used, total, pct);
                }
            }
            DashboardCommand::Net(rx, tx) => {
                if let Some(system) = &self.system {
                    system.apply_net(rx, tx);
                }
            }
            DashboardCommand::Disk(mount, used, total) => {
                if let Some(system) = &self.system {
                    system.apply_disk(&mount, used, total);
                }
            }
        }
    }
}

impl DashboardModel {
    fn media_event(&mut self, event: MediaEvent, sender: &ComponentSender<Self>) {
        if !self.live {
            return;
        }
        let player = self.player.clone();
        match event {
            MediaEvent::PlayPause | MediaEvent::Next | MediaEvent::Previous => {
                if let Some(p) = player {
                    mshell_services::tokio_rt_spawn(async move {
                        let _ = match event {
                            MediaEvent::Next => p.next().await,
                            MediaEvent::Previous => p.previous().await,
                            _ => p.play_pause().await,
                        };
                    });
                }
            }
            MediaEvent::SwitchPlayer(forward) => {
                let ids: Vec<String> = mshell_services::media_service()
                    .map(|m| {
                        m.players()
                            .into_iter()
                            .filter(|p| p.playback_state.get() != PlaybackState::Stopped)
                            .map(|p| p.id.bus_name().to_string())
                            .collect()
                    })
                    .unwrap_or_default();
                let current = self.player.as_ref().map(|p| p.id.bus_name().to_string());
                let at = current
                    .and_then(|c| ids.iter().position(|i| *i == c))
                    .unwrap_or(0);
                if !ids.is_empty() {
                    let next = tab_state::cycle(ids.len(), at, forward);
                    if let Ok(mut picked) = self.picked_player.lock() {
                        *picked = Some(ids[next].clone());
                    }
                }
            }
            MediaEvent::Resume => {
                mshell_services::tokio_rt_spawn(async move {
                    mshell_services::mtune::mtune_service()
                        .player
                        .play_pause()
                        .await;
                });
            }
            MediaEvent::PlayStation(key) => {
                mshell_services::tokio_rt_spawn(async move {
                    if let Err(e) = mshell_services::mtune::mtune_service()
                        .player
                        .play_radio_station(&key)
                        .await
                    {
                        tracing::warn!(error = %e, "mdash: couldn't start the station");
                    }
                });
            }
            MediaEvent::OpenMusic => {
                let _ = sender.output(DashboardOutput::OpenMenu(MenuId::Mtune));
            }
        }
    }
}

/// The feeds that run only while their tab is on screen.
fn spawn_live_feeds(
    sender: &ComponentSender<DashboardModel>,
    today_gate: &RevealGate,
    system_gate: &RevealGate,
    picked: &Arc<std::sync::Mutex<Option<String>>>,
) {
    mshell_utils::weather::spawn_weather_watcher(sender, || DashboardCommand::WeatherChanged);

    // Media: a 1 s pass while Today is on screen (position, track, state).
    let (gate, picked) = (today_gate.clone(), picked.clone());
    sender.command(move |out, shutdown| {
        shutdown
            .register(async move {
                loop {
                    gate.until_revealed().await;
                    let pick = picked.lock().ok().and_then(|p| p.clone());
                    let (view, player) = media_snapshot(pick).await;
                    if out.send(DashboardCommand::Media(view, player)).is_err() {
                        break;
                    }
                    gate.tick(Duration::from_secs(1)).await;
                }
            })
            .drop_on_shutdown()
    });

    // System: the shared sysinfo streams, subscribed only while System is
    // on screen (wayle polls only with a subscriber).
    let sensor = crate::bars::bar_widgets::sysstat::find_cpu_temp_sensor_pub();
    let gate = system_gate.clone();
    sender.command(move |out, shutdown| {
        shutdown
            .register(async move {
                gate.stream_while_revealed(
                    || mshell_services::sys_info_service().cpu.watch().boxed(),
                    |cpu| {
                        let temp = cpu.temperature_celsius.map(f64::from).or_else(|| {
                            sensor
                                .as_ref()
                                .and_then(crate::bars::bar_widgets::sysstat::read_temp_millideg_pub)
                                .map(|m| f64::from(m) / 1000.0)
                        });
                        let _ = out.send(DashboardCommand::Cpu(
                            f64::from(cpu.usage_percent),
                            Some(cpu.avg_frequency_mhz),
                            temp,
                        ));
                    },
                )
                .await;
            })
            .drop_on_shutdown()
    });
    let gate = system_gate.clone();
    sender.command(move |out, shutdown| {
        shutdown
            .register(async move {
                gate.stream_while_revealed(
                    || mshell_services::sys_info_service().memory.watch().boxed(),
                    |m| {
                        let _ = out.send(DashboardCommand::Memory(
                            m.used_bytes,
                            m.total_bytes,
                            f64::from(m.usage_percent),
                        ));
                    },
                )
                .await;
            })
            .drop_on_shutdown()
    });
    let gate = system_gate.clone();
    sender.command(move |out, shutdown| {
        shutdown
            .register(async move {
                gate.stream_while_revealed(
                    || mshell_services::sys_info_service().network.watch().boxed(),
                    |ifaces| {
                        // Physical links only: a tunnel's bytes also cross
                        // the link that carries it.
                        let (rx, tx) = ifaces
                            .iter()
                            .filter(|i| !mshell_utils::netstat::is_virtual(&i.interface))
                            .fold((0, 0), |(rx, tx), i| {
                                (rx + i.rx_bytes_per_sec, tx + i.tx_bytes_per_sec)
                            });
                        let _ = out.send(DashboardCommand::Net(rx, tx));
                    },
                )
                .await;
            })
            .drop_on_shutdown()
    });
    let gate = system_gate.clone();
    sender.command(move |out, shutdown| {
        shutdown
            .register(async move {
                gate.stream_while_revealed(
                    || mshell_services::sys_info_service().disks.watch().boxed(),
                    |disks| {
                        let root = disks
                            .iter()
                            .find(|d| d.mount_point == std::path::Path::new("/"))
                            .or_else(|| disks.iter().max_by_key(|d| d.total_bytes));
                        if let Some(d) = root {
                            let _ = out.send(DashboardCommand::Disk(
                                d.mount_point.display().to_string(),
                                d.used_bytes,
                                d.total_bytes,
                            ));
                        }
                    },
                )
                .await;
            })
            .drop_on_shutdown()
    });
}

impl Drop for DashboardModel {
    fn drop(&mut self) {
        self.stop_clock();
    }
}

impl std::fmt::Debug for DashboardModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DashboardModel")
            .field("tabs", &self.tabs)
            .field("current", &self.current)
            .finish()
    }
}

/// Test access for the render fixture.
#[cfg(test)]
impl DashboardModel {
    pub(crate) fn fixture_parts(
        &mut self,
    ) -> (
        Option<&TodayTab>,
        Option<&ControlsTab>,
        Option<&SystemTab>,
        &Strip,
        &mut StripState,
        &mut Option<NaiveDateTime>,
    ) {
        (
            self.today.as_ref(),
            self.controls.as_ref(),
            self.system.as_ref(),
            &self.strip,
            &mut self.strip_state,
            &mut self.frozen_now,
        )
    }

    pub(crate) fn fixture_refresh(&mut self) {
        self.refresh_header();
        self.refresh_timers();
        self.strip.apply(&self.strip_state);
    }

    pub(crate) fn stack(&self) -> &gtk::Stack {
        &self.stack
    }
}

#[cfg(test)]
mod tests {
    use super::{ai_view, default_route_in};
    use crate::agents::limits::{LimitWindow, PlanUsage, Provider, Severity, WindowKind};
    use crate::agents::{ProviderLimits, UsageSnapshot};

    fn w(kind: WindowKind, label: &str, percent: f64, resets_at: Option<i64>) -> LimitWindow {
        LimitWindow {
            kind,
            label: label.into(),
            percent,
            resets_at,
            period_ms: 0,
            severity: Severity::Normal,
        }
    }

    fn limits(provider: Provider, windows: Vec<LimitWindow>) -> ProviderLimits {
        ProviderLimits {
            provider,
            usage: Some(PlanUsage {
                provider,
                plan: String::new(),
                windows,
            }),
            error: None,
            fetched_at: Some(0),
        }
    }

    fn snapshot(claude: Vec<LimitWindow>, antigravity: Vec<LimitWindow>) -> UsageSnapshot {
        UsageSnapshot {
            claude: limits(Provider::Claude, claude),
            claude_label: None,
            others: Vec::new(),
            codex: None,
            antigravity: Some(limits(Provider::Antigravity, antigravity)),
            local: Default::default(),
            session_rate: None,
            now_ms: 0,
        }
    }

    #[test]
    fn the_ai_card_shows_the_limits_in_use_the_worst_first() {
        let snap = snapshot(
            vec![
                w(WindowKind::Session, "5-hour", 30.0, Some(1)),
                w(WindowKind::Weekly, "Weekly", 100.0, Some(1)),
            ],
            vec![
                w(WindowKind::Weekly, "Gemini · Weekly", 4.4, Some(1)),
                w(WindowKind::Session, "Gemini · 5-hour", 0.0, Some(1)),
            ],
        );
        let (view, alert) = ai_view(&snap);
        let got: Vec<_> = view.rows.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(got, ["Claude weekly", "Claude 5-hour"], "two at most");
        assert_eq!(view.rows[0].level, "danger");
        let alert = alert.expect("a used-up limit");
        assert!(alert.used_up);
        assert_eq!(alert.subject, "Claude weekly");
    }

    #[test]
    fn an_untouched_limit_has_no_row() {
        let snap = snapshot(
            vec![w(WindowKind::Session, "5-hour", 0.0, None)],
            vec![w(WindowKind::Weekly, "Gemini · Weekly", 4.4, Some(1))],
        );
        let (view, _) = ai_view(&snap);
        assert_eq!(view.rows.len(), 1);
        assert_eq!(view.rows[0].label, "Gemini · weekly");
    }

    #[test]
    fn calm_plans_raise_no_alert() {
        let snap = snapshot(
            vec![w(WindowKind::Session, "5-hour", 30.0, Some(1))],
            Vec::new(),
        );
        let (view, alert) = ai_view(&snap);
        assert!(view.verdict.is_some());
        assert_eq!(alert, None);
    }

    #[test]
    fn a_default_route_means_online() {
        let head = "Iface\tDestination\tGateway\n";
        assert!(!default_route_in(head));
        assert!(!default_route_in(&format!(
            "{head}wlan0\t0000A8C0\t00000000\n"
        )));
        assert!(default_route_in(&format!(
            "{head}usb0\t00000000\t0100A8C0\n"
        )));
    }
}
