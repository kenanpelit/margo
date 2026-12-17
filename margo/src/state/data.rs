//! Pure compositor data types — `MargoClient`, `MargoMonitor`, and
//! the small enums/snapshots they reference. Extracted from `state.rs`
//! (roadmap Q1) so adding a per-client flag or a per-monitor field
//! doesn't recompile the rest of the 6000-LOC translation unit.
//!
//! Nothing here references `MargoState`. The only outward coupling is
//! to existing crate-level data (`crate::layout::Rect`,
//! `crate::animation::*`, `crate::render::open_close::OpenCloseKind`,
//! etc.) plus a few smithay types via re-exports — all stable.

use std::collections::VecDeque;

use margo_config::Config;
use smithay::{
    desktop::Window,
    output::Output,
    wayland::{
        compositor::with_states,
        shell::xdg::{SurfaceCachedState, ToplevelSurface, XdgToplevelSurfaceData},
    },
};

use crate::{
    animation::{ClientAnimation, OpacityAnimation},
    layout::{LayoutId, Pertag, Rect},
    protocols::foreign_toplevel::ForeignToplevelHandle,
};

// ── Hot corner enum ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl HotCorner {
    /// Pull the matching dispatch-action string out of `Config`. Empty
    /// string = "this corner is disabled".
    ///
    /// mango's `enable_hotarea` / `hotarea_corner` alias onto this: the
    /// hot-area corner toggles the overview unless its own
    /// `hot_corner_<corner>` says otherwise.
    pub fn action_str(self, cfg: &Config) -> &str {
        let own = match self {
            HotCorner::TopLeft => &cfg.hot_corner_top_left,
            HotCorner::TopRight => &cfg.hot_corner_top_right,
            HotCorner::BottomLeft => &cfg.hot_corner_bottom_left,
            HotCorner::BottomRight => &cfg.hot_corner_bottom_right,
        };
        if own.trim().is_empty() && self.is_hotarea(cfg) {
            "toggle_overview"
        } else {
            own
        }
    }

    /// Whether this is the enabled mango hot-area corner.
    pub fn is_hotarea(self, cfg: &Config) -> bool {
        use margo_config::HotareaCorner as H;
        cfg.enable_hotarea
            && matches!(
                (self, cfg.hotarea_corner),
                (HotCorner::TopLeft, H::TopLeft)
                    | (HotCorner::TopRight, H::TopRight)
                    | (HotCorner::BottomLeft, H::BottomLeft)
                    | (HotCorner::BottomRight, H::BottomRight)
            )
    }

    /// Side of the square trigger zone in logical px: `hotarea_size` for
    /// the hot-area corner, otherwise the 1×1 corner pixel (niri).
    pub fn zone_size(self, cfg: &Config) -> f64 {
        if self.is_hotarea(cfg) {
            f64::from(cfg.hotarea_size.max(1))
        } else {
            1.0
        }
    }
}

// ── Fullscreen mode ──────────────────────────────────────────────────────────

/// How "fullscreen" a client is.
///
/// Two distinct modes — both reachable from a key bind today:
///
/// ```text
/// bind = super,f,togglefullscreen            # WorkArea
/// bind = super+shift,f,togglefullscreen_exclusive  # Exclusive
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum FullscreenMode {
    #[default]
    Off,
    WorkArea,
    Exclusive,
}

// ── Window-rule reapply trigger ──────────────────────────────────────────────

/// Tags the three sites that drive a post-mount window-rule reapply.
/// Lets `MargoState::reapply_rules` log the trigger reason and gives
/// future per-trigger policy (e.g. "don't move clients on `Reload`,
/// only on `InitialMap`") a single place to live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WindowRuleReason {
    InitialMap,
    AppIdSettled,
    Reload,
}

// ── Resize snapshot ──────────────────────────────────────────────────────────

/// Captured snapshot of a window's rendered content, used to keep the
/// pre-resize visuals on screen while the client (typically Electron:
/// Helium, Spotify, Discord) takes 50–100 ms to ack a configure and
/// commit a buffer at the new size.
pub struct ResizeSnapshot {
    pub texture: smithay::backend::renderer::gles::GlesTexture,
    pub source_size: smithay::utils::Size<i32, smithay::utils::Logical>,
    pub captured_at: std::time::Instant,
    /// The crossfade's live layer (`tex_next`), re-captured only when the
    /// window commits and rendered into the same texture while its size
    /// holds. A `RefCell` because element building only has `&MargoState`.
    pub live: std::cell::RefCell<
        crate::render::window_capture::CaptureSlot<smithay::backend::renderer::gles::GlesTexture>,
    >,
}

impl std::fmt::Debug for ResizeSnapshot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResizeSnapshot")
            .field("source_size", &self.source_size)
            .field("captured_at", &self.captured_at)
            .finish_non_exhaustive()
    }
}

// ── Per-window state ─────────────────────────────────────────────────────────

/// Monotonic source of stable per-client ids. Never reused within a
/// compositor run, so an id can't alias a different window even after
/// `clients` reallocates or removes elements.
static NEXT_CLIENT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

pub struct MargoClient {
    /// Stable identity for this client, minted once at construction.
    /// Used as the screencast / xdp-introspect window id — keying those
    /// on the element's memory address (`&*c as u64`) silently broke
    /// when the `clients` Vec grew or shifted, freezing a window share
    /// or (worse) capturing the wrong window.
    pub id: u64,
    pub surface_type: crate::SurfaceType,
    pub geom: Rect,
    pub pending: Rect,
    pub float_geom: Rect,
    pub tags: u32,
    pub old_tags: u32,
    /// MRU recency key (monotonic `focus_counter` at last focus). 0 = never
    /// focused. Drives the Super+Tab window switcher's ordering.
    pub last_focus_serial: u64,
    pub is_floating: bool,
    /// Whether the client is in any fullscreen mode. Kept as a bool
    /// for backward-compat; the *kind* lives in `fullscreen_mode` and
    /// setters keep the two in lock-step.
    pub is_fullscreen: bool,
    pub fullscreen_mode: FullscreenMode,
    pub is_fake_fullscreen: bool,
    pub is_maximized_screen: bool,
    /// Hidden from every tag: a tucked-away scratchpad, or a window the
    /// user / app / taskbar minimized (see [`Self::is_user_minimized`]).
    pub is_minimized: bool,
    /// argv this window's process runs with (`/proc/<pid>/cmdline`), read
    /// once when a session snapshot or `session_auto_add` first needs it.
    pub launch_argv: Option<Vec<String>>,
    /// Minimize order, for `restore_last`: larger = minimized later. 0
    /// while not minimized (and for hidden scratchpads, which have their
    /// own toggle).
    pub minimized_seq: u64,
    pub is_urgent: bool,
    pub is_global: bool,
    pub is_unglobal: bool,
    pub is_overlay: bool,
    pub is_in_scratchpad: bool,
    pub is_scratchpad_show: bool,
    pub is_named_scratchpad: bool,
    /// A window rule gave this client a size (`width` / `height` or a
    /// fraction). A scratchpad then keeps that size; otherwise it is
    /// sized from `scratchpad_*_ratio` on every show (mango b12b06f0).
    pub has_rule_size: bool,
    pub is_term: bool,
    pub no_swallow: bool,
    /// `windowrule = confine_pointer:1, …` — see the field doc on
    /// `margo_config::types::WindowRule::confine_pointer`.
    pub confine_pointer: bool,
    pub is_killing: bool,
    pub is_tag_switching: bool,
    /// True while the pointer is hovering this client's grid slot
    /// during overview. Border layer paints with `focuscolor` instead
    /// of `bordercolor` while set.
    pub is_overview_hovered: bool,
    pub no_border: bool,
    pub no_shadow: bool,
    pub no_radius: bool,
    pub no_animation: bool,
    pub open_silent: bool,
    pub tag_silent: bool,
    /// Window-rule `idle_inhibit_when_focus`: keep idle timers inhibited
    /// while this client has focus, independent of whether it holds a
    /// protocol-level `zwp_idle_inhibit_manager_v1` request. See
    /// `MargoState::recompute_idle_inhibit`.
    pub idle_inhibit_when_focus: bool,
    /// A window-rule has already placed this client (`tags` / `monitor`).
    /// Placement is one-time: later reapplies (e.g. a browser changing its
    /// title) must not re-assert the rule tag and yank a window the user has
    /// since summoned / tagged elsewhere.
    pub rule_placement_done: bool,
    pub allow_csd: bool,
    pub no_focus: bool,
    /// Resolved from `WindowRule::focus_on_xdg_activate == Some(false)`
    /// (inverted, like `no_focus` from `open_focused`). When set,
    /// `request_activation` (xdg_activation.rs) marks the client
    /// urgent instead of focusing it.
    pub block_activation_focus: bool,
    /// Window rule `stay_focused:1`: while focused and visible, keeps focus
    /// from new windows and activation requests
    /// ([`MargoState::focus_is_held`]).
    pub stay_focused: bool,
    /// Window rule `vrr` (`state::vrr`).
    pub vrr: Option<margo_config::WindowVrr>,
    /// Window rule `offscreen_fps` (`repaint::send_frame_callbacks_fallback`).
    pub offscreen_fps: Option<u32>,
    /// Since when the window has been out of sight, and whether it was told
    /// so with the xdg_toplevel `suspended` state (`state::suspend`).
    pub hidden_since: Option<std::time::Instant>,
    pub suspended: bool,
    /// Window rule `focuscolor` / `bordercolor` (`border::color_for`).
    pub focus_color: Option<margo_config::Rgba>,
    pub border_color: Option<margo_config::Rgba>,
    /// Window rule `allow_shortcuts_inhibit:0` refuses this client's
    /// keyboard-shortcuts-inhibit requests.
    pub allow_shortcuts_inhibit: bool,
    /// Window rule `shortcuts_inhibit:1`: margo's binds are off while it
    /// has focus, whether or not it asks for an inhibitor.
    pub force_shortcuts_inhibit: bool,
    pub no_fade_in: bool,
    pub no_fade_out: bool,
    pub no_blur: bool,
    /// Tabbed window group identity. `None` for the overwhelming
    /// majority of windows (ungrouped). When `Some(id)`, this client
    /// is one tab of the group `id`: the group occupies a single
    /// layout slot (the Deck rect), and only the member with
    /// `group_active = true` is mapped + sized full-slot — the rest
    /// are unmapped (treated as not-visible) until cycled to.
    ///
    /// Purely additive: nothing sets this unless the user runs
    /// `togglegroup` / a `group:1` windowrule, so existing sessions
    /// see zero behaviour change.
    pub group_id: Option<u32>,
    /// True for the single displayed member of this client's group.
    /// Invariant maintained by the `state::groups` helpers: a group
    /// always has exactly one active member. Meaningless (and left
    /// `false`) when `group_id` is `None`.
    pub group_active: bool,
    /// `true` only while the current layout (`Floating` or `Mosaic` — see
    /// `auto_float_owner`) is auto-floating this client. Lets a switch back
    /// to a tiling layout re-tile the windows a layout floated without
    /// disturbing windows the user floated by hand
    /// (`is_floating && !floated_by_layout`).
    pub floated_by_layout: bool,
    /// Which layout set `floated_by_layout` — `Some(Floating)` or
    /// `Some(Mosaic)`, `None` when `floated_by_layout` is false. Both
    /// layouts auto-float via the same `is_floating`/`float_geom`
    /// machinery, so this is what stops `reconcile_floating_layout` and
    /// `reconcile_mosaic_layout` from fighting over (or un-floating) each
    /// other's clients when a tag switches between the two.
    pub auto_float_owner: Option<LayoutId>,
    /// `true` for the duration of an interactive move or resize grab
    /// (`MoveSurfaceGrab` / `ResizeSurfaceGrab`) on this client. Both
    /// grabs drive `float_geom` from the cursor every motion tick and call
    /// `arrange_monitor`, which for `Mosaic` re-packs every governed
    /// client on *every* pass (unlike `Floating`, which only seeds a
    /// client's geometry once) — without this flag, `reconcile_mosaic_
    /// layout` would immediately snap a dragged/resized window back to
    /// its packed slot, fighting the user's own grab. Set when a grab
    /// starts, cleared unconditionally when it ends.
    pub interactive_grab: bool,
    /// Set by a window rule. When true, screen-capture clients see
    /// solid black for this window's region.
    pub block_out_from_screencast: bool,
    pub min_width: i32,
    pub min_height: i32,
    pub max_width: i32,
    pub max_height: i32,
    /// The window rules' own `min_width` / `min_height` / `max_width` /
    /// `max_height` (0 = none), without the app's xdg hints: a fullscreen
    /// window is fit inside these and centred (niri ef54ab54 — letterbox
    /// a game on an ultrawide).
    pub rule_size_limits: [i32; 4],
    /// `mosaic_overflow_stack` alternative to the tag-move eviction: this
    /// client currently overflows `Mosaic`'s packing but, instead of
    /// moving tags, stays put shrunk to a small "peek" in the work area's
    /// corner (`mosaic_stack_peek_rect`). Excluded from normal packing
    /// while set; cleared (and rejoins the pack) as soon as it's focused
    /// again — see `refresh_keyboard_focus`. Always `false` when
    /// `mosaic_overflow_stack` is off; reset whenever the tag leaves
    /// `Mosaic` entirely, same as `floated_by_layout`/`auto_float_owner`.
    pub is_mosaic_stacked: bool,
    pub force_fake_maximize: bool,
    pub force_tiled_state: bool,
    pub is_master: bool,
    pub border_width: u32,
    pub scroller_proportion: f32,
    pub scroller_proportion_single: f32,
    pub master_mfact_per: f64,
    pub master_inner_per: f64,
    pub stack_inner_per: f64,
    pub focused_opacity: f32,
    pub unfocused_opacity: f32,
    pub pid: u32,
    pub animation: ClientAnimation,
    pub opacity_animation: OpacityAnimation,
    /// Niri-style resize animation snapshot. Set when the layout slot
    /// size changes; the next render captures the current surface tree
    /// to a `GlesTexture` and stores it here.
    pub resize_snapshot: Option<ResizeSnapshot>,
    pub snapshot_pending: bool,
    /// True while the client is between `new_toplevel` and its first
    /// post-app_id commit. Prevents Qt-style "appears then snaps"
    /// flicker for rules keyed on app_id.
    pub is_initial_map_pending: bool,
    /// When the client finished its initial map. Used to keep delivering
    /// frame callbacks to a freshly-mapped window even while it sits on a
    /// hidden tag, so frame-throttled clients (Electron / CEF: Spotify,
    /// Webcord, Ferdium…) finish initialising at login instead of stalling
    /// until their tag is first visited. See `warmup_hidden_ms` in the config
    /// + the warm-up nudge in `send_frame_callbacks`.
    pub mapped_at: Option<std::time::Instant>,
    pub opening_animation: Option<crate::animation::OpenCloseClientAnim>,
    pub opening_texture: Option<smithay::backend::renderer::gles::GlesTexture>,
    pub opening_capture_pending: bool,
    pub animation_type_open: Option<String>,
    pub animation_type_close: Option<String>,
    pub app_id: String,
    pub title: String,
    pub monitor: usize,
    pub window: Window,
    pub foreign_toplevel_handle: Option<ForeignToplevelHandle>,
    pub border: crate::border::ClientBorder,
    /// True if any of this client's surfaces was scanned out directly
    /// (zero-copy primary/overlay plane) on the most recent frame.
    pub last_scanout: bool,
}

impl MargoClient {
    pub fn new(window: Window, monitor: usize, tags: u32, config: &Config) -> Self {
        Self {
            id: NEXT_CLIENT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            surface_type: crate::SurfaceType::XdgShell,
            geom: Rect::default(),
            pending: Rect::default(),
            float_geom: Rect::default(),
            tags,
            old_tags: 0,
            last_focus_serial: 0,
            is_floating: false,
            is_fullscreen: false,
            fullscreen_mode: FullscreenMode::Off,
            is_fake_fullscreen: false,
            is_maximized_screen: false,
            is_minimized: false,
            launch_argv: None,
            minimized_seq: 0,
            is_urgent: false,
            is_global: false,
            is_unglobal: false,
            is_overlay: false,
            is_in_scratchpad: false,
            is_scratchpad_show: false,
            is_named_scratchpad: false,
            has_rule_size: false,
            is_term: false,
            no_swallow: false,
            confine_pointer: false,
            is_killing: false,
            is_tag_switching: false,
            is_overview_hovered: false,
            no_border: false,
            no_shadow: false,
            no_radius: false,
            no_animation: false,
            open_silent: false,
            tag_silent: false,
            idle_inhibit_when_focus: false,
            rule_placement_done: false,
            allow_csd: false,
            no_focus: false,
            block_activation_focus: false,
            stay_focused: false,
            vrr: None,
            offscreen_fps: None,
            hidden_since: None,
            suspended: false,
            focus_color: None,
            border_color: None,
            allow_shortcuts_inhibit: true,
            force_shortcuts_inhibit: false,
            no_fade_in: false,
            no_fade_out: false,
            no_blur: false,
            group_id: None,
            group_active: false,
            floated_by_layout: false,
            auto_float_owner: None,
            interactive_grab: false,
            block_out_from_screencast: false,
            min_width: 0,
            min_height: 0,
            max_width: 0,
            max_height: 0,
            rule_size_limits: [0; 4],
            is_mosaic_stacked: false,
            force_fake_maximize: false,
            force_tiled_state: false,
            is_master: false,
            border_width: config.borderpx,
            scroller_proportion: config.scroller_default_proportion,
            scroller_proportion_single: config.scroller_default_proportion_single,
            master_mfact_per: 0.0,
            master_inner_per: 0.0,
            stack_inner_per: 0.0,
            focused_opacity: config.focused_opacity,
            unfocused_opacity: config.unfocused_opacity,
            pid: 0,
            animation: ClientAnimation::default(),
            opacity_animation: OpacityAnimation::default(),
            resize_snapshot: None,
            snapshot_pending: false,
            is_initial_map_pending: false,
            mapped_at: None,
            opening_animation: None,
            opening_texture: None,
            opening_capture_pending: false,
            animation_type_open: None,
            animation_type_close: None,
            app_id: String::new(),
            title: String::new(),
            monitor,
            window,
            foreign_toplevel_handle: None,
            border: crate::border::ClientBorder::default(),
            last_scanout: false,
        }
    }

    pub fn is_tiled(&self) -> bool {
        !self.is_floating
            && !self.is_minimized
            && !self.is_killing
            && !self.is_maximized_screen
            && !self.is_fullscreen
            && !self.is_unglobal
    }

    /// A grouped tab that is NOT the active member of its group.
    /// These windows stay in `self.clients` (so cycling can bring
    /// them back) but are unmapped from the scene and skipped by
    /// layout — the group shows one member at a time. Ungrouped
    /// windows (`group_id == None`) are never hidden by this.
    pub fn is_hidden_group_member(&self) -> bool {
        self.group_id.is_some() && !self.group_active
    }

    /// Minimized by the user, the app (`xdg_toplevel.set_minimized`, an X11
    /// iconify) or a taskbar (wlr foreign-toplevel) — as opposed to a hidden
    /// scratchpad, which also carries `is_minimized` but comes back through
    /// its own toggle.
    pub fn is_user_minimized(&self) -> bool {
        self.is_minimized && !self.is_in_scratchpad
    }

    pub fn is_visible_on(&self, mon: usize, tagset: u32) -> bool {
        // Hidden scratchpads (in_scratchpad without `show`) are
        // unmapped from the scene but remain in `clients` so the next
        // toggle picks the same instance up. is_visible_on is the
        // single chokepoint every layout/focus/IPC path goes through,
        // so guarding it here keeps the rest of the codebase from
        // each having to learn about the scratchpad show flag.
        if self.is_in_scratchpad && !self.is_scratchpad_show {
            return false;
        }
        // A minimized window keeps its tags (so `restore` can put it back)
        // but is off every tag until restored — same chokepoint.
        if self.is_minimized {
            return false;
        }
        // Non-active members of a tabbed group collapse to the active
        // member's slot — they're unmapped until cycled to. Same
        // chokepoint rationale as scratchpads above: every
        // layout/focus/IPC path goes through `is_visible_on`, so the
        // single member shows and the rest stay off-screen everywhere.
        if self.is_hidden_group_member() {
            return false;
        }
        self.monitor == mon && (self.tags & tagset) != 0
    }

    /// Pixels of clearance kept inside the border for
    /// `windowrule = confine_pointer:1` — matches mango's own margin.
    pub const CONFINE_POINTER_MARGIN: f64 = 5.0;

    /// The logical-coordinate box [`confine_pointer`](Self::confine_pointer)
    /// clamps the cursor into: this client's geometry, inset by its border
    /// width plus [`CONFINE_POINTER_MARGIN`](Self::CONFINE_POINTER_MARGIN)
    /// on every side. Degenerate (zero-size) geometry collapses min == max
    /// rather than inverting, so a clamp against it is always well-formed.
    pub fn confine_box(&self) -> (f64, f64, f64, f64) {
        let margin = self.border_width as f64 + Self::CONFINE_POINTER_MARGIN;
        let min_x = self.geom.x as f64 + margin;
        let min_y = self.geom.y as f64 + margin;
        let max_x = ((self.geom.x + self.geom.width) as f64 - margin).max(min_x);
        let max_y = ((self.geom.y + self.geom.height) as f64 - margin).max(min_y);
        (min_x, min_y, max_x, max_y)
    }
}

// ── Rule-matching helpers ───────────────────────────────────────────────────

/// Whether a `LayerRule` applies to a given layer-shell namespace.
/// Empty `layer_name` patterns match every namespace.
pub(crate) fn matches_layer_name(rule: &margo_config::LayerRule, namespace: &str) -> bool {
    rule.layer_name
        .as_deref()
        .filter(|p| !p.is_empty())
        .map(|p| matches_rule_text(p, namespace))
        .unwrap_or(true)
}

/// Substring fallback for patterns the regex engine rejects — match the
/// literal text between optional anchors.
fn rule_text_substring_fallback(pattern: &str, value: &str) -> bool {
    let trimmed = pattern.trim_start_matches('^').trim_end_matches('$');
    value == trimmed || value.contains(trimmed)
}

pub(crate) fn matches_rule_text(pattern: &str, value: &str) -> bool {
    if pattern.is_empty() {
        return true;
    }
    if value.is_empty() {
        return false;
    }
    thread_local! {
        // Compiled-regex cache keyed by the pattern string. Window/layer
        // rule matching runs on the hot title/app_id-change path; without
        // this, every match recompiled the pattern (≈tens of µs for the
        // shipped alternation rules) — apps that rewrite their title
        // continuously (players, htop, browser tabs) paid that many times
        // per second. Keyed by the pattern text, so it stays correct
        // across `mctl reload`: identical patterns reuse the entry, removed
        // ones just linger harmlessly. `None` = pattern didn't compile
        // (fall back to substring match). The compositor is single-
        // threaded, so a `thread_local` needs no lock.
        static REGEX_CACHE: std::cell::RefCell<std::collections::HashMap<String, Option<regex::Regex>>> =
            std::cell::RefCell::new(std::collections::HashMap::new());
    }
    REGEX_CACHE.with(|cache| {
        // Fast path: cache hit, no allocation.
        if let Some(entry) = cache.borrow().get(pattern) {
            return match entry {
                Some(regex) => regex.is_match(value),
                None => rule_text_substring_fallback(pattern, value),
            };
        }
        // Miss: compile once, then insert (allocating the key only here).
        let compiled = regex::Regex::new(pattern).ok();
        let result = match &compiled {
            Some(regex) => regex.is_match(value),
            None => rule_text_substring_fallback(pattern, value),
        };
        cache.borrow_mut().insert(pattern.to_string(), compiled);
        result
    })
}

pub(crate) fn read_toplevel_identity(surface: &ToplevelSurface) -> (String, String) {
    with_states(surface.wl_surface(), |states| {
        states
            .data_map
            .get::<XdgToplevelSurfaceData>()
            .and_then(|data| data.lock().ok())
            .map(|data| {
                (
                    data.app_id.clone().unwrap_or_default(),
                    data.title.clone().unwrap_or_default(),
                )
            })
            .unwrap_or_default()
    })
}

/// The app's own `xdg_toplevel.set_min_size` / `set_max_size` request, as
/// `(min_width, min_height, max_width, max_height)`. Each axis is `0` when
/// the app left it unconstrained — same convention `MargoClient::min_width`
/// etc. already use for "no rule/hint set". This is the *protocol* size
/// hint; a `window_rules.conf` rule with a nonzero value still overrides it
/// (see `apply_matched_window_rules`), so this is only ever a baseline.
pub(crate) fn read_toplevel_size_hints(surface: &ToplevelSurface) -> (i32, i32, i32, i32) {
    with_states(surface.wl_surface(), |states| {
        let mut cached = states.cached_state.get::<SurfaceCachedState>();
        let current = cached.current();
        (
            current.min_size.w,
            current.min_size.h,
            current.max_size.w,
            current.max_size.h,
        )
    })
}

/// Like [`read_toplevel_identity`] but compares against the client's
/// current `(app_id, title)` *inside* the surface-state lock and clones
/// the strings out only when something actually changed. The per-commit
/// identity refresh runs on every toplevel commit (60 fps video → per
/// window per frame) and early-returns unchanged >99% of the time, so the
/// two unconditional `String` clones the plain reader does were pure
/// waste there. Returns `(app_id, title, app_id_changed, title_changed)`
/// or `None` when neither changed.
pub(crate) fn read_toplevel_identity_if_changed(
    surface: &ToplevelSurface,
    cur_app_id: &str,
    cur_title: &str,
) -> Option<(String, String, bool, bool)> {
    with_states(surface.wl_surface(), |states| {
        let data = states
            .data_map
            .get::<XdgToplevelSurfaceData>()
            .and_then(|data| data.lock().ok())?;
        let app_id = data.app_id.as_deref().unwrap_or_default();
        let title = data.title.as_deref().unwrap_or_default();
        let app_id_changed = app_id != cur_app_id;
        let title_changed = title != cur_title;
        if !app_id_changed && !title_changed {
            return None;
        }
        Some((
            app_id.to_owned(),
            title.to_owned(),
            app_id_changed,
            title_changed,
        ))
    })
}

/// Clamp `(w, h)` in place against `min_*`/`max_*` constraints. Each
/// constraint is ignored if its value is `0`.
pub(crate) fn clamp_size(w: &mut i32, h: &mut i32, min_w: i32, min_h: i32, max_w: i32, max_h: i32) {
    if min_w > 0 && *w < min_w {
        *w = min_w;
    }
    if min_h > 0 && *h < min_h {
        *h = min_h;
    }
    if max_w > 0 && *w > max_w {
        *w = max_w;
    }
    if max_h > 0 && *h > max_h {
        *h = max_h;
    }
}

// ── Per-monitor state ────────────────────────────────────────────────────────

pub struct MargoMonitor {
    pub name: String,
    pub output: Output,
    /// The output's rect in layout (logical) space: position, and the
    /// current mode's size after transform and fractional scale — the
    /// same rect as `Space::output_geometry`. Built with
    /// [`logical_output_rect`]; `update_output_work_area` keeps the size
    /// in step with mode / scale / transform changes.
    pub monitor_area: Rect,
    /// `monitor_area` minus the layer-shell exclusive zones (logical).
    pub work_area: Rect,
    pub seltags: usize,
    pub tagset: [u32; 2],
    pub gappih: i32,
    pub gappiv: i32,
    pub gappoh: i32,
    pub gappov: i32,
    pub pertag: Pertag,
    pub selected: Option<usize>,
    pub prev_selected: Option<usize>,
    pub is_overview: bool,
    pub overview_backup_tagset: u32,
    pub minimap_visible: bool,
    pub enabled: bool,
    /// Last N focused-client stable ids for this monitor (MRU order,
    /// most recent first). Capped at `FOCUS_HISTORY_DEPTH`.
    ///
    /// Vector slots change under scroller smart-insert and teardown; the
    /// monotonic [`MargoClient::id`] neither shifts nor aliases another window.
    pub focus_history: VecDeque<u64>,
    /// Number of u16 entries per channel in DRM `GAMMA_LUT_SIZE`.
    /// 0 → gamma control unsupported (winit backend or connector
    /// without GAMMA_LUT). Set by the udev backend on output add.
    pub gamma_size: u32,
    /// Visible (non-minimized) clients on the current tagset, and how many
    /// of those are tiled — refreshed after every arrange. Drive
    /// `no_border_when_single` / `no_radius_when_single`.
    pub visible_clients: usize,
    pub visible_tiled: usize,
    /// VRR set by an output-management client (`wlr-randr
    /// --adaptive-sync`), over the monitor rule until the next reload
    /// (`state::vrr`).
    pub vrr_override: Option<bool>,
    /// The connector can do VRR (set by the udev backend).
    pub vrr_capable: bool,
    /// VRR is on now (the udev backend's last switch).
    pub vrr_active: bool,
}

impl MargoMonitor {
    /// This monitor's gaps, or all-zero when gaps are globally disabled.
    pub fn gaps(&self, enable_gaps: bool) -> crate::layout::GapConfig {
        let on = |v: i32| if enable_gaps { v } else { 0 };
        crate::layout::GapConfig {
            gappih: on(self.gappih),
            gappiv: on(self.gappiv),
            gappoh: on(self.gappoh),
            gappov: on(self.gappov),
        }
    }

    pub fn current_tagset(&self) -> u32 {
        self.tagset[self.seltags]
    }
    pub fn current_layout(&self) -> LayoutId {
        self.pertag.ltidxs[self.pertag.curtag]
    }
    pub fn current_mfact(&self) -> f32 {
        self.pertag.mfacts[self.pertag.curtag]
    }
    pub fn current_nmaster(&self) -> u32 {
        self.pertag.nmasters[self.pertag.curtag]
    }
}

/// `output`'s rect in layout space with its top-left at `(x, y)`: the
/// current mode's size, transformed, then divided by the fractional scale
/// and rounded up — exactly what `Space::output_geometry` reports, but
/// usable before the output is mapped into the space (or after it is
/// unmapped). An output without a mode is 0×0.
pub fn logical_output_rect(output: &Output, x: i32, y: i32) -> Rect {
    let size = output
        .current_mode()
        .map(|mode| {
            output
                .current_transform()
                .transform_size(mode.size)
                .to_f64()
                .to_logical(output.current_scale().fractional_scale())
                .to_i32_ceil::<i32>()
        })
        .unwrap_or_default();
    Rect {
        x,
        y,
        width: size.w,
        height: size.h,
    }
}

// ── In-flight close transitions ──────────────────────────────────────────────

/// A window in the middle of its close animation. Lives in
/// `MargoState::closing_clients` from `toplevel_destroyed` (or X11
/// `destroyed_window`) until `tick_animations` decides the curve is
/// done. The captured `texture` is what the render path draws — we
/// can't render the live `wl_surface` because it's already gone.
#[derive(Debug)]
pub struct ClosingClient {
    pub id: smithay::backend::renderer::element::Id,
    pub texture: Option<smithay::backend::renderer::gles::GlesTexture>,
    pub capture_pending: bool,
    pub geom: Rect,
    pub monitor: usize,
    pub tags: u32,
    pub time_started: u32,
    pub duration: u32,
    pub progress: f32,
    pub kind: crate::render::open_close::OpenCloseKind,
    pub extreme_scale: f32,
    pub border_radius: f32,
    /// The window's alpha when it left (`animation::client_opacity`), so
    /// the fade starts from what was on screen.
    pub opacity: f32,
    pub source_surface: Option<smithay::reexports::wayland_server::protocol::wl_surface::WlSurface>,
}

/// Layer surface in mid-open or mid-close transition. Mirrors
/// `ClosingClient` but stripped down — layer surfaces have no
/// per-tag visibility or monitor migration.
#[derive(Debug)]
pub struct LayerSurfaceAnim {
    pub output: smithay::output::Output,
    pub layer: smithay::wayland::shell::wlr_layer::Layer,
    pub time_started: u32,
    pub duration: u32,
    pub progress: f32,
    pub is_close: bool,
    pub texture: Option<smithay::backend::renderer::gles::GlesTexture>,
    pub capture_pending: bool,
    pub geom: Rect,
    pub kind: crate::render::open_close::OpenCloseKind,
    pub source_surface: Option<smithay::reexports::wayland_server::protocol::wl_surface::WlSurface>,
}
