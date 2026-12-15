//! Hotplug side of the display profiles: whenever the shell's monitor set
//! changes (GDK `items-changed`, also once at startup), re-read the
//! outputs on a worker thread and carry out [`plan_hotplug`].
//!
//! The decision is pure ([`crate::display_profiles`]); this file only runs
//! `wlr-randr`, remembers the last setup key and records seen outputs.

use crate::display_profiles::{
    HotplugPlan, WatchOptions, ident, plan_hotplug, setup_key, setup_label, store,
};
use crate::monitors_arrange::{parse_wlr_randr, wlr_randr_args};
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::ConfigStoreFields;
use mshell_process::desktop::{Notice, notify};
use reactive_graph::traits::GetUntracked;
use std::sync::Mutex;
use std::time::Duration;
use tracing::{info, warn};

/// Setup key of the last outputs the watcher looked at (`None` until the
/// first look after start, which never auto-configures).
static LAST_KEY: Mutex<Option<String>> = Mutex::new(None);
/// `(running, again)`: one look at a time; a change while one runs asks
/// the running worker for one more look.
static WORKER: Mutex<(bool, bool)> = Mutex::new((false, false));

/// The monitor set changed: restore / auto-configure as configured.
/// Call on the GTK main thread (reads the config store); the work runs on
/// a worker thread.
pub fn display_outputs_changed() {
    let cfg = config_manager().config().display_profiles().get_untracked();
    let opts = WatchOptions {
        auto_restore: cfg.auto_restore,
        auto_configure_new: cfg.auto_configure_new,
    };
    {
        let mut w = WORKER.lock().unwrap_or_else(|e| e.into_inner());
        if w.0 {
            w.1 = true;
            return;
        }
        *w = (true, false);
    }
    std::thread::Builder::new()
        .name("display-profiles".into())
        .spawn(move || {
            loop {
                // Let the compositor finish bringing the outputs up first.
                std::thread::sleep(Duration::from_millis(800));
                look(opts);
                let mut w = WORKER.lock().unwrap_or_else(|e| e.into_inner());
                if !std::mem::take(&mut w.1) {
                    w.0 = false;
                    break;
                }
            }
        })
        .map_err(|e| {
            warn!("display profiles: cannot spawn watcher: {e}");
            *WORKER.lock().unwrap_or_else(|e| e.into_inner()) = (false, false);
        })
        .ok();
}

fn read_outputs() -> Option<Vec<crate::monitors_arrange::Head>> {
    let out = std::process::Command::new("wlr-randr")
        .arg("--json")
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_wlr_randr(&String::from_utf8_lossy(&out.stdout)).ok()
}

fn look(opts: WatchOptions) {
    let Some(live) = read_outputs() else {
        return;
    };
    let key = setup_key(&live);
    let previous = LAST_KEY
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .replace(key.clone());
    let s = store();
    s.ensure_loaded();
    let doc = s.snapshot().value;
    let plan = plan_hotplug(&doc, &live, previous.as_deref(), opts);

    // Record every connected output as seen (after planning, so a new one
    // still counts as new this time).
    let idents: Vec<String> = live.iter().map(ident).collect();
    if idents.iter().any(|i| !doc.seen.contains(i)) {
        let _ = s.update(|d| d.seen.extend(idents));
    }

    let (target, what) = match plan {
        HotplugPlan::Nothing => return,
        HotplugPlan::Restore(t) => (t, "Restored the saved layout"),
        HotplugPlan::AutoConfigure(t, _) => (t, "Configured the new monitor"),
    };
    let status = std::process::Command::new("wlr-randr")
        .args(wlr_randr_args(&target))
        .stdin(std::process::Stdio::null())
        .status();
    match status {
        Ok(st) if st.success() => {
            info!(setup = %key, "display profiles: {what}");
            notify(
                Notice::new("Displays", what.to_string(), setup_label(&key))
                    .icon("video-display-symbolic")
                    .replace("mshell-display-profile"),
            );
        }
        Ok(st) => warn!(setup = %key, "display profiles: wlr-randr exited {st}"),
        Err(e) => warn!(setup = %key, "display profiles: wlr-randr: {e}"),
    }
}
