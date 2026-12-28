//! Storage: what fills the disks and what can be freed (the Storage menu
//! and pill), plus the low-space warning.
//!
//! * [`plan`] — pure logic (mount filtering, size parsing, thresholds,
//!   path safety), [`items`] — the cleanup items and their fixed command
//!   lines, [`scan`] — the I/O.
//! * One worker thread at nice 19 measures sizes (tools with a timeout,
//!   walks with a deadline) and runs cleanups, one job at a time; results
//!   are cached for [`CACHE_SECS`] and published on a `watch`.
//! * Nothing is deleted without the menu's confirmation; root cleanups run
//!   a fixed argv through `pkexec`.
//! * The low-space check is one `statvfs` per watched mount every ten
//!   minutes, notifying once per drop below the threshold.

pub mod items;
pub mod plan;
pub mod scan;

use items::{CleanPlan, Dirs, ItemId};
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{ConfigStoreFields, StorageConfig};
use mshell_process::desktop::{Notice, Urgency, ask};
use reactive_graph::traits::GetUntracked;
use scan::ItemRow;
use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tokio::sync::watch;

/// Sizes are reused for this long before an open re-measures them.
pub const CACHE_SECS: u64 = 300;
/// Overall budget of one scan; walks stop there and report "at least".
const SCAN_BUDGET: Duration = Duration::from_secs(60);
/// The low-space check period.
const CHECK_PERIOD: Duration = Duration::from_secs(600);

/// One filesystem of the overview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsRow {
    pub mount: String,
    pub fstype: String,
    pub device: String,
    pub also: Vec<String>,
    pub total: u64,
    pub avail: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StorageState {
    pub filesystems: Vec<FsRow>,
    pub items: Vec<ItemRow>,
    /// The ten largest entries of the user cache (name, bytes).
    pub cache_top: Vec<(String, u64)>,
    pub cache_root: PathBuf,
    pub home: PathBuf,
    /// A measurement is running.
    pub scanning: bool,
    /// A cleanup is running (which item / cache entry).
    pub cleaning: Option<String>,
    /// Sizes have been measured at least once.
    pub measured: bool,
    /// Result of the last cleanup.
    pub message: Option<String>,
}

enum Job {
    Scan { journal_mb: u32 },
    Clean { label: String, plan: CleanPlan },
    DeleteCacheEntry(String),
}

static STATE: LazyLock<watch::Sender<StorageState>> =
    LazyLock::new(|| watch::channel(StorageState::default()).0);
static LAST_SCAN: Mutex<Option<Instant>> = Mutex::new(None);

fn dirs() -> Dirs {
    let home = margo_fs::xdg::home().unwrap_or_default();
    let cache = margo_fs::xdg::cache_home();
    let cargo_home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home.join(".cargo"));
    let go_cache = std::env::var_os("GOCACHE")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| cache.join("go-build"));
    Dirs {
        data: margo_fs::xdg::data_home(),
        home,
        cache,
        cargo_home,
        go_cache,
    }
}

fn worker() -> &'static Mutex<mpsc::Sender<Job>> {
    static TX: OnceLock<Mutex<mpsc::Sender<Job>>> = OnceLock::new();
    TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<Job>();
        let spawned = std::thread::Builder::new()
            .name("storage".into())
            .spawn(move || {
                scan::lower_priority();
                while let Ok(job) = rx.recv() {
                    run_job(job);
                }
            });
        if let Err(e) = spawned {
            tracing::warn!(error = %e, "storage: worker thread failed to start");
        }
        Mutex::new(tx)
    })
}

fn send(job: Job) {
    let tx = worker().lock().unwrap_or_else(|e| e.into_inner());
    let _ = tx.send(job);
}

fn run_job(job: Job) {
    let d = dirs();
    match job {
        Job::Scan { journal_mb } => {
            STATE.send_modify(|s| s.scanning = true);
            let deadline = Instant::now() + SCAN_BUDGET;
            let items = scan::measure(&d, journal_mb, deadline);
            let cache_top = scan::largest_children(&d.cache, 10, deadline);
            *LAST_SCAN.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
            let filesystems = read_filesystems();
            STATE.send_modify(|s| {
                s.items = items;
                s.cache_top = cache_top;
                s.cache_root = d.cache.clone();
                s.home = d.home.clone();
                s.filesystems = filesystems;
                s.scanning = false;
                s.measured = true;
            });
        }
        Job::Clean { label, plan } => {
            STATE.send_modify(|s| {
                s.cleaning = Some(label.clone());
                s.message = None;
            });
            let before = read_filesystems();
            let res = scan::run_plan(&plan, &d.home);
            finish_clean(&label, res, &before);
        }
        Job::DeleteCacheEntry(name) => {
            STATE.send_modify(|s| {
                s.cleaning = Some(name.clone());
                s.message = None;
            });
            let before = read_filesystems();
            let res = scan::delete_child(&d.cache, &name, &d.home);
            finish_clean(&name, res, &before);
        }
    }
}

/// Report a finished cleanup (with the space it freed on `/`-ish mounts)
/// and re-measure.
fn finish_clean(label: &str, res: Result<(), String>, before: &[FsRow]) {
    let after = read_filesystems();
    let freed: u64 = after
        .iter()
        .filter_map(|a| {
            let b = before.iter().find(|b| b.mount == a.mount)?;
            Some(a.avail.saturating_sub(b.avail))
        })
        .sum();
    let msg = match res {
        Ok(()) if freed > 0 => format!("{label}: freed {}", plan::format_bytes(freed)),
        Ok(()) => format!("{label}: done"),
        Err(e) => format!("{label}: {e}"),
    };
    STATE.send_modify(|s| {
        s.cleaning = None;
        s.message = Some(msg);
        s.filesystems = after;
    });
    let journal_mb = JOURNAL_MB.lock().map(|m| *m).unwrap_or(200);
    run_job(Job::Scan { journal_mb });
}

/// `journal_vacuum_mb`, snapshot from the GTK thread for the worker.
static JOURNAL_MB: Mutex<u32> = Mutex::new(200);

fn config() -> StorageConfig {
    let c = config_manager().config().storage().get_untracked();
    if let Ok(mut m) = JOURNAL_MB.lock() {
        *m = c.journal_vacuum_mb;
    }
    c
}

/// Every real filesystem with its space (cheap: one statvfs each).
pub fn read_filesystems() -> Vec<FsRow> {
    let text = std::fs::read_to_string("/proc/self/mounts").unwrap_or_default();
    plan::filesystems(&plan::parse_mounts(&text))
        .into_iter()
        .filter_map(|f| {
            let (total, avail) = scan::statvfs(&f.mount)?;
            (total > 0).then_some(FsRow {
                mount: f.mount,
                fstype: f.fstype,
                device: f.device,
                also: f.also,
                total,
                avail,
            })
        })
        .collect()
}

/// Subscribe (the menu, on open): refreshes the overview now and
/// re-measures when the cached sizes are older than [`CACHE_SECS`].
pub(crate) fn subscribe() -> watch::Receiver<StorageState> {
    rescan(false);
    STATE.subscribe()
}

/// Measure again; `force` ignores the cache (the Rescan button).
pub(crate) fn rescan(force: bool) {
    let cfg = config();
    let fresh = LAST_SCAN
        .lock()
        .ok()
        .and_then(|l| *l)
        .is_some_and(|t| t.elapsed() < Duration::from_secs(CACHE_SECS));
    let busy = STATE.borrow().scanning;
    if busy || (fresh && !force) {
        let fs = read_filesystems();
        STATE.send_if_modified(|s| {
            let changed = s.filesystems != fs;
            s.filesystems = fs;
            changed
        });
        return;
    }
    // Mark it now so a second open before the worker starts doesn't queue
    // another full scan.
    STATE.send_modify(|s| s.scanning = true);
    send(Job::Scan {
        journal_mb: cfg.journal_vacuum_mb,
    });
}

/// Clean one item with the plan the menu showed (after its confirm).
pub(crate) fn clean(id: ItemId) {
    let plan = STATE
        .borrow()
        .items
        .iter()
        .find(|r| r.id == id)
        .and_then(|r| r.plan.clone());
    if let Some(plan) = plan {
        let _ = config();
        send(Job::Clean {
            label: id.title().to_string(),
            plan,
        });
    }
}

/// Delete one top-level user-cache entry (after its confirm).
pub(crate) fn delete_cache_entry(name: String) {
    let _ = config();
    send(Job::DeleteCacheEntry(name));
}

/// The watched mount with the least room, when it is low by the rule the
/// low-space notification uses: `(mount, bytes free, percent free)`.
pub(crate) fn low_mount() -> Option<(String, u64, f64)> {
    let cfg = WATCH_CFG.lock().map(|c| c.clone()).unwrap_or_default();
    let th = plan::Threshold {
        percent: cfg.low_space_percent,
        gb: cfg.low_space_gb,
    };
    cfg.watch_mounts
        .into_iter()
        .filter_map(|m| scan::statvfs(&m).map(|(t, a)| (m, t, a)))
        .filter(|(_, total, avail)| th.is_low(*avail, *total))
        .map(|(m, total, avail)| (m, avail, plan::free_percent(avail, total)))
        .min_by(|a, b| a.2.total_cmp(&b.2))
}

/// Free space of `mount` for the pill: `(total, avail)`.
pub(crate) fn mount_space(mount: &str) -> Option<(u64, u64)> {
    scan::statvfs(mount)
}

// ── Low-space warning ────────────────────────────────────────────────────

static WATCH_CFG: LazyLock<Mutex<StorageConfig>> =
    LazyLock::new(|| Mutex::new(StorageConfig::default()));
static WATCH_NUDGE: LazyLock<tokio::sync::Notify> = LazyLock::new(tokio::sync::Notify::new);

/// Config effect (GTK thread): start the watcher once, hand it the config.
pub(crate) fn configure(cfg: &StorageConfig) {
    if let Ok(mut c) = WATCH_CFG.lock() {
        *c = cfg.clone();
    }
    if let Ok(mut m) = JOURNAL_MB.lock() {
        *m = cfg.journal_vacuum_mb;
    }
    static STARTED: OnceLock<()> = OnceLock::new();
    if !cfg.low_space_warning && STARTED.get().is_none() {
        return;
    }
    STARTED.get_or_init(|| {
        mshell_services::tokio_rt_spawn(watch_low_space());
    });
    WATCH_NUDGE.notify_one();
}

async fn watch_low_space() {
    let mut tracker = plan::LowSpaceTracker::default();
    loop {
        let cfg = WATCH_CFG.lock().map(|c| c.clone()).unwrap_or_default();
        if cfg.low_space_warning {
            let th = plan::Threshold {
                percent: cfg.low_space_percent,
                gb: cfg.low_space_gb,
            };
            let mounts = cfg.watch_mounts.clone();
            let readings = tokio::task::spawn_blocking(move || {
                mounts
                    .into_iter()
                    .filter_map(|m| scan::statvfs(&m).map(|(t, a)| (m, t, a)))
                    .collect::<Vec<_>>()
            })
            .await
            .unwrap_or_default();
            for (mount, total, avail) in readings {
                if tracker.check(&mount, avail, total, th) {
                    notify_low(&mount, total, avail);
                }
            }
        }
        tokio::select! {
            () = tokio::time::sleep(CHECK_PERIOD) => {}
            () = WATCH_NUDGE.notified() => {}
        }
    }
}

fn notify_low(mount: &str, total: u64, avail: u64) {
    let pct = plan::free_percent(avail, total);
    let urgency = if pct < 3.0 {
        Urgency::Critical
    } else {
        Urgency::Normal
    };
    let notice = Notice::new(
        "Storage",
        format!("Low disk space on {mount}"),
        format!(
            "{} free ({pct:.0}%). Open Storage to see what can be cleaned.",
            plan::format_bytes(avail)
        ),
    )
    .icon("drive-harddisk-symbolic")
    .urgency(urgency)
    .replace(format!("mshell-low-space-{mount}"))
    .action("open", "Open Storage");
    std::thread::spawn(move || {
        if ask(notice).as_deref() == Some("open") {
            // Through the shell's own bus verb, like a keybind would.
            let _ = std::process::Command::new("mshellctl")
                .args(["menu", "storage"])
                .stdin(std::process::Stdio::null())
                .status();
        }
    });
}
