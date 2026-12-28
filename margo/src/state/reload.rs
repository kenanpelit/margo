//! Config reload on `MargoState`: explicit (`mctl reload`) and
//! watcher-driven (`auto_reload_config`) reloads, and the config-file
//! watcher's lifecycle. Extracted from `state.rs`.

use super::*;

mod cursor;

impl MargoState {
    /// Decode the overview backdrop image off the event loop. A large image
    /// takes long enough to decode that doing it inside `reload_config`
    /// froze input and rendering; the decode now runs on a short-lived
    /// thread and the result is uploaded when it arrives. The previous
    /// backdrop stays up until then; a newer request (or clearing the
    /// path) supersedes a decode still in flight.
    pub(crate) fn load_overview_backdrop_async(&mut self, path: Option<String>) {
        use crate::wallpaper::{DecodedImage, WallpaperState};
        self.overview_backdrop_request = self.overview_backdrop_request.wrapping_add(1);
        let request = self.overview_backdrop_request;
        // Resolve here, not on the thread: it reads `HOME` (see
        // `DecodedImage::resolve_exact`).
        let Some(path) = path.as_deref().and_then(DecodedImage::resolve_exact) else {
            self.overview_backdrop = None;
            self.request_repaint();
            return;
        };
        self.decode_off_loop(path, "margo-backdrop", move |state, image| {
            if state.overview_backdrop_request == request {
                state.overview_backdrop = image.map(WallpaperState::from_decoded);
                state.request_repaint();
            }
        });
    }

    /// Re-resolve and decode the configured `wallpaper` (with its fallback
    /// chain) off the event loop after a reload changed it. The old image
    /// stays until the new one lands, and stays if it fails to decode; a
    /// newer reload supersedes a decode in flight.
    pub(crate) fn load_wallpaper_async(&mut self, configured: Option<String>) {
        use crate::wallpaper::{DecodedImage, WallpaperState};
        self.wallpaper_request = self.wallpaper_request.wrapping_add(1);
        let request = self.wallpaper_request;
        // Resolved here: the fallback chain reads `HOME`.
        let Some(path) = DecodedImage::resolve_wallpaper(configured.as_deref()) else {
            self.wallpaper = None;
            self.request_repaint();
            return;
        };
        self.decode_off_loop(path, "margo-wallpaper", move |state, image| {
            if state.wallpaper_request == request
                && let Some(image) = image
            {
                state.wallpaper = Some(WallpaperState::from_decoded(image));
                state.request_repaint();
            }
        });
    }

    /// Decode `path` on a short-lived thread and hand the result to
    /// `deliver` on the event loop; inline when no thread or channel can
    /// be set up.
    fn decode_off_loop(
        &mut self,
        path: std::path::PathBuf,
        thread: &str,
        deliver: impl Fn(&mut MargoState, Option<crate::wallpaper::DecodedImage>) + 'static,
    ) {
        use crate::wallpaper::DecodedImage;
        let deliver = std::rc::Rc::new(deliver);
        let on_loop = deliver.clone();
        let (tx, rx) = calloop::channel::channel::<Option<DecodedImage>>();
        let inserted = self.loop_handle.insert_source(rx, move |event, _, state| {
            if let calloop::channel::Event::Msg(image) = event {
                on_loop(state, image);
            }
        });
        if let Err(error) = inserted {
            tracing::warn!(
                ?error,
                thread,
                "image decode: channel insert failed, decoding inline"
            );
            deliver(self, DecodedImage::decode(&path));
            return;
        }
        let thread_path = path.clone();
        let spawned = std::thread::Builder::new()
            .name(thread.into())
            .spawn(move || {
                // The receiver may be gone (compositor shutting down).
                let _ = tx.send(DecodedImage::decode(&thread_path));
            });
        if let Err(error) = spawned {
            tracing::warn!(
                ?error,
                thread,
                "image decode: thread failed, decoding inline"
            );
            deliver(self, DecodedImage::decode(&path));
        }
    }

    /// Run the config checker once after boot: its diagnostics go into
    /// `last_reload_diagnostics` (so `mctl config-errors` lists them right
    /// away, after any `E-BOOT` entry), errors arm the config-error banner,
    /// and a notification with the counts follows a few seconds later, once
    /// the shell's notification daemon is likely up. Without this, warnings
    /// stayed invisible until the first reload.
    pub fn check_config_at_boot(&mut self) {
        let diagnostics = margo_config::validator::boot_diagnostics(self.config_path.as_deref());
        if diagnostics.iter().any(|d| d.is_error()) {
            self.config_error_overlay_until =
                Some(std::time::Instant::now() + std::time::Duration::from_secs(10));
            self.request_repaint();
        }
        if let Some((summary, body)) = margo_config::diagnostics::problem_notification(&diagnostics)
        {
            tracing::warn!("{summary}: {body}");
            let timer = calloop::timer::Timer::from_duration(std::time::Duration::from_secs(8));
            let inserted = self.loop_handle.insert_source(timer, move |_, _, _| {
                let _ = crate::utils::spawn([
                    "notify-send",
                    "-a",
                    "margo",
                    "-i",
                    "dialog-warning",
                    "-t",
                    "8000",
                    summary.as_str(),
                    body.as_str(),
                ]);
                calloop::timer::TimeoutAction::Drop
            });
            if let Err(error) = inserted {
                tracing::warn!(?error, "boot config notification: timer insert failed");
            }
        }
        self.last_reload_diagnostics.extend(diagnostics);
    }

    /// Explicit reload (`mctl reload`, the reload keybind).
    pub fn reload_config(&mut self) -> Result<()> {
        self.reload_config_inner(false, false)
    }

    /// The `reload` dispatch: `force` as its argument (`mctl reload
    /// --force`) applies a config even when the validator reports errors.
    /// A file that can't be read still fails, and the forced config is not
    /// saved as last-good.
    pub fn reload_config_requested(&mut self, arg: Option<&str>) -> Result<()> {
        let force = margo_config::diagnostics::reload_force_requested(arg);
        self.reload_config_inner(false, force)
    }

    /// Reload requested by the `auto_reload_config` watcher. Skipped when
    /// the watched files' content is unchanged since the last applied
    /// reload — e.g. Settings wrote a fragment *and* ran `mctl reload`,
    /// so the watcher's follow-up event would only repeat that reload.
    pub fn reload_config_on_change(&mut self) -> Result<()> {
        if self.config_fingerprint == Some(config_fingerprint(&self.config_sources)) {
            tracing::debug!("config auto-reload: content unchanged, skipping");
            return Ok(());
        }
        self.reload_config_inner(true, false)
    }

    /// Put every client back on the global `focused_opacity` /
    /// `unfocused_opacity`. Both are copied into the client at map time, so
    /// without this a reload only reached windows opened afterwards; the
    /// reload's `reapply_rules` pass then restores window-rule overrides
    /// (nothing else writes these fields).
    pub(crate) fn reset_client_opacity_to_config(&mut self) {
        let (focused, unfocused) = (self.config.focused_opacity, self.config.unfocused_opacity);
        for client in &mut self.clients {
            client.focused_opacity = focused;
            client.unfocused_opacity = unfocused;
        }
    }

    fn reload_config_inner(&mut self, auto: bool, force: bool) -> Result<()> {
        // Validate first. The parser is permissive (silent defaults
        // on malformed values), so a "successful" parse can still mean
        // the user's intent was misread. Run the structured validator
        // and bail before swapping config if it found errors —
        // compositor stays on the previous good config — unless forced
        // (see `margo_config::diagnostics::reload_gate`).
        let mut save_generation = true;
        let mut banner = false;
        match margo_config::validator::validate_config(self.config_path.as_deref()) {
            Ok(report) => {
                self.last_reload_diagnostics = report.diagnostics.clone();
                match margo_config::diagnostics::reload_gate(&report, force) {
                    margo_config::diagnostics::ReloadGate::Refuse(message) => {
                        // Trigger the C2 on-screen banner. 10 s ought to be
                        // long enough to read "your config is broken, run
                        // mctl check-config" without being a pest.
                        self.config_error_overlay_until =
                            Some(std::time::Instant::now() + std::time::Duration::from_secs(10));
                        self.request_repaint();
                        return Err(anyhow::anyhow!(message));
                    }
                    margo_config::diagnostics::ReloadGate::Apply {
                        save_generation: save,
                        banner: show,
                    } => {
                        save_generation = save;
                        banner = show;
                    }
                }
            }
            Err(e) => {
                tracing::warn!(error = ?e, "config validator could not read file");
                // Fall through: let parse_config produce the canonical
                // error so the caller's message says "I/O failure"
                // rather than "validator missing".
            }
        }

        let (new_config, sources) =
            margo_config::parse_config_with_defaults_and_sources(self.config_path.as_deref())
                .with_context(|| "reload margo config")?;
        // The keymap is the last step that can still fail (an xkb layout
        // typo passes the validator). Apply it before committing anything
        // else: a reload that fails here must not become the newest "last
        // good" generation, nor have its fingerprint recorded as applied.
        // smithay keeps the old keymap when compiling the new one fails.
        //
        // An automatic reload leaves an unchanged keymap alone (mango
        // 39cb89c2): a new one starts with Caps and Num Lock as configured,
        // not as the user left them. A reload asked for also picks up edited
        // xkb files.
        let new_keymap = !auto
            || new_config.xkb_rules != self.config.xkb_rules
            || self.active_virtual_keymap.is_some();
        if new_keymap {
            self.load_keymap(&new_config)?;
        }
        let set_lock_keys = new_keymap
            || (new_config.numlock_on, new_config.capslock)
                != (self.config.numlock_on, self.config.capslock);
        if let Some(keyboard) = self.seat.get_keyboard() {
            keyboard.change_repeat_info(new_config.repeat_rate, new_config.repeat_delay);
        }

        self.config_fingerprint = Some(config_fingerprint(&sources));
        self.config_sources = sources;

        // Save this generation now that it's confirmed to parse (the
        // validator above already confirmed it has no errors — a forced
        // reload of a config with errors is not saved, so it never becomes
        // the boot fallback). Mirrors the boot-path save in main.rs — see
        // docs/superpowers/specs/2026-09-01-config-generations-rollback-design.md.
        if save_generation
            && let Some(path) = self
                .config_path
                .as_deref()
                .map(std::path::PathBuf::from)
                .or_else(|| {
                    std::env::var("HOME")
                        .ok()
                        .map(|h| std::path::PathBuf::from(h).join(".config/margo/config.conf"))
                })
            && let Ok(raw) = std::fs::read_to_string(&path)
        {
            if auto {
                let _ = generations::save_coalescing_to(
                    &self.generations_dir,
                    &raw,
                    20,
                    GENERATION_COALESCE_WINDOW,
                );
            } else {
                let _ = generations::save_to(&self.generations_dir, &raw, 20);
            }
        }

        // Successful reload — clear any stale diagnostics + overlay
        // (warnings from the validation pass above are still in
        // last_reload_diagnostics, intentionally; the user can still
        // query them via mctl config-errors). A forced reload of a config
        // with errors keeps the banner up instead.
        self.config_error_overlay_until =
            banner.then(|| std::time::Instant::now() + std::time::Duration::from_secs(10));
        // A reload re-parses the rulebook from scratch — a `windowrule-once`
        // the user is actively iterating on should be able to fire again.
        self.rule_once_consumed.clear();

        self.input_keyboard.repeat_rate = new_config.repeat_rate;
        self.input_keyboard.repeat_delay = new_config.repeat_delay;

        // A reload hands VRR back to the monitor rules (an output-management
        // `--adaptive-sync` choice lasts until then).
        for mon in &mut self.monitors {
            mon.vrr_override = None;
        }
        // Editing `disable_trackpad` takes over from a `toggle_touchpad`
        // choice; any other reload keeps that choice.
        if new_config.disable_trackpad != self.config.disable_trackpad {
            self.input_pointer.touchpad_override = None;
        }
        let touchpad_off = self
            .input_pointer
            .touchpad_override
            .unwrap_or(new_config.disable_trackpad);
        for device in &mut self.libinput_devices {
            crate::libinput_config::apply_to_device(device, &new_config, touchpad_off);
        }

        for mon in &mut self.monitors {
            mon.gappih = new_config.gappih as i32;
            mon.gappiv = new_config.gappiv as i32;
            mon.gappoh = new_config.gappoh as i32;
            mon.gappov = new_config.gappov as i32;
        }

        self.animation_curves = AnimationCurves::bake(&new_config);
        self.enable_gaps = new_config.enable_gaps;
        DISABLE_MIDDLE_PASTE.store(
            new_config.disable_middle_paste,
            std::sync::atomic::Ordering::Relaxed,
        );
        // Re-decode the overview backdrop image if the configured path
        // changed (incl. cleared → `None`), so Settings → Overview
        // applies live. Only re-reads the file when the path actually
        // differs — avoids a needless decode on every `mctl reload`.
        if new_config.overview_backdrop_image != self.config.overview_backdrop_image {
            self.load_overview_backdrop_async(new_config.overview_backdrop_image.clone());
        }
        // The same for the compositor wallpaper (it used to need a restart).
        if new_config.wallpaper != self.config.wallpaper {
            self.load_wallpaper_async(new_config.wallpaper.clone());
        }
        // `client.border_width` is seeded from `config.borderpx` at map time
        // (see `state/data.rs`), so a bare config swap would leave every
        // already-open window on the OLD border width — `borderpx` would only
        // affect windows opened after the reload. Re-apply the new global to
        // every client that was tracking it (i.e. whose width still equals the
        // old global), leaving per-window `windowrule` border overrides alone.
        let old_borderpx = self.config.borderpx;
        let new_borderpx = new_config.borderpx;
        // `wp_color_management_v1` (HDR opt-in): flip the global live
        // instead of requiring a re-login — see
        // `ColorManagementState::set_enabled`.
        if new_config.color_management != self.config.color_management {
            let display_handle = self.display_handle.clone();
            self.protocols
                .color_management
                .set_enabled::<Self>(&display_handle, new_config.color_management);
        }
        let internal_keyboard_auto_was = self.config.internal_keyboard_auto;
        self.config = new_config;
        self.title_rules_exist = config_has_title_rules(&self.config);
        // The device loop above re-enabled every keyboard; re-assert the
        // built-in keyboard's off-state against the new pattern / auto.
        self.internal_keyboard_after_reload(internal_keyboard_auto_was);
        // `cursor_theme` / `cursor_size` (or their `env` lines) changed:
        // new pointer theme, children's XCURSOR_*, XWayland.
        self.apply_cursor_settings();
        // A keymode the new config no longer declares has no binds left:
        // return to `default` instead of stranding the keyboard there (the
        // state push below updates the keymode pill).
        if !crate::input::keymode_exists(&self.config.key_bindings, &self.input_keyboard.mode) {
            tracing::info!(
                mode = %self.input_keyboard.mode,
                "reload: keymode no longer declared, back to default"
            );
            self.set_keymode("default");
        } else {
            // Its `keymoderule` may have a new timeout.
            self.arm_keymode_timeout();
        }

        // Re-apply the file-logging knobs live so `mctl config reload`
        // (and Settings → Logging via the compositor `.conf`) takes effect
        // without a restart. `keep_sessions` only matters at the next start.
        if let Some(h) = crate::LOG_HANDLE.get() {
            let _ = h.set_enabled(self.config.log_to_file);
            let _ = h.set_level(&self.config.log_file_level);
        }

        if new_borderpx != old_borderpx {
            for client in self.clients.iter_mut() {
                if client.border_width == old_borderpx {
                    client.border_width = new_borderpx;
                }
            }
        }
        // Per-tag tiling layouts: re-assert the configured `taglayout`
        // directives on reload so Settings → Tiling Layout "Apply"
        // (which writes the config + runs `mctl reload`) takes effect
        // live. `seed_taglayouts` only touches tags that have an
        // explicit directive, so unconfigured "(default)" tags keep
        // whatever the running session set. `current_layout()` reads
        // `ltidxs[curtag]` directly, so the `arrange_all()` below
        // re-tiles the visible tag immediately.
        let taglayouts = self.config.taglayouts.clone();
        if !taglayouts.is_empty() {
            for mon in &mut self.monitors {
                mon.pertag.seed_taglayouts(&taglayouts);
            }
        }
        // Apply the global `default_layout` to every tag that has neither an
        // explicit `taglayout` override nor a live user-picked layout, so
        // changing "Default layout" in Settings → Tiling Layout takes effect
        // on reload (not only at the next start). user_picked tags (a manual
        // `setlayout`) are left alone — the session keeps them. Runs before
        // `apply_tag_rules_to_monitor`, so a per-tag `tagrule` layout still
        // wins over the global default (precedence: taglayout > tagrule >
        // default).
        if let Some(def) = LayoutId::from_name(&self.config.default_layout) {
            let override_tags: std::collections::HashSet<usize> =
                taglayouts.iter().map(|(t, _)| *t as usize).collect();
            for mon in &mut self.monitors {
                for tag in 1..mon.pertag.ltidxs.len() {
                    let picked = mon
                        .pertag
                        .user_picked_layout
                        .get(tag)
                        .copied()
                        .unwrap_or(false);
                    if !override_tags.contains(&tag) && !picked {
                        mon.pertag.ltidxs[tag] = def;
                    }
                }
            }
        }
        // Reload re-establishes "what the file says" — invalidate the
        // theme baseline so a subsequent `mctl theme default` resets
        // to the freshly-parsed values.
        self.theme_baseline = None;
        self.reset_client_opacity_to_config();
        for idx in 0..self.clients.len() {
            self.reapply_rules(idx, WindowRuleReason::Reload);
        }
        for mon_idx in 0..self.monitors.len() {
            self.apply_tag_rules_to_monitor(mon_idx);
        }
        self.arrange_all();
        self.mark_state_dirty();
        self.request_repaint();
        // Config swap may have flipped twilight on/off or changed
        // day/night temps — force a resample so the new values
        // take effect immediately instead of waiting for the next
        // tick. Drop the schedule cache first so edited presets /
        // a changed schedule dir are re-read on this resample.
        self.twilight.schedule_cache = None;
        self.tick_twilight();
        // `auto_reload_config` itself, or the source/include tree, may
        // have just changed — start/stop/re-sync the watcher to match.
        self.sync_config_watcher();
        self.arm_cursor_hide_timer();
        if set_lock_keys {
            self.apply_lock_keys();
        }
        // `allow_shortcuts_inhibit = 0` withdraws inhibitors already
        // granted; 2 (deny new) leaves them alone.
        if self.config.allow_shortcuts_inhibit == margo_config::ShortcutsInhibit::Disable {
            for inhibitor in self.keyboard_shortcuts_inhibiting_surfaces.values() {
                inhibitor.inactivate();
            }
        }
        tracing::info!("config reloaded");
        Ok(())
    }

    /// Give the seat the keymap `config` asks for.
    fn load_keymap(&mut self, new_config: &margo_config::Config) -> Result<()> {
        let Some(keyboard) = self.seat.get_keyboard() else {
            return Ok(());
        };
        let xkb_options = new_config.xkb_rules.options_or_none();
        // The layout the user switched to (`us,tr` + `grp:` toggle, or
        // `cyclekblayout`) survives the reload, as long as the new
        // keymap still has that many layouts (mango a204cde0). A
        // virtual keyboard's own keymap has no say in it.
        let layout_before = self.active_virtual_keymap.is_none().then(|| {
            keyboard.with_xkb_state(self, |ctx| {
                let xkb = ctx.xkb().lock().unwrap_or_else(|e| e.into_inner());
                xkb.active_layout()
            })
        });
        keyboard
            .set_xkb_config(
                self,
                smithay::input::keyboard::XkbConfig {
                    rules: &new_config.xkb_rules.rules,
                    model: &new_config.xkb_rules.model,
                    layout: &new_config.xkb_rules.layout,
                    variant: &new_config.xkb_rules.variant,
                    options: xkb_options,
                },
            )
            .map_err(|e| anyhow::anyhow!("reload xkb config: {e:?}"))?;
        if let Some(layout) = layout_before.filter(|l| l.0 > 0) {
            keyboard.with_xkb_state(self, |mut ctx| {
                let count = {
                    let xkb = ctx.xkb().lock().unwrap_or_else(|e| e.into_inner());
                    xkb.layouts().count()
                };
                if (layout.0 as usize) < count {
                    ctx.set_layout(layout);
                }
            });
        }
        // The seat now carries the configured keymap, not a virtual
        // keyboard's: forget the marker so that device's next key
        // re-installs its own keymap instead of being decoded with
        // the user's layout.
        self.active_virtual_keymap = None;
        // The bar's layout pill: the new keymap's name for the layout.
        self.refresh_keyboard_layout();
        // The new keymap's Caps / Num / Scroll lock state on the
        // keyboards' lights (niri 12de51d6).
        self.sync_keyboard_leds(keyboard.led_state());
        Ok(())
    }

    /// Start/stop/re-sync the config auto-reload watcher
    /// (`auto_reload_config`, default on) to match the live config.
    /// Called once right after startup (from `main.rs`, once
    /// `set_config_reload_sender` has wired up where its signal goes)
    /// and again at the end of every [`reload_config`](Self::reload_config).
    pub fn sync_config_watcher(&mut self) {
        if !self.config.auto_reload_config {
            self.config_watcher = None;
            return;
        }
        let Some(tx) = self.config_reload_tx.clone() else {
            // Startup ordering: called once before the sender is wired
            // up (no-op) and once right after (does the real work) —
            // see `main.rs`. Never hit from `reload_config` itself,
            // since that can't run before startup finishes.
            return;
        };
        if self.config_sources.is_empty() {
            // Startup: the boot parse in main.rs doesn't report its
            // file list, so walk the tree once here.
            self.config_sources =
                margo_config::config_source_files(self.config_path.as_deref()).unwrap_or_default();
            self.config_fingerprint = Some(config_fingerprint(&self.config_sources));
        }
        let paths =
            crate::config_watcher::watch_list(self.config_path.as_deref(), &self.config_sources);
        match &mut self.config_watcher {
            Some(watcher) => watcher.update(&paths),
            None => {
                self.config_watcher =
                    crate::config_watcher::ConfigWatcher::new(&paths, move || {
                        let _ = tx.send(());
                    });
            }
        }
    }

    /// Wire the signal `sync_config_watcher` sends on a settled
    /// filesystem change into `reload_tx` — a `calloop::channel`
    /// whose receiver end `main.rs` has already inserted into the
    /// event loop, calling `reload_config` on the compositor's own
    /// thread when a message arrives. Called once, right after the
    /// event loop (and therefore the channel) exists.
    pub fn set_config_reload_sender(&mut self, reload_tx: calloop::channel::Sender<()>) {
        self.config_reload_tx = Some(reload_tx);
        self.sync_config_watcher();
    }
}

/// Auto-reload saves landing within this window of the previous
/// auto-reload generation replace it instead of adding a new one.
const GENERATION_COALESCE_WINDOW: std::time::Duration = std::time::Duration::from_secs(10 * 60);

/// Content hash of the config file tree; a missing file hashes as a
/// distinct marker so creating a `source`d file still counts as a change.
fn config_fingerprint(paths: &[std::path::PathBuf]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for path in paths {
        path.hash(&mut hasher);
        std::fs::read(path).ok().hash(&mut hasher);
    }
    hasher.finish()
}
