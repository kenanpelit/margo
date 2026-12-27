//! Public IP menu widget — content surface for `MenuType::Ip`.
//!
//! Mirrors the noctalia `ip/Panel.qml` layout: a hero card with
//! the IP address front-and-centre + a status pill, then a list
//! of detail rows (City / Region / Country / Coordinates /
//! Timezone / Organisation). Footer has Copy-IP, Refresh, and
//! "Open in browser" buttons.
//!
//! Polls ipinfo.io every 300 s on its own loop (so the panel
//! stays fresh while open even if the bar pill's poll cycle is
//! elsewhere), plus a manual Refresh button.

use crate::bars::bar_widgets::ip::{FetchState, IpInfo, IpSnapshot, fetch_snapshot};
use crate::menus::kit;
use crate::menus::reveal_poll::RevealGate;
use mshell_config::schema::menu_widgets::MenuWidget;
use relm4::gtk::prelude::{BoxExt, ButtonExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::time::Duration;
use tracing::warn;

const REFRESH_INTERVAL: Duration = Duration::from_secs(300);

pub(crate) struct IpMenuWidgetModel {
    snapshot: IpSnapshot,
    ip_label: gtk::Label,
    status_badge: gtk::Label,
    /// Detail rows keyed by field name — the value Label is what
    /// `sync_view` updates. Order matters (it's the display
    /// order), so a Vec rather than a map.
    detail_values: Vec<(&'static str, gtk::Label)>,
    copy_button: gtk::Button,
    /// `true` once the refresh loop has been spawned (on first reveal).
    poll_started: bool,
    /// Shared with the refresh loop; gates the network fetch so it only
    /// runs while the panel is actually visible.
    visible: RevealGate,
}

impl std::fmt::Debug for IpMenuWidgetModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IpMenuWidgetModel")
            .field("snapshot", &self.snapshot)
            .finish()
    }
}

#[derive(Debug)]
pub(crate) enum IpMenuWidgetInput {
    RefreshNow,
    CopyIp,
    OpenInBrowser,
    /// Sent by the host menu when it is shown/hidden. The perpetual
    /// refresh loop is started lazily on first reveal, so a menu the
    /// user never opens performs no public-IP network requests.
    ParentRevealChanged(bool),
}

#[derive(Debug)]
pub(crate) enum IpMenuWidgetOutput {}

pub(crate) struct IpMenuWidgetInit {}

#[derive(Debug)]
pub(crate) enum IpMenuWidgetCommandOutput {
    Refreshed(IpSnapshot),
}

#[relm4::component(pub(crate))]
impl Component for IpMenuWidgetModel {
    type CommandOutput = IpMenuWidgetCommandOutput;
    type Input = IpMenuWidgetInput;
    type Output = IpMenuWidgetOutput;
    type Init = IpMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: kit::GAP,

            #[name = "header"]
            #[template]
            kit::Header {
                #[template_child]
                icon { set_icon_name: Some("globe-symbolic") },
                #[template_child]
                title { set_label: MenuWidget::Ip.display_name() },
                #[template_child]
                status {
                    add_css_class: "ip-address",
                    set_selectable: true,
                },
                #[template_child]
                refresh {
                    set_visible: true,
                    connect_clicked => IpMenuWidgetInput::RefreshNow,
                },
            },

            #[local_ref]
            details_box -> gtk::Box {},

            gtk::Box {
                set_spacing: kit::TILE_GAP,
                set_homogeneous: true,

                #[local_ref]
                copy_button_widget -> gtk::Button {
                    set_css_classes: &["ok-button-surface", "ok-button-cell"],
                    set_label: "Copy address",
                    connect_clicked => IpMenuWidgetInput::CopyIp,
                },
                gtk::Button {
                    set_css_classes: &["ok-button-surface", "ok-button-cell"],
                    set_label: "Open website",
                    connect_clicked => IpMenuWidgetInput::OpenInBrowser,
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let copy_button_widget = gtk::Button::new();
        let details_box = kit::list();

        // Build the fixed set of detail rows once. Each row is a
        // `Label(caption) — Label(value)` pair; we keep the value
        // Labels on the model so `sync_view` only touches text.
        let mut detail_values: Vec<(&'static str, gtk::Label)> = Vec::new();
        for caption in [
            "City",
            "Region",
            "Country",
            "Coordinates",
            "Timezone",
            "Organisation",
        ] {
            let row = kit::row("", caption, "");
            row.value.set_selectable(true);
            row.value.set_ellipsize(gtk::pango::EllipsizeMode::End);
            details_box.append(row.as_ref());
            detail_values.push((caption, row.value.clone()));
        }

        // The refresh loop is *not* started here — it spawns lazily on
        // first reveal (see `ParentRevealChanged`), so a menu the user
        // never opens issues zero public-IP network requests.
        let mut model = IpMenuWidgetModel {
            snapshot: IpSnapshot::default(),
            ip_label: gtk::Label::default(),
            status_badge: gtk::Label::default(),
            detail_values,
            copy_button: copy_button_widget.clone(),
            poll_started: false,
            visible: RevealGate::new(false),
        };

        let widgets = view_output!();
        model.ip_label = widgets.header.status.clone();
        model.status_badge = widgets.header.badge.clone();
        sync_view(&model);

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            IpMenuWidgetInput::RefreshNow => {
                sender.command(|out, _shutdown| async move {
                    let snap = fetch_snapshot().await;
                    let _ = out.send(IpMenuWidgetCommandOutput::Refreshed(snap));
                });
            }
            IpMenuWidgetInput::ParentRevealChanged(visible) => {
                self.visible.set(visible);
                if visible {
                    if !self.poll_started {
                        self.poll_started = true;
                        start_polling(&sender, self.visible.clone());
                    }
                    // Fresh data the moment the panel opens, without
                    // waiting for the next interval tick.
                    sender.input(IpMenuWidgetInput::RefreshNow);
                }
            }
            IpMenuWidgetInput::CopyIp => {
                if let Some(ip) = self.snapshot.info.as_ref().map(|i| i.ip.clone())
                    && !ip.is_empty()
                {
                    // `wl-copy` is in the package depends; pipe
                    // the IP to it. Detached — we don't care
                    // about the exit status, the clipboard set
                    // is fire-and-forget.
                    tokio::spawn(async move {
                        use tokio::io::AsyncWriteExt;
                        match tokio::process::Command::new("wl-copy")
                            .stdin(std::process::Stdio::piped())
                            .spawn()
                        {
                            Ok(mut child) => {
                                if let Some(mut stdin) = child.stdin.take() {
                                    let _ = stdin.write_all(ip.as_bytes()).await;
                                }
                                let _ = child.wait().await;
                            }
                            Err(e) => warn!(error = %e, "wl-copy spawn failed"),
                        }
                    });
                }
            }
            IpMenuWidgetInput::OpenInBrowser => {
                let url = match self.snapshot.info.as_ref() {
                    Some(i) if !i.ip.is_empty() => format!("https://ipinfo.io/{}", i.ip),
                    _ => "https://ipinfo.io".to_string(),
                };
                if let Err(e) = mshell_process::desktop::open(&url) {
                    tracing::warn!(error = %e, %url, "ip: open failed");
                }
            }
        }
    }

    fn update_cmd_with_view(
        &mut self,
        _widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            IpMenuWidgetCommandOutput::Refreshed(snap) => {
                if self.snapshot != snap {
                    self.snapshot = snap;
                    sync_view(self);
                }
            }
        }
    }
}

/// Spawn the refresh loop. Started lazily on first reveal. It waits on
/// the `visible` gate, so while the panel is hidden it arms no timer and
/// makes no network request.
fn start_polling(sender: &ComponentSender<IpMenuWidgetModel>, visible: RevealGate) {
    sender.command(move |out, shutdown| async move {
        let shutdown_fut = shutdown.wait();
        tokio::pin!(shutdown_fut);
        loop {
            // No timer while hidden; the reveal handler refreshes on open.
            let resumed = tokio::select! {
                () = &mut shutdown_fut => break,
                r = visible.tick(REFRESH_INTERVAL) => r,
            };
            if !resumed {
                let snap = fetch_snapshot().await;
                let _ = out.send(IpMenuWidgetCommandOutput::Refreshed(snap));
            }
        }
    });
}

fn sync_view(model: &IpMenuWidgetModel) {
    let snap = &model.snapshot;

    let (ip, badge, tone) = match (snap.state, &snap.info) {
        (FetchState::Loading, _) => ("…", "Loading", kit::Tone::Quiet),
        (FetchState::Ok, Some(i)) if !i.ip.is_empty() => (i.ip.as_str(), "Online", kit::Tone::On),
        (FetchState::Ok, _) => ("Not available", "No data", kit::Tone::Warn),
        (FetchState::Err, _) => ("Not available", "Error", kit::Tone::Danger),
    };
    model.ip_label.set_label(ip);
    kit::set_badge(&model.status_badge, badge, tone);

    // Detail rows.
    let info = snap.info.clone().unwrap_or_default();
    for (caption, label) in &model.detail_values {
        let value = detail_value(caption, &info);
        label.set_label(if value.is_empty() { "—" } else { &value });
    }

    // Copy needs an address; the browser button falls back to ipinfo.io.
    let has_ip = snap
        .info
        .as_ref()
        .map(|i| !i.ip.is_empty())
        .unwrap_or(false);
    model.copy_button.set_sensitive(has_ip);
}

fn detail_value(caption: &str, info: &IpInfo) -> String {
    match caption {
        "City" => info.city.clone(),
        "Region" => info.region.clone(),
        "Country" => info.country.clone(),
        "Coordinates" => info.loc.clone(),
        "Timezone" => info.timezone.clone(),
        "Organisation" => info.org.clone(),
        _ => String::new(),
    }
}
