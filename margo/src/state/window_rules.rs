//! Window-rule, tag-rule and layout-placement methods on `MargoState`.
//!
//! Extracted from `state.rs` (roadmap Q1 / state.rs split): the cluster that
//! decides *where and how* a client lands — `default_layout`, per-tag rule
//! application, window-rule matching + float geometry, and the Wayland
//! toplevel-identity refresh. Pure `MargoState` glue; no new types. Kept as a
//! sibling so editing rule logic doesn't recompile the whole state machine.

use super::*;

impl MargoState {
    pub fn default_layout(&self) -> LayoutId {
        LayoutId::from_name(&self.config.default_layout).unwrap_or(LayoutId::Tile)
    }

    /// Look up the "home monitor" for a given tag bitmask, by matching
    /// any single bit in the mask against `tagrule = id:N,monitor_name:X`
    /// entries. Returns the monitor index if exactly one tag is set in
    /// the mask AND a tagrule pins it. Used by `view_tag` and
    /// `new_toplevel` to route cross-monitor.
    pub fn tag_home_monitor(&self, tagmask: u32) -> Option<usize> {
        if tagmask == 0 {
            return None;
        }
        // Translate single-bit mask to 1-indexed tag id.
        let id = if tagmask.is_power_of_two() {
            (tagmask.trailing_zeros() + 1) as i32
        } else {
            // Multi-tag mask — use the lowest set bit.
            ((tagmask & tagmask.wrapping_neg()).trailing_zeros() + 1) as i32
        };
        let name = self
            .config
            .tag_rules
            .iter()
            .find(|r| r.id == id && r.monitor_name.is_some())
            .and_then(|r| r.monitor_name.clone())?;
        self.monitors
            .iter()
            .position(|m| m.enabled && m.name == name)
    }

    pub fn apply_tag_rules_to_monitor(&mut self, mon_idx: usize) {
        // Tags with an explicit Settings → Tiling Layout (`taglayout`)
        // directive: that per-tag layout (already seeded into `ltidxs`)
        // wins over a tagrule's `layout_name`, so a layout picked in the
        // UI isn't clobbered by a blanket `tagrule = …,layout_name:…`.
        // The rule's mfact / nmaster / wallpaper still apply.
        let taglayout_tags: std::collections::HashSet<usize> = self
            .config
            .taglayouts
            .iter()
            .map(|(t, _)| *t as usize)
            .collect();
        let Some(mon) = self.monitors.get_mut(mon_idx) else {
            return;
        };

        for rule in &self.config.tag_rules {
            if rule.id <= 0 || rule.id as usize > crate::MAX_TAGS {
                continue;
            }
            if let Some(name) = &rule.monitor_name {
                if name != &mon.name {
                    continue;
                }
            }

            let tag = rule.id as usize;
            if let Some(layout_name) = &rule.layout_name {
                if !taglayout_tags.contains(&tag) {
                    if let Some(layout) = LayoutId::from_name(layout_name) {
                        mon.pertag.ltidxs[tag] = layout;
                    }
                }
            }
            if rule.mfact > 0.0 {
                mon.pertag.mfacts[tag] = rule.mfact.clamp(0.05, 0.95);
            }
            if rule.nmaster > 0 {
                mon.pertag.nmasters[tag] = rule.nmaster as u32;
            }
            if let Some(wp) = &rule.wallpaper {
                mon.pertag.wallpapers[tag] = wp.clone();
            }
        }
    }

    /// Move keyboard focus + cursor "home" onto the given monitor. Does
    /// NOT change the monitor's current tagset — the caller (view_tag,
    /// focus_mon) is responsible for that. Used by view_tag's tag-home
    /// redirect: if the user presses super+N for a tag pinned to another
    /// monitor, we warp here first so the upcoming view operation
    /// happens in the right place.
    pub fn warp_focus_to_monitor(&mut self, mon_idx: usize) {
        if mon_idx >= self.monitors.len() {
            return;
        }
        let area = self.monitors[mon_idx].monitor_area;
        // Center the pointer on the target monitor so subsequent
        // sloppy-focus / focus-under lookups land on this output.
        self.input_pointer.x = (area.x + area.width / 2) as f64;
        self.input_pointer.y = (area.y + area.height / 2) as f64;
        self.focus_most_recent_visible_or_clear(mon_idx);
    }

    /// Focus whichever visible client on `mon_idx`'s current tagset was
    /// focused most recently (highest `last_focus_serial` — the same MRU
    /// key the Alt/Super-Tab switcher uses), or clear focus if nothing on
    /// the tagset is visible. Used after anything that changes what's
    /// shown (tag switch, monitor switch, overview/scratchpad exit, DPMS
    /// wake, …) so returning to a tag restores whatever you were actually
    /// looking at there — not just the oldest-created window on it.
    pub(crate) fn focus_most_recent_visible_or_clear(&mut self, mon_idx: usize) {
        if mon_idx >= self.monitors.len() {
            self.focus_surface(None);
            return;
        }

        let tagset = self.monitors[mon_idx].current_tagset();
        // A sticky (global) window is visible on every tag and usually the
        // most recently focused one, so it would take focus on every tag
        // switch. Prefer the tag's own windows; fall back to a sticky one
        // only when the tag has nothing else.
        let most_recent = |global: bool| {
            self.clients
                .iter()
                .enumerate()
                .filter(|(_, c)| c.is_global == global && c.is_visible_on(mon_idx, tagset))
                .filter(|(_, c)| c.takes_keyboard())
                .max_by_key(|(_, c)| c.last_focus_serial)
                .map(|(idx, _)| idx)
        };
        let candidate = most_recent(false).or_else(|| most_recent(true));

        if let Some(idx) = candidate {
            self.monitors[mon_idx].selected = Some(idx);
            let window = self.clients[idx].window.clone();
            self.focus_surface(Some(FocusTarget::Window(window)));
        } else {
            self.monitors[mon_idx].selected = None;
            self.focus_surface(None);
        }
    }

    pub(crate) fn update_pertag_for_tagset(&mut self, mon_idx: usize, tagmask: u32) {
        let Some(mon) = self.monitors.get_mut(mon_idx) else {
            return;
        };

        // Only a single-tag view has one real tag to point `curtag` at.
        // A multi-tag `toggleview` combo leaves `curtag` exactly where
        // it was — pointing at whichever real tag was last the sole
        // selection — instead of collapsing to 0.
        //
        // `Pertag::ltidxs`/`mfacts`/`nmasters` reserve index 0 for
        // Overview ("indexed 0 = overview, 1..=MAXTAGS"). Collapsing
        // `curtag` to 0 for *any* multi-tag view aliased that same
        // slot: a layout/mfact/nmaster change made while several tags
        // were toggled into view landed in that one shared bucket
        // instead of the tag it was meant for, and every *other*,
        // unrelated toggleview combo then read the same stale value
        // back — auto-floating (or re-packing) whichever of *their*
        // clients happened to be visible, regardless of what layout
        // those tags were actually set to.
        // Bits above `MAX_TAGS` have no `Pertag` slot; pointing `curtag`
        // at one would make every later per-tag read index out of bounds.
        if tagmask.count_ones() == 1 && tagmask & crate::TAGMASK != 0 {
            mon.pertag.prevtag = mon.pertag.curtag;
            mon.pertag.curtag = tagmask.trailing_zeros() as usize + 1;
        }
    }

    /// Reset one tag slot on `mon_idx` back to "fresh, unused tag": the
    /// global layout/mfact/nmaster defaults, no gap override, no
    /// user-picked-layout sticky bit, no wallpaper — then
    /// re-seeds it from `taglayout`/`tagrule` config so it immediately
    /// picks up whatever's configured for its (possibly new) tag number,
    /// matching the precedence `reload_config` uses (taglayout > tagrule >
    /// default). Called on tags freed by [`Self::remap_monitor_tags`].
    fn reset_pertag_slot(&mut self, mon_idx: usize, tag: usize) {
        let default_layout = self.default_layout();
        let default_mfact = self.config.default_mfact;
        let default_nmaster = self.config.default_nmaster;
        if let Some(mon) = self.monitors.get_mut(mon_idx) {
            mon.pertag.ltidxs[tag] = default_layout;
            mon.pertag.mfacts[tag] = default_mfact;
            mon.pertag.nmasters[tag] = default_nmaster;
            mon.pertag.gaps[tag] = crate::layout::GapConfig::default();
            mon.pertag.user_picked_layout[tag] = false;
            mon.pertag.wallpapers[tag].clear();
        }
        let taglayouts = self.config.taglayouts.clone();
        if !taglayouts.is_empty()
            && let Some(mon) = self.monitors.get_mut(mon_idx)
        {
            mon.pertag.seed_taglayouts(&taglayouts);
        }
        self.apply_tag_rules_to_monitor(mon_idx);
    }

    /// Renumber tags on `mon_idx` through `map`: `map[old_tag] = new_tag`
    /// (1-based), or `0` if `old_tag`'s content isn't being carried
    /// anywhere — that tag is left to [`Self::reset_pertag_slot`].
    /// Remaps every client's tag bits, the monitor's tagset slots +
    /// overview-backup mask, and `pertag.curtag`/`prevtag`; then moves
    /// the per-tag layout/mfact/nmaster/gap/wallpaper state from each old
    /// slot to its new one (via a full pre-remap snapshot, so a chain of
    /// moves — however they overlap — can never read an already-
    /// overwritten slot) and resets whichever tags end up with nothing
    /// pointing at them.
    ///
    /// Shared by `tag_gather` (compact-to-consecutive) and `view_insert`
    /// (shift-to-make-room) — both are "renumber tag N as tag map[N]"
    /// operations on the same monitor. Ports mango 0.16.1's
    /// `tag_remap_mask` / `tag_gather_move_pertag` / `tag_gather_reset_slot`.
    pub(crate) fn remap_monitor_tags(
        &mut self,
        mon_idx: usize,
        map: &[usize; crate::MAX_TAGS + 1],
    ) {
        let remap_mask = |mask: u32| -> u32 {
            let mut out = 0u32;
            for (i, &m) in map.iter().enumerate().skip(1) {
                if mask & (1 << (i - 1)) != 0 {
                    let dst = if m != 0 { m } else { i };
                    out |= 1 << (dst - 1);
                }
            }
            out
        };

        for c in self.clients.iter_mut() {
            if c.monitor == mon_idx {
                c.tags = remap_mask(c.tags);
            }
        }

        let Some(mon) = self.monitors.get(mon_idx) else {
            return;
        };
        let old_pertag = mon.pertag.clone();
        let reached: std::collections::HashSet<usize> = (1..=crate::MAX_TAGS)
            .filter(|&i| map[i] != 0)
            .map(|i| map[i])
            .collect();

        let mon = &mut self.monitors[mon_idx];
        mon.tagset[0] = remap_mask(mon.tagset[0]);
        mon.tagset[1] = remap_mask(mon.tagset[1]);
        mon.overview_backup_tagset = remap_mask(mon.overview_backup_tagset);
        if mon.pertag.curtag <= crate::MAX_TAGS && map[mon.pertag.curtag] != 0 {
            mon.pertag.curtag = map[mon.pertag.curtag];
        }
        if mon.pertag.prevtag <= crate::MAX_TAGS && map[mon.pertag.prevtag] != 0 {
            mon.pertag.prevtag = map[mon.pertag.prevtag];
        }

        for (i, &dst) in map.iter().enumerate().skip(1) {
            if dst == 0 || dst == i {
                continue;
            }
            mon.pertag.ltidxs[dst] = old_pertag.ltidxs[i];
            mon.pertag.mfacts[dst] = old_pertag.mfacts[i];
            mon.pertag.nmasters[dst] = old_pertag.nmasters[i];
            mon.pertag.gaps[dst] = old_pertag.gaps[i];
            mon.pertag.user_picked_layout[dst] = old_pertag.user_picked_layout[i];
            mon.pertag.wallpapers[dst] = old_pertag.wallpapers[i].clone();
        }

        for tag in (1..=crate::MAX_TAGS).filter(|i| !reached.contains(i)) {
            self.reset_pertag_slot(mon_idx, tag);
        }
    }

    /// mango 0.16.1's `tag_gather`: compact this monitor's occupied tags
    /// to consecutive numbers starting at 1 (e.g. windows on tags 1, 3, 9
    /// move to 1, 2, 3). The current view always counts as "occupied"
    /// even with zero clients, so switching to an empty tag doesn't get
    /// compacted away out from under you. No-op if nothing would move.
    pub(crate) fn tag_gather_apply(&mut self, mon_idx: usize) {
        let Some(mon) = self.monitors.get(mon_idx) else {
            return;
        };
        let mut occupied_mask = mon.tagset[mon.seltags];
        for c in &self.clients {
            if c.monitor == mon_idx {
                occupied_mask |= c.tags;
            }
        }

        let mut map = [0usize; crate::MAX_TAGS + 1];
        let mut next = 1usize;
        let mut changed = false;
        for (i, m) in map.iter_mut().enumerate().skip(1) {
            if occupied_mask & (1 << (i - 1)) != 0 {
                *m = next;
                if next != i {
                    changed = true;
                }
                next += 1;
            }
        }
        if !changed {
            return;
        }
        self.remap_monitor_tags(mon_idx, &map);
    }

    /// Why a window-rule reapply is happening. Lets the single
    /// reapply path log meaningfully and (in future) skip rule subsets
    /// that don't make sense for a given trigger (e.g. `tags:`
    /// shouldn't move a client on `Reload`).
    pub(crate) fn apply_window_rules(&mut self, client: &mut MargoClient) {
        // Pre-mount path (X11 + initial XDG before the client is in
        // `self.clients`). The post-mount equivalent is
        // [`reapply_rules`].
        let rules = self.matching_rules_for(client);
        // Pre-mount clients aren't in `self.clients` yet, so there is no
        // "focused window" to anchor a dialog over — centre on the work area.
        Self::apply_matched_window_rules(
            &self.monitors,
            client,
            &rules,
            None,
            &mut self.rule_once_consumed,
        );
    }

    pub(crate) fn apply_matched_window_rules(
        monitors: &[MargoMonitor],
        client: &mut MargoClient,
        rules: &[(usize, WindowRule)],
        focus_anchor: Option<Rect>,
        once_consumed: &mut std::collections::HashSet<usize>,
    ) {
        // Placement (`tags` / `monitor`) is a *one-time* decision, applied the
        // first time a rule matches (initial map, or the first time a late
        // app_id/title settles). After that the window's location belongs to
        // the user — `summon`, `tag`, `toggletag`, a drag, etc. Re-asserting it
        // on every later reapply (e.g. a browser updating its title on each
        // click) would yank a summoned window straight back to its rule tag.
        // Visual rules below keep applying on every reapply.
        let place = !client.rule_placement_done;
        let mut placed = false;
        // Size bounds that came from a rule. The floating geometry is
        // clamped to these only — never to the app's own xdg min/max
        // hints, which are already loaded into `client.min_*` and would
        // override an explicit rule size (mango 85f9fd76).
        let (mut rule_min_w, mut rule_min_h, mut rule_max_w, mut rule_max_h) = (0, 0, 0, 0);
        for (rule_idx, rule) in rules {
            // `windowrule-once`: this rule applies to the first client
            // that ever matches it, then is consumed for the rest of
            // the session (mango 0.17 port, 8c2ce916).
            if rule.once && once_consumed.contains(rule_idx) {
                continue;
            }
            if place && rule.tags != 0 {
                client.tags = rule.tags;
                placed = true;
            }
            if place
                && let Some(monitor_name) = &rule.monitor
                && let Some(mon_idx) = monitors
                    .iter()
                    .position(|mon| mon.enabled && &mon.name == monitor_name)
            {
                client.monitor = mon_idx;
                placed = true;
            }

            if let Some(value) = rule.is_floating {
                client.is_floating = value;
            }
            if let Some(value) = rule.is_fullscreen {
                client.is_fullscreen = value;
            }
            // Maximized is work-area fullscreen in margo; finalize_initial_map
            // turns the flag into the mode.
            if rule.is_maximized == Some(true) {
                client.is_fullscreen = true;
            }
            if let Some(value) = rule.is_fake_fullscreen {
                client.is_fake_fullscreen = value;
            }
            if let Some(value) = rule.no_border {
                client.no_border = value;
            }
            if let Some(value) = rule.no_shadow {
                client.no_shadow = value;
            }
            if let Some(value) = rule.no_radius {
                client.no_radius = value;
            }
            if let Some(value) = rule.no_animation {
                client.no_animation = value;
            }
            if let Some(value) = rule.border_width {
                client.border_width = value;
            }
            if let Some(value) = rule.open_silent {
                client.open_silent = value;
            }
            if let Some(value) = rule.tag_silent {
                client.tag_silent = value;
            }
            if let Some(value) = rule.idle_inhibit_when_focus {
                client.idle_inhibit_when_focus = value;
            }
            if let Some(value) = rule.is_named_scratchpad {
                client.is_named_scratchpad = value;
            }
            if let Some(value) = rule.is_unglobal {
                client.is_unglobal = value;
            }
            if let Some(value) = rule.is_global {
                client.is_global = value;
            }
            if let Some(value) = rule.is_overlay {
                client.is_overlay = value;
            }
            if let Some(value) = rule.no_focus {
                client.no_focus = value;
            }
            if let Some(allow) = rule.focus_on_xdg_activate {
                client.block_activation_focus = !allow;
            }
            if let Some(value) = rule.stay_focused {
                client.stay_focused = value;
            }
            if let Some(value) = rule.vrr {
                client.vrr = Some(value);
            }
            if let Some(fps) = rule.offscreen_fps {
                client.offscreen_fps = Some(fps);
            }
            if let Some(color) = rule.focus_color {
                client.focus_color = Some(color);
            }
            if let Some(color) = rule.border_color {
                client.border_color = Some(color);
            }
            if let Some(allow) = rule.allow_shortcuts_inhibit {
                client.allow_shortcuts_inhibit = allow;
            }
            if let Some(force) = rule.shortcuts_inhibit {
                client.force_shortcuts_inhibit = force;
            }
            if let Some(value) = rule.no_fade_in {
                client.no_fade_in = value;
            }
            if let Some(value) = rule.no_fade_out {
                client.no_fade_out = value;
            }
            if let Some(value) = rule.is_term {
                client.is_term = value;
            }
            if let Some(value) = rule.allow_csd {
                client.allow_csd = value;
            }
            if let Some(value) = rule.force_fake_maximize {
                client.force_fake_maximize = value;
            }
            if let Some(value) = rule.force_tiled_state {
                client.force_tiled_state = value;
                if value {
                    client.is_floating = false;
                }
            }
            if let Some(value) = rule.no_swallow {
                client.no_swallow = value;
            }
            if let Some(value) = rule.confine_pointer {
                client.confine_pointer = value;
            }
            if let Some(value) = rule.no_blur {
                client.no_blur = value;
            }
            if let Some(value) = rule.scroller_proportion {
                client.scroller_proportion = value.clamp(0.1, 1.0);
            }
            if let Some(value) = rule.scroller_proportion_single {
                client.scroller_proportion_single = value.clamp(0.1, 1.0);
            }
            if let Some(value) = rule.focused_opacity {
                client.focused_opacity = value.clamp(0.0, 1.0);
            }
            if let Some(value) = rule.unfocused_opacity {
                client.unfocused_opacity = value.clamp(0.0, 1.0);
            }
            // Per-window animation-type overrides. The rule's
            // `animation_type_open` / `animation_type_close` win over
            // the global config when the window opens or closes —
            // `finalize_initial_map` and `toplevel_destroyed` already
            // read these per-client fields and only fall back to the
            // global `Config::animation_type_*` when they're `None`.
            if let Some(value) = rule.animation_type_open.as_ref() {
                client.animation_type_open = Some(value.clone());
            }
            if let Some(value) = rule.animation_type_close.as_ref() {
                client.animation_type_close = Some(value.clone());
            }
            // Niri-style additions.
            if rule.min_width > 0 {
                client.min_width = rule.min_width;
                rule_min_w = rule.min_width;
            }
            if rule.min_height > 0 {
                client.min_height = rule.min_height;
                rule_min_h = rule.min_height;
            }
            if rule.max_width > 0 {
                client.max_width = rule.max_width;
                rule_max_w = rule.max_width;
            }
            if rule.max_height > 0 {
                client.max_height = rule.max_height;
                rule_max_h = rule.max_height;
            }
            if let Some(focused) = rule.open_focused {
                // open_focused=false → equivalent to no_focus=true
                client.no_focus = !focused;
            }
            if let Some(value) = rule.block_out_from_screencast {
                client.block_out_from_screencast = value;
            }
            if rule.width > 0
                || rule.height > 0
                || rule.width_fraction.is_some()
                || rule.height_fraction.is_some()
                || rule.offset_x != 0
                || rule.offset_y != 0
            {
                client.is_floating = true;
                client.float_geom =
                    Self::rule_float_geometry_for(monitors, client.monitor, rule, focus_anchor);
            }
            // A rule that sizes the window owns its scratchpad size too;
            // without one the scratchpad uses `scratchpad_*_ratio`.
            if rule.width > 0
                || rule.height > 0
                || rule.width_fraction.is_some()
                || rule.height_fraction.is_some()
            {
                client.has_rule_size = true;
            }
            if rule.once {
                once_consumed.insert(*rule_idx);
            }
        }
        // Lock placement after the first time a rule actually set a tag /
        // monitor, so later reapplies (title changes) leave the window where
        // the user has since put it.
        if placed {
            client.rule_placement_done = true;
        }
        // Fallback: if a rule flagged `isfloating:1` but didn't
        // give any size / offset hint, `client.float_geom` stays
        // at the (0,0,0,0) default. The arrange path then sees
        // `float_geom.width == 0` and *skips* applying it, leaving
        // the toplevel sized to 0×0 → invisible. Synthesize a
        // sensible default geometry from the empty rule so the
        // window gets the same 60 %-of-work-area treatment as a
        // size-bearing rule. Same code path, just sourced from
        // the empty rule's defaults (offsets = 0, no fractions).
        if client.is_floating && client.float_geom.width == 0 {
            let empty_rule = margo_config::WindowRule::default();
            client.float_geom =
                Self::rule_float_geometry_for(monitors, client.monitor, &empty_rule, focus_anchor);
        }
        // After all matched rules are applied, clamp the floating geometry
        // to the size constraints the rules set.
        clamp_size(
            &mut client.float_geom.width,
            &mut client.float_geom.height,
            rule_min_w,
            rule_min_h,
            rule_max_w,
            rule_max_h,
        );
        client.rule_size_limits = [rule_min_w, rule_min_h, rule_max_w, rule_max_h];
    }

    fn rule_float_geometry(&self, mon_idx: usize, rule: &WindowRule) -> Rect {
        Self::rule_float_geometry_for(&self.monitors, mon_idx, rule, None)
    }

    /// The on-screen rect of the currently-focused window on `mon_idx`, used
    /// as the centering anchor for a freshly-floated dialog so a keyring /
    /// polkit prompt lands over the window that triggered it rather than the
    /// monitor's centre. This matters most in the scroller layout, where the
    /// focused window is rarely at the work-area centre — the old behaviour
    /// popped the dialog over whichever window happened to sit in the middle.
    ///
    /// Returns `None` (→ caller falls back to work-area centring) when the
    /// monitor has no selection, the selection is the new client itself, the
    /// selected client lives on another monitor, or its geometry is
    /// degenerate. Callers must read this at `InitialMap` time, before focus
    /// moves to the new window, so `selected` still points at the trigger.
    pub(crate) fn focus_anchor_for(&self, mon_idx: usize, new_idx: usize) -> Option<Rect> {
        let sel = self.monitors.get(mon_idx)?.selected?;
        if sel == new_idx {
            return None;
        }
        let anchor = self.clients.get(sel)?;
        if anchor.monitor != mon_idx || anchor.geom.width <= 0 || anchor.geom.height <= 0 {
            return None;
        }
        Some(anchor.geom)
    }

    pub(crate) fn rule_float_geometry_for(
        monitors: &[MargoMonitor],
        mon_idx: usize,
        rule: &WindowRule,
        focus_anchor: Option<Rect>,
    ) -> Rect {
        let area = monitors
            .get(mon_idx)
            .map(|mon| mon.work_area)
            .unwrap_or_else(|| Rect::new(0, 0, 1280, 720));
        // Monitor-fraction (`width:50%`) wins over absolute pixels
        // when both are set on the same rule — mango 0.13's
        // flexible-window-rules. Falls back to the legacy 60 %
        // default when neither key is present.
        let width = if let Some(frac) = rule.width_fraction {
            ((area.width as f32) * frac).round() as i32
        } else if rule.width > 0 {
            rule.width.min(area.width)
        } else {
            (area.width as f32 * 0.6) as i32
        };
        let height = if let Some(frac) = rule.height_fraction {
            ((area.height as f32) * frac).round() as i32
        } else if rule.height > 0 {
            rule.height.min(area.height)
        } else {
            (area.height as f32 * 0.6) as i32
        };

        let mut x = area.x + (area.width - width) / 2 + rule.offset_x;
        let mut y = area.y + (area.height - height) / 2 + rule.offset_y;
        // When the rule pins no explicit screen offset, centre the dialog over
        // the focused window instead of the work-area centre, then clamp so a
        // dialog centred over an edge window never spills off-screen. Rules
        // that DO pin an offset (copyq corner, PiP, …) keep their exact
        // screen-relative placement — the offset path above is left untouched.
        if rule.offset_x == 0
            && rule.offset_y == 0
            && let Some(anchor) = focus_anchor
        {
            x = anchor.x + (anchor.width - width) / 2;
            y = anchor.y + (anchor.height - height) / 2;
            x = x.clamp(area.x, (area.x + area.width - width).max(area.x));
            y = y.clamp(area.y, (area.y + area.height - height).max(area.y));
        }
        Rect::new(x, y, width, height)
    }

    /// `idx` is the committing client's index (the commit handler has
    /// already resolved it).
    pub(crate) fn refresh_wayland_toplevel_identity(
        &mut self,
        idx: usize,
        toplevel: &ToplevelSurface,
    ) {
        if idx >= self.clients.len() {
            return;
        }

        // Compare the freshly-committed identity against the client's
        // current one inside the surface-state lock; only clone the
        // strings out when something changed. This handler fires on every
        // toplevel commit and is a no-op >99% of the time.
        let Some((app_id, title, app_id_changed, title_changed)) =
            read_toplevel_identity_if_changed(
                toplevel,
                &self.clients[idx].app_id,
                &self.clients[idx].title,
            )
        else {
            return;
        };

        let (old_monitor, handle) = {
            let client = &mut self.clients[idx];
            let old_monitor = client.monitor;
            let handle = client.foreign_toplevel_handle.clone();
            client.app_id = app_id.clone();
            client.title = title.clone();
            (old_monitor, handle)
        };

        if let Some(handle) = handle {
            if app_id_changed {
                handle.send_app_id(crate::utils::clamp_wire_str(&app_id));
            }
            if title_changed {
                handle.send_title(crate::utils::clamp_wire_str(&title));
            }
            handle.send_done();
        }

        // Cached at config-load time (`config_has_title_rules`) instead
        // of re-scanning every window rule on each title commit.
        let should_reapply_rules = (app_id_changed && !app_id.is_empty())
            || (title_changed && !title.is_empty() && self.title_rules_exist);

        if should_reapply_rules && self.reapply_rules(idx, WindowRuleReason::AppIdSettled) {
            let new_monitor = self.clients[idx].monitor;
            if old_monitor != new_monitor {
                self.arrange_monitor(old_monitor);
            }
            self.arrange_monitor(new_monitor);
            self.mark_state_dirty();
        } else if title_changed || app_id_changed {
            // Even when no rule reapply was needed (the client just
            // changed its title — e.g. browser tab switch — and no
            // title-keyed rules exist), noctalia / waybar-dwl still
            // care about the new title / app_id for their focused-
            // window indicator. Mango broadcasts on every title
            // commit; without this the bar would freeze on the
            // previous title until something else triggered a
            // broadcast.
            self.mark_state_dirty();
        }
    }
}

impl MargoState {
    /// Single post-mount window-rule reapply path. All three trigger
    /// sites — initial XDG mount, late `app_id` settle, config reload —
    /// route through this with a [`WindowRuleReason`] tag so the debug
    /// log says *why* a rule fired.
    pub(crate) fn reapply_rules(&mut self, idx: usize, reason: WindowRuleReason) -> bool {
        if idx >= self.clients.len() {
            return false;
        }
        let (app_id, title) = {
            let client = &self.clients[idx];
            (client.app_id.clone(), client.title.clone())
        };
        let rules = self.matching_rules_for(&self.clients[idx]);
        if rules.is_empty() {
            tracing::trace!(
                target: "windowrule",
                reason = ?reason,
                app_id = %app_id,
                title = %title,
                "reapply: no rules match",
            );
            return false;
        }
        // On the initial map, `selected` still points at the window that had
        // focus when this client opened (focus doesn't move to the new window
        // until after this reapply). Centre any rule-floated dialog over that
        // trigger window rather than the work-area centre. Later reapplies
        // (`AppIdSettled`, `Reload`) must NOT re-centre — the user may have
        // moved the window since — so they pass `None`.
        let focus_anchor = if reason == WindowRuleReason::InitialMap {
            let mon = self.clients[idx].monitor;
            self.focus_anchor_for(mon, idx)
        } else {
            None
        };
        Self::apply_matched_window_rules(
            &self.monitors,
            &mut self.clients[idx],
            &rules,
            focus_anchor,
            &mut self.rule_once_consumed,
        );
        tracing::debug!(
            target: "windowrule",
            reason = ?reason,
            count = rules.len(),
            app_id = %app_id,
            title = %title,
            "reapply: applied {} rules",
            rules.len(),
        );
        true
    }

    /// Matched rules paired with their position in `config.window_rules`
    /// — `apply_matched_window_rules` needs the index to key
    /// `rule_once_consumed` for `windowrule-once`.
    /// The window rules that match a window with `app_id` and `title`;
    /// `csd` is whether it draws its own decorations (`None`: not known
    /// yet, so a rule with a `csd:` condition does not match).
    pub(crate) fn matching_window_rules(
        &self,
        app_id: &str,
        title: &str,
        csd: Option<bool>,
    ) -> Vec<(usize, WindowRule)> {
        self.config
            .window_rules
            .iter()
            .enumerate()
            .filter(|(_, rule)| {
                self.window_rule_matches(rule, app_id, title)
                    && rule.csd.is_none_or(|want| csd == Some(want))
            })
            .map(|(i, rule)| (i, rule.clone()))
            .collect()
    }

    /// The window rules that match `client`, its `csd:` state included.
    pub(crate) fn matching_rules_for(&self, client: &MargoClient) -> Vec<(usize, WindowRule)> {
        self.matching_window_rules(
            &client.app_id,
            &client.title,
            Some(self.client_draws_decorations(client)),
        )
    }

    pub(crate) fn window_rule_matches(&self, rule: &WindowRule, app_id: &str, title: &str) -> bool {
        // Positive matches: every present pattern must match.
        let app_ok = rule
            .id
            .as_deref()
            .filter(|p| !p.is_empty())
            .map(|p| matches_rule_text(p, app_id))
            .unwrap_or(true);
        let title_ok = rule
            .title
            .as_deref()
            .filter(|p| !p.is_empty())
            .map(|p| matches_rule_text(p, title))
            .unwrap_or(true);
        if !(app_ok && title_ok) {
            return false;
        }

        // Negative matches (niri-style): if either exclude pattern matches,
        // the rule is rejected even if the positive matches succeed.
        if let Some(p) = rule.exclude_id.as_deref().filter(|p| !p.is_empty()) {
            if matches_rule_text(p, app_id) {
                return false;
            }
        }
        if let Some(p) = rule.exclude_title.as_deref().filter(|p| !p.is_empty()) {
            if matches_rule_text(p, title) {
                return false;
            }
        }
        true
    }
}
