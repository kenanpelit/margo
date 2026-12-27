//! Network Console menu widget — content surface for
//! `MenuType::Network`.
//!
//! Layout:
//!   * **Hero** — active-connection summary (icon + name +
//!     IP + connectivity badge).
//!   * **Controls** — Wi-Fi radio toggle Switch + Rescan button.
//!   * **Network list** — scrollable rows of scanned APs, each:
//!     signal-strength icon + SSID + lock glyph (if secured) +
//!     Connect / Connected button.
//!
//! Link / Wi-Fi state is read reactively from `network_service()`
//! (NetworkManager over D-Bus) — no polling. Actions are still
//! unprivileged `nmcli` invocations, but only on a user click:
//!   * `nmcli radio wifi on/off`
//!   * `nmcli device wifi rescan`
//!   * `nmcli device wifi connect <ssid>` (NM prompts via its
//!     own agent if the saved secret is missing — for the MVP
//!     we connect to already-known SSIDs; unknown-SSID password
//!     entry is a follow-up).
//!   * `nmcli connection down <name>` to disconnect.
//! After an action the D-Bus watchers refresh the panel — no
//! re-probe.
//!
//! **Speed test** card (`speed_test.rs`): on-demand Ookla/speedtest-cli
//! run with a live ring gauge, ping/jitter/loss and server/ISP.
//!
//! **Hotspot** section: a switch row that starts/stops a NetworkManager
//! access point (`mshell_utils::hotspot`, SSID/password from
//! `network.hotspot_*`) and, while it runs, the connected clients
//! (`iw station dump` + `ip neigh`). Probed on reveal and every
//! [`HOTSPOT_INTERVAL`] while the panel is visible — nmcli has no cheap
//! client-change signal, so this is the one polled part of the panel.
//!
//! **Share as QR**: a QR button in the header (while on Wi-Fi) and on the
//! Hotspot row expands an inline code a phone camera joins from (the
//! standard `WIFI:` payload, `menus::menu_widgets::qr::wifi_code`). The
//! code is the network password: it is read from NetworkManager only on
//! that click, never copied to the clipboard, and dropped when the panel
//! hides.

use super::speed_test::{SpeedTestInput, SpeedTestModel};
use crate::bars::bar_widgets::network::{
    LinkKind, NetworkState, SpeedSample, WifiNetwork, read_network_state, wifi_signal_icon,
};
use crate::common_widgets::qr_view::QrView;
use crate::menus::kit;
use crate::menus::menu_widgets::panel_header::PanelHeader;
use crate::menus::reveal_poll::RevealGate;
use mshell_common::WatcherToken;
use mshell_config::schema::menu_widgets::MenuWidget;
use mshell_utils::hotspot::{self, HotspotClient, HotspotStatus};
use mshell_utils::network::{
    spawn_available_wifi_networks_watcher, spawn_network_watcher, spawn_wifi_watcher,
    spawn_wired_watcher,
};
use relm4::gtk::glib;
use relm4::gtk::prelude::{
    AccessibleExtManual, BoxExt, ButtonExt, DrawingAreaExt, DrawingAreaExtManual, ListBoxRowExt,
    ObjectExt, OrientableExt, WidgetExt,
};
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use tracing::warn;

/// Rolling traffic-history window length (samples). At the 2 s poll
/// cadence below that's ~2 minutes of history.
const HISTORY_LEN: usize = 60;
/// Poll cadence for the `/proc/net/dev` throughput sampler.
const SPEED_INTERVAL: Duration = Duration::from_secs(2);
/// Bytes/s below which a direction reads as idle (dims its label).
const IDLE_THRESHOLD: u64 = 3000;
/// Hotspot status / client-list poll cadence while the panel is visible.
const HOTSPOT_INTERVAL: Duration = Duration::from_secs(5);

pub(crate) struct NetworkMenuWidgetModel {
    state: NetworkState,
    header: PanelHeader,
    wifi_switch: gtk::Switch,
    wifi_switch_signal: glib::SignalHandlerId,
    network_list: gtk::ListBox,
    wifi_watcher_token: WatcherToken,
    wired_watcher_token: WatcherToken,
    // ── Traffic graphs (network-indicator port) ──
    rx_area: gtk::DrawingArea,
    tx_area: gtk::DrawingArea,
    rx_speed_label: gtk::Label,
    tx_speed_label: gtk::Label,
    rx_peak_label: gtk::Label,
    tx_peak_label: gtk::Label,
    rx_hist: Rc<RefCell<Vec<f64>>>,
    tx_hist: Rc<RefCell<Vec<f64>>>,
    /// `true` once the throughput sampler has been spawned (first reveal).
    poll_started: bool,
    /// Shared with the sampler; gates the `/proc/net/dev` read so it
    /// only samples while the panel is visible.
    visible: RevealGate,
    // ── Hotspot ──
    hotspot: HotspotStatus,
    /// A start/stop is in flight (nmcli can take seconds to bring up an AP).
    hotspot_busy: bool,
    hotspot_switch: gtk::Switch,
    hotspot_switch_signal: glib::SignalHandlerId,
    hotspot_subtitle: gtk::Label,
    hotspot_clients: gtk::ListBox,
    hotspot_share_btn: gtk::Button,
    // ── Share as QR (Wi-Fi under the header, hotspot under its row) ──
    wifi_share_btn: gtk::Button,
    wifi_share: Share,
    hotspot_share: Share,
    // ── Speed test card (child component) ──
    speed_test: Controller<SpeedTestModel>,
}

impl std::fmt::Debug for NetworkMenuWidgetModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NetworkMenuWidgetModel")
            .field("state", &self.state)
            .finish()
    }
}

/// One inline QR share: its revealer + code, and the generation that
/// drops a late answer after the user collapsed it.
struct Share {
    revealer: gtk::Revealer,
    view: QrView,
    generation: u64,
}

impl Share {
    fn new() -> Self {
        let view = QrView::new();
        view.root().add_css_class("network-share");
        let revealer = gtk::Revealer::builder()
            .transition_type(gtk::RevealerTransitionType::SlideDown)
            .reveal_child(false)
            .child(view.root())
            .build();
        kit::closed_revealer(&revealer);
        Self {
            revealer,
            view,
            generation: 0,
        }
    }

    fn is_open(&self) -> bool {
        self.revealer.reveals_child()
    }

    /// Collapse and forget the code (it is the network password).
    fn close(&mut self) {
        self.generation += 1;
        kit::reveal(&self.revealer, false);
        self.view.clear();
    }
}

#[derive(Debug)]
pub(crate) enum NetworkMenuWidgetInput {
    SetWifiEnabled(bool),
    Rescan,
    /// Run the home-network login reconcile now (Wi-Fi up + Mullvad + Blocky).
    ConnectHomeNetwork,
    Connect(String),
    Disconnect,
    /// Sent by the host menu on show/hide. The 2 s `/proc/net/dev`
    /// throughput sampler is started lazily on first reveal and skips
    /// its read while hidden, so a menu the user never opens does no
    /// per-second traffic sampling. (The D-Bus state watchers stay
    /// live — they are event-driven, not polled.)
    ParentRevealChanged(bool),
    /// Hotspot switch flipped by the user.
    SetHotspot(bool),
    /// Show / hide the QR code of the current Wi-Fi (`false`) or of the
    /// hotspot (`true`).
    ToggleShare(bool),
}

#[derive(Debug)]
pub(crate) enum NetworkMenuWidgetOutput {}

pub(crate) struct NetworkMenuWidgetInit {}

#[derive(Debug)]
pub(crate) enum NetworkMenuWidgetCommandOutput {
    /// Link / Wi-Fi / AP state changed (a D-Bus watcher fired).
    NetworkChanged,
    /// The Wi-Fi device was (un)plugged — re-arm its sub-watchers.
    WifiChanged,
    /// The wired device was (un)plugged — re-arm its sub-watcher.
    WiredChanged,
    /// A fresh `/proc/net/dev` throughput sample (down/up bytes/s).
    SpeedTick(SpeedSample),
    /// Fresh hotspot status. `true` = the probe that follows the user's
    /// start/stop (clears the busy state, success or not); `false` = a poll.
    Hotspot(HotspotStatus, bool),
    /// `(hotspot, generation, code + caption | why not)` for a share.
    Shared(
        bool,
        u64,
        Result<(mshell_utils::qr::QrMatrix, String), String>,
    ),
}

#[relm4::component(pub(crate))]
impl Component for NetworkMenuWidgetModel {
    type CommandOutput = NetworkMenuWidgetCommandOutput;
    type Input = NetworkMenuWidgetInput;
    type Output = NetworkMenuWidgetOutput;
    type Init = NetworkMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: kit::GAP,

            #[local_ref]
            header_root -> gtk::Box {},
            #[local_ref]
            wifi_share_revealer -> gtk::Revealer {},

            gtk::Box {
                set_css_classes: &kit::LIST,
                set_orientation: gtk::Orientation::Vertical,

                #[template]
                kit::Row {
                    #[template_child]
                    icon { set_icon_name: Some("network-wireless-symbolic") },
                    #[template_child]
                    title { set_label: "Wi-Fi" },
                    #[local_ref]
                    wifi_switch_widget -> gtk::Switch {
                        set_valign: gtk::Align::Center,
                    },
                },

                #[name = "hotspot_row"]
                #[template]
                kit::Row {
                    #[template_child]
                    icon { set_icon_name: Some("network-wireless-hotspot-symbolic") },
                    #[template_child]
                    title { set_label: "Hotspot" },
                    #[local_ref]
                    hotspot_share_btn_widget -> gtk::Button {
                        add_css_class: "ok-icon-button",
                        set_valign: gtk::Align::Center,
                        set_icon_name: "screenshot-qr-symbolic",
                        set_tooltip_text: Some("Show a QR code a phone can join the hotspot from"),
                        update_property: &[gtk::accessible::Property::Label("Share the hotspot as a QR code")],
                        set_visible: false,
                        connect_clicked => NetworkMenuWidgetInput::ToggleShare(true),
                    },
                    #[local_ref]
                    hotspot_switch_widget -> gtk::Switch {
                        set_valign: gtk::Align::Center,
                        set_tooltip_text: Some("Share this machine's connection over Wi-Fi (Settings → Network)"),
                    },
                },
            },
            #[local_ref]
            hotspot_share_revealer -> gtk::Revealer {},
            #[local_ref]
            hotspot_clients_widget -> gtk::ListBox {
                set_css_classes: &kit::LIST,
                set_selection_mode: gtk::SelectionMode::None,
                set_visible: false,
            },

            #[template]
            kit::Section { set_label: "Networks" },
            #[name = "fill_list"]
            gtk::ScrolledWindow {
                set_min_content_height: 0,
                set_max_content_height: 420,
                set_hscrollbar_policy: gtk::PolicyType::Never,
                set_propagate_natural_height: true,

                #[local_ref]
                network_list_widget -> gtk::ListBox {
                    set_css_classes: &kit::LIST,
                    set_selection_mode: gtk::SelectionMode::None,
                },
            },

            #[template]
            kit::Section { set_label: "Activity" },
            gtk::Box {
                add_css_class: "ok-card",
                set_orientation: gtk::Orientation::Horizontal,
                set_homogeneous: true,
                set_spacing: 16,

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 4,
                    gtk::Box {
                        set_spacing: 8,
                        gtk::Image {
                            add_css_class: "network-rx",
                            set_icon_name: Some("go-down-symbolic"),
                            set_tooltip_text: Some("Download"),
                        },
                        #[local_ref]
                        rx_speed_label_widget -> gtk::Label {
                            add_css_class: "network-speed",
                            set_hexpand: true,
                            set_xalign: 0.0,
                        },
                        #[local_ref]
                        rx_peak_label_widget -> gtk::Label {
                            add_css_class: "ok-row-detail",
                        },
                    },
                    #[local_ref]
                    rx_area_widget -> gtk::DrawingArea {
                        add_css_class: "network-rx",
                        set_hexpand: true,
                        set_content_height: 48,
                    },
                },
                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 4,
                    gtk::Box {
                        set_spacing: 8,
                        gtk::Image {
                            add_css_class: "network-tx",
                            set_icon_name: Some("go-up-symbolic"),
                            set_tooltip_text: Some("Upload"),
                        },
                        #[local_ref]
                        tx_speed_label_widget -> gtk::Label {
                            add_css_class: "network-speed",
                            set_hexpand: true,
                            set_xalign: 0.0,
                        },
                        #[local_ref]
                        tx_peak_label_widget -> gtk::Label {
                            add_css_class: "ok-row-detail",
                        },
                    },
                    #[local_ref]
                    tx_area_widget -> gtk::DrawingArea {
                        add_css_class: "network-tx",
                        set_hexpand: true,
                        set_content_height: 48,
                    },
                },
            },

            // Speed test (on demand; Ookla / speedtest-cli).
            #[local_ref]
            speed_test_widget -> gtk::Box {},

            gtk::Box {
                set_spacing: kit::TILE_GAP,
                set_homogeneous: true,

                gtk::Button {
                    set_css_classes: &["ok-button-surface", "ok-button-cell"],
                    set_label: "Disconnect",
                    connect_clicked => NetworkMenuWidgetInput::Disconnect,
                },
                gtk::Button {
                    set_css_classes: &["ok-button-surface", "ok-button-cell"],
                    set_label: "Home VPN",
                    set_tooltip_text: Some("Bring up the saved Wi-Fi + connect Mullvad (Settings → Network)"),
                    connect_clicked => NetworkMenuWidgetInput::ConnectHomeNetwork,
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let wifi_share_btn = kit::header_button(
            "screenshot-qr-symbolic",
            "Show a QR code a phone can join this Wi-Fi from",
        );
        wifi_share_btn.set_visible(false);
        let s = sender.clone();
        wifi_share_btn
            .connect_clicked(move |_| s.input(NetworkMenuWidgetInput::ToggleShare(false)));
        let s = sender.clone();
        let header = PanelHeader::new("network-wired-symbolic", MenuWidget::Network.display_name())
            .tool(&wifi_share_btn)
            .refresh("Rescan Wi-Fi networks", move || {
                s.input(NetworkMenuWidgetInput::Rescan)
            });
        let header_root = header.root().clone();
        let wifi_switch_widget = gtk::Switch::new();
        let network_list_widget = gtk::ListBox::new();
        let speed_test = SpeedTestModel::builder().launch(()).detach();
        let speed_test_widget = speed_test.widget().clone();
        let hotspot_switch_widget = gtk::Switch::new();
        let hotspot_clients_widget = gtk::ListBox::new();
        let hotspot_share_btn_widget = gtk::Button::new();
        let wifi_share = Share::new();
        let hotspot_share = Share::new();
        let wifi_share_revealer = wifi_share.revealer.clone();
        let hotspot_share_revealer = hotspot_share.revealer.clone();
        let hotspot_sender = sender.clone();
        let hotspot_switch_signal = hotspot_switch_widget.connect_state_set(move |_, want_on| {
            hotspot_sender.input(NetworkMenuWidgetInput::SetHotspot(want_on));
            glib::Propagation::Stop
        });

        // Traffic graphs + live-speed labels.
        let rx_speed_label_widget = gtk::Label::new(Some("0 B/s"));
        let tx_speed_label_widget = gtk::Label::new(Some("0 B/s"));
        let rx_peak_label_widget = gtk::Label::new(None);
        let tx_peak_label_widget = gtk::Label::new(None);
        let rx_area_widget = gtk::DrawingArea::new();
        let tx_area_widget = gtk::DrawingArea::new();
        let rx_hist: Rc<RefCell<Vec<f64>>> = Rc::new(RefCell::new(Vec::new()));
        let tx_hist: Rc<RefCell<Vec<f64>>> = Rc::new(RefCell::new(Vec::new()));
        {
            let h = rx_hist.clone();
            rx_area_widget.set_draw_func(move |a, cr, w, ht| draw_graph(a, cr, w, ht, &h.borrow()));
        }
        {
            let h = tx_hist.clone();
            tx_area_widget.set_draw_func(move |a, cr, w, ht| draw_graph(a, cr, w, ht, &h.borrow()));
        }

        // The `/proc/net/dev` throughput sampler is started lazily on
        // first reveal — see `ParentRevealChanged` — so a menu the user
        // never opens does no per-second traffic sampling.

        let toggle_sender = sender.clone();
        let wifi_switch_signal = wifi_switch_widget.connect_state_set(move |_, want_on| {
            toggle_sender.input(NetworkMenuWidgetInput::SetWifiEnabled(want_on));
            glib::Propagation::Stop
        });

        // Reactive — NetworkManager over D-Bus, no polling.
        spawn_network_watcher(
            &sender,
            || NetworkMenuWidgetCommandOutput::NetworkChanged,
            || NetworkMenuWidgetCommandOutput::WifiChanged,
            || NetworkMenuWidgetCommandOutput::WiredChanged,
        );

        let mut model = NetworkMenuWidgetModel {
            state: read_network_state(),
            header,
            wifi_switch: wifi_switch_widget.clone(),
            wifi_switch_signal,
            network_list: network_list_widget.clone(),
            wifi_watcher_token: WatcherToken::new(),
            wired_watcher_token: WatcherToken::new(),
            rx_area: rx_area_widget.clone(),
            tx_area: tx_area_widget.clone(),
            rx_speed_label: rx_speed_label_widget.clone(),
            tx_speed_label: tx_speed_label_widget.clone(),
            rx_peak_label: rx_peak_label_widget.clone(),
            tx_peak_label: tx_peak_label_widget.clone(),
            rx_hist,
            tx_hist,
            poll_started: false,
            visible: RevealGate::new(false),
            hotspot: HotspotStatus::default(),
            hotspot_busy: false,
            hotspot_switch: hotspot_switch_widget.clone(),
            hotspot_switch_signal,
            hotspot_subtitle: gtk::Label::default(),
            hotspot_clients: hotspot_clients_widget.clone(),
            hotspot_share_btn: hotspot_share_btn_widget.clone(),
            wifi_share_btn,
            wifi_share,
            hotspot_share,
            speed_test,
        };
        arm_wifi_watchers(&sender, &mut model.wifi_watcher_token);
        arm_wired_watcher(&sender, &mut model.wired_watcher_token);

        let widgets = view_output!();
        model.hotspot_subtitle = widgets.hotspot_row.detail.clone();
        crate::menus::list_fit::mark_menu_list(&widgets.fill_list, 420);
        sync_view(&model, &sender);
        sync_hotspot(&model);

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            NetworkMenuWidgetInput::SetWifiEnabled(on) => {
                let arg = if on { "on" } else { "off" };
                run_nmcli(
                    vec!["radio".into(), "wifi".into(), arg.into()],
                    sender.clone(),
                );
            }
            NetworkMenuWidgetInput::Rescan => {
                run_nmcli(
                    vec!["device".into(), "wifi".into(), "rescan".into()],
                    sender.clone(),
                );
            }
            NetworkMenuWidgetInput::ConnectHomeNetwork => {
                mshell_services::login_net::run_now();
            }
            NetworkMenuWidgetInput::Connect(ssid) => {
                run_nmcli(
                    vec!["device".into(), "wifi".into(), "connect".into(), ssid],
                    sender.clone(),
                );
            }
            NetworkMenuWidgetInput::Disconnect => {
                let name = self.state.active_name.clone();
                if !name.is_empty() {
                    run_nmcli(
                        vec!["connection".into(), "down".into(), name],
                        sender.clone(),
                    );
                }
            }
            NetworkMenuWidgetInput::ParentRevealChanged(visible) => {
                self.visible.set(visible);
                if !visible {
                    // Off screen: no password code left behind.
                    self.wifi_share.close();
                    self.hotspot_share.close();
                }
                self.speed_test
                    .emit(SpeedTestInput::ParentRevealChanged(visible));
                if visible && !self.poll_started {
                    self.poll_started = true;
                    start_speed_sampler(&sender, self.visible.clone());
                    start_hotspot_poller(&sender, self.visible.clone());
                }
            }
            NetworkMenuWidgetInput::ToggleShare(hotspot) => {
                let share = if hotspot {
                    &mut self.hotspot_share
                } else {
                    &mut self.wifi_share
                };
                if share.is_open() {
                    share.close();
                    return;
                }
                share.generation += 1;
                share
                    .view
                    .message("Reading the network from NetworkManager…", false);
                kit::reveal(&share.revealer, true);
                let generation = share.generation;
                sender.oneshot_command(async move {
                    NetworkMenuWidgetCommandOutput::Shared(
                        hotspot,
                        generation,
                        crate::menus::menu_widgets::qr::wifi_code(hotspot).await,
                    )
                });
            }
            NetworkMenuWidgetInput::SetHotspot(on) => {
                if self.hotspot_busy || on == self.hotspot.is_active() {
                    sync_hotspot(self);
                    return;
                }
                self.hotspot_busy = true;
                sync_hotspot(self);
                let active = self.hotspot.active.clone();
                let iface = self.hotspot.wifi_interface.clone();
                sender.oneshot_command(async move {
                    let _ = hotspot::toggle(active, iface).await;
                    NetworkMenuWidgetCommandOutput::Hotspot(
                        hotspot::probe(&hotspot::configured_interface()).await,
                        true,
                    )
                });
            }
        }
    }

    fn update_cmd_with_view(
        &mut self,
        _widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            NetworkMenuWidgetCommandOutput::NetworkChanged => {}
            NetworkMenuWidgetCommandOutput::WifiChanged => {
                arm_wifi_watchers(&sender, &mut self.wifi_watcher_token);
            }
            NetworkMenuWidgetCommandOutput::WiredChanged => {
                arm_wired_watcher(&sender, &mut self.wired_watcher_token);
            }
            NetworkMenuWidgetCommandOutput::SpeedTick(sample) => {
                // Throughput updates are frequent and unrelated to the
                // NM state — repaint just the graphs + labels, never
                // the (expensive) AP-list rebuild below.
                push_capped(&self.rx_hist, sample.down_bps as f64);
                push_capped(&self.tx_hist, sample.up_bps as f64);
                self.rx_speed_label
                    .set_label(&mshell_utils::units::rate(sample.down_bps as f64));
                self.tx_speed_label
                    .set_label(&mshell_utils::units::rate(sample.up_bps as f64));
                set_idle(&self.rx_speed_label, sample.down_bps);
                set_idle(&self.tx_speed_label, sample.up_bps);
                self.rx_peak_label.set_label(&peak_text(&self.rx_hist));
                self.tx_peak_label.set_label(&peak_text(&self.tx_hist));
                self.rx_area.queue_draw();
                self.tx_area.queue_draw();
                return;
            }
            NetworkMenuWidgetCommandOutput::Shared(hotspot, generation, result) => {
                let share = if hotspot {
                    &self.hotspot_share
                } else {
                    &self.wifi_share
                };
                if generation == share.generation && share.is_open() {
                    match result {
                        Ok((matrix, caption)) => share.view.show(matrix, &caption),
                        Err(e) => share.view.message(&e, true),
                    }
                }
                return;
            }
            NetworkMenuWidgetCommandOutput::Hotspot(status, from_action) => {
                // A poll landing mid start/stop would flip the switch back
                // before nmcli finished: ignore polls while busy; only the
                // action's own probe clears the busy state.
                if self.hotspot_busy && !from_action {
                    return;
                }
                self.hotspot_busy = false;
                self.hotspot = status;
                sync_hotspot(self);
                return;
            }
        }
        let state = read_network_state();
        if self.state != state {
            // Left the network the code was for: drop it.
            if state.active_kind != LinkKind::Wifi || state.active_name != self.state.active_name {
                self.wifi_share.close();
            }
            self.state = state;
            sync_view(self, &sender);
        }
    }
}

/// Arm (or re-arm) the Wi-Fi device sub-watchers — enabled /
/// connectivity / ssid / strength plus the scanned-AP list.
/// The top-level `spawn_network_watcher` only re-fires on
/// hot-plug, so this picks up everything in between.
/// Spawn the `/proc/net/dev` throughput sampler. Started lazily on
/// first reveal; while the panel is hidden it arms no timer, and a
/// reveal re-reads its baseline, so re-revealing warms up cleanly over one
/// interval instead of emitting a bogus accumulated-bytes spike.
fn start_speed_sampler(sender: &ComponentSender<NetworkMenuWidgetModel>, visible: RevealGate) {
    sender.command(move |out, shutdown| async move {
        let shutdown_fut = shutdown.wait();
        tokio::pin!(shutdown_fut);
        // Read the baseline immediately (we only start when revealed) so
        // the first delta lands after one interval, not two.
        let mut prev: Option<(u64, u64)> = if visible.is_revealed() {
            Some(mshell_utils::netstat::read_physical_totals())
        } else {
            None
        };
        loop {
            // No timer while hidden.
            let resumed = tokio::select! {
                () = &mut shutdown_fut => break,
                r = visible.tick(SPEED_INTERVAL) => r,
            };
            if resumed {
                // Drop the baseline so the first sample after the reveal
                // measures a fresh 2 s window, not the whole hidden period.
                prev = None;
            }
            let cur = mshell_utils::netstat::read_physical_totals();
            if let Some(p) = prev {
                let secs = SPEED_INTERVAL.as_secs().max(1);
                let down = cur.0.saturating_sub(p.0) / secs;
                let up = cur.1.saturating_sub(p.1) / secs;
                let _ = out.send(NetworkMenuWidgetCommandOutput::SpeedTick(SpeedSample {
                    down_bps: down,
                    up_bps: up,
                }));
            }
            prev = Some(cur);
        }
    });
}

/// Poll the hotspot state while the panel is visible: immediately on the
/// first reveal, then every [`HOTSPOT_INTERVAL`].
fn start_hotspot_poller(sender: &ComponentSender<NetworkMenuWidgetModel>, visible: RevealGate) {
    sender.command(move |out, shutdown| async move {
        let shutdown_fut = shutdown.wait();
        tokio::pin!(shutdown_fut);
        let mut first = true;
        loop {
            // No timer while hidden; a reveal re-probes at once.
            if !first {
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    _ = visible.tick(HOTSPOT_INTERVAL) => {}
                }
            }
            first = false;
            let status = hotspot::probe(&hotspot::configured_interface()).await;
            let _ = out.send(NetworkMenuWidgetCommandOutput::Hotspot(status, false));
        }
    });
}

/// Render the hotspot section from `model.hotspot`.
fn sync_hotspot(model: &NetworkMenuWidgetModel) {
    let st = &model.hotspot;
    let subtitle = if model.hotspot_busy {
        "Working…".to_string()
    } else if !st.available {
        "NetworkManager (nmcli) not available".to_string()
    } else if let Some(a) = &st.active {
        let mut line = format!("{} · {}", a.ssid, st.subtitle());
        if !a.address.is_empty() {
            line.push_str(" · ");
            line.push_str(a.address.split('/').next().unwrap_or_default());
        }
        line
    } else {
        st.subtitle()
    };
    model.hotspot_subtitle.set_label(&subtitle);

    let on = st.is_active();
    let sw = &model.hotspot_switch;
    sw.block_signal(&model.hotspot_switch_signal);
    sw.set_state(on);
    sw.set_active(on);
    sw.unblock_signal(&model.hotspot_switch_signal);
    sw.set_sensitive(st.available && !model.hotspot_busy && (on || st.wifi_interface.is_some()));
    // The code needs a hotspot profile; one exists once it ran (or its
    // password was set), so offer it whenever NetworkManager is there.
    model.hotspot_share_btn.set_visible(st.available);

    let list = &model.hotspot_clients;
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
    list.set_visible(on);
    if on {
        if st.clients.is_empty() {
            list.append(&placeholder_row("No devices connected yet"));
        }
        for c in &st.clients {
            list.append(&make_client_row(c));
        }
    }
}

fn make_client_row(c: &HotspotClient) -> gtk::ListBoxRow {
    let row = gtk::ListBoxRow::new();
    row.set_activatable(false);
    row.set_selectable(false);
    let content = kit::row(
        "network-wireless-symbolic",
        &hotspot::client_title(c),
        &hotspot::client_detail(c),
    );
    row.set_child(Some(content.as_ref()));
    row
}

fn arm_wifi_watchers(sender: &ComponentSender<NetworkMenuWidgetModel>, token: &mut WatcherToken) {
    let t = token.reset();
    spawn_wifi_watcher(sender, t.clone(), || {
        NetworkMenuWidgetCommandOutput::NetworkChanged
    });
    spawn_available_wifi_networks_watcher(sender, t, || {
        NetworkMenuWidgetCommandOutput::NetworkChanged
    });
}

fn arm_wired_watcher(sender: &ComponentSender<NetworkMenuWidgetModel>, token: &mut WatcherToken) {
    let t = token.reset();
    spawn_wired_watcher(sender, t, || NetworkMenuWidgetCommandOutput::NetworkChanged);
}

/// Run `nmcli <args…>` once, on a user action. The panel
/// refresh comes from the D-Bus watchers picking up the
/// NetworkManager state change — no re-probe here.
fn run_nmcli(args: Vec<String>, _sender: ComponentSender<NetworkMenuWidgetModel>) {
    tokio::spawn(async move {
        match tokio::process::Command::new("nmcli")
            .args(&args)
            .status()
            .await
        {
            Ok(s) if s.success() => {}
            Ok(s) => warn!(?s, ?args, "nmcli action returned non-zero"),
            Err(e) => warn!(error = %e, ?args, "nmcli spawn failed"),
        }
    });
}

fn sync_view(model: &NetworkMenuWidgetModel, sender: &ComponentSender<NetworkMenuWidgetModel>) {
    let s = &model.state;

    let name = |fallback: &str| {
        if s.active_name.is_empty() {
            fallback.to_string()
        } else {
            s.active_name.clone()
        }
    };
    let (icon, status) = match s.active_kind {
        LinkKind::Wifi => (
            wifi_signal_icon(s.active_signal),
            format!("{} · {}% signal", name("Wi-Fi"), s.active_signal),
        ),
        LinkKind::Wired => ("network-wired-symbolic", name("Wired")),
        LinkKind::None if s.wifi_enabled => (
            "network-wireless-offline-symbolic",
            "Not connected".to_string(),
        ),
        LinkKind::None => (
            "network-wireless-disabled-symbolic",
            "Not connected · Wi-Fi is off".to_string(),
        ),
    };
    model
        .wifi_share_btn
        .set_visible(s.active_kind == LinkKind::Wifi);
    model.header.icon().set_icon_name(Some(icon));
    model.header.subtitle().set_label(&status);

    let (text, tone) = match s.connectivity.as_str() {
        "full" => ("Online", kit::Tone::On),
        "limited" | "portal" => ("Limited", kit::Tone::Warn),
        "none" => ("Offline", kit::Tone::Danger),
        other => (other, kit::Tone::Quiet),
    };
    kit::set_badge(model.header.meta(), text, tone);

    // Wi-Fi switch — block our own handler during the
    // programmatic set so it doesn't loop back into a radio
    // toggle.
    if model.wifi_switch.state() != s.wifi_enabled {
        model.wifi_switch.block_signal(&model.wifi_switch_signal);
        model.wifi_switch.set_state(s.wifi_enabled);
        model.wifi_switch.set_active(s.wifi_enabled);
        model.wifi_switch.unblock_signal(&model.wifi_switch_signal);
    }

    // Network list.
    while let Some(child) = model.network_list.first_child() {
        model.network_list.remove(&child);
    }
    if !s.available {
        model
            .network_list
            .append(&placeholder_row("NetworkManager not available"));
    } else if !s.wifi_enabled {
        model.network_list.append(&placeholder_row("Wi-Fi is off"));
    } else if s.networks.is_empty() {
        model
            .network_list
            .append(&placeholder_row("No networks found. Rescan to look again."));
    } else {
        for net in &s.networks {
            model.network_list.append(&make_network_row(net, sender));
        }
    }
}

fn placeholder_row(text: &str) -> gtk::ListBoxRow {
    let row = gtk::ListBoxRow::new();
    row.set_activatable(false);
    row.set_selectable(false);
    row.set_child(Some(&kit::note(text)));
    row
}

fn make_network_row(
    net: &WifiNetwork,
    sender: &ComponentSender<NetworkMenuWidgetModel>,
) -> gtk::ListBoxRow {
    let row = gtk::ListBoxRow::new();
    row.set_activatable(false);
    row.set_selectable(false);
    let content = kit::row(
        wifi_signal_icon(net.signal),
        &net.ssid,
        &format!(
            "{}% · {}",
            net.signal,
            if net.secured { "secured" } else { "open" }
        ),
    );
    if !net.in_use {
        let connect = gtk::Button::with_label("Connect");
        connect.set_css_classes(&["ok-button-surface", "ok-button-small"]);
        connect.set_valign(gtk::Align::Center);
        let ssid = net.ssid.clone();
        let s = sender.clone();
        connect.connect_clicked(move |_| {
            s.input(NetworkMenuWidgetInput::Connect(ssid.clone()));
        });
        content.append(&connect);
    }
    kit::mark_active(&row, &content, net.in_use);
    row.set_child(Some(content.as_ref()));
    row
}

// ── Traffic-graph helpers (network-indicator port) ──────────────

/// Append a sample to a rolling history, capped at [`HISTORY_LEN`].
pub(crate) fn push_capped(hist: &Rc<RefCell<Vec<f64>>>, value: f64) {
    let mut h = hist.borrow_mut();
    h.push(value);
    let len = h.len();
    if len > HISTORY_LEN {
        h.drain(0..len - HISTORY_LEN);
    }
}

/// "peak X/s" label text from a history window (empty while warming
/// up so the row stays clean).
pub(crate) fn peak_text(hist: &Rc<RefCell<Vec<f64>>>) -> String {
    let peak = hist.borrow().iter().copied().fold(0.0_f64, f64::max);
    if peak < 1.0 {
        String::new()
    } else {
        format!("peak {}", mshell_utils::units::rate(peak))
    }
}

/// Dim a speed label when its direction is idle (below threshold).
pub(crate) fn set_idle(label: &gtk::Label, bps: u64) {
    if bps >= IDLE_THRESHOLD {
        label.remove_css_class("idle");
    } else {
        label.add_css_class("idle");
    }
}

/// Draw a smooth filled history sparkline. The accent colour comes
/// from the area's resolved CSS `color` (`.network-rx` / `.network-tx`
/// in SCSS), so it tracks the matugen theme automatically. The line is
/// a Catmull-Rom spline, the fill an accent→transparent gradient.
/// Auto-scales to the window's peak.
pub(crate) fn draw_graph(
    area: &gtk::DrawingArea,
    cr: &gtk::cairo::Context,
    w: i32,
    h: i32,
    hist: &[f64],
) {
    use gtk::cairo::{LineCap, LineJoin, LinearGradient};

    let (w, h) = (w as f64, h as f64);
    let c = area.color();
    let (r, g, b) = (c.red() as f64, c.green() as f64, c.blue() as f64);

    // Faint baseline gridlines at 1/3 + 2/3 height.
    cr.set_line_width(1.0);
    cr.set_source_rgba(r, g, b, 0.08);
    for frac in [0.33_f64, 0.66] {
        let y = h * (1.0 - frac);
        cr.move_to(0.0, y);
        cr.line_to(w, y);
        let _ = cr.stroke();
    }

    if hist.len() < 2 {
        return;
    }
    let max = hist.iter().copied().fold(1.0_f64, f64::max);
    let n = hist.len();
    let step = w / (n as f64 - 1.0);
    // Leave 2 px headroom top + bottom so the stroke + end dot aren't
    // clipped at the peak / baseline.
    let pts: Vec<(f64, f64)> = hist
        .iter()
        .enumerate()
        .map(|(i, v)| (i as f64 * step, h - 2.0 - (v / max) * (h - 4.0)))
        .collect();

    // Gradient-filled area under the smooth curve.
    smooth_path(cr, &pts);
    cr.line_to(w, h);
    cr.line_to(0.0, h);
    cr.close_path();
    let grad = LinearGradient::new(0.0, 0.0, 0.0, h);
    grad.add_color_stop_rgba(0.0, r, g, b, 0.32);
    grad.add_color_stop_rgba(1.0, r, g, b, 0.0);
    let _ = cr.set_source(&grad);
    let _ = cr.fill();

    // Stroke the curve on top, rounded.
    cr.set_line_width(2.0);
    cr.set_line_cap(LineCap::Round);
    cr.set_line_join(LineJoin::Round);
    cr.set_source_rgba(r, g, b, 0.95);
    smooth_path(cr, &pts);
    let _ = cr.stroke();

    // "Now" dot at the leading (right-most) sample.
    if let Some(&(x, y)) = pts.last() {
        cr.set_source_rgba(r, g, b, 1.0);
        cr.arc(x, y, 2.5, 0.0, std::f64::consts::TAU);
        let _ = cr.fill();
    }
}

/// Emit a Catmull-Rom spline through `pts` as cairo `curve_to`s
/// (move_to first point, then one cubic per segment). Endpoints are
/// clamped so the curve starts/ends exactly on the data.
pub(crate) fn smooth_path(cr: &gtk::cairo::Context, pts: &[(f64, f64)]) {
    let n = pts.len();
    cr.move_to(pts[0].0, pts[0].1);
    for i in 0..n - 1 {
        let p0 = pts[i.saturating_sub(1)];
        let p1 = pts[i];
        let p2 = pts[i + 1];
        let p3 = pts[(i + 2).min(n - 1)];
        let c1 = (p1.0 + (p2.0 - p0.0) / 6.0, p1.1 + (p2.1 - p0.1) / 6.0);
        let c2 = (p2.0 - (p3.0 - p1.0) / 6.0, p2.1 - (p3.1 - p1.1) / 6.0);
        cr.curve_to(c1.0, c1.1, c2.0, c2.1, p2.0, p2.1);
    }
}
