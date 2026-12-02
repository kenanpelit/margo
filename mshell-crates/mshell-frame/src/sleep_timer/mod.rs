//! Sleep timer: after N minutes, pause every media player (MPRIS + native
//! MPD), then run the end action (`sleep_timer.end_action`: nothing /
//! suspend / power off). Optional fade over the last 30 s, a notification a
//! minute before the end with a "+10 min" button.
//!
//! The timer lives in mshell (like the Keep Awake session and the Alarm
//! Clock timers), not in a transient systemd unit: the fade and the pause
//! need mshell's MPRIS / audio services anyway, and a unit firing while
//! mshell is down could not pause anything. The deadline is saved to
//! `$XDG_STATE_HOME/margo/sleep-timer.json` and re-armed at start, so an
//! mshell restart keeps the timer; a deadline that passed while mshell was
//! not running is dropped, never fired late.
//!
//! State changes happen on the GTK thread (menu, pill, `mshellctl` via the
//! local IPC command); the countdown task on the relm4 runtime only reads
//! the epoch and drives the players, and hops back to the GTK thread for
//! the end.

pub mod plan;

use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{ConfigStoreFields, SleepEndAction};
use mshell_process::desktop::{Notice, ask, notify};
use mshell_services::media_service;
use mshell_services::mpd::mpd_service;
use mshell_utils::session::{SessionAction, run_session_action};
use plan::{Command, FADE_SECS, Saved, WARN_SECS};
use reactive_graph::traits::GetUntracked;
use relm4::gtk::glib;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex, Once};
use std::time::Duration;
use tokio::sync::watch;
use wayle_media::types::PlaybackState;

/// Current deadline (unix seconds); `None` = no timer.
static STATE: LazyLock<watch::Sender<Option<i64>>> = LazyLock::new(|| watch::channel(None).0);
/// Bumped on every (re)arm so a stale countdown task bails out.
static EPOCH: AtomicU64 = AtomicU64::new(0);
/// Serialises the state-file writes (each writes the latest state).
static SAVE_LOCK: Mutex<()> = Mutex::new(());

const APP: &str = "Sleep timer";
const ICON: &str = "weather-clear-night-symbolic";

fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

fn state_path() -> PathBuf {
    margo_fs::xdg::state_home().join("margo/sleep-timer.json")
}

/// Subscribe to deadline changes (pill + menu).
pub(crate) fn watch() -> watch::Receiver<Option<i64>> {
    STATE.subscribe()
}

/// Seconds left, or `None` when no timer runs.
pub(crate) fn remaining_secs() -> Option<i64> {
    STATE.borrow().map(|d| plan::left(d, now_secs()))
}

/// The configured end action.
pub(crate) fn end_action() -> SleepEndAction {
    config_manager()
        .config()
        .sleep_timer()
        .get_untracked()
        .end_action
}

/// Start (or restart) the timer for `minutes`.
pub(crate) fn start(minutes: i64) {
    arm(Some(plan::start_deadline(now_secs(), minutes)));
}

/// Move the end by `delta_minutes`; no-op while no timer runs.
pub(crate) fn adjust(delta_minutes: i64) {
    let current = *STATE.borrow();
    if let Some(d) = current {
        arm(Some(plan::adjusted(d, now_secs(), delta_minutes)));
    }
}

/// Cancel the running timer (a fade in progress restores the volume).
pub(crate) fn cancel() {
    arm(None);
}

/// Save the end action to the config.
pub(crate) fn set_end_action(action: SleepEndAction) {
    config_manager().update_config(move |c| c.sleep_timer.end_action = action);
}

/// `mshellctl sleep-timer …` on the GTK thread; returns the status line.
pub fn run(cmd: Command) -> String {
    match cmd {
        Command::Start(m) => start(m),
        Command::Adjust(m) => adjust(m),
        Command::Stop => cancel(),
        Command::Status => {}
        Command::Action(a) => set_end_action(a),
    }
    // `update_config` applies synchronously; a just-set action reads back.
    let action = match cmd {
        Command::Action(a) => a,
        _ => end_action(),
    };
    plan::status_line(remaining_secs(), action)
}

/// Re-arm a timer saved by a previous mshell process (once per process).
pub(crate) fn restore_at_startup() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let saved = std::fs::read_to_string(state_path())
            .ok()
            .and_then(|s| serde_json::from_str::<Saved>(&s).ok());
        match plan::restorable(saved, now_secs()) {
            Some(d) => arm(Some(d)),
            // Drop a stale file (ended while mshell was off).
            None if saved.is_some() => save_state(),
            None => {}
        }
    });
}

fn arm(deadline: Option<i64>) {
    let epoch = EPOCH.fetch_add(1, Ordering::SeqCst) + 1;
    STATE.send_replace(deadline);
    save_state();
    if let Some(d) = deadline {
        let cfg = config_manager().config().sleep_timer().get_untracked();
        relm4::spawn(countdown(epoch, d, cfg.fade, cfg.warn));
    }
}

/// Write the current state off the GTK thread; no timer = no file.
fn save_state() {
    std::thread::spawn(|| {
        let _guard = SAVE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let path = state_path();
        let current = *STATE.borrow();
        let res = match current {
            Some(deadline) => {
                if let Some(dir) = path.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                let json = serde_json::to_vec(&Saved { deadline }).unwrap_or_default();
                margo_fs::atomic_write::atomic_write(&path, &json)
            }
            None => match std::fs::remove_file(&path) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                other => other,
            },
        };
        if let Err(e) = res {
            tracing::warn!(error = %e, "sleep timer: could not save state");
        }
    });
}

fn live(epoch: u64) -> bool {
    EPOCH.load(Ordering::SeqCst) == epoch
}

/// Sleep until `secs_before` seconds before `deadline` (now if already
/// past). Returns false when the timer was re-armed or cancelled meanwhile.
async fn sleep_until_before(epoch: u64, deadline: i64, secs_before: i64) -> bool {
    loop {
        let wait = deadline - secs_before - now_secs();
        if wait <= 0 {
            return live(epoch);
        }
        // Wake at least every 30 s: wall-clock based, so a suspend in the
        // middle cannot stretch the timer.
        tokio::time::sleep(Duration::from_secs(wait.min(30) as u64)).await;
        if !live(epoch) {
            return false;
        }
    }
}

async fn countdown(epoch: u64, deadline: i64, fade: bool, warn: bool) {
    if warn && plan::left(deadline, now_secs()) > WARN_SECS + 5 {
        if !sleep_until_before(epoch, deadline, WARN_SECS).await {
            return;
        }
        warn_one_minute(epoch);
    }
    let mut faded = Faded::default();
    if fade {
        if !sleep_until_before(epoch, deadline, FADE_SECS).await {
            return;
        }
        if !fade_out(epoch, deadline, &mut faded).await {
            faded.restore().await;
            return;
        }
    }
    if !sleep_until_before(epoch, deadline, 0).await {
        faded.restore().await;
        return;
    }
    let paused = pause_all().await;
    if !faded.is_empty() {
        // Let the pause land before the volume comes back up.
        tokio::time::sleep(Duration::from_millis(1500)).await;
        faded.restore().await;
    }
    glib::MainContext::default().invoke(move || finish(epoch, paused));
}

/// The one-minute warning with a "+10 min" button. `ask` blocks until the
/// notification closes, so it runs on its own thread.
fn warn_one_minute(epoch: u64) {
    let action = end_action();
    let body = match action {
        SleepEndAction::Nothing => "Media pauses in 1 minute.".to_string(),
        SleepEndAction::Suspend => "Media pauses and the computer suspends in 1 minute.".into(),
        SleepEndAction::Poweroff => "Media pauses and the computer powers off in 1 minute.".into(),
    };
    let notice = Notice::new(APP, "1 minute left", body)
        .icon(ICON)
        .replace("mshell-sleep-timer")
        .timeout_ms(55_000)
        .action("extend", format!("+{} min", plan::SNOOZE_MINUTES));
    std::thread::spawn(move || {
        if ask(notice).as_deref() == Some("extend") {
            glib::MainContext::default().invoke(move || {
                if live(epoch) {
                    adjust(plan::SNOOZE_MINUTES);
                }
            });
        }
    });
}

/// Volumes changed by the fade, to put back afterwards.
#[derive(Default)]
struct Faded {
    players: Vec<(std::sync::Arc<wayle_media::core::player::Player>, f64)>,
    sink: Option<(
        std::sync::Arc<wayle_audio::core::device::output::OutputDevice>,
        wayle_audio::volume::types::Volume,
    )>,
}

impl Faded {
    fn is_empty(&self) -> bool {
        self.players.is_empty() && self.sink.is_none()
    }

    async fn set(&self, factor: f64) {
        for (p, orig) in &self.players {
            let _ = p.set_volume((orig * factor).into()).await;
        }
        if let Some((dev, orig)) = &self.sink {
            let _ = dev.set_volume(scaled(orig, factor)).await;
        }
    }

    async fn restore(&self) {
        self.set(1.0).await;
    }
}

fn scaled(
    v: &wayle_audio::volume::types::Volume,
    factor: f64,
) -> wayle_audio::volume::types::Volume {
    let ch: Vec<f64> = v.as_slice().iter().map(|c| c * factor).collect();
    wayle_audio::volume::types::Volume::with_amplification(ch.clone())
        .unwrap_or_else(|_| wayle_audio::volume::types::Volume::new(ch))
}

/// Lower the volume step by step until the end. Players that take an MPRIS
/// Volume are faded one by one; when none does (browsers often ignore it),
/// the default output is faded instead. False when cancelled midway.
async fn fade_out(epoch: u64, deadline: i64, faded: &mut Faded) -> bool {
    let playing: Vec<_> = media_service()
        .map(|svc| svc.players())
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.playback_state.get() == PlaybackState::Playing)
        .collect();
    let factor0 = plan::fade_factor(plan::left(deadline, now_secs()) as f64);
    for p in playing {
        let orig = *p.volume.get();
        if orig > 0.0 && p.set_volume((orig * factor0).into()).await.is_ok() {
            faded.players.push((p, orig));
        }
    }
    let any_playing = faded.players.is_empty() && mpd_or_mpris_playing();
    if any_playing
        && let Some(dev) = mshell_services::audio_service().and_then(|a| a.default_output.get())
    {
        let orig = dev.volume.get();
        faded.sink = Some((dev, orig));
    }
    if faded.is_empty() {
        return live(epoch);
    }
    loop {
        if !live(epoch) {
            return false;
        }
        let left = plan::left(deadline, now_secs());
        faded.set(plan::fade_factor(left as f64)).await;
        if left <= 0 {
            return true;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

fn mpd_or_mpris_playing() -> bool {
    let mpris = media_service()
        .map(|svc| {
            svc.players()
                .iter()
                .any(|p| p.playback_state.get() == PlaybackState::Playing)
        })
        .unwrap_or(false);
    let mpd = mpd_service().player.clone();
    mpris || (mpd.connected.get() && mpd.playback_state.get() == PlaybackState::Playing)
}

/// Pause every playing player; how many were paused.
async fn pause_all() -> usize {
    let mut n = 0;
    for p in media_service().map(|svc| svc.players()).unwrap_or_default() {
        if p.playback_state.get() == PlaybackState::Playing && p.play_pause().await.is_ok() {
            n += 1;
        }
    }
    let mpd = mpd_service().player.clone();
    if mpd.connected.get()
        && mpd.playback_state.get() == PlaybackState::Playing
        && mpd.play_pause().await.is_ok()
    {
        n += 1;
    }
    n
}

/// GTK thread: clear the timer and run the end action.
fn finish(epoch: u64, paused: usize) {
    if !live(epoch) {
        return;
    }
    arm(None);
    let action = end_action();
    let what = match paused {
        0 => "Nothing was playing".to_string(),
        1 => "Paused 1 player".to_string(),
        n => format!("Paused {n} players"),
    };
    let then = match action {
        SleepEndAction::Nothing => "",
        SleepEndAction::Suspend => ", suspending",
        SleepEndAction::Poweroff => ", powering off",
    };
    notify(
        Notice::new(APP, "Sleep timer ended", format!("{what}{then}."))
            .icon(ICON)
            .replace("mshell-sleep-timer"),
    );
    match action {
        SleepEndAction::Nothing => {}
        SleepEndAction::Suspend => run_session_action(SessionAction::Suspend),
        SleepEndAction::Poweroff => run_session_action(SessionAction::Shutdown),
    }
}
