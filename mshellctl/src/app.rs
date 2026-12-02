use clap::{Parser, Subcommand};
use clap_complete::Shell;
use std::path::PathBuf;

use crate::subcommands::audio::AudioCommands;
use crate::subcommands::bar::BarCommands;
use crate::subcommands::bluetooth::BluetoothCommands;
use crate::subcommands::brightness::BrightnessCommands;
use crate::subcommands::calendar::CalendarCommands;
use crate::subcommands::color::ColorArgs;
use crate::subcommands::layout::LayoutCommands;
use crate::subcommands::lock::LockCommands;
use crate::subcommands::media::MediaCommands;
use crate::subcommands::menu::MenuCommands;
use crate::subcommands::mtune::MtuneCommands;
use crate::subcommands::notification::NotificationCommands;
use crate::subcommands::osk::OskCommands;
use crate::subcommands::play::PlayCommands;
use crate::subcommands::plugin::PluginCommands;
use crate::subcommands::power::PowerCommands;
use crate::subcommands::screen_record::ScreenRecordCommands;
use crate::subcommands::screenshot::ScreenshotCommands;
use crate::subcommands::session::SessionCommands;
use crate::subcommands::settings::SettingsCommands;
use crate::subcommands::sleep_timer::SleepTimerCommands;
use crate::subcommands::theme::ThemeCommands;
use crate::subcommands::timer::TimerCommands;
use crate::subcommands::ufw::UfwCommands;
use crate::subcommands::vpn::VpnCommands;
use crate::subcommands::wallpaper::WallpaperCommands;
use mshell_cli_style;

#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about = "Control the margo desktop shell (mshell) over D-Bus.",
    // clap has no native subcommand grouping, so the overview is a curated
    // grouped list in the help template. KEEP IT IN SYNC with the `Commands`
    // enum below — full per-command help stays on each variant's `///` doc,
    // shown by `mshellctl <command> --help`.
    help_template = "\
{about}

The single control surface for the SHELL — menus, bars, audio, the session,
notifications, and the companion tools. `mctl` controls the COMPOSITOR
(windows, tags, tiling); the two talk to different daemons.

Usage: {usage}

SURFACES
  menu            Open / close / toggle a shell menu (control-center, mdash, …)
  bar             Show / hide / toggle the top & bottom bars
  hidden-bar      Control a Hidden Bar drawer (toggle / pin / collapse)
  custom-refresh  Re-run a custom bar pill's exec now
  dock            Standalone mdock surface — toggle / show / hide
  settings        Open or close the Settings window
  wizard          Open the in-shell setup wizard
  inspect         Open the GTK4 inspector

AUDIO & MEDIA
  audio           Output / input volume, mute, device switching
  media           Play-pause, next, previous — MPRIS + native MPD
  brightness      Backlight — up / down
  mtune           The mtune music player — playback, queue, playlists

APPEARANCE
  wallpaper       Cycle wallpaper — next / prev / random
  set-wallpaper   Set a specific wallpaper image (one-shot)
  theme           List / show / switch the colour scheme live

SESSION & NOTIFICATIONS
  session         Lock / logout / suspend / reboot / shutdown
  lock            Lock the session (`lock check` reports state)
  notification    Panel / clear / Do-Not-Disturb / count
  toast           Show a transient toast (the notify-send equivalent)
  gamemode        Game Mode — on / off / toggle / status

FOCUS & BREAKS
  pomodoro        Pomodoro timer — toggle / start / pause / skip / reset / status
  timer           One-line timers & reminders — add / list / cancel / clear
  sleep-timer     Sleep timer — start / add / stop / status / action
  eyecare         20-20-20 eye breaks — break / skip / reset / on / off / status

CAPTURE
  screenshot      Region / window / output / full → file + clipboard
  screenrecord    Screen recording — start / stop / toggle
  clipboard       History — list / copy / pin / delete / clear
  translate       Translate the selection / clipboard, copy + toast it
  qr              Show a QR code — text / clipboard / Wi-Fi / hotspot

COMPANION TOOLS
  calendar        Events & connected accounts           (mcal)
  vpn             Mullvad VPN control                   (mvpn)
  power           Power profile — status / set / cycle   (mpower)
  layout          Saved tiling-layout snapshots          (mlayout)
  osk             On-screen keyboard — show/hide/toggle  (mkeys)
  color           Pick a screen colour                   (mpicker)
  play            mpv companion + video wallpaper

SYSTEM & DIAGNOSTICS
  bluetooth       Auto-connect engine — toggle/connect/disconnect
  ufw             UFW firewall — status / enable / disable / allow / delete
  log             Shell file-logging controls
  plugin          Manage installed WASM plugins
  doctor          Health check — bus, version, services
  completions     Generate a bash/zsh/fish completion script
  quit            Quit the shell (the compositor keeps running)

Run `mshellctl <command> --help` for a command's options.

Options:
{options}{after-help}",
    after_help = "\nEXAMPLES
  mshellctl menu control-center       toggle the quick-settings panel
  mshellctl audio volume 60           set output volume to 60%
  mshellctl brightness up             raise backlight by 5%
  mshellctl session logout            log out of the session
  mshellctl notification dnd on       enable Do Not Disturb
  mshellctl calendar today            today's calendar events
  mshellctl vpn toggle                Mullvad VPN on / off
  mshellctl power set balanced        switch the power profile

See also: man mshellctl · man mctl · man margo"
)]
#[command(styles = mshell_cli_style::get_styles())]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Quit the shell process — bars and menus disappear, but the
    /// compositor (margo) keeps running.
    Quit,
    /// Open the GTK4 inspector — handy for finding CSS node names and
    /// classes while styling.
    Inspect,
    /// Set the wallpaper to a specific image (one-shot). Use `wallpaper`
    /// to cycle through a directory instead.
    SetWallpaper {
        /// Path to the image file
        path: PathBuf,
    },
    /// Open, close, or toggle a shell menu (control-center, mdash,
    /// clipboard, …).
    Menu {
        #[command(subcommand)]
        command: MenuCommands,
    },
    /// Show, hide, or toggle the top and bottom bars.
    Bar {
        #[command(subcommand)]
        command: BarCommands,
    },
    /// Control a Hidden Bar drawer widget. With no `name`, the verb reaches
    /// every drawer; pass a `name` to target one named drawer (a
    /// `bars.widgets.hidden_bars` entry, placed via `!HiddenBarNamed <name>`).
    HiddenBar {
        /// toggle | expand | collapse | pin | unpin
        action: String,
        /// Optional drawer name to target (omit to act on all drawers).
        name: Option<String>,
    },
    /// Re-run a custom bar pill's `exec` now instead of waiting for its
    /// interval. With no `name`, every custom pill refreshes.
    CustomRefresh {
        /// The `bars.widgets.custom_widgets` entry's `name` (omit for all).
        name: Option<String>,
    },
    /// Audio control — output/input volume, mute, and device switching.
    Audio {
        #[command(subcommand)]
        command: AudioCommands,
    },
    /// Bluetooth auto-connect engine: toggle / connect / disconnect the
    /// configured device(s). Bind `bluetooth toggle` to F10 to replace the
    /// old bluetooth_toggle script.
    Bluetooth {
        #[command(subcommand)]
        command: BluetoothCommands,
    },
    /// Control the native `mtune` music player — playback, speed, queue,
    /// library + playlists. Talks straight to mtune (no shell needed).
    Mtune {
        #[command(subcommand)]
        command: MtuneCommands,
    },
    /// Control the active media player — play/pause, next, previous.
    /// Auto-picks across every MPRIS player and native MPD by a weighted
    /// score (playing beats paused, app/backend bonuses, last-used
    /// tie-break); an explicit target (`spotify`, `browser`, `mpd`) skips
    /// scoring and goes straight to that backend.
    Media {
        #[command(subcommand)]
        command: MediaCommands,
    },
    /// Backlight brightness — raise, lower, or set a level.
    Brightness {
        #[command(subcommand)]
        command: BrightnessCommands,
    },
    /// Shell file-logging controls (~/.local/state/margo/logs/mshell-*.log).
    /// `level`/`enable`/`disable` retune the running shell live.
    Log {
        #[command(subcommand)]
        command: crate::subcommands::log::LogCommands,
    },
    /// Standalone mdock surface — toggle / show / hide.
    Dock {
        #[command(subcommand)]
        command: crate::subcommands::dock::DockCommands,
    },
    /// Lock the session. Bare `lock` locks; `lock check` reports state.
    Lock {
        #[command(subcommand)]
        command: Option<LockCommands>,
    },
    /// Session / power actions — lock, logout, suspend, reboot, shutdown, or
    /// open the session menu. Bind `session logout` to a key to replace a
    /// wlogout/rofi script.
    Session {
        #[command(subcommand)]
        command: SessionCommands,
    },
    /// Notification centre — open the panel, clear, dismiss popups, toggle
    /// Do Not Disturb, or print the history count.
    Notification {
        #[command(subcommand)]
        command: NotificationCommands,
    },
    /// Open or close the Settings window.
    Settings {
        #[command(subcommand)]
        command: SettingsCommands,
    },
    /// Open the in-shell setup wizard (a layer-shell menu).
    Wizard,
    /// Cycle the wallpaper — next, previous, or random.
    Wallpaper {
        #[command(subcommand)]
        command: WallpaperCommands,
    },
    /// Colour scheme — list, show, or switch the active scheme live
    /// (the same picker as Settings → Theme → Color Scheme; no restart).
    Theme {
        #[command(subcommand)]
        command: ThemeCommands,
    },
    /// Manage installed WASM plugins (reload from disk, …).
    Plugin {
        #[command(subcommand)]
        command: PluginCommands,
    },
    /// Capture a screenshot — region / window / output / full, delivered to
    /// file + clipboard (or `--copy` / `--save` / `--edit`). Drives the
    /// shell's own screenshot engine (same path as the screenshot menu).
    Screenshot {
        #[command(subcommand)]
        command: ScreenshotCommands,
    },
    /// Screen recording — start / stop / toggle. Drives the shell's own
    /// recording engine (same as the screenshot menu's recording section).
    #[command(name = "screenrecord")]
    ScreenRecord {
        #[command(subcommand)]
        command: ScreenRecordCommands,
    },
    /// Clipboard history — list / copy / pin / delete / clear / wipe.
    /// Drives the same store as `mshellctl menu clipboard`.
    Clipboard {
        #[command(subcommand)]
        command: crate::subcommands::clipboard::ClipboardCommands,
    },
    /// Headless translate: select or copy text, run this (bind it to a
    /// keybind/gesture), get the result copied + toasted back. No menu
    /// panel involved — use `mshellctl menu translate` for manual entry.
    Translate {
        #[command(subcommand)]
        command: crate::subcommands::translate::TranslateCommands,
    },
    /// Show a QR code to scan from a phone in the QR menu: a text / URL
    /// (`-` = stdin), the clipboard, the Wi-Fi network this machine is on,
    /// or its hotspot (`mshellctl menu qr` just toggles the menu).
    Qr(crate::subcommands::qr::QrArgs),
    /// Show a transient state-change toast — the `notify-send` equivalent for
    /// the toast surface. Ephemeral (no notification history); usable from
    /// scripts and startup services.
    Toast {
        /// Toast title (the bold first line).
        title: String,
        /// Optional body line.
        body: Option<String>,
        /// Symbolic icon name (default: dialog-information-symbolic).
        #[arg(long)]
        icon: Option<String>,
        /// Severity tint: calm | warn | danger | positive.
        #[arg(long, default_value = "calm")]
        severity: String,
    },
    /// Game Mode — drop compositor effects, silence notifications, and keep
    /// the session awake while gaming; optionally switch the power profile,
    /// hide the bars / dock, hold back the OSD, stop the wallpaper, pause
    /// media and run your hooks. Configure what it affects in
    /// Settings → Game Mode.
    Gamemode {
        /// on | off | toggle | status (default: toggle).
        #[arg(value_enum, default_value = "toggle")]
        action: GameModeAction,
    },
    /// Pomodoro timer — work / short-break / long-break cycle. Prints the
    /// status line after the action (`phase=work state=running
    /// remaining=24:13 session=1/4 completed=0`). Lengths and auto-start
    /// live in Settings → Widgets → Alarm Clock.
    Pomodoro {
        /// toggle | start | pause | skip | reset | reset-all | status
        /// (default: status).
        #[arg(value_enum, default_value = "status")]
        action: PomodoroAction,
    },
    /// One-shot timers and reminders from one line of text: `timer add 10m
    /// tea`, `timer add "14:30 meeting"`, `timer add tomorrow 9am`, `timer
    /// add "10 dk sonra çay"`. They ring with the Alarm Clock's tone and a
    /// Stop / Snooze notification, survive a shell restart, and show in the
    /// Alarm Clock menu's Timers tab. Bare `timer` lists them.
    Timer {
        #[command(subcommand)]
        command: Option<TimerCommands>,
    },
    /// Sleep timer: pause every media player after N minutes, then the end
    /// action (nothing / suspend / power off; `sleep_timer.end_action`).
    /// Also in the Keep Awake menu. Bare `sleep-timer` prints the status.
    SleepTimer {
        #[command(subcommand)]
        command: Option<SleepTimerCommands>,
    },
    /// 20-20-20 eye-care reminder — every 20 minutes of screen time, look
    /// ~6 m away for 20 seconds. Prints the status line after the action
    /// (`state=active next-break-in=840s`). Off by default; `on` enables it.
    /// Lengths live in Settings → Widgets → Eye Care.
    Eyecare {
        /// break | skip | reset | on | off | toggle | status (default: status).
        #[arg(value_enum, default_value = "status")]
        action: EyeCareAction,
    },
    /// Calendar — today's / upcoming events and connected accounts
    /// (proxied to the `mcal` calendar tool). `calendar account setup
    /// google` connects a Google account.
    Calendar {
        #[command(subcommand)]
        command: CalendarCommands,
    },
    /// Mullvad VPN control — connect / disconnect / pick a relay (proxied to
    /// `mvpn`). Use `vpn menu` for the shell's DNS/VPN panel.
    Vpn {
        #[command(subcommand)]
        command: VpnCommands,
    },
    /// Power-profile control — status / cycle / set / pause / resume (proxied
    /// to the `mpower` daemon). Use `menu power` for the panel.
    Power {
        #[command(subcommand)]
        command: PowerCommands,
    },
    /// UFW firewall — status / enable / disable / allow / deny / reject /
    /// limit / delete, through the shell's root helper (one polkit prompt
    /// per change). Use `menu ufw` for the panel.
    Ufw {
        #[command(subcommand)]
        command: UfwCommands,
    },
    /// Saved tiling-layout snapshots — list / set / next / prev / preview
    /// (proxied to `mlayout`).
    Layout {
        #[command(subcommand)]
        command: LayoutCommands,
    },
    /// On-screen keyboard — show / hide / toggle (proxied to `mkeys`).
    Osk {
        #[command(subcommand)]
        command: OskCommands,
    },
    /// Pick a screen colour (proxied to `mpicker`) — prints the colour;
    /// use `--copy` / `--notify` / `--format`.
    Color(ColorArgs),
    /// mpv companion — window control, playback, yt-dlp downloads, and the
    /// native video-wallpaper engine.
    Play {
        #[command(subcommand)]
        command: PlayCommands,
    },
    /// Health check — is the shell on the session bus, is it the same
    /// version as this `mshellctl`, are its key services up. Run
    /// `mctl doctor` for the compositor side.
    Doctor,
    /// Generate a shell-completion script (bash / zsh / fish / …) to stdout.
    Completions {
        /// Shell to generate for.
        #[arg(value_enum)]
        shell: Shell,
    },
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum PomodoroAction {
    Toggle,
    Start,
    Pause,
    Skip,
    Reset,
    ResetAll,
    Status,
}

impl PomodoroAction {
    /// The bus verb (`mshell_frame::pomodoro::Command::parse`).
    pub fn verb(self) -> &'static str {
        match self {
            Self::Toggle => "toggle",
            Self::Start => "start",
            Self::Pause => "pause",
            Self::Skip => "skip",
            Self::Reset => "reset",
            Self::ResetAll => "reset-all",
            Self::Status => "status",
        }
    }
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum EyeCareAction {
    Break,
    Skip,
    Reset,
    On,
    Off,
    Toggle,
    Status,
}

impl EyeCareAction {
    /// The bus verb (`mshell_frame::eyecare::Command::parse`).
    pub fn verb(self) -> &'static str {
        match self {
            Self::Break => "break",
            Self::Skip => "skip",
            Self::Reset => "reset",
            Self::On => "on",
            Self::Off => "off",
            Self::Toggle => "toggle",
            Self::Status => "status",
        }
    }
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum GameModeAction {
    On,
    Off,
    Toggle,
    Status,
}
