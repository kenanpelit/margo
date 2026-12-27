//! DNS / VPN menu widget — content surface for `MenuType::Dns`.
//!
//! Mirrors the noctalia `dns/Panel.qml` layout but built from the
//! same primitives every other mshell menu widget uses. Three
//! sections:
//!
//!   1. **Hero header** — `dns-status-badge` chip carrying the mode
//!      (Protected / Auto / Preset / Blocked / Idle), title /
//!      subtitle, then three info lines (VPN state, Blocky state,
//!      current DNS list).
//!   2. **Primary actions** — four equal-width buttons (Mullvad,
//!      Blocky, Default, Toggle). The one matching the current
//!      mode gets the `.selected` class so the matugen primary
//!      accent paints it.
//!   3. **Preset rows** — Google / Cloudflare / OpenDNS / AdGuard
//!      / Quad9 with icon + label + IPs and an Apply / Active
//!      button. Active highlight is order-insensitive against the
//!      preset's DNS list.
//!
//! Action handlers:
//!   * `mullvad` — `mullvad connect / disconnect` (rootless per-
//!     user daemon socket).
//!   * `blocky` — `systemctl start / stop blocky.service`.
//!   * `default` — `nmcli connection modify <primary> ipv4.dns ""
//!     && ipv4.ignore-auto-dns no && up`, falling back to
//!     `resolvectl revert <iface>` when nmcli isn't on PATH.
//!   * preset — `resolvectl dns <iface> <ips…>`, scoped to the
//!     primary non-loopback / non-wireguard interface the probe
//!     discovered.
//!   * `toggle` — protected → off (default), idle → on (mullvad).
//!
//! Privileged steps go through `run_privileged`, which prefers
//! `sudo -n` when the user has passwordless sudo — silent, no GUI
//! agent to lose keyboard focus to under the compositor (the same
//! approach noctalia's `apply.sh` takes) — and only falls back to
//! pkexec's graphical agent when `sudo -n` isn't available.

use super::state::{DnsState, Mode, probe_dns_state};
use crate::menus::kit;
use crate::menus::reveal_poll::RevealGate;
use mshell_config::schema::menu_widgets::MenuWidget;
use relm4::gtk::prelude::{BoxExt, ButtonExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::time::Duration;
use tracing::warn;

const REFRESH_INTERVAL: Duration = Duration::from_secs(30);
const POST_ACTION_DELAY: Duration = Duration::from_millis(750);

/// Static preset list — matches the upstream plugin's `presets:`
/// array. (id, label, dns IPs joined by space, icon name.)
const PRESETS: &[(&str, &str, &str, &str)] = &[
    ("google", "Google", "8.8.8.8 8.8.4.4", "globe-symbolic"),
    (
        "cloudflare",
        "Cloudflare",
        "1.1.1.1 1.0.0.1",
        "globe-symbolic",
    ),
    (
        "opedns",
        "OpenDNS",
        "208.67.222.222 208.67.220.220",
        "globe-symbolic",
    ),
    (
        "adguard",
        "AdGuard",
        "94.140.14.14 94.140.15.15",
        "shield-check-symbolic",
    ),
    (
        "quad9",
        "Quad9",
        "9.9.9.9 149.112.112.112",
        "shield-check-symbolic",
    ),
];

pub(crate) struct DnsMenuWidgetModel {
    state: DnsState,
    /// The header's status line and badge.
    header: Option<(gtk::Label, gtk::Label)>,
    /// Action buttons keyed by their id so `sync_view` can flip
    /// the `.selected` class onto whichever matches the current
    /// mode.
    action_buttons: Vec<(String, gtk::Button)>,
    /// A row per preset with its addresses; the one in use is marked.
    preset_rows: Vec<(&'static str, gtk::Button, kit::Row)>,
    /// `true` once the poll loop has been spawned (on first reveal).
    poll_started: bool,
    /// A privileged action is in flight. Serialises toggles (osc-mullvad uses a
    /// flock for the same reason) so a second click — or hitting Mullvad +
    /// Blocky together — can't stack overlapping VPN/DNS/sudo operations.
    action_busy: bool,
    /// Shared with the poll loop; gates the probes so they only run
    /// while the panel is visible.
    visible: RevealGate,
    /// Embedded inside the VPN menu's DNS section: only the presets; header
    /// and mode are the host menu's.
    embedded: bool,
}

impl std::fmt::Debug for DnsMenuWidgetModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DnsMenuWidgetModel")
            .field("state", &self.state)
            .finish()
    }
}

#[derive(Debug)]
pub(crate) enum DnsMenuWidgetInput {
    RunAction(String),
    RefreshNow,
    /// Sent by the host menu on show/hide. The poll loop (which probes
    /// `sudo -n`, mullvad, resolvectl) is started lazily on first
    /// reveal, so a menu the user never opens runs no DNS probes.
    ParentRevealChanged(bool),
}

#[derive(Debug)]
pub(crate) enum DnsMenuWidgetOutput {}

pub(crate) struct DnsMenuWidgetInit {
    /// See [`DnsMenuWidgetModel::embedded`].
    pub(crate) embedded: bool,
}

#[derive(Debug)]
pub(crate) enum DnsMenuWidgetCommandOutput {
    Refreshed(DnsState),
    /// A user action finished (vs. a background poll) — also clears the
    /// in-flight guard so the next toggle is accepted.
    ActionDone(DnsState),
}

#[relm4::component(pub(crate))]
impl Component for DnsMenuWidgetModel {
    type CommandOutput = DnsMenuWidgetCommandOutput;
    type Input = DnsMenuWidgetInput;
    type Output = DnsMenuWidgetOutput;
    type Init = DnsMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            set_hexpand: false,
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: kit::GAP,

            // Embedded in the VPN menu only the presets are shown: header, mode
            // and refresh are the host menu's.
            #[name = "header"]
            #[template]
            kit::Header {
                set_visible: !model.embedded,
                #[template_child]
                icon { set_icon_name: Some("network-vpn-symbolic") },
                #[template_child]
                title { set_label: MenuWidget::Dns.display_name() },
                #[template_child]
                refresh {
                    set_visible: true,
                    connect_clicked => DnsMenuWidgetInput::RefreshNow,
                },
            },

            #[local_ref]
            actions_box -> gtk::Box {
                set_spacing: kit::TILE_GAP,
                set_homogeneous: true,
                set_visible: !model.embedded,
            },

            #[template]
            kit::Section {
                set_label: "Resolver",
                set_visible: !model.embedded,
            },
            #[local_ref]
            presets_box -> gtk::Box {},
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let embedded = params.embedded;

        // Build action buttons row. Embedded in the VPN menu it renders only
        // the DNS presets — the Mullvad / Blocky / Default mode selector is
        // owned by the host VPN menu, which forwards `RunAction` to us.
        let actions_box = gtk::Box::new(gtk::Orientation::Horizontal, kit::TILE_GAP);
        let mut action_buttons: Vec<(String, gtk::Button)> = Vec::with_capacity(4);
        let actions: &[(&str, &str, &str)] = if embedded {
            &[]
        } else {
            &[
                ("mullvad", "Mullvad", "vpn-symbolic"),
                ("blocky", "Blocky", "server-symbolic"),
                ("default", "Default", "network-wired-symbolic"),
                ("toggle", "Toggle", "settings-symbolic"),
            ]
        };
        for &(id, label, icon) in actions {
            let btn = kit::tile(icon, label);
            let s = sender.clone();
            let id_owned = id.to_string();
            btn.connect_clicked(move |_| s.input(DnsMenuWidgetInput::RunAction(id_owned.clone())));
            action_buttons.push((id.to_string(), btn));
        }

        // One row per preset; the row applies it.
        let presets_box = kit::list();
        let mut preset_rows = Vec::with_capacity(PRESETS.len());
        for (id, label, ips, icon) in PRESETS {
            let content = kit::row(icon, label, ips);
            let row = kit::row_button(&content);
            row.set_tooltip_text(Some("Use this resolver"));
            let s = sender.clone();
            let action = format!("provider:{id}");
            row.connect_clicked(move |_| s.input(DnsMenuWidgetInput::RunAction(action.clone())));
            presets_box.append(&row);
            preset_rows.push((*ips, row, content));
        }

        // The poll loop is started lazily on first reveal — see
        // `ParentRevealChanged` — so a menu the user never opens runs
        // no DNS / sudo probes.
        let mut model = DnsMenuWidgetModel {
            state: DnsState::default(),
            header: None,
            action_buttons: action_buttons.clone(),
            preset_rows,
            poll_started: false,
            action_busy: false,
            visible: RevealGate::new(false),
            embedded,
        };

        // Attach the action buttons we built to the actions_box
        // before view_output! splices it into the view tree.
        for (_, btn) in &action_buttons {
            actions_box.append(btn);
        }

        let widgets = view_output!();
        model.header = Some((widgets.header.status.clone(), widgets.header.badge.clone()));
        sync_view(&model);

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            DnsMenuWidgetInput::RunAction(action) => {
                // Serialise: ignore a new action while one is still running.
                // This is what made "press Mullvad + Blocky together" pile up
                // overlapping VPN/DNS/sudo work — now the second is dropped.
                if self.action_busy {
                    return;
                }
                self.action_busy = true;
                run_action(action, self.state.clone(), sender.clone());
            }
            DnsMenuWidgetInput::RefreshNow => {
                sender.command(|out, _shutdown| async move {
                    let s = probe_dns_state().await;
                    let _ = out.send(DnsMenuWidgetCommandOutput::Refreshed(s));
                });
            }
            DnsMenuWidgetInput::ParentRevealChanged(visible) => {
                self.visible.set(visible);
                if visible {
                    if !self.poll_started {
                        self.poll_started = true;
                        start_polling(&sender, self.visible.clone());
                    }
                    sender.input(DnsMenuWidgetInput::RefreshNow);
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
            DnsMenuWidgetCommandOutput::Refreshed(state) => {
                if self.state != state {
                    self.state = state;
                    sync_view(self);
                }
            }
            DnsMenuWidgetCommandOutput::ActionDone(state) => {
                self.action_busy = false;
                if self.state != state {
                    self.state = state;
                    sync_view(self);
                }
            }
        }
    }
}

/// Spawn the poll loop. Started lazily on first reveal; it waits on the
/// `visible` gate, so while the panel is hidden it arms no timer and runs
/// no DNS / sudo / mullvad probe.
fn start_polling(sender: &ComponentSender<DnsMenuWidgetModel>, visible: RevealGate) {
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
                let s = probe_dns_state().await;
                let _ = out.send(DnsMenuWidgetCommandOutput::Refreshed(s));
            }
        }
    });
}

fn sync_view(model: &DnsMenuWidgetModel) {
    let s = &model.state;

    if let Some((status, badge)) = &model.header {
        let (text, tone) = match s.mode_id() {
            Mode::Mullvad | Mode::Blocky | Mode::Mixed => ("Protected", kit::Tone::On),
            Mode::Default => ("Auto", kit::Tone::Quiet),
            Mode::Custom => ("Preset", kit::Tone::Quiet),
            Mode::Blocked => ("Blocked", kit::Tone::Danger),
            Mode::Idle => ("Idle", kit::Tone::Quiet),
        };
        kit::set_badge(badge, text, tone);
        // Which mode is on shows on the tiles; the resolver itself does not.
        status.set_label(&match (s.display_dns.as_str(), s.auto_dns) {
            ("", _) => "No resolver".to_string(),
            (dns, true) => format!("{dns} (auto)"),
            (dns, false) => dns.to_string(),
        });
    }

    let mode = s.mode_id();
    for (id, btn) in &model.action_buttons {
        let active = matches!(
            (id.as_str(), mode),
            ("mullvad", Mode::Mullvad)
                | ("mullvad", Mode::Mixed)
                | ("blocky", Mode::Blocky)
                | ("blocky", Mode::Mixed)
                | ("default", Mode::Default)
        );
        if active {
            btn.add_css_class("selected");
        } else {
            btn.remove_css_class("selected");
        }
    }

    for (ips, row, content) in &model.preset_rows {
        kit::mark_active(row, content, s.matches_preset(ips));
    }
}

/// Dispatch an action by id. Spawns the appropriate subprocess
/// chain on relm4's tokio executor and triggers a refresh once
/// it settles.
fn run_action(action: String, state: DnsState, sender: ComponentSender<DnsMenuWidgetModel>) {
    sender.command(move |out, _shutdown| async move {
        let result = match action.as_str() {
            "mullvad" => action_mullvad(!state.vpn).await,
            "blocky" => action_blocky(!state.blocky).await,
            "default" => action_default(state.primary_conn.clone()).await,
            "toggle" => action_toggle(state.clone()).await,
            _ if action.starts_with("provider:") => {
                let preset_id = &action["provider:".len()..];
                if let Some((_, _, ips, _)) = PRESETS.iter().find(|p| p.0 == preset_id) {
                    // Pass the NM connection NAME (not the device
                    // interface name) — preset apply goes through
                    // `nmcli con mod ipv4.dns` against the active
                    // connection, matching noctalia's apply.sh.
                    // The previous resolvectl-based path silently
                    // succeeded but the override is per-link and
                    // ephemeral; NM clobbered it on the next link
                    // refresh, so user-visible nothing changed.
                    action_apply_preset(state.primary_conn.clone(), ips).await
                } else {
                    Err(format!("unknown preset: {preset_id}"))
                }
            }
            _ => Err(format!("unknown action: {action}")),
        };
        let ok = result.is_ok();
        if let Err(e) = &result {
            warn!(action = %action, error = %e, "dns action failed");
        }
        tokio::time::sleep(POST_ACTION_DELAY).await;
        let s = probe_dns_state().await;
        // Desktop notification on every transition, like osc-mullvad's
        // toggle_result_notify.
        notify_transition(&action, &s, ok);
        // ActionDone (not Refreshed) so update_cmd_with_view clears the
        // in-flight guard even if nothing about the state changed.
        let _ = out.send(DnsMenuWidgetCommandOutput::ActionDone(s));
    });
}

/// Fire a desktop notification (`notify-send`) describing the resulting
/// DNS/VPN posture after an action — mirrors osc-mullvad's result notify.
fn notify_transition(action: &str, s: &DnsState, ok: bool) {
    let (title, body, icon) = if !ok {
        (
            "⚠️ DNS / VPN".to_string(),
            format!("Action failed: {action}"),
            "dialog-warning-symbolic",
        )
    } else if action.starts_with("provider:") {
        (
            "DNS preset".to_string(),
            "Custom DNS applied".to_string(),
            "network-server-symbolic",
        )
    } else if s.vpn {
        (
            "🔒 Mullvad VPN".to_string(),
            "Connected · Blocky off".to_string(),
            "network-vpn-symbolic",
        )
    } else if s.blocky {
        (
            "🛡 Blocky DNS".to_string(),
            "VPN off · local ad-block DNS active".to_string(),
            "network-server-symbolic",
        )
    } else {
        (
            "🔓 DNS".to_string(),
            "VPN & Blocky off · default resolver".to_string(),
            "network-wired-symbolic",
        )
    };
    mshell_process::desktop::notify(
        mshell_process::desktop::Notice::new("Mullvad VPN", title, body).icon(icon),
    );
}

/// Raw `mullvad connect/disconnect` — no coupling (so the coupled wrappers
/// below don't form a recursive async cycle).
async fn mullvad_set(connect: bool) -> Result<(), String> {
    let arg = if connect { "connect" } else { "disconnect" };
    let s = tokio::process::Command::new("mullvad")
        .arg(arg)
        .status()
        .await
        .map_err(|e| format!("mullvad spawn: {e}"))?;
    if !s.success() {
        return Err(format!("mullvad {arg} exit {s}"));
    }
    Ok(())
}

/// Raw Blocky start/stop (+ resolv.conf → 127.0.0.1 on start) — no coupling.
async fn blocky_set(active: bool) -> Result<(), String> {
    let subcmd = if active { "start" } else { "stop" };
    run_privileged(&["systemctl", subcmd, "blocky.service"]).await?;
    if active {
        // Blocky is the local resolver while it runs — point resolv.conf at it
        // (osc-mullvad's blocky_set_resolver_local). Best-effort.
        let _ = run_privileged_sh(
            "rm -f /etc/resolv.conf; \
             printf 'nameserver 127.0.0.1\\nnameserver ::1\\n' > /etc/resolv.conf",
        )
        .await;
    }
    Ok(())
}

/// Connect/disconnect the VPN. Connecting first stops Blocky — VPN and Blocky
/// are mutually exclusive (Blocky is only the no-VPN DNS fallback), so the two
/// can never both end up active (= both buttons selected).
async fn action_mullvad(connect: bool) -> Result<(), String> {
    if connect {
        let _ = blocky_set(false).await;
    }
    mullvad_set(connect).await
}

/// Start/stop Blocky. Starting it first disconnects the VPN (mutual exclusion).
async fn action_blocky(want_active: bool) -> Result<(), String> {
    if want_active {
        let _ = mullvad_set(false).await;
    }
    blocky_set(want_active).await
}

async fn action_default(primary_conn: Option<String>) -> Result<(), String> {
    if let Some(name) = primary_conn {
        run_privileged(&["nmcli", "connection", "modify", &name, "ipv4.dns", ""]).await?;
        run_privileged(&[
            "nmcli",
            "connection",
            "modify",
            &name,
            "ipv4.ignore-auto-dns",
            "no",
        ])
        .await?;
        let _ = run_privileged(&["nmcli", "connection", "up", &name]).await;
        Ok(())
    } else {
        run_privileged(&["resolvectl", "revert"]).await
    }
}

async fn action_apply_preset(conn: Option<String>, ips: &str) -> Result<(), String> {
    // Port of noctalia-nplugins/dns/scripts/apply.sh `set_dns`:
    //
    //   nmcli con mod "$con" ipv4.dns "$dns" ipv4.ignore-auto-dns yes
    //   nmcli con up  "$con"
    //
    // `nmcli con mod` only edits the saved profile — the override
    // doesn't take effect until `nmcli con up` re-applies it.
    // Skipping the `up` step was the bug behind "Apply doesn't do
    // anything" — the saved DNS would update but the active
    // resolver still pointed at whatever the previous activation
    // had pushed (typically DHCP-supplied DNS or a previous
    // override).
    //
    // We also pass `ipv4.ignore-auto-dns yes` so DHCP-supplied DNS
    // servers don't clobber the explicit list on the next renew.
    let name = conn.ok_or_else(|| "no primary NetworkManager connection".to_string())?;
    // Space-separated IP list per nmcli: "8.8.8.8 8.8.4.4"
    let dns_value = ips.split_whitespace().collect::<Vec<_>>().join(" ");
    run_privileged(&[
        "nmcli",
        "con",
        "mod",
        &name,
        "ipv4.dns",
        &dns_value,
        "ipv4.ignore-auto-dns",
        "yes",
    ])
    .await?;
    // Re-activate so the new DNS takes effect immediately.
    run_privileged(&["nmcli", "con", "up", &name]).await
}

/// VPN-centric coupled toggle, mirroring osc-mullvad's
/// `toggle_basic_vpn_with_blocky`: Blocky is the DNS ad-block **fallback** used
/// while the VPN is down, and is kept off (no resolver conflict) while the VPN
/// is up.
///
///   * VPN ON  → OFF: disconnect, then start Blocky (+ point resolv.conf at it).
///   * VPN OFF → ON : stop Blocky first, then connect.
///
/// (The heavier guards in the script — account/blocked-state checks, the
/// post-connect internet health-check + rollback — are deliberately left to the
/// `osc-mullvad` CLI for now; this is the safe coupled core.)
async fn action_toggle(state: DnsState) -> Result<(), String> {
    // The two actions are mutually exclusive (each turns the other off), so the
    // toggle just flips the dominant path: VPN up → bring Blocky fallback up
    // (which disconnects the VPN); VPN down → connect the VPN (which stops
    // Blocky).
    if state.vpn {
        action_blocky(true).await
    } else {
        action_mullvad(true).await
    }
}

/// Resolve a **non-interactive** privilege launcher, mirroring osc-mullvad's
/// `sudo_run`. Returns the sudo prefix (`["sudo","-n"]` or `["sudo","-A"]`) and
/// an optional `SUDO_ASKPASS` value, or `None` when neither passwordless sudo
/// nor an askpass helper is available.
///
/// We must NOT fall back to an interactive prompt here. The old `pkexec`
/// fallback popped a polkit password dialog, but the DNS menu is a layer-shell
/// surface holding an **exclusive keyboard grab**, so the dialog never received
/// keyboard focus — you couldn't type the password, `pkexec` blocked forever,
/// and the whole shell appeared frozen. So: passwordless `sudo -n`; else an
/// askpass via `sudo -A` if one is configured; else `None` (notify + skip).
async fn sudo_launcher() -> Option<(&'static [&'static str], Option<std::ffi::OsString>)> {
    // NOPASSWD / cached creds — silent, no agent.
    let have_sudo_n = tokio::process::Command::new("sudo")
        .args(["-n", "true"])
        .status()
        .await
        .map(|s| s.success())
        .unwrap_or(false);
    if have_sudo_n {
        return Some((&["-n"], None));
    }
    // GUI askpass: honour an existing SUDO_ASKPASS, else an `askpass` helper on
    // PATH (matches the script's `SUDO_ASKPASS=askpass`). Such a dialog is a
    // normal window, not a focus-grabbing polkit prompt, so it's safe here.
    if let Some(ap) = std::env::var_os("SUDO_ASKPASS") {
        return Some((&["-A"], Some(ap)));
    }
    if let Some(p) = margo_fs::path::find_in_path("askpass") {
        return Some((&["-A"], Some(p.into_os_string())));
    }
    None
}

/// Notify + bail when no non-interactive privilege path exists, so a privileged
/// toggle degrades to a toast instead of a hang.
fn no_priv_toast() {
    mshell_launcher::notify::toast(
        "DNS / VPN",
        "Needs passwordless sudo — set up NOPASSWD for systemctl/nmcli/resolvectl (skipped, no prompt).",
    );
}

/// Run a privileged command (argv form).
async fn run_privileged(args: &[&str]) -> Result<(), String> {
    let Some((prefix, askpass)) = sudo_launcher().await else {
        no_priv_toast();
        return Err("no non-interactive privilege path".into());
    };
    let mut cmd = tokio::process::Command::new("sudo");
    cmd.args(prefix);
    if let Some(ap) = askpass {
        cmd.env("SUDO_ASKPASS", ap);
    }
    let s = cmd
        .args(args)
        .status()
        .await
        .map_err(|e| format!("sudo spawn: {e}"))?;
    if !s.success() {
        return Err(format!("sudo {} exit {s}", args.join(" ")));
    }
    Ok(())
}

/// Run a privileged shell snippet (`sudo … bash -c "<script>"`) — for the
/// multi-step resolv.conf rewrite that osc-mullvad's `blocky_set_resolver_local`
/// does. Same non-interactive policy as [`run_privileged`].
async fn run_privileged_sh(script: &str) -> Result<(), String> {
    let Some((prefix, askpass)) = sudo_launcher().await else {
        no_priv_toast();
        return Err("no non-interactive privilege path".into());
    };
    let mut cmd = tokio::process::Command::new("sudo");
    cmd.args(prefix);
    if let Some(ap) = askpass {
        cmd.env("SUDO_ASKPASS", ap);
    }
    let s = cmd
        .arg("bash")
        .arg("-c")
        .arg(script)
        .status()
        .await
        .map_err(|e| format!("sudo spawn: {e}"))?;
    if !s.success() {
        return Err(format!("sudo bash -c exit {s}"));
    }
    Ok(())
}
