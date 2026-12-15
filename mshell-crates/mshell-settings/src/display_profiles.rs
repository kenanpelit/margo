//! Display profiles: one remembered monitor layout per *set* of connected
//! outputs (a "setup"), restored on hotplug, docking and login.
//!
//! A setup is keyed by each output's EDID identity (make, model, serial),
//! so the same monitors on different ports still match; outputs that
//! report no identity fall back to their connector name. The key covers
//! every connected output, enabled or not.
//!
//! Pure: [`setup_key`], [`capture`], [`restore`], [`auto_configure`] and
//! [`plan_hotplug`] take and return [`Head`]s. The process-wide store
//! ([`store`], `$XDG_DATA_HOME/mshell/display-profiles.json`) and the
//! hotplug watcher (`display_profiles_watch`) are the only I/O.

use crate::monitors_arrange::{Head, Mode, TRANSFORMS, normalise_origin};
use mshell_config::doc_store::DocStore;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, LazyLock};

/// Pixel density that maps to scale 1.0 on an external monitor.
pub(crate) const EXTERNAL_PPI: f64 = 110.0;
/// Pixel density that maps to scale 1.0 on a laptop panel (viewed closer).
pub(crate) const INTERNAL_PPI: f64 = 140.0;

/// One output in a saved layout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct SavedOutput {
    /// [`ident`] of the output this entry belongs to.
    pub ident: String,
    /// Connector it was on when saved (tie-break for identical monitors).
    pub name: String,
    pub enabled: bool,
    #[serde(default)]
    pub width: i32,
    #[serde(default)]
    pub height: i32,
    #[serde(default)]
    pub refresh: f64,
    pub x: i32,
    pub y: i32,
    /// One of [`TRANSFORMS`].
    pub transform: String,
    pub scale: f64,
    #[serde(default)]
    pub adaptive_sync: bool,
}

/// A saved layout for one setup.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub(crate) struct Profile {
    pub outputs: Vec<SavedOutput>,
    /// Unix seconds of the last save.
    #[serde(default)]
    pub saved_at: u64,
}

/// The whole `display-profiles.json` document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub(crate) struct ProfileDoc {
    /// Setup key → layout.
    #[serde(default)]
    pub profiles: BTreeMap<String, Profile>,
    /// Every output identity ever connected, so "new monitor" means new.
    #[serde(default)]
    pub seen: BTreeSet<String>,
}

pub(crate) fn store_path() -> PathBuf {
    margo_fs::xdg::data_home()
        .join("mshell")
        .join("display-profiles.json")
}

/// The one profile document the Monitors page and the watcher share.
pub(crate) fn store() -> &'static Arc<DocStore<ProfileDoc>> {
    static STORE: LazyLock<Arc<DocStore<ProfileDoc>>> =
        LazyLock::new(|| DocStore::new("Display profiles", store_path()));
    &STORE
}

fn meaningful(s: &str) -> bool {
    let t = s.trim();
    !t.is_empty() && !t.eq_ignore_ascii_case("unknown")
}

/// Stable identity of one output: `make model serial` when the EDID says
/// anything, else `connector:<name>`.
pub(crate) fn ident(h: &Head) -> String {
    let parts: Vec<&str> = [&h.make, &h.model, &h.serial]
        .into_iter()
        .map(String::as_str)
        .filter(|s| meaningful(s))
        .collect();
    if parts.is_empty() {
        format!("connector:{}", h.name)
    } else {
        parts.join(" ")
    }
}

/// The setup key: every connected output's identity, sorted, joined.
/// Order-independent, and the same for any arrangement of one set.
pub(crate) fn setup_key(heads: &[Head]) -> String {
    let mut ids: Vec<String> = heads.iter().map(ident).collect();
    ids.sort();
    ids.join(" + ")
}

/// Short human label for a setup key ("2 outputs: DELL U2720Q + eDP-1").
pub(crate) fn setup_label(key: &str) -> String {
    let parts: Vec<&str> = key
        .split(" + ")
        .map(|p| p.strip_prefix("connector:").unwrap_or(p))
        .collect();
    let n = parts.len();
    format!(
        "{n} output{}: {}",
        if n == 1 { "" } else { "s" },
        parts.join(" + ")
    )
}

/// Snapshot the current layout.
pub(crate) fn capture(heads: &[Head], now: u64) -> Profile {
    Profile {
        outputs: heads
            .iter()
            .map(|h| {
                let m = h.mode.unwrap_or(Mode {
                    width: 0,
                    height: 0,
                    refresh: 0.0,
                    preferred: false,
                });
                SavedOutput {
                    ident: ident(h),
                    name: h.name.clone(),
                    enabled: h.enabled,
                    width: m.width,
                    height: m.height,
                    refresh: m.refresh,
                    x: h.x,
                    y: h.y,
                    transform: TRANSFORMS[h.transform.min(7)].to_string(),
                    scale: h.scale,
                    adaptive_sync: h.adaptive_sync,
                }
            })
            .collect(),
        saved_at: now,
    }
}

/// The advertised mode closest to a saved one (same size, nearest
/// refresh within 0.5 Hz).
fn find_mode(h: &Head, s: &SavedOutput) -> Option<Mode> {
    h.modes
        .iter()
        .filter(|m| m.width == s.width && m.height == s.height)
        .filter(|m| (m.refresh - s.refresh).abs() < 0.5)
        .min_by(|a, b| {
            (a.refresh - s.refresh)
                .abs()
                .total_cmp(&(b.refresh - s.refresh).abs())
        })
        .copied()
}

/// Apply a saved profile to the live outputs. Each saved entry claims the
/// live output with the same identity, preferring the same connector when
/// two identical monitors are attached. Outputs the profile does not
/// mention keep their live state. A saved mode the output no longer
/// advertises keeps the live mode.
pub(crate) fn restore(profile: &Profile, live: &[Head]) -> Vec<Head> {
    let mut out = live.to_vec();
    let mut claimed = vec![false; out.len()];
    // Exact connector matches first, so identical monitors keep their ports.
    let mut order: Vec<&SavedOutput> = profile.outputs.iter().collect();
    order.sort_by_key(|s| !live.iter().any(|h| h.name == s.name && ident(h) == s.ident));
    for s in order {
        let pick = out
            .iter()
            .enumerate()
            .filter(|(i, h)| !claimed[*i] && ident(h) == s.ident)
            .max_by_key(|(_, h)| h.name == s.name)
            .map(|(i, _)| i);
        let Some(i) = pick else { continue };
        claimed[i] = true;
        let h = &mut out[i];
        h.enabled = s.enabled;
        if let Some(m) = find_mode(h, s) {
            h.mode = Some(m);
        }
        h.x = s.x;
        h.y = s.y;
        h.transform = TRANSFORMS
            .iter()
            .position(|t| *t == s.transform)
            .unwrap_or(0);
        if s.scale > 0.0 {
            h.scale = s.scale;
        }
        h.adaptive_sync = s.adaptive_sync;
    }
    // Never leave every screen dark.
    if !out.is_empty() && out.iter().all(|h| !h.enabled) {
        let i = out.iter().position(|h| is_internal(&h.name)).unwrap_or(0);
        out[i].enabled = true;
    }
    out
}

/// Laptop panel connectors.
pub(crate) fn is_internal(name: &str) -> bool {
    ["eDP", "LVDS", "DSI"].iter().any(|p| name.starts_with(p))
}

/// Native resolution (the preferred mode's size, else the largest) at its
/// highest refresh rate.
pub(crate) fn best_mode(h: &Head) -> Option<Mode> {
    let (w, hh) = h
        .modes
        .iter()
        .find(|m| m.preferred)
        .map(|m| (m.width, m.height))
        .or_else(|| h.resolutions().first().copied())?;
    h.rates(w, hh).first().copied()
}

/// Scale from pixel density: `ppi / target`, rounded to 0.25 and clamped
/// to 1–3. `None` when the output reports no usable physical size.
pub(crate) fn dpi_scale(name: &str, mode: Mode, phys_mm: (i32, i32)) -> Option<f64> {
    let (pw, ph) = phys_mm;
    if pw <= 0 || ph <= 0 || mode.width <= 0 || mode.height <= 0 {
        return None;
    }
    let diag_px = f64::from(mode.width).hypot(f64::from(mode.height));
    let diag_in = f64::from(pw).hypot(f64::from(ph)) / 25.4;
    // A "physical size" under 5" is an aspect-ratio placeholder, not a size.
    if diag_in < 5.0 {
        return None;
    }
    let target = if is_internal(name) {
        INTERNAL_PPI
    } else {
        EXTERNAL_PPI
    };
    let raw = (diag_px / diag_in) / target;
    Some(((raw * 4.0).round() / 4.0).clamp(1.0, 3.0))
}

/// Defaults for a monitor never seen before: on, native resolution at the
/// highest refresh rate, DPI scale (the live scale when the size is
/// unknown), placed to the right of everything else.
pub(crate) fn auto_configure(live: &[Head], fresh: &BTreeSet<String>) -> Vec<Head> {
    let mut out = live.to_vec();
    let mut right = out
        .iter()
        .filter(|h| h.enabled && !fresh.contains(&ident(h)))
        .map(|h| h.x + h.logical_size().0)
        .max()
        .unwrap_or(0);
    for h in out.iter_mut().filter(|h| fresh.contains(&ident(h))) {
        h.enabled = true;
        if let Some(m) = best_mode(h) {
            h.mode = Some(m);
            if let Some(s) = dpi_scale(&h.name, m, h.phys_mm) {
                h.scale = s;
            }
        }
        h.x = right;
        h.y = 0;
        right += h.logical_size().0;
    }
    normalise_origin(&mut out);
    out
}

/// What the watcher should do after the connected outputs changed.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum HotplugPlan {
    /// Same setup as last time, nothing saved, or already in place.
    Nothing,
    /// Put the saved layout for this setup back.
    Restore(Vec<Head>),
    /// Configure the never-seen outputs (identities listed) with defaults.
    AutoConfigure(Vec<Head>, Vec<String>),
}

/// The switches the watcher runs under (`display_profiles.*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WatchOptions {
    pub auto_restore: bool,
    pub auto_configure_new: bool,
}

/// Decide what to do for `live`. `previous_key` is the setup seen last
/// time (`None` on the first look after mshell starts: a saved layout is
/// still restored, but outputs are never auto-configured at login — they
/// keep what margo's monitor rules gave them and are only recorded).
pub(crate) fn plan_hotplug(
    doc: &ProfileDoc,
    live: &[Head],
    previous_key: Option<&str>,
    opts: WatchOptions,
) -> HotplugPlan {
    if live.is_empty() {
        return HotplugPlan::Nothing;
    }
    let key = setup_key(live);
    if previous_key == Some(key.as_str()) {
        return HotplugPlan::Nothing;
    }
    if let Some(profile) = doc.profiles.get(&key) {
        if !opts.auto_restore {
            return HotplugPlan::Nothing;
        }
        let target = restore(profile, live);
        return if target == live {
            HotplugPlan::Nothing
        } else {
            HotplugPlan::Restore(target)
        };
    }
    if !opts.auto_configure_new || previous_key.is_none() {
        return HotplugPlan::Nothing;
    }
    let fresh: BTreeSet<String> = live
        .iter()
        .map(ident)
        .filter(|i| !doc.seen.contains(i))
        .collect();
    if fresh.is_empty() {
        return HotplugPlan::Nothing;
    }
    let target = auto_configure(live, &fresh);
    if target == live {
        HotplugPlan::Nothing
    } else {
        HotplugPlan::AutoConfigure(target, fresh.into_iter().collect())
    }
}

/// Unix seconds now.
pub(crate) fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monitors_arrange::parse_wlr_randr;

    const DOCKED: &str = r#"[
      {"name":"eDP-1","make":"BOE","model":"0x0BCA","serial":"Unknown",
       "physical_size":{"width":300,"height":190},"enabled":true,
       "modes":[{"width":2880,"height":1800,"refresh":120.0,"preferred":true,"current":false},
                {"width":2880,"height":1800,"refresh":60.0,"preferred":false,"current":true},
                {"width":1920,"height":1200,"refresh":60.0,"preferred":false,"current":false}],
       "position":{"x":0,"y":0},"transform":"normal","scale":1.0,"adaptive_sync":false},
      {"name":"DP-3","make":"Dell Inc.","model":"U2720Q","serial":"ABC123",
       "physical_size":{"width":600,"height":340},"enabled":true,
       "modes":[{"width":3840,"height":2160,"refresh":60.0,"preferred":true,"current":false},
                {"width":2560,"height":1440,"refresh":144.0,"preferred":false,"current":true},
                {"width":2560,"height":1440,"refresh":59.95,"preferred":false,"current":false}],
       "position":{"x":2880,"y":0},"transform":"normal","scale":1.0,"adaptive_sync":false}
    ]"#;

    fn docked() -> Vec<Head> {
        parse_wlr_randr(DOCKED).unwrap()
    }

    fn opts(auto_restore: bool, auto_configure_new: bool) -> WatchOptions {
        WatchOptions {
            auto_restore,
            auto_configure_new,
        }
    }

    #[test]
    fn ident_prefers_edid_and_falls_back_to_the_connector() {
        let hs = docked();
        assert_eq!(ident(&hs[0]), "BOE 0x0BCA");
        assert_eq!(ident(&hs[1]), "Dell Inc. U2720Q ABC123");
        let mut anon = hs[1].clone();
        anon.make = "Unknown".into();
        anon.model = String::new();
        anon.serial = "unknown".into();
        assert_eq!(ident(&anon), "connector:DP-3");
    }

    #[test]
    fn setup_key_is_order_independent_and_covers_disabled_outputs() {
        let mut hs = docked();
        let a = setup_key(&hs);
        hs.reverse();
        assert_eq!(setup_key(&hs), a);
        hs[0].enabled = false;
        assert_eq!(setup_key(&hs), a);
        assert_eq!(a, "BOE 0x0BCA + Dell Inc. U2720Q ABC123");
        assert_eq!(setup_key(&hs[..1]), "Dell Inc. U2720Q ABC123");
        assert_eq!(
            setup_label("connector:HDMI-A-1 + BOE"),
            "2 outputs: HDMI-A-1 + BOE"
        );
    }

    #[test]
    fn capture_then_restore_round_trips_the_layout() {
        let mut saved = docked();
        saved[1].mode = Some(saved[1].rates(2560, 1440)[1]); // 59.95
        saved[1].x = 0;
        saved[0].x = 2560;
        saved[0].scale = 1.75;
        saved[1].transform = 1;
        let profile = capture(&saved, 7);
        assert_eq!(profile.saved_at, 7);
        assert_eq!(profile.outputs[1].transform, "90");
        // The JSON survives a round trip too.
        let json = serde_json::to_string(&profile).unwrap();
        let back: Profile = serde_json::from_str(&json).unwrap();
        assert_eq!(back, profile);

        let restored = restore(&back, &docked());
        assert_eq!(restored, saved);
    }

    #[test]
    fn restore_matches_by_identity_not_port() {
        let saved = docked();
        let profile = capture(&saved, 0);
        // The Dell moved from DP-3 to HDMI-A-1.
        let mut live = docked();
        live[1].name = "HDMI-A-1".into();
        live[1].x = 99;
        let out = restore(&profile, &live);
        assert_eq!(out[1].name, "HDMI-A-1");
        assert_eq!(out[1].x, 2880);
    }

    #[test]
    fn restore_keeps_the_live_mode_when_the_saved_one_is_gone() {
        let mut profile = capture(&docked(), 0);
        profile.outputs[1].width = 1024;
        profile.outputs[1].height = 768;
        let out = restore(&profile, &docked());
        assert_eq!(out[1].mode, docked()[1].mode);
    }

    #[test]
    fn restore_never_turns_every_screen_off() {
        let mut profile = capture(&docked(), 0);
        for o in &mut profile.outputs {
            o.enabled = false;
        }
        let out = restore(&profile, &docked());
        assert!(out.iter().find(|h| h.name == "eDP-1").unwrap().enabled);
        assert!(!out.iter().find(|h| h.name == "DP-3").unwrap().enabled);
    }

    #[test]
    fn identical_monitors_keep_their_ports() {
        let mut live = docked();
        let mut twin = live[1].clone();
        twin.name = "DP-4".into();
        twin.x = 5440;
        live.push(twin);
        let mut saved = live.clone();
        saved[1].y = 10; // DP-3
        saved[2].y = 20; // DP-4
        let out = restore(&capture(&saved, 0), &live);
        assert_eq!(out[1].y, 10);
        assert_eq!(out[2].y, 20);
    }

    #[test]
    fn best_mode_is_native_at_the_highest_refresh() {
        let hs = docked();
        let m = best_mode(&hs[0]).unwrap();
        assert_eq!((m.width, m.height, m.refresh), (2880, 1800, 120.0));
        let m = best_mode(&hs[1]).unwrap();
        assert_eq!((m.width, m.height), (3840, 2160));
    }

    #[test]
    fn dpi_scale_rounds_to_quarters_and_clamps() {
        let m = |w, h| Mode {
            width: w,
            height: h,
            refresh: 60.0,
            preferred: true,
        };
        // 27" 2560x1440 ≈ 109 PPI → 1.0.
        assert_eq!(dpi_scale("DP-1", m(2560, 1440), (597, 336)), Some(1.0));
        // 14" 2880x1800 panel ≈ 243 PPI / 140 → 1.75.
        assert_eq!(dpi_scale("eDP-1", m(2880, 1800), (302, 189)), Some(1.75));
        // 27" 4K ≈ 163 PPI / 110 → 1.5.
        assert_eq!(dpi_scale("DP-2", m(3840, 2160), (597, 336)), Some(1.5));
        // Unknown or placeholder sizes give no opinion.
        assert_eq!(dpi_scale("HDMI-A-1", m(1920, 1080), (0, 0)), None);
        assert_eq!(dpi_scale("HDMI-A-1", m(1920, 1080), (16, 9)), None);
        // A huge PPI clamps to 3.
        assert_eq!(dpi_scale("DP-1", m(7680, 4320), (120, 70)), Some(3.0));
    }

    #[test]
    fn auto_configure_only_touches_fresh_outputs_and_places_them_right() {
        let live = docked();
        let fresh: BTreeSet<String> = [ident(&live[1])].into_iter().collect();
        let out = auto_configure(&live, &fresh);
        assert_eq!(out[0], live[0]);
        let dell = &out[1];
        assert_eq!(dell.mode.unwrap().width, 3840);
        assert_eq!(dell.scale, 1.5);
        assert_eq!((dell.x, dell.y), (2880, 0));
    }

    #[test]
    fn plan_restores_a_saved_setup_and_skips_one_already_in_place() {
        let live = docked();
        let mut wanted = live.clone();
        wanted[0].scale = 2.0;
        let mut doc = ProfileDoc::default();
        doc.profiles.insert(setup_key(&live), capture(&wanted, 0));
        match plan_hotplug(&doc, &live, None, opts(true, false)) {
            HotplugPlan::Restore(t) => assert_eq!(t, wanted),
            other => panic!("expected Restore, got {other:?}"),
        }
        assert_eq!(
            plan_hotplug(&doc, &wanted, None, opts(true, false)),
            HotplugPlan::Nothing
        );
        // Same setup as last time: nothing, even if it drifted.
        let key = setup_key(&live);
        assert_eq!(
            plan_hotplug(&doc, &live, Some(&key), opts(true, false)),
            HotplugPlan::Nothing
        );
        // Switched off.
        assert_eq!(
            plan_hotplug(&doc, &live, None, opts(false, true)),
            HotplugPlan::Nothing
        );
    }

    #[test]
    fn plan_auto_configures_only_new_monitors_on_a_real_hotplug() {
        let live = docked();
        let mut doc = ProfileDoc::default();
        doc.seen.insert(ident(&live[0]));
        let laptop_only = setup_key(&live[..1]);
        // At login (no previous setup) nothing is auto-configured.
        assert_eq!(
            plan_hotplug(&doc, &live, None, opts(true, true)),
            HotplugPlan::Nothing
        );
        // Off by default.
        assert_eq!(
            plan_hotplug(&doc, &live, Some(&laptop_only), opts(true, false)),
            HotplugPlan::Nothing
        );
        match plan_hotplug(&doc, &live, Some(&laptop_only), opts(true, true)) {
            HotplugPlan::AutoConfigure(t, ids) => {
                assert_eq!(ids, vec![ident(&live[1])]);
                assert_eq!(t[1].mode.unwrap().width, 3840);
            }
            other => panic!("expected AutoConfigure, got {other:?}"),
        }
        // Once seen, it is not new any more.
        doc.seen.insert(ident(&live[1]));
        assert_eq!(
            plan_hotplug(&doc, &live, Some(&laptop_only), opts(true, true)),
            HotplugPlan::Nothing
        );
        assert_eq!(
            plan_hotplug(&doc, &[], Some(&laptop_only), opts(true, true)),
            HotplugPlan::Nothing
        );
    }

    #[test]
    fn an_older_or_partial_document_parses() {
        let doc: ProfileDoc = serde_json::from_str("{}").unwrap();
        assert!(doc.profiles.is_empty());
        let doc: ProfileDoc = serde_json::from_str(
            r#"{"profiles":{"k":{"outputs":[{"ident":"a","name":"DP-1","enabled":true,
                "x":0,"y":0,"transform":"normal","scale":1.0}]}}}"#,
        )
        .unwrap();
        assert_eq!(doc.profiles["k"].outputs[0].width, 0);
    }
}
