//! Action dispatcher.
//!
//! Each `match` arm below maps an action name (`view`, `setlayout`,
//! `spawn`, …) to its compositor-side implementation. The action
//! name comes from one of three sources:
//!
//!   1. **Keybinds** parsed from `config.conf` — the parser produces
//!      a `KeyBinding { action, arg, .. }` and the keyboard handler
//!      calls this function directly.
//!   2. **socket `dispatch` requests** from `mctl dispatch <name> [args…]`.
//!      The IPC handler decodes the 5 string slots into an `Arg`
//!      and calls in.
//!   3. **Gesture / mouse / axis binds** — same handler shape, just
//!      a different action name pool.
//!
//! ## Reading `arg`
//!
//! The slot-to-field mapping is documented in detail on the
//! `margo_config::Arg` struct (see `margo-config/src/types.rs`).
//! TL;DR for handler authors:
//!
//! * `arg.i` / `arg.i2` — numeric args 1 / 2 (i32, default 0).
//! * `arg.f`            — numeric arg 3 (f32, default 0.0).
//! * `arg.v` / `arg.v2` — primary / secondary string. `Some` when
//!   the wire slot was non-empty.
//! * `arg.v3` / `arg.ui` / `arg.ui2` / `arg.f2` — bind-only,
//!   populated by the config parser. NOT on the IPC wire.
//!
//! ## Footgun
//!
//! When passing a string from `mctl` (slot 4 → `arg.v`), the three
//! preceding slots **must be empty strings** — they're numeric-
//! parsed and dropped on a non-numeric value, so the right behavior
//! is to leave them blank. Three CLI bugs (`mctl theme default`,
//! `mctl session load <path>`, `mctl run <script>`) landed in
//! 0.1.5 / 0.1.6 with the string in slot 1; their fix was to move
//! the payload to slot 4. Look at `mctl::Command::Theme` /
//! `Command::Run` / `Command::SessionLoad` for the canonical
//! "empty,empty,empty,STRING,empty" pattern.

#![allow(dead_code)]
use margo_config::Arg;
use tracing::debug;

use crate::layout::LayoutId;
use crate::state::MargoState;
use crate::state::mru_switcher::MruDirection;

mod sendkey;

/// Canonical, ordered layout list — the index space `mctl layout
/// <index>` (and the legacy dwl-ipc `SetLayout`) addresses. Kept in
/// sync with the `layouts` array in the state snapshot.
const ALL_LAYOUTS: &[LayoutId] = &[
    LayoutId::Tile,
    LayoutId::Scroller,
    LayoutId::Grid,
    LayoutId::Monocle,
    LayoutId::Deck,
    LayoutId::CenterTile,
    LayoutId::RightTile,
    LayoutId::TgMix,
    LayoutId::Dwindle,
    LayoutId::Floating,
];

/// What `dispatch_action` did with a request. The IPC layer must not
/// paper `Unknown` or `Failed` over as `{"ok":true}`: a caller typo
/// (`mctl dispatch focuslsat`), a reload margo refused, or a mirror /
/// output request naming no output must make the CLI exit non-zero so
/// scripts (and Settings pages) notice. Handlers that report failure
/// return `Failed` with the reason; the rest still log their own errors
/// and report `Handled`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DispatchOutcome {
    Handled,
    Unknown,
    /// Recognised, but refused or failed; the text says why.
    Failed(String),
}

/// The output named by `arg.v`, or the `Failed` reply for a missing or
/// unknown name.
fn named_output(state: &MargoState, arg: &Arg) -> Result<usize, DispatchOutcome> {
    let Some(name) = arg.v.as_deref().filter(|n| !n.is_empty()) else {
        return Err(DispatchOutcome::Failed("an output name is needed".into()));
    };
    state
        .monitors
        .iter()
        .position(|m| m.name == name)
        .ok_or_else(|| DispatchOutcome::Failed(format!("no output named {name}")))
}

/// Switch output `idx` off; the `Failed` reply when margo refuses (it is
/// the last output on).
fn switch_output_off(state: &mut MargoState, idx: usize) -> Result<(), DispatchOutcome> {
    if !state.disable_monitor(idx) && state.monitors[idx].enabled {
        return Err(DispatchOutcome::Failed(format!(
            "cannot switch {} off: no other output is on",
            state.monitors[idx].name
        )));
    }
    Ok(())
}

pub fn dispatch_action(state: &mut MargoState, action: &str, arg: &Arg) -> DispatchOutcome {
    debug!(action = %action, "dispatch");
    match action {
        "quit" => state.should_quit = true,
        "session_end" => state.session_end(arg.v.as_deref().unwrap_or("")),
        // Ctrl+Alt+F<n> (injected by margo-config). Only the udev backend
        // owns a seat; nested (winit) margo ignores it.
        "chvt" => {
            if let Some(backend) = state.udev_backend.as_ref() {
                backend.borrow_mut().change_vt(arg.ui as i32);
            }
        }
        "debug_dump" | "debug-dump" | "diagnose" => state.debug_dump(),
        // Runtime compositor wallpaper (see `crate::wallpaper::runtime`): a
        // shell hands margo its image instead of drawing it in a layer
        // surface. `arg.v` is the whole tail.
        "wallpaper_set" => return state.wallpaper_set(arg.v.as_deref().unwrap_or("")),
        "wallpaper_update" => return state.wallpaper_update(arg.v.as_deref().unwrap_or("")),
        "wallpaper_clear" => return state.wallpaper_clear(arg.v.as_deref().unwrap_or("")),
        // Cycle the keyboard to the next configured xkb layout. Driven
        // by a keybind or the shell's keyboard-layout pill (via mctl).
        "cyclekblayout" | "cycle_kb_layout" | "cycle-kb-layout" => state.cycle_keyboard_layout(),
        // Emergency escape from a stuck lock screen. Tears down the
        // current ext_session_lock from the compositor side without
        // requiring the locker client to cooperate — useful when
        // noctalia/Quickshell can't accept keyboard input and the user
        // would otherwise have to switch to a TTY (or reboot) to
        // recover. This action is whitelisted in handle_keyboard so
        // it works *even while* `session_locked` is true.
        "force_unlock" | "force-unlock" => state.force_unlock(),
        "moveresize" => {
            // mango legacy: arg `curmove` → start move grab; `curresize`
            // → start resize grab. Anything else falls back to move.
            match arg.v.as_deref().unwrap_or("curmove") {
                "curresize" | "resize" => state.start_interactive_resize(),
                _ => state.start_interactive_move(),
            }
        }
        // xdg-desktop-portal GlobalShortcuts registration — sent by
        // margo-portal over the control socket (see global_shortcuts.rs).
        "global_shortcuts_bind" => {
            if let Some(v) = arg.v.as_deref() {
                state.global_shortcuts_bind(v);
            }
        }
        "global_shortcuts_unbind" => {
            if let Some(v) = arg.v.as_deref() {
                state.global_shortcuts_unbind(v);
            }
        }
        "session_save" | "save_session" => {
            let path = match crate::session::session_path() {
                Ok(p) => p,
                Err(e) => {
                    tracing::error!(error = ?e, "session_save: resolve path");
                    return DispatchOutcome::Handled;
                }
            };
            let snap = crate::session::SessionSnapshot::capture(state);
            let n = snap.monitors.len();
            let w = snap.windows.len();
            match crate::session::save_to(&path, &snap) {
                Ok(()) => {
                    tracing::info!(target: "session", "saved {n} monitors to {path:?}");
                    let _ = crate::utils::spawn([
                        "notify-send",
                        "-a",
                        "margo",
                        "-i",
                        "document-save",
                        "-t",
                        "1500",
                        "Margo session",
                        &format!("Saved {n} monitor(s), {w} window(s)"),
                    ]);
                }
                Err(e) => {
                    tracing::error!(target: "session", "save failed: {e:?}");
                    let _ = crate::utils::spawn([
                        "notify-send",
                        "-a",
                        "margo",
                        "-i",
                        "dialog-error",
                        "-t",
                        "3000",
                        "Margo session save failed",
                        &format!("{e}"),
                    ]);
                }
            }
        }
        "session_load" | "load_session" => {
            let path = match crate::session::session_path() {
                Ok(p) => p,
                Err(e) => {
                    tracing::error!(error = ?e, "session_load: resolve path");
                    return DispatchOutcome::Handled;
                }
            };
            let snap = match crate::session::load_from(&path) {
                Ok(s) => s,
                Err(e) => {
                    tracing::warn!(target: "session", "load failed: {e:?}");
                    let _ = crate::utils::spawn([
                        "notify-send",
                        "-a",
                        "margo",
                        "-i",
                        "dialog-warning",
                        "-t",
                        "3000",
                        "Margo session load failed",
                        &format!("{e}"),
                    ]);
                    return DispatchOutcome::Handled;
                }
            };
            let applied = crate::session::apply_to_state(state, &snap);
            tracing::info!(target: "session", "loaded {applied} monitors from {path:?}");
            let mut summary = format!("Restored {applied} monitor(s)");
            if state.config.session_restore_windows {
                let r = state.restore_session_windows(&snap);
                summary.push_str(&format!(
                    ", moved {} window(s), launched {} app(s)",
                    r.moved, r.launched
                ));
            }
            let _ = crate::utils::spawn([
                "notify-send",
                "-a",
                "margo",
                "-i",
                "document-open",
                "-t",
                "1500",
                "Margo session",
                &summary,
            ]);
        }
        "theme" | "set_theme" => {
            let name = arg.v.as_deref().unwrap_or("default");
            match state.apply_theme_preset(name) {
                Ok(()) => {
                    let _ = crate::utils::spawn([
                        "notify-send",
                        "-a",
                        "margo",
                        "-i",
                        "preferences-desktop-theme",
                        "-t",
                        "1500",
                        "Margo theme",
                        name,
                    ]);
                }
                Err(e) => {
                    tracing::warn!(error = %e, "theme preset failed");
                    let _ = crate::utils::spawn([
                        "notify-send",
                        "-a",
                        "margo",
                        "-i",
                        "dialog-warning",
                        "-t",
                        "3000",
                        "Margo theme",
                        &e,
                    ]);
                }
            }
        }
        "force_send_frame_callbacks" | "force-send-frame-callbacks" => {
            state.force_send_frame_callbacks()
        }
        "loglevel" | "log_level" => {
            let level = arg.v.as_deref().unwrap_or("info");
            match crate::LOG_HANDLE.get() {
                Some(h) => match h.set_level(level) {
                    Ok(()) => tracing::info!("file log level set to {level}"),
                    Err(e) => tracing::warn!("loglevel: {e}"),
                },
                None => tracing::warn!("loglevel: log handle not initialised"),
            }
        }
        "logenabled" | "log_enabled" => {
            let on = matches!(
                arg.v
                    .as_deref()
                    .unwrap_or("true")
                    .trim()
                    .to_ascii_lowercase()
                    .as_str(),
                "1" | "true" | "on" | "yes" | "enable" | "enabled"
            );
            match crate::LOG_HANDLE.get() {
                Some(h) => {
                    let _ = h.set_enabled(on);
                    tracing::info!("file logging {}", if on { "enabled" } else { "disabled" });
                }
                None => tracing::warn!("logenabled: log handle not initialised"),
            }
        }
        "reload" | "reload_config" => match state.reload_config_requested(arg.v.as_deref()) {
            Ok(()) => {
                // Reload succeeded — but warnings from the validator
                // pass survive into `last_reload_diagnostics` (the
                // compositor only refused to apply on *errors*).
                // Surface them so the user knows the reload technically
                // worked but with N typos / orphan keys silently
                // defaulted. Body text routes the user to `mctl
                // config-errors` for the full list.
                let warn_count = state
                    .last_reload_diagnostics
                    .iter()
                    .filter(|d| matches!(d.severity, margo_config::diagnostics::Severity::Warning,))
                    .count();
                if warn_count > 0 {
                    tracing::info!("config reloaded with {warn_count} warning(s)");
                    let body = format!(
                        "Reload OK but {warn_count} warning{} — run `mctl config-errors`",
                        if warn_count == 1 { "" } else { "s" }
                    );
                    let _ = crate::utils::spawn([
                        "notify-send",
                        "-a",
                        "margo",
                        "-i",
                        "dialog-warning",
                        "-u",
                        "normal",
                        "-t",
                        "5000",
                        "Margo: config reloaded with warnings",
                        body.as_str(),
                    ]);
                } else {
                    tracing::info!("config reloaded");
                    let _ = crate::utils::spawn([
                        "notify-send",
                        "-a",
                        "margo",
                        "-i",
                        "preferences-system",
                        "-t",
                        "2500",
                        "Margo",
                        "Config reloaded ✓",
                    ]);
                }
            }
            Err(e) => {
                tracing::error!(error = ?e, "reload config failed");
                let _ = crate::utils::spawn([
                    "notify-send",
                    "-a",
                    "margo",
                    "-i",
                    "dialog-error",
                    "-u",
                    "critical",
                    "-t",
                    "5000",
                    "Margo: config reload failed",
                    &format!("{e}"),
                ]);
                return DispatchOutcome::Failed(format!(
                    "config reload failed (the previous config stays): {e:#}"
                ));
            }
        },
        "spawn" => {
            if let Some(cmd) = &arg.v {
                if let Err(e) = crate::utils::spawn_shell(cmd) {
                    tracing::error!(cmd = %cmd, error = ?e, "spawn failed");
                }
            }
        }

        // Inject a synthetic key combo into the focused window (optionally
        // app-id gated, with a fallback action). See `sendkey.rs`.
        "sendkey" => state.send_key(arg),

        // ── Twilight (built-in blue-light filter) ───────────────────
        // All four follow the same shape: mutate `state.twilight.engine`
        // and then force a resample via `tick_twilight()` so the
        // change lands on the very next frame instead of waiting
        // for the calloop timer.
        "twilight_preview" => {
            // arg.i = Kelvin, arg.i2 = gamma % (0 ⇒ keep current 100)
            let k = if arg.i > 0 { arg.i as u32 } else { 4000 };
            let g = if arg.i2 > 0 { arg.i2 as u32 } else { 100 };
            state.twilight.engine.set_preview(k, g);
            state.force_tick_twilight();
            tracing::info!(temp_k = k, gamma_pct = g, "twilight preview");
        }
        "twilight_test" => {
            // arg.i = duration seconds (clamped 1–60 in the CLI)
            let dur_s = if arg.i > 0 { arg.i as u64 } else { 5 };
            state.twilight.engine.start_test(dur_s.saturating_mul(1000));
            state.force_tick_twilight();
            tracing::info!(duration_s = dur_s, "twilight test: sweeping day→night");
        }
        "twilight_reset" => {
            state.twilight.engine.reset();
            state.force_tick_twilight();
            tracing::info!("twilight reset to schedule");
        }
        "twilight_toggle" => {
            state.config.twilight = !state.config.twilight;
            state.twilight.engine.reset();
            state.force_tick_twilight();
            tracing::info!(enabled = state.config.twilight, "twilight toggled");
        }
        "twilight_set" => {
            // arg.v = "field=value" (e.g. "day_temp=5500"). Live
            // config tweak — survives until next reload, not
            // persisted to disk.
            if let Some(spec) = arg.v.as_deref() {
                if let Some((field, raw_val)) = spec.split_once('=') {
                    let field = field.trim();
                    let val = raw_val.trim();
                    let applied = match field {
                        "day_temp" => val
                            .parse::<u32>()
                            .ok()
                            .map(|v| state.config.twilight_day_temp = v.clamp(1000, 25000)),
                        "night_temp" => val
                            .parse::<u32>()
                            .ok()
                            .map(|v| state.config.twilight_night_temp = v.clamp(1000, 25000)),
                        "day_gamma" => val
                            .parse::<u32>()
                            .ok()
                            .map(|v| state.config.twilight_day_gamma = v.clamp(10, 200)),
                        "night_gamma" => val
                            .parse::<u32>()
                            .ok()
                            .map(|v| state.config.twilight_night_gamma = v.clamp(10, 200)),
                        "enabled" | "twilight" => val
                            .parse::<u32>()
                            .ok()
                            .map(|v| state.config.twilight = v != 0),
                        "transition_s" => val
                            .parse::<u32>()
                            .ok()
                            .map(|v| state.config.twilight_transition_s = v.clamp(30, 7200)),
                        "mode" => {
                            // Accept the same lowercase tokens as the
                            // on-disk `twilight_mode` config key so the
                            // CLI / GUI stay symmetrical with the file.
                            match val.to_ascii_lowercase().as_str() {
                                "geo" => {
                                    state.config.twilight_mode = margo_config::TwilightMode::Geo;
                                    Some(())
                                }
                                "manual" => {
                                    state.config.twilight_mode = margo_config::TwilightMode::Manual;
                                    Some(())
                                }
                                "static" => {
                                    state.config.twilight_mode = margo_config::TwilightMode::Static;
                                    Some(())
                                }
                                "schedule" => {
                                    state.config.twilight_mode =
                                        margo_config::TwilightMode::Schedule;
                                    Some(())
                                }
                                _ => None,
                            }
                        }
                        _ => None,
                    };
                    if applied.is_some() {
                        state.twilight.engine.reset();
                        state.force_tick_twilight();
                        tracing::info!(field = %field, value = %val, "twilight_set");
                    } else {
                        tracing::warn!("twilight_set: unknown field or bad value: {spec:?}");
                    }
                }
            }
        }
        // W3.2 — one-shot Rhai script eval. `mctl run <file>` is
        // the user-facing wrapper; it just calls dispatch with
        // this action + path arg. Fully sandboxed via the
        // existing scripting engine; same recursion guards as
        // init.rhai.
        "run_script" | "run-script" | "rhai-eval" => {
            if let Some(path) = arg.v.as_deref() {
                let p = std::path::Path::new(path);
                crate::scripting::run_script_file(state, p);
            }
        }
        // ── Screenshot dispatch ─────────────────────────────
        // All screenshot actions delegate to the `mscreenshot`
        // companion binary (a workspace sibling of `mctl` and
        // `mlayout`). It orchestrates grim / slurp /
        // wl-copy + an optional editor (swappy / satty).
        //
        //   screenshot              → focused output → editor → file
        //   screenshot-screen       → alias of `screenshot`
        //   screenshot-window       → focused window → editor → file
        //   screenshot-region       → drag-region → save (no edit)
        //
        // Required runtime tools (PKGBUILD `depends`): grim, slurp,
        // wl-clipboard. Optional editor: swappy / satty (optdep).
        "screenshot" | "screenshot-screen" | "screenshot_screen" => {
            let mode = match arg.v.as_deref() {
                Some("window") => "window",
                _ => "screen",
            };
            if let Err(e) = crate::utils::spawn_shell(&format!("mscreenshot {}", mode)) {
                tracing::error!(error = ?e, "spawn mscreenshot failed");
            }
        }
        "screenshot-window" | "screenshot_window" => {
            if let Err(e) = crate::utils::spawn_shell("mscreenshot window") {
                tracing::error!(error = ?e, "spawn mscreenshot failed");
            }
        }
        "screenshot-region" | "screenshot_region" => {
            // `area` mode: region → save to disk only.
            if let Err(e) = crate::utils::spawn_shell("mscreenshot area") {
                tracing::error!(error = ?e, "spawn mscreenshot failed");
            }
        }
        "screenshot-output" | "screenshot_output" => {
            if let Err(e) = crate::utils::spawn_shell("mscreenshot screen") {
                tracing::error!(error = ?e, "spawn mscreenshot failed");
            }
        }
        // Region tools: OCR → clipboard (optional arg = tesseract
        // languages, e.g. `eng+tur`).
        "screenshot-ocr" | "screenshot_ocr" => {
            if let Err(e) = crate::utils::spawn_shell(&ocr_spawn_command(arg.v.as_deref())) {
                tracing::error!(error = ?e, "spawn mscreenshot failed");
            }
        }
        "screenshot-qr" | "screenshot_qr" => {
            if let Err(e) = crate::utils::spawn_shell("mscreenshot qr") {
                tracing::error!(error = ?e, "spawn mscreenshot failed");
            }
        }
        "screenshot-palette" | "screenshot_palette" => {
            if let Err(e) = crate::utils::spawn_shell("mscreenshot palette") {
                tracing::error!(error = ?e, "spawn mscreenshot failed");
            }
        }
        "killclient" => state.kill_focused(),
        "smartkillclient" => state.smart_kill_client(),
        // Focus a specific window by its `state snapshot` client index, jumping
        // to its tag first if hidden. Lets the shell dock focus the exact
        // window a user clicks (margo is tag-based and otherwise has no
        // focus-by-window dispatch). The index arrives as the first dispatch
        // arg → `arg.i` (the socket dispatch maps arg1→i, not v); reading
        // `arg.v` here is why the first cut silently did nothing.
        "focuswindow" | "activatewindow" | "focusclient" => {
            if arg.i >= 0 {
                state.activate_window_idx(arg.i as usize);
            }
        }
        // Race-free variant of `focuswindow`: focus by the client's stable
        // `id` (not its positional slot index), so a window that closed
        // between the shell snapshotting and this dispatch arriving can't
        // shift the index onto — and focus — the wrong window. Ids are
        // session-monotonic from 1, so they fit the `arg.i` slot.
        "focuswindowid" => {
            if arg.i >= 0 {
                state.activate_window_id(arg.i as u64);
            }
        }
        "focusstack" => {
            let (direction, skip_master) = stack_arg(arg);
            state.focus_stack_in(direction, skip_master);
            state.warp_cursor_to_focus(false);
        }
        // Spatial (mango). A numeric argument (`focusdir,1`) keeps the old
        // stack-cycling meaning.
        "focusdir" => {
            match direction4(arg) {
                margo_config::Direction::None => state.focus_stack(direction_arg(arg)),
                dir => state.focus_direction(dir),
            }
            state.warp_cursor_to_focus(false);
        }
        // dwl's `focuslast` — jump back to the window you were on before
        // the current one; press again to return.
        "focuslast" | "focus_last" | "focus-last" => state.focus_last(),
        // Spatial directional focus with a workspace-switch fallback (mango
        // 0.15.5): focus the window left/right/up/down, or — if there's none
        // that way — view the adjacent tag instead. Needs the true 4-way
        // direction, not `direction_arg`'s collapsed -1/+1.
        "focus_window_or_workspace" | "focuswindoworworkspace" => {
            state.focus_window_or_workspace(direction4(arg));
            state.warp_cursor_to_focus(false);
        }
        // niri-style MRU window switcher (Super+Tab). `arg.v` = scope
        // (all|output|workspace), `arg.v2` = filter (all|appid).
        "mru_next" | "mruwindow" => {
            state.mru_advance_args(arg.v.as_deref(), arg.v2.as_deref(), MruDirection::Forward)
        }
        "mru_prev" => {
            state.mru_advance_args(arg.v.as_deref(), arg.v2.as_deref(), MruDirection::Backward)
        }
        "exchange_client" | "smartmovewin" => {
            state.exchange_stack(direction_arg(arg));
            state.warp_cursor_to_focus(false);
        }
        "move_client" => {
            state.move_client(direction4(arg));
            state.warp_cursor_to_focus(false);
        }
        // Tag switches take a trailing `no_animation` flag (niri
        // `17111dbd` `skip-animation`) → `arg.skip_animation`: switch
        // instantly, cancelling any tag slide in flight.
        "view" => {
            state.with_tag_animation_skipped(arg.skip_animation, |s| s.view_tag(tag_arg(arg)))
        }
        "toggleview" => state.toggle_view_tag(tag_arg(arg)),
        "tag" | "tagsilent" => state.tag_focused(tag_arg(arg)),
        // `tagview` = move the focused window to <tag> AND switch the
        // current monitor to that tag, so you follow the window. This
        // is the behaviour the user usually wants when they think
        // "send this window to tag N and take me there." Plain `tag`
        // stays dwm-/dwl-style: window goes, user stays put.
        "tagview" | "tag_view" | "tag-view" | "movetagview" => {
            state.with_tag_animation_skipped(arg.skip_animation, |s| s.tag_view(tag_arg(arg)))
        }
        "toggletag" => state.toggle_client_tag(tag_arg(arg)),
        "tagall" => {
            state.with_tag_animation_skipped(arg.skip_animation, |s| s.view_tag(crate::TAGMASK))
        }
        "viewtoleft" | "viewtoleft_have_client" => {
            state.with_tag_animation_skipped(arg.skip_animation, |s| s.view_relative(-1))
        }
        "viewtoright" | "viewtoright_have_client" => {
            state.with_tag_animation_skipped(arg.skip_animation, |s| s.view_relative(1))
        }
        // mango 0.16.1: view the adjacent tag if empty, else insert a
        // fresh empty tag before/after the current one and switch to it.
        // `arg.v` = "prev" | "next" (anything else defaults to "prev",
        // matching mango's own `strcmp(..., "next") == 0 ? NEXT : PREV`).
        "view_insert" => state.with_tag_animation_skipped(arg.skip_animation, |s| {
            s.view_insert(arg.v.as_deref() == Some("next"))
        }),
        "tagtoleft" => state.tag_relative(-1),
        "tagtoright" => state.tag_relative(1),
        "setlayout" => {
            if let Some(name) = &arg.v {
                state.set_layout(name);
                // Mirror switch_layout's OSD: explicit-pick is also
                // a user-triggered change, deserves the same hint.
                state.notify_layout(name);
            }
        }
        "switch_layout" => state.switch_layout(),
        // ── IPC-only setters (ports of the old dwl-ipc protocol ops so
        //    mctl's `tags` / `client-tags` / `layout <index>` keep
        //    working over the socket). Applied to the focused monitor. ──
        // `settagset`: set the active tagset by raw bitmask.
        //   arg.i = tagmask, arg.i2 != 0 → write the *inactive* slot.
        "settagset" => {
            let idx = state.focused_monitor();
            let mask = arg.i as u32 & crate::TAGMASK;
            if idx < state.monitors.len() && mask != 0 {
                let sel = if arg.i2 != 0 {
                    state.monitors[idx].seltags ^ 1
                } else {
                    state.monitors[idx].seltags
                };
                state.monitors[idx].tagset[sel] = mask;
                state.arrange_monitor(idx);
                state.mark_state_dirty();
            }
        }
        // `setclienttags`: mutate the focused client's tags as
        //   `(current & arg.i) ^ arg.i2` (and-mask / xor-mask).
        "setclienttags" => {
            let idx = state.focused_monitor();
            if let Some(cidx) = state.focused_client_idx()
                && state.clients[cidx].monitor == idx
            {
                let current = state.clients[cidx].tags;
                let new = ((current & arg.i as u32) ^ arg.i2 as u32) & crate::TAGMASK;
                if new != 0 {
                    state.animate_tag_departure(cidx);
                    state.clients[cidx].old_tags = state.clients[cidx].tags;
                    state.clients[cidx].is_tag_switching = true;
                    state.clients[cidx].animation.running = false;
                    state.clients[cidx].tags = new;
                    state.arrange_monitor(idx);
                    state.mark_state_dirty();
                }
            }
        }
        // `setlayoutindex`: pick a layout by 0-based index into the
        //   canonical layout list.
        "setlayoutindex" => {
            if let Some(layout) = ALL_LAYOUTS.get(arg.i as usize) {
                state.set_layout(layout.name());
                state.notify_layout(layout.name());
                state.mark_state_dirty();
            }
        }
        "togglefloating" => state.toggle_floating(),
        "togglefullscreen"
        | "togglefullscreen_exclusive"
        | "togglefullscreen-exclusive"
        | "togglefullscreenexclusive" => {
            use crate::libinput_config::internal_keyboard::Request;
            let mode = if action == "togglefullscreen" {
                crate::state::FullscreenMode::WorkArea
            } else {
                crate::state::FullscreenMode::Exclusive
            };
            // Anything else (an old config's leftover arg) toggles, as
            // these actions always did.
            let req = Request::parse(arg.v.as_deref()).unwrap_or(Request::Toggle);
            state.fullscreen_request(mode, req);
        }
        // niri-float-sticky equivalent — pin the focused client to
        // every tag on its monitor. Toggle via the same action;
        // second press restores the previous tag set.
        "sticky_window" | "togglesticky" | "toggle_sticky" | "sticky" => state.toggle_sticky(),
        // Mango-style named scratchpad. Three args (mapped from the
        // bind line):
        //   v  → app_id pattern (e.g. `dropdown-terminal`)
        //   v2 → optional title pattern (use `none` to skip)
        //   v3 → spawn command run when no matching client exists
        // Together: `bind = super,Return,toggle_named_scratchpad,
        //           dropdown-terminal,none,kitty --class dropdown-terminal`
        "toggle_named_scratchpad" | "togglenamedscratchpad" | "toggle-named-scratchpad" => {
            let name = arg.v.as_deref();
            let title = arg.v2.as_deref().filter(|s| {
                let t = s.trim();
                !t.is_empty() && !t.eq_ignore_ascii_case("none")
            });
            let spawn = arg.v3.as_deref().filter(|s| !s.trim().is_empty());
            state.toggle_named_scratchpad(name, title, spawn);
        }
        "toggle_scratchpad" | "togglescratchpad" => state.toggle_scratchpad(),
        // Show / hide one scratchpad by its stable window id (the shell's
        // scratchpad chips). Ids are session-monotonic from 1 → `arg.i`.
        "togglescratchpadid" | "toggle_scratchpad_id" => {
            if arg.i > 0 {
                state.toggle_scratchpad_id(arg.i as u64);
            }
        }
        // Minimize: the focused window, or the window with stable id arg 1.
        "minimize" | "minimize_window" | "minimizewindow" => {
            if arg.i > 0 {
                state.minimize_window_id(arg.i as u64);
            } else {
                state.minimize_focused();
            }
        }
        "restore_last" | "restorelast" | "restore-last" | "unminimize" => {
            state.restore_last_minimized();
        }
        "restore_all" | "restoreall" | "restore-all" => state.restore_all_minimized(),
        // The built-in keyboard: `on` / `off` / `toggle` (default) in `v`.
        "internal_keyboard" | "internalkeyboard" | "toggle_internal_keyboard" => {
            use crate::libinput_config::internal_keyboard::Request;
            match Request::parse(arg.v.as_deref()) {
                Some(req) => state.internal_keyboard_request(req),
                None => {
                    tracing::warn!(arg = ?arg.v, "internal_keyboard: expected on, off or toggle")
                }
            }
        }
        "toggle_touchpad" | "toggletouchpad" | "touchpad" => {
            use crate::libinput_config::internal_keyboard::Request;
            match Request::parse(arg.v.as_deref()) {
                Some(req) => state.touchpad_request(req),
                None => tracing::warn!(arg = ?arg.v, "toggle_touchpad: expected on, off or toggle"),
            }
        }
        "restore_window" | "restorewindow" | "restore-window" => {
            if arg.i > 0 {
                state.restore_minimized_id(arg.i as u64);
            }
        }
        // mango-here equivalent — bring a window to the current tag,
        // launch it if it isn't running. Three args mirror
        // toggle_named_scratchpad:
        //   v  → app_id regex
        //   v2 → optional title regex (`none` to skip)
        //   v3 → spawn command if no instance exists
        // Bind example:
        //   bind = alt,1,summon,^Kenp$,none,start-kkenp
        //   bind = alt,2,summon,^firefox$,,firefox
        "summon" | "taghere" | "tag_here" | "tag-here" | "bring_here" | "bringhere" => {
            let name = arg.v.as_deref();
            let title = arg.v2.as_deref().filter(|s| {
                let t = s.trim();
                !t.is_empty() && !t.eq_ignore_ascii_case("none")
            });
            let spawn = arg.v3.as_deref().filter(|s| !s.trim().is_empty());
            let op = crate::state::MatchOp::parse(arg.v4.as_deref());
            state.summon(name, title, op, spawn);
        }
        // Run-or-raise: focus the app *where it is* (switch to its tag),
        // cycling instances; launch if missing. Same args as `summon`, plus
        // the optional 4th match operator. Bind:
        //   bind = super,b,focusapp,^firefox$,none,firefox
        "focusapp" | "raiseapp" | "runorraise" | "run_or_raise" | "focus_app" => {
            let name = arg.v.as_deref();
            let title = arg.v2.as_deref().filter(|s| {
                let t = s.trim();
                !t.is_empty() && !t.eq_ignore_ascii_case("none")
            });
            let spawn = arg.v3.as_deref().filter(|s| !s.trim().is_empty());
            let op = crate::state::MatchOp::parse(arg.v4.as_deref());
            state.focus_or_raise(name, title, op, spawn);
        }
        // Recovery action: pull the focused client back out of any
        // scratchpad state. Useful when a regular window
        // accidentally got promoted to scratchpad (typo bind, fuzzy
        // app_id match) and the user wants it back as a normal
        // tile / float.
        "unscratchpad" | "unscratchpad_focused" | "exit_scratchpad" => state.unscratchpad_focused(),
        // ── Tabbed window groups ────────────────────────────────────
        // `togglegroup`: group the focused window with its layout
        // neighbour, or ungroup it if it's already in a group. The
        // group occupies one tile slot and shows one member at a time
        // (tab strip at the top). Bind:
        //   bind = super,g,togglegroup
        "togglegroup" | "toggle_group" | "togglegroupmerge" => state.toggle_group(),
        // `changegroupactive next|prev`: cycle the displayed member of
        // the focused window's group. Falls back to `next` when no arg.
        //   bind = super,Tab,changegroupactive,next
        //   bind = super+shift,Tab,changegroupactive,prev
        "changegroupactive" | "change_group_active" | "groupcycle" => {
            state.change_group_active(direction_arg(arg))
        }
        // `movegroupwindow next|prev`: reorder the focused window inside
        // its group's tab strip (no wrap).
        //   bind = super+ctrl,l,movegroupwindow,next
        //   bind = super+ctrl,h,movegroupwindow,prev
        "movegroupwindow" | "move_group_window" | "movewindowingroup" => {
            state.move_group_window(direction_arg(arg))
        }
        // `movewindowtogroup`: absorb the focused window into the group
        // of its layout neighbour (only ever adds — never ungroups).
        //   bind = super+shift,g,movewindowtogroup
        "movewindowtogroup" | "move_window_to_group" => state.move_window_to_group(),
        // `lockgroups [on|off|toggle]`: freeze group/ungroup ops.
        //   bind = super+alt,g,lockgroups,toggle
        "lockgroups" | "lock_groups" => {
            let mode = match arg
                .v
                .as_deref()
                .unwrap_or("toggle")
                .to_ascii_lowercase()
                .as_str()
            {
                "on" | "1" | "true" | "lock" | "locked" | "enable" => crate::state::GroupLock::On,
                "off" | "0" | "false" | "unlock" | "unlocked" | "disable" => {
                    crate::state::GroupLock::Off
                }
                _ => crate::state::GroupLock::Toggle,
            };
            state.set_groups_locked(mode);
        }
        "incnmaster" => state.inc_nmaster(arg.i),
        "setmfact" => state.set_mfact(arg.f),
        // Put the master/stack split back to its configured value. An
        // optional monitor name (a lone non-numeric dispatch arg fills
        // `v`) targets that output — the shell's per-bar layout menu.
        // A name that matches no output (just unplugged, a typo) resets
        // nothing — not the monitor you happen to work on.
        "resetmfact" | "reset_mfact" | "resetsplit" | "reset_split" => {
            let mon_idx = match arg.v.as_deref().filter(|n| !n.is_empty()) {
                None => Some(state.focused_monitor()),
                Some(name) => state.monitors.iter().position(|m| m.name == name),
            };
            match mon_idx {
                Some(idx) => state.reset_mfact(idx),
                None => {
                    let name = arg.v.as_deref().unwrap_or_default();
                    tracing::warn!(output = name, "resetmfact: no such output");
                    return DispatchOutcome::Failed(format!("no output named {name}"));
                }
            }
        }
        "togglegaps" => state.toggle_gaps(),
        "incgaps" => state.inc_gaps(arg.i),
        "set_proportion" => state.set_focused_proportion(float_arg(arg)),
        "switch_proportion_preset" => state.switch_focused_proportion_preset(),
        "movewin" => state.move_focused(arg.i, arg.i2),
        "resizewin" => state.resize_focused(arg.i, arg.i2),
        "zoom" => state.zoom(),
        "setkeymode" => {
            if let Some(mode) = &arg.v
                && !crate::input::keymode_exists(&state.config.key_bindings, mode)
            {
                // No binds of its own: only the `common` binds would stay
                // live, and no key could get back to `default`.
                tracing::warn!(mode = %mode, "setkeymode: no binds declare this keymode, ignored");
            } else if let Some(mode) = &arg.v
                && state.input_keyboard.mode != *mode
            {
                debug!(mode = %mode, "key mode change");
                state.input_keyboard.mode = mode.clone();
                // The shell's keymode pill / toast read `keymode` from the
                // state snapshot, so a change must push a frame.
                state.mark_state_dirty();
            }
        }
        "focusmon" => {
            state.focus_mon(direction_arg(arg));
            state.warp_cursor_to_focus(true);
        }
        "tagmon" => {
            state.tag_mon(direction_arg(arg));
            state.warp_cursor_to_focus(true);
        }
        // Soft-disable / enable an output by name, mirroring the
        // wlr_output_management protocol path. Useful for keybind-
        // driven multi-monitor workflows ("toggle the laptop panel
        // when I dock"). Arg is the connector name (DP-3, eDP-1).
        // Last enabled monitor is protected — disabling it is
        // refused, and the dispatch reply says so.
        //   bind = super+ctrl,F1,disable_output,eDP-1
        //   bind = super+ctrl,F2,enable_output,eDP-1
        //   bind = super+ctrl,F3,toggle_output,eDP-1
        "disable_output" | "disable-output" => {
            let idx = match named_output(state, arg) {
                Ok(idx) => idx,
                Err(failed) => return failed,
            };
            if let Err(failed) = switch_output_off(state, idx) {
                return failed;
            }
        }
        "enable_output" | "enable-output" => match named_output(state, arg) {
            Ok(idx) => state.enable_monitor(idx),
            Err(failed) => return failed,
        },
        "toggle_output" | "toggle-output" => {
            let idx = match named_output(state, arg) {
                Ok(idx) => idx,
                Err(failed) => return failed,
            };
            if state.monitors[idx].enabled {
                if let Err(failed) = switch_output_off(state, idx) {
                    return failed;
                }
            } else {
                state.enable_monitor(idx);
            }
        }
        // Output mirroring (presentation mode): show arg 1's picture on
        // arg 2, scaled to fit and letterboxed. Bare: laptop panel onto
        // the first external output. The target leaves the layout until
        // `stop_mirror` / either output unplugs. A refusal is the dispatch
        // reply's error, and is published as `mirror.error` in the state
        // snapshot for the shell to show.
        //   mctl dispatch mirror_output eDP-1 DP-3
        //   bind = super,p,toggle_mirror
        "mirror_output" | "mirror-output" | "mirror" => {
            let r = state.start_mirror(arg.v.as_deref(), arg.v2.as_deref());
            let failed = r.as_ref().err().map(ToString::to_string);
            state.note_mirror_result(r);
            if let Some(e) = failed {
                return DispatchOutcome::Failed(e);
            }
        }
        "toggle_mirror" | "toggle-mirror" => {
            let r = state.toggle_mirror(arg.v.as_deref(), arg.v2.as_deref());
            let failed = r.as_ref().err().map(ToString::to_string);
            state.note_mirror_result(r);
            if let Some(e) = failed {
                return DispatchOutcome::Failed(e);
            }
        }
        "stop_mirror" | "stop-mirror" | "unmirror" => {
            state.stop_mirror();
            state.note_mirror_result(Ok(()));
        }
        // Real panel power (DPMS) off/on. arg.v = on|off|toggle (default
        // toggle); arg.v2 = optional output name (default all). Any input
        // afterwards wakes the screen, so an off is always recoverable.
        //   bind = super,F10,dpms,off            # all panels off
        //   mctl dispatch dpms off eDP-1          # one panel off
        "dpms" => {
            let on = match arg.v.as_deref().unwrap_or("toggle") {
                "on" => Some(true),
                "off" => Some(false),
                _ => None,
            };
            let target = arg.v2.as_deref().filter(|n| !n.is_empty());
            if let Some(name) = target
                && !state.monitors.iter().any(|m| m.name == name)
            {
                return DispatchOutcome::Failed(format!("no output named {name}"));
            }
            state.request_dpms(on, target);
        }
        // Routes to the grid or scroller overview per `overview_style`
        // (Settings → Overview). `toggle_grid_overview` /
        // `toggle_scroller_overview` force a specific one.
        "toggle_overview" => state.toggle_overview_styled(),
        "togglejump" | "toggle_jump" => {
            let current_only = arg.i == 1 || arg.v.as_deref().is_some_and(|v| v.trim() == "1");
            state.toggle_jump(current_only);
        }
        "toggle_grid_overview" => state.toggle_overview(),
        "open_grid_overview" => state.open_overview(),
        "close_grid_overview" => state.close_overview(None),
        // Keyboard navigation while overview is open. The action
        // handlers are no-ops outside overview, but the keybinding
        // dispatcher still intercepts the keystroke — pick combos
        // (alt+Tab, mod+J/K, ...) that don't collide with normal
        // text input. Binding bare Return would swallow Enter
        // everywhere, including terminals.
        // Style-aware: drive whichever overview `overview_style` selects,
        // so the grid and scroller are never both reachable. The
        // grid-only variants stay available explicitly below.
        "overview_focus_next" => state.overview_focus_next_styled(),
        "overview_focus_prev" => state.overview_focus_prev_styled(),
        "overview_activate" => state.overview_activate_styled(),
        "grid_overview_focus_next" => state.overview_focus_next(),
        "grid_overview_focus_prev" => state.overview_focus_prev(),
        "grid_overview_activate" => state.overview_activate(),
        // niri-style scroller overview — separate from the grid overview
        // above. `toggle_scroller_overview` is the primary bindable
        // trigger; open/close exist for one-shot binds (e.g. press to
        // open, Esc to close).
        "toggle_scroller_overview" => state.toggle_scroller_overview(),
        "open_scroller_overview" => state.open_scroller_overview(),
        "close_scroller_overview" => state.close_scroller_overview(),
        "scroller_overview_focus_next" => state.scroller_overview_select(1),
        "scroller_overview_focus_prev" => state.scroller_overview_select(-1),
        "scroller_overview_activate" => state.scroller_overview_activate(),
        _ => {
            debug!("unhandled action: {action}");
            return DispatchOutcome::Unknown;
        }
    }
    DispatchOutcome::Handled
}

/// The tag mask an action argument names: the `ui` slot (Rhai, config tag
/// masks) or a positive `i` (IPC, binds), cut down to the real tags. Every
/// string→`Arg` mapper (config, IPC, Rhai) lands here, so this is the one
/// place a stray high bit (`mctl dispatch view 512`) gets dropped; a mask
/// with no real tag left is 0, which every tag action ignores.
fn tag_arg(arg: &Arg) -> u32 {
    let raw = if arg.ui != 0 {
        arg.ui
    } else if arg.i > 0 {
        arg.i as u32
    } else {
        0
    };
    raw & crate::TAGMASK
}

fn float_arg(arg: &Arg) -> f32 {
    if arg.f != 0.0 { arg.f } else { arg.i as f32 }
}

/// `focusstack`'s argument: a direction, or mango's `stack_next` /
/// `stack_prev`, which also skip the master area.
fn stack_arg(arg: &Arg) -> (i32, bool) {
    let value = arg.v.as_deref().or(arg.v2.as_deref()).unwrap_or("");
    if value.eq_ignore_ascii_case("stack_next") {
        (1, true)
    } else if value.eq_ignore_ascii_case("stack_prev") {
        (-1, true)
    } else {
        (direction_arg(arg), false)
    }
}

fn direction_arg(arg: &Arg) -> i32 {
    if arg.i != 0 {
        return arg.i.signum();
    }
    let value = arg
        .v
        .as_deref()
        .or(arg.v2.as_deref())
        .unwrap_or("next")
        .to_ascii_lowercase();

    match value.as_str() {
        "left" | "up" | "prev" | "previous" | "-1" => -1,
        "right" | "down" | "next" | "1" => 1,
        _ => 1,
    }
}

/// The full 4-way direction from a bind/IPC arg, for actions whose behaviour
/// differs per axis (unlike `direction_arg`, which collapses to -1/+1).
/// Anything unrecognised is `Direction::None` (the caller no-ops).
fn direction4(arg: &Arg) -> margo_config::Direction {
    use margo_config::Direction;
    let value = arg
        .v
        .as_deref()
        .or(arg.v2.as_deref())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match value.as_str() {
        "left" | "l" => Direction::Left,
        "right" | "r" => Direction::Right,
        "up" | "u" => Direction::Up,
        "down" | "d" => Direction::Down,
        _ => Direction::None,
    }
}

/// `sh -c` command line for the `screenshot-ocr` action. The optional
/// language arg is filtered to tessdata-name characters (`[A-Za-z0-9_+-]`)
/// because the line goes through a shell.
pub(crate) fn ocr_spawn_command(langs: Option<&str>) -> String {
    let lang: String = langs
        .unwrap_or("")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '_' | '-'))
        .collect();
    if lang.is_empty() {
        "mscreenshot ocr".to_string()
    } else {
        format!("mscreenshot ocr --lang {lang}")
    }
}
