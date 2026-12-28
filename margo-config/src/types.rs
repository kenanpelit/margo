use serde::{Deserialize, Serialize};

// ── Modifier flags (mirrors WLR_MODIFIER_*) ─────────────────────────────────
bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub struct Modifiers: u32 {
        const SHIFT = 1 << 0;
        const CAPS  = 1 << 1;
        const CTRL  = 1 << 2;
        const ALT   = 1 << 3;
        const MOD2  = 1 << 4;
        const MOD3  = 1 << 5;
        const LOGO  = 1 << 6;
        const MOD5  = 1 << 7;
    }
}

impl serde::Serialize for Modifiers {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u32(self.bits())
    }
}

impl<'de> serde::Deserialize<'de> for Modifiers {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let bits = u32::deserialize(d)?;
        Ok(Modifiers::from_bits_truncate(bits))
    }
}

// ── Direction / edge enums ───────────────────────────────────────────────────
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TouchSwipe {
    Up,
    Down,
    Left,
    Right,
    UpLeft,
    UpRight,
    DownLeft,
    DownRight,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EdgeOrCorner {
    Any,
    None,
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Distance {
    Any,
    Short,
    Medium,
    Long,
}

/// A `switchbind`'s switch state: `Fold` = the switch turned on (lid
/// closed, tablet mode entered, keypad slid out), `Unfold` = turned off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FoldState {
    Unfold,
    Fold,
    Invalid,
}

/// Which hardware switch a `switchbind` is for (mango bf9ed9c5 / 4d389a31):
/// a lid bind must not run when a convertible enters tablet mode.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SwitchKind {
    #[default]
    Lid,
    TabletMode,
    KeypadSlide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CircleDir {
    Prev,
    Next,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TagAnimDirection {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum WallpaperFit {
    /// Crop-fill: scale the image until the output is fully covered;
    /// overhang outside the output rectangle is trimmed. Aspect ratio
    /// preserved. Default — matches what every desktop user expects.
    #[default]
    Cover,
    /// Letterbox: scale the image until it fits entirely inside the
    /// output; remaining strips painted with `rootcolor`. Aspect ratio
    /// preserved.
    Contain,
    /// Stretch: scale x and y independently to match the output
    /// rectangle. Aspect ratio NOT preserved.
    Fill,
    /// Native size, centred; pads with `rootcolor`.
    Center,
    /// `Contain` for an image larger than the output, `Center` for one
    /// that already fits: never scaled up. GTK's `ContentFit::ScaleDown`,
    /// so mshell's wallpaper looks the same when margo draws it.
    ScaleDown,
}

impl WallpaperFit {
    /// Every fit's name, in [`Self::ALL`] order.
    pub const NAMES: &[&str] = &["cover", "contain", "fill", "center", "scale-down"];

    /// Every fit, in the order the names are documented.
    pub const ALL: &[WallpaperFit] = &[
        WallpaperFit::Cover,
        WallpaperFit::Contain,
        WallpaperFit::Fill,
        WallpaperFit::Center,
        WallpaperFit::ScaleDown,
    ];

    /// The config / IPC name (`wallpaper_fit = <name>`, `fit=<name>`).
    pub fn name(self) -> &'static str {
        match self {
            WallpaperFit::Cover => "cover",
            WallpaperFit::Contain => "contain",
            WallpaperFit::Fill => "fill",
            WallpaperFit::Center => "center",
            WallpaperFit::ScaleDown => "scale-down",
        }
    }

    /// The fit named `name` (case-insensitive, surrounding blanks ignored).
    pub fn from_name(name: &str) -> Option<Self> {
        let name = name.trim();
        Self::ALL
            .iter()
            .copied()
            .find(|fit| fit.name().eq_ignore_ascii_case(name))
    }

    /// `cover|contain|fill|center|scale-down`, for error messages.
    pub fn names_joined() -> String {
        Self::NAMES.join("|")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HotareaCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TearingMode {
    Disabled,
    WindowHint,
    Always,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShortcutsInhibit {
    Disable,
    Enable,
    DenyNew,
}

/// Twilight (blue-light filter) schedule mode.
///
/// * `Geo` — sun-elevation-driven. Uses lat/lon to figure out where
///   in the day/night cycle we are.
/// * `Manual` — explicit `twilight_sunrise` / `twilight_sunset`
///   wall-clock times. Useful at high latitudes where the solar
///   curve degenerates, or for users who prefer a fixed clock.
/// * `Static` — a single fixed temperature and gamma 24/7. Reads
///   `twilight_static_temp` / `twilight_static_gamma` and ignores
///   the schedule.
/// * `Schedule` — multi-step time-of-day preset schedule.
///   Reads a directory of presets (each pinning a `static_temp` +
///   `static_gamma`) and a `schedule.conf` mapping `HH:MM` to
///   preset names. Interpolates in mired space between consecutive
///   presets. Path knob: `twilight_schedule_dir`, default
///   `~/.config/margo/twilight`. First-run seeds a starter set
///   of six presets the user can edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TwilightMode {
    #[default]
    Geo,
    Manual,
    Static,
    Schedule,
}

/// Order `alt+Tab` walks the overview thumbnails in.
///
/// * `Mru` — most-recently-used first, driven by `focus_history`.
///   Matches i3/sway/Hypr/niri/GNOME muscle memory. Cycle order
///   reflects how the user actually navigates between windows.
/// * `Tag` — strict tag order (tag 1 → 9), then clients-vec order
///   inside each tag. Spatial-memory mental model: tag 1 first
///   always, tag 9 last always. Predictable across sessions.
/// * `Mixed` — current tag's clients in MRU order first, then the
///   remaining tags in strict tag order. The "MRU where it
///   matters, tag elsewhere" hybrid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OverviewCycleOrder {
    #[default]
    Mru,
    Tag,
    Mixed,
}

/// Which overview the generic `toggle_overview` action opens.
///
/// * `Grid` — the classic mango/dwl grid: every visible window
///   flattened into one grid, alt+Tab-navigable. The historical
///   default, so it stays the default here.
/// * `Scroller` — the niri-style scroller overview: each tag shown as
///   a scaled-down mini-desktop in a vertical strip, navigated by
///   scroll / arrows / click.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OverviewStyle {
    #[default]
    Grid,
    Scroller,
}

// ── Key identifier ───────────────────────────────────────────────────────────
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyType {
    Sym,
    Code,
}

/// Up to three physical keycodes that map to the same keysym.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct MultiKeycode {
    pub code1: u32,
    pub code2: u32,
    pub code3: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeySymCode {
    pub keysym: u32,
    pub keycode: MultiKeycode,
    pub key_type: KeyType,
}

// ── Argument passed to action callbacks ─────────────────────────────────────
//
// Polymorphic action argument. Mirrors dwl's `union Arg`, but on
// the dispatch boundary we present each typed slot as a named
// field so a Rust callee picks the right one without UB.
//
// **dwl-ipc wire ↔ field mapping** (footgunny — three CLI bugs
// landed before this was finally written down):
//
// | dwl-ipc slot | `Arg` field | parsed as | when to use |
// |--------------|-------------|-----------|-------------|
// | `arg1` (`""` allowed) | `i`   | `i32::parse_or(0)` | numeric (`incnmaster`, `view`, `tag`) |
// | `arg2` | `i2`  | `i32::parse_or(0)` | secondary numeric (rare) |
// | `arg3` | `f`   | `f32::parse_or(0.0)` | floating-point (`setmfact 0.05`) |
// | `arg4` | `v`   | `Option<String>` (Some when non-empty) | primary string (`spawn`, `theme`, `run_script`, scratchpad app_id, etc.) |
// | `arg5` | `v2`  | `Option<String>` (Some when non-empty) | secondary string (scratchpad title pattern) |
//
// `v3`, `ui`, `ui2`, `f2` are set in-process by the config parser
// (binds parsed from the file) and don't traverse the wire — those
// slots are dispatch-internal only.
//
// **Common pitfall**: passing a string in slot 1 instead of slot 4.
// `mctl dispatch theme default` used to stuff `"default"` into
// slot 1 (which is parsed as i32 → 0 → falls through to the
// "no preset" path). The fix in all three CLI commands
// (`Theme`, `SessionLoad`, `Run`) is: keep slots 1-3 EMPTY strings
// and put the string payload in slot 4. See `mctl/cli.rs::Command::Theme`
// for the canonical example.
//
// Reading the typed value: in dispatch handlers, prefer
// `arg.v.as_deref()` over `arg.v.as_ref()` so the string path
// matches the empty → `None` convention the wire layer uses. For
// numeric, just read `arg.i` / `arg.f` — they default to 0 when
// the slot was empty.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Arg {
    /// Slot 1. Wire `arg1`. Primary i32. Empty wire slot ⇒ 0.
    pub i: i32,
    /// Slot 2. Wire `arg2`. Secondary i32. Rarely used.
    pub i2: i32,
    /// Slot 3. Wire `arg3`. f32 (mfact deltas, ratios). Empty ⇒ 0.0.
    pub f: f32,
    /// Bind-only secondary f32; not on the IPC wire.
    pub f2: f32,
    /// Slot 4. Wire `arg4`. Primary string payload — `Some` when
    /// non-empty, `None` otherwise. This is the slot most string-
    /// taking actions read from (`spawn`, `theme`, `run_script`,
    /// scratchpad `app_id`, `session_save` target, …).
    pub v: Option<String>,
    /// Slot 5. Wire `arg5`. Secondary string (scratchpad title
    /// regex, spawn additional arg, …). `Some` when non-empty.
    pub v2: Option<String>,
    /// Bind-only tertiary string; not on the IPC wire. Used for
    /// scratchpad spawn commands parsed from config.
    pub v3: Option<String>,
    /// Bind-only quaternary string; not on the IPC wire. Used for the
    /// `summon` / `focusapp` match operator (`and` / `or` / `difference`).
    pub v4: Option<String>,
    /// Bind-only u32 (tag bitmasks parsed from config). Not on wire.
    pub ui: u32,
    /// Bind-only secondary u32. Not on wire.
    pub ui2: u32,
    /// Tag-switch actions only: switch without the tag slide/fade. Set
    /// from a trailing `no_animation` token (bind, IPC or rhai) by
    /// [`crate::actions::take_skip_animation_flag`]; never a wire slot.
    #[serde(default)]
    pub skip_animation: bool,
}

// ── Action name (replaces C function pointer in stored bindings) ─────────────
pub type ActionName = String;

// ── Keybinding ───────────────────────────────────────────────────────────────
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyBinding {
    pub modifiers: Modifiers,
    pub key: KeySymCode,
    pub action: ActionName,
    pub arg: Arg,
    pub mode: String,
    pub is_common_mode: bool,
    pub is_default_mode: bool,
    pub lock_apply: bool,
    pub release_apply: bool,
    pub pass_apply: bool,
    /// `c` suffix (`bindc`) — this bind knowingly shares its MODS+KEY combo
    /// with another bind (submap/mode disambiguation) and should not trip
    /// the validator's W004 "shadowed bind" warning. Only suppresses the
    /// warning when set on BOTH sides of the pair; runtime dispatch is
    /// unaffected (still first-match-wins via `find_keybinding`).
    pub allow_conflict: bool,
    /// `n` suffix (`bindn`, mango `cdd80428`): fire once per press. A held
    /// key otherwise repeats its bind at `repeat_rate` after `repeat_delay`.
    #[serde(default)]
    pub no_repeat: bool,
}

// ── Mouse / axis / switch / gesture bindings ────────────────────────────────
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MouseBinding {
    pub modifiers: Modifiers,
    pub button: u32,
    pub action: ActionName,
    pub arg: Arg,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AxisBinding {
    pub modifiers: Modifiers,
    pub direction: u32,
    pub action: ActionName,
    pub arg: Arg,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwitchBinding {
    pub fold: FoldState,
    #[serde(default)]
    pub switch: SwitchKind,
    pub action: ActionName,
    pub arg: Arg,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GestureBinding {
    pub modifiers: Modifiers,
    pub motion: u32,
    pub fingers: u32,
    pub action: ActionName,
    pub arg: Arg,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TouchGestureBinding {
    pub swipe: TouchSwipe,
    pub edge: EdgeOrCorner,
    pub distance: Distance,
    pub fingers: u32,
    pub action: ActionName,
    pub arg: Arg,
}

// ── Window rule ──────────────────────────────────────────────────────────────
/// Matches windows by app-id or title (regex).
///
/// Match semantics (niri-compatible):
/// * `id` and `title` are positive matches — both must match (logical AND)
/// * `exclude_id` and `exclude_title` are negative — if either matches the
///   rule is skipped, even when the positive matches succeed
/// * Empty strings or `None` are treated as "no constraint"
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WindowRule {
    pub id: Option<String>,
    pub title: Option<String>,
    pub exclude_id: Option<String>,
    pub exclude_title: Option<String>,
    /// `csd:1` / `csd:0` (Hyprland d5e6dea2e): match only windows that draw
    /// their own decorations, or only those that don't (`MargoState::
    /// client_draws_decorations`: xdg / KDE decoration mode, X11 Motif hints).
    pub csd: Option<bool>,
    pub tags: u32,
    /// Optional size constraints (logical px). `0` = unconstrained.
    pub min_width: i32,
    pub min_height: i32,
    pub max_width: i32,
    pub max_height: i32,
    /// `open_focused = Some(false)` opens the window without grabbing focus.
    /// Niri's `open-focused` semantic (more readable than `no_focus`).
    pub open_focused: Option<bool>,
    /// Hide window content from `wlr-screencopy` / `ext-screencopy` clients.
    /// Useful for password managers, secrets, etc. Renders solid black to
    /// the screencast stream while staying visible on the actual output.
    pub block_out_from_screencast: Option<bool>,
    pub is_floating: Option<bool>,
    pub is_fullscreen: Option<bool>,
    /// `is_maximized:1` (mango 2473fbec): the window opens maximized, which in
    /// margo is work-area fullscreen (bar stays visible), as an app's own
    /// maximize request is.
    pub is_maximized: Option<bool>,
    pub is_fake_fullscreen: Option<bool>,
    pub scroller_proportion: Option<f32>,
    pub animation_type_open: Option<String>,
    pub animation_type_close: Option<String>,
    pub layer_animation_type_open: Option<String>,
    pub layer_animation_type_close: Option<String>,
    pub no_border: Option<bool>,
    pub no_shadow: Option<bool>,
    pub no_radius: Option<bool>,
    pub no_animation: Option<bool>,
    pub border_width: Option<u32>,
    pub open_silent: Option<bool>,
    pub tag_silent: Option<bool>,
    pub is_named_scratchpad: Option<bool>,
    pub is_unglobal: Option<bool>,
    pub is_global: Option<bool>,
    pub is_overlay: Option<bool>,
    pub allow_shortcuts_inhibit: Option<bool>,
    /// `shortcuts_inhibit:1`: margo's own binds are off while this window
    /// has focus, as if it held a keyboard-shortcuts inhibitor, for apps
    /// that never ask for one (a VM or remote-desktop viewer). Hyprland
    /// `a2eb48601`.
    pub shortcuts_inhibit: Option<bool>,
    pub ignore_maximize: Option<bool>,
    pub ignore_minimize: Option<bool>,
    pub no_size_hint: Option<bool>,
    pub idle_inhibit_when_focus: Option<bool>,
    /// Set by `windowrule-once = ...` instead of `windowrule = ...`:
    /// this rule applies to the first client that ever matches it, then
    /// is consumed for the rest of the compositor session (until the
    /// next `mctl reload` re-parses the rulebook). Consumption is
    /// tracked in `MargoState::rule_once_consumed`, keyed by this
    /// rule's position in `Config::window_rules` — mango 0.17 port
    /// (8c2ce916).
    pub once: bool,
    pub monitor: Option<String>,
    pub offset_x: i32,
    pub offset_y: i32,
    pub width: i32,
    pub height: i32,
    /// Fractional width as 0..=1 of the monitor's usable width.
    /// Set by `windowrule = width:50%,...` (parser strips the
    /// trailing `%`). When `Some`, overrides `width` at apply
    /// time — the consumer multiplies by the target monitor's
    /// width. Backport of mango 0.13's "flexible window rules".
    pub width_fraction: Option<f32>,
    /// Fractional height as 0..=1 of the monitor's usable height.
    /// Mirror of `width_fraction`.
    pub height_fraction: Option<f32>,
    pub no_focus: Option<bool>,
    /// `false` denies focus-steal from xdg-activation requests on an
    /// already-mapped window (e.g. a Picture-in-Picture popup
    /// re-activating itself) — the window is marked urgent instead.
    /// `true`/unset keeps today's behaviour (always focus). Niri port
    /// (`focus-on-xdg-activate`, d89a3eb). Resolved into
    /// `MargoClient::block_activation_focus` (inverted, like
    /// `open_focused` → `no_focus`).
    pub focus_on_xdg_activate: Option<bool>,
    /// `stay_focused:1` (mango 604d6f04): while this window has focus and
    /// stays visible, new windows and xdg-activation requests do not take
    /// focus from it (a password manager you are typing into). Resolved
    /// into `MargoClient::stay_focused`.
    pub stay_focused: Option<bool>,
    pub no_fade_in: Option<bool>,
    pub no_fade_out: Option<bool>,
    pub no_force_center: Option<bool>,
    pub is_term: Option<bool>,
    pub allow_csd: Option<bool>,
    pub force_fake_maximize: Option<bool>,
    pub force_tiled_state: Option<bool>,
    pub force_tearing: Option<bool>,
    /// `vrr:1` / `vrr:fullscreen` / `vrr:0` — see [`WindowVrr`].
    pub vrr: Option<WindowVrr>,
    /// `offscreen_fps:N` (niri 8cace164): frame callbacks a second while
    /// the window is not shown (another tag, a hidden scratchpad, the
    /// screens off), for apps that must keep running hidden (a call, a
    /// stream); default 1, at most 60.
    pub offscreen_fps: Option<u32>,
    /// `focuscolor:` / `bordercolor:` (also `active_border:` /
    /// `inactive_border:`): this window's border colour when focused /
    /// idle, over the global ones (urgent still wins).
    pub focus_color: Option<Rgba>,
    pub border_color: Option<Rgba>,
    pub no_swallow: Option<bool>,
    /// While this window is focused, mapped and visible, force the
    /// cursor to stay inside it — for X11 (Proton/Wine) games whose own
    /// pointer-confine can get dropped by Xwayland, letting the cursor
    /// escape to another monitor. Doesn't require the client to use the
    /// pointer-constraints protocol; yields to a real protocol-level
    /// constraint if one is active. Resolved into
    /// `MargoClient::confine_pointer`.
    pub confine_pointer: Option<bool>,
    pub no_blur: Option<bool>,
    /// `group:1` — auto-merge matching windows into a tabbed group
    /// keyed by their app-id, so e.g. every terminal opens as a tab of
    /// the same group. `None`/`Some(false)` leaves the window
    /// ungrouped (the default).
    pub group: Option<bool>,
    pub focused_opacity: Option<f32>,
    pub unfocused_opacity: Option<f32>,
    pub scroller_proportion_single: Option<f32>,
    pub pass_mod: u32,
    pub pass_keysym: u32,
}

// ── Monitor rule ─────────────────────────────────────────────────────────────
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MonitorRule {
    pub name: Option<String>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub transform: i32,
    pub scale: f32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub refresh: f32,
    /// `vrr:1`: variable refresh rate always on (when the panel can).
    pub vrr: bool,
    /// `vrr:on-demand` (`vrr:2`, niri's `on-demand=true`): VRR only while
    /// a window with a `vrr` window rule is shown on this output.
    #[serde(default)]
    pub vrr_on_demand: bool,
    pub custom_mode: bool,
    /// `bitdepth:10`: scan out 10 bits a channel (less banding in dark
    /// gradients) and raise the connector's `max bpc` to match (Hyprland
    /// e0e9c8437). 0 = unset: 8 bits, `max bpc` left as the kernel has it.
    #[serde(default)]
    pub bitdepth: u8,
}

/// A window rule's `vrr` (niri `variable-refresh-rate`, 83193223): on an
/// output with `vrr:on-demand`, turn VRR on while this window is shown —
/// or only while it is fullscreen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindowVrr {
    Off,
    On,
    FullscreenOnly,
}

// ── Tag rule ─────────────────────────────────────────────────────────────────
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TagRule {
    pub id: i32,
    pub layout_name: Option<String>,
    pub monitor_name: Option<String>,
    pub monitor_make: Option<String>,
    pub monitor_model: Option<String>,
    pub monitor_serial: Option<String>,
    pub mfact: f32,
    pub nmaster: i32,
    pub no_render_border: bool,
    pub open_as_floating: bool,
    pub no_hide: bool,
    /// Per-tag wallpaper hint (W3.6). Path or shell-glob the tag's
    /// preferred wallpaper. The compositor stores it on Pertag and
    /// broadcasts it via dwl-ipc on tag-switch — wallpaper daemons
    /// (swaybg-wrapper, noctalia, custom) read the broadcast and
    /// swap accordingly. niri can't host this — it has no tags;
    /// it's a margo-unique extension of the dwl-ipc surface.
    pub wallpaper: Option<String>,
}

// ── Layer rule ───────────────────────────────────────────────────────────────
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LayerRule {
    pub layer_name: Option<String>,
    pub animation_type_open: Option<String>,
    pub animation_type_close: Option<String>,
    pub no_blur: bool,
    pub no_anim: bool,
    pub no_shadow: bool,
    /// Keep an Overlay surface on screen above an exclusive-fullscreen
    /// window, which otherwise hides every layer surface. Display only: it
    /// takes no pointer or keyboard input there.
    #[serde(default)]
    pub over_fullscreen: bool,
}

// ── Keymode rule ─────────────────────────────────────────────────────────────
/// How one keymode (`setkeymode NAME`) behaves, from a `keymoderule` line.
/// A mode without a rule keeps the plain behaviour: only its own and the
/// `common` binds are live, every other key reaches the focused window, and
/// the mode lasts until something leaves it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeymodeRule {
    pub name: String,
    /// Keys the mode doesn't bind run the `default` mode's binds, so tag
    /// switching and the volume keys keep working inside the mode.
    pub fallthrough: bool,
    /// Keys no bind claims are dropped instead of being typed into the
    /// focused window. Combos with Super / Ctrl / Alt still pass.
    pub swallow: bool,
    /// One bind, then back to `default`.
    pub once: bool,
    /// Back to `default` after this many milliseconds without a key the
    /// mode binds. `0` = no timeout.
    pub timeout_ms: u32,
}

// ── Bezier animation curve (4 control-point components) ─────────────────────
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct BezierCurve(pub [f64; 4]);

impl Default for BezierCurve {
    fn default() -> Self {
        BezierCurve([0.46, 1.0, 0.29, 0.99])
    }
}

// ── Blur parameters ──────────────────────────────────────────────────────────
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct BlurParams {
    pub num_passes: i32,
    pub radius: i32,
    pub noise: f32,
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
}

impl Default for BlurParams {
    fn default() -> Self {
        BlurParams {
            num_passes: 1,
            radius: 5,
            noise: 0.02,
            brightness: 0.9,
            contrast: 0.9,
            saturation: 1.2,
        }
    }
}

// ── RGBA colour ──────────────────────────────────────────────────────────────
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Rgba(pub [f32; 4]);

impl Rgba {
    pub fn from_hex(hex: u32) -> Self {
        Rgba([
            ((hex >> 24) & 0xff) as f32 / 255.0,
            ((hex >> 16) & 0xff) as f32 / 255.0,
            ((hex >> 8) & 0xff) as f32 / 255.0,
            (hex & 0xff) as f32 / 255.0,
        ])
    }
}

// ── XKB rule names ───────────────────────────────────────────────────────────
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct XkbRules {
    pub rules: String,
    pub model: String,
    pub layout: String,
    pub variant: String,
    pub options: String,
}

impl XkbRules {
    /// `xkbcommon`'s RMLVO options slot is `Option<String>`, not a plain
    /// string — an empty `options` means "none configured", not "an
    /// empty options string". Every caller building an xkb `XkbConfig`/
    /// `Keymap` from this struct (margo's own seat config, its config
    /// reload, mkeys' proxy keymap) needs this same normalization; keep
    /// it here once instead of three independent copies drifting apart.
    pub fn options_or_none(&self) -> Option<String> {
        (!self.options.is_empty()).then(|| self.options.clone())
    }
}

// ── Input acceleration profile ───────────────────────────────────────────────
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccelProfile {
    None,
    Flat,
    Adaptive,
}

// ── Scroll / click methods ───────────────────────────────────────────────────
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScrollMethod {
    NoScroll,
    TwoFinger,
    Edge,
    OnButtonDown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClickMethod {
    None,
    ButtonAreas,
    Clickfinger,
}

// ── Top-level Config ─────────────────────────────────────────────────────────
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    // animations
    pub animations: bool,
    pub layer_animations: bool,
    pub animation_type_open: String,
    pub animation_type_close: String,
    pub layer_animation_type_open: String,
    pub layer_animation_type_close: String,
    pub animation_fade_in: bool,
    pub animation_fade_out: bool,
    pub tag_animation_direction: TagAnimDirection,
    pub zoom_initial_ratio: f32,
    pub zoom_end_ratio: f32,
    pub fadein_begin_opacity: f32,
    pub fadeout_begin_opacity: f32,
    pub animation_duration_move: u32,
    pub animation_duration_open: u32,
    pub animation_duration_tag: u32,
    pub animation_duration_close: u32,
    pub animation_duration_focus: u32,
    pub animation_curve_move: BezierCurve,
    pub animation_curve_open: BezierCurve,
    pub animation_curve_tag: BezierCurve,
    pub animation_curve_close: BezierCurve,
    pub animation_curve_focus: BezierCurve,
    pub animation_curve_opafadein: BezierCurve,
    pub animation_curve_opafadeout: BezierCurve,
    /// Animation engine for the move/tile transition. `"bezier"` (default)
    /// drives the existing baked-curve + fixed-duration model; `"spring"`
    /// switches to a critically-damped harmonic oscillator that
    /// preserves velocity across mid-flight retargets and settles in a
    /// refresh-rate-invariant way. See `animation::spring` for the
    /// integrator. Move uses the actual spring physics (with velocity
    /// carry-over); other animation types (`animation_clock_open`/
    /// `_close`/`_tag`/`_focus`/`_layer`) sample a *spring-shaped*
    /// 0→1 curve baked at config-load time — same lookup-table
    /// machinery as bezier, just with a different shape.
    pub animation_clock_move: String,
    /// Animation engine for the open transition (zoom + fade-in).
    /// `"bezier"` (default) | `"spring"`. Spring mode produces a
    /// snappier-with-tiny-overshoot pop versus bezier's smoothed
    /// approach. Both honour `animation_duration_open`.
    pub animation_clock_open: String,
    /// Animation engine for the close transition (zoom + fade-out).
    /// Same `"bezier"` / `"spring"` choice as open. Spring mode
    /// gives a more "kicked-out" feel.
    pub animation_clock_close: String,
    /// Animation engine for tag-switch slide.
    pub animation_clock_tag: String,
    /// Animation engine for focus highlight cross-fade (border
    /// colour + opacity blend).
    pub animation_clock_focus: String,
    /// Animation engine for layer-surface open/close (bar,
    /// notifications, OSDs).
    pub animation_clock_layer: String,
    /// Spring constant. Higher → snappier pull toward the target.
    /// Niri's window-movement default is 800.
    pub animation_spring_stiffness: f64,
    /// Damping ratio. 1.0 = critical (no overshoot). Set <1 for bouncy
    /// feels, >1 for sluggish settles. 0.85–1.0 is the sane window-move
    /// range.
    pub animation_spring_damping_ratio: f64,
    /// Effective mass. 1.0 is canonical.
    pub animation_spring_mass: f64,

    // scroller
    pub scroller_structs: i32,
    pub scroller_default_proportion: f32,
    pub scroller_default_proportion_single: f32,
    pub scroller_ignore_proportion_single: bool,
    pub scroller_focus_center: bool,
    pub scroller_prefer_center: bool,
    pub scroller_prefer_overspread: bool,
    pub edge_scroller_pointer_focus: bool,
    /// Edge-scroller pointer focus speed gate. When the pointer rests
    /// at a scroller's leading/trailing edge and its per-event motion
    /// magnitude is **below** this value, focus shifts to the adjacent
    /// column. `0.0` (default) disables the feature entirely; a value
    /// like `40.0` enables it for slow nudges while ignoring fast
    /// cross-screen sweeps. Clamped to 0..1000.
    pub edge_scroller_focus_allow_speed: f32,
    pub scroller_proportion_presets: Vec<f32>,
    pub circle_layouts: Vec<String>,

    // layout / focus
    pub new_is_master: bool,
    /// Advertise `wp_color_management_v1` (HDR). Opt-in while the
    /// Phase-2 composite path stabilises against real client probes
    /// (mpv / Chromium) — see `margo/src/protocols/color_management.rs`.
    pub color_management: bool,
    pub default_layout: String,
    /// Per-tag default tiling layout: `(tag_number_1_based, layout_name)`.
    /// Seeds a tag's layout when the compositor sets up an output. Repeatable
    /// `taglayout = <tag>, <name>` lines accumulate here.
    pub taglayouts: Vec<(u32, String)>,
    /// When true, re-apply [`Self::taglayouts`] on every startup, overriding
    /// any per-tag layout the session snapshot restored. When false (default),
    /// the per-tag defaults only seed empty/first-run state and the user's
    /// live changes (persisted in the session) win.
    pub taglayout_force: bool,
    pub default_mfact: f32,
    pub default_nmaster: u32,
    pub center_master_overspread: bool,
    pub center_when_single_stack: bool,
    /// Auto-pick the best layout for each tag based on visible-client
    /// count and the monitor's aspect ratio. Off by default — when
    /// on, `arrange_monitor` updates the per-tag layout on every
    /// pass unless the user has explicitly called `setlayout` /
    /// `switch_layout` on that tag (`Pertag::user_picked_layout`
    /// sticky bit).
    pub auto_layout: bool,
    pub focus_cross_monitor: bool,
    pub exchange_cross_monitor: bool,
    pub scratchpad_cross_monitor: bool,
    pub focus_cross_tag: bool,
    pub view_current_to_back: bool,
    pub no_border_when_single: bool,
    pub no_radius_when_single: bool,
    /// `monocle_no_radius` (mango 023a05bb): square corners on every tiled
    /// or maximized window while the monitor's layout is monocle.
    pub monocle_no_radius: bool,
    pub snap_distance: i32,
    pub enable_floating_snap: bool,
    pub drag_tile_to_tile: bool,
    /// While the user is dragging a tile (with `drag_tile_to_tile`
    /// enabled), shrink the window to a small 300×300 thumbnail
    /// centred on the cursor for the duration of the drag. The
    /// pre-drag floating geometry is restored on release. Helps
    /// the user see where they're dropping when the source
    /// window is large. Backport of mango 0.13's
    /// `drag_tile_small`.
    pub drag_tile_small: bool,
    /// `Mosaic` layout only: when even shrinking every window to its own
    /// minimum size still doesn't fit the work area, move the most
    /// recently opened offending window to the first empty tag on the
    /// same monitor instead of leaving it crushed. GNOME's "windows that
    /// don't fit move to a new workspace" — margo has a fixed set of tags
    /// rather than infinite dynamic workspaces, so this moves to the
    /// first tag with no clients on it (per-monitor) rather than creating
    /// one; a no-op if every tag already has something on it.
    pub mosaic_auto_overflow_tag: bool,
    /// Only consulted when `mosaic_auto_overflow_tag` is also on. When
    /// true, an overflowing client doesn't leave the tag at all — it
    /// shrinks to a small, always-visible "peek" anchored to the work
    /// area's bottom-right corner (PaperWM's `stackoverlay.js`: windows
    /// that don't fit stay reachable as a fanned-out stack of cards
    /// instead of moving to another workspace). Clicking or otherwise
    /// focusing a peeked client un-stacks it and lets it rejoin normal
    /// packing, possibly bumping a different client to take its place.
    /// `false` (default) keeps the original move-to-an-empty-tag
    /// behaviour.
    pub mosaic_overflow_stack: bool,
    pub swipe_min_threshold: u32,
    pub focused_opacity: f32,
    pub unfocused_opacity: f32,

    // dim overlay: a translucent layer over window content (mango 0.17.3).
    pub dim_enable: bool,
    pub dim_focused_color: Rgba,
    pub dim_unfocused_color: Rgba,

    // hotarea
    pub hotarea_size: u32,
    pub hotarea_corner: HotareaCorner,
    pub enable_hotarea: bool,

    // overview
    pub ov_tab_mode: u32,
    pub overview_gap_inner: i32,
    pub overview_gap_outer: i32,
    /// Visual zoom factor applied to overview thumbnails. niri uses
    /// 0.5 as default; lower → more workspaces fit at once. Values
    /// outside `[0.1, 1.0]` clamp at parse time.
    pub overview_zoom: f32,
    /// `togglejump` (mango a515ad9b): the characters given out as jump
    /// hints, in order, one per overview window; windows past the end get
    /// none.
    pub jump_labels: String,
    /// Snappy overview open/close transition duration (ms). Falls
    /// back to a hard-coded 180ms when 0.
    pub overview_transition_ms: u32,
    /// "Warm-up" window: for this many ms after a window first maps, keep
    /// delivering frame callbacks to it even while it sits on a hidden tag.
    /// Lets frame-throttled clients (Electron / CEF — Spotify, Webcord,
    /// Ferdium…) launched at login finish initialising instead of stalling
    /// half-drawn until their tag is first visited. 0 disables (strict
    /// "frames only when visible"). Default 10000 (10s).
    pub warmup_hidden_ms: u32,
    /// Border-width multiplier for the keyboard-cycle / pointer-hover
    /// "selected" thumbnail in overview. 1.0 = same as normal border;
    /// 1.5–2.0 makes the selection pop visually without resorting to
    /// a separate render path. Clamped to `[1.0, 4.0]`.
    pub overview_selected_border_multiplier: f32,
    /// Alpha multiplier applied to non-selected thumbnails while
    /// overview is open. 1.0 = no dimming (every thumbnail at full
    /// opacity); 0.55–0.7 gives the cinematic "spotlight on the
    /// selection" feel that Hypr/Niri ship by default. Clamped to
    /// `[0.1, 1.0]`. The selected (focuscolor-bordered) thumbnail
    /// always renders at 1.0.
    pub overview_dim_alpha: f32,
    /// Order in which `alt+Tab` walks overview thumbnails. See
    /// [`OverviewCycleOrder`] for the three modes. Default `Mru`.
    pub overview_cycle_order: OverviewCycleOrder,

    /// Which overview the generic `toggle_overview` action opens —
    /// the classic `Grid` (default) or the niri-style `Scroller`.
    pub overview_style: OverviewStyle,
    /// Scroller overview zoom (cell size = output × zoom). Independent
    /// of `overview_zoom` so the two overviews tune separately.
    /// Clamped to `[0.1, 1.0]`. Default `0.5` (niri's default).
    pub scroller_overview_zoom: f32,
    /// Vertical gap between scroller-overview tag cells, in pre-zoom
    /// logical pixels. Default `40`.
    pub scroller_overview_gap: i32,

    // ── MRU window switcher (Super/Alt+Tab) ──────────────────────────
    /// Thumbnail height in the MRU switcher overlay, logical px. Default `170`.
    pub mru_thumb_height: u32,
    /// Default switcher scope when a bind passes none: `all` | `output` |
    /// `workspace`. Default `all`.
    pub mru_scope: String,
    /// Default switcher filter when a bind passes none: `all` | `appid`.
    /// Default `all`.
    pub mru_filter: String,
    /// Draw the app-id label under each thumbnail. Default `true`.
    pub mru_show_labels: bool,
    /// Max thumbnails shown in the switcher overlay. The cycle still walks
    /// every window; this only bounds the visible strip. Default `8`.
    pub mru_max: u32,
    /// Gap between switcher thumbnails, logical px. Default `16`.
    pub mru_thumb_gap: u32,
    /// Inner padding of the switcher panel, logical px. Default `22`.
    pub mru_panel_padding: u32,
    /// Backdrop dim behind the switcher overlay, `0.0`–`0.9` (`0` = off).
    /// Default `0.35`.
    pub mru_dim_alpha: f32,
    /// Tint the selection ring, scope title and selected label with the theme
    /// accent (`focuscolor`) instead of neutral grey. Default `true`.
    pub mru_accent_selection: bool,
    /// Wrap the scroller overview around: scrolling past the last tag
    /// continues seamlessly to the first (and vice versa) instead of
    /// rubber-banding at the ends. Default `false`.
    pub scroller_overview_loop: bool,
    /// Solid colour painted behind the scroller-overview tag cells (the
    /// area around / between the mini-desktops). Default a neutral dark
    /// grey. Overridden by `overview_backdrop_image` when that decodes.
    pub overview_backdrop_color: Rgba,
    /// Optional image painted (cover-fit) behind the scroller-overview
    /// tag cells instead of the solid `overview_backdrop_color`. `None`
    /// (empty value) keeps the solid colour. `~` expands to `$HOME`.
    pub overview_backdrop_image: Option<String>,

    // ── Twilight (blue-light filter) ───────────────────────────────
    /// Master switch. `false` disables every twilight code path —
    /// no timer, no gamma writes, no `pending_gamma` traffic. Off
    /// by default so the user opts in.
    pub twilight: bool,
    pub twilight_mode: TwilightMode,
    /// Kelvin. Daylight reference, default `6500` (D65).
    pub twilight_day_temp: u32,
    /// Kelvin. Night reference; users typically pick 2800–3500.
    pub twilight_night_temp: u32,
    /// Brightness percentage at day. `100` = pass-through.
    pub twilight_day_gamma: u32,
    /// Brightness percentage at night. Typical 85–95.
    pub twilight_night_gamma: u32,
    /// Total transition window in seconds. The schedule centres the
    /// transition on sunrise / sunset (manual mode) or the sun-
    /// elevation crossing of −2° / +6° (geo mode).
    pub twilight_transition_s: u32,
    /// Idle tick interval in seconds. Only matters at stable
    /// Day / Night phases; during a transition the tick is fixed
    /// at ~250 ms regardless.
    pub twilight_update_interval: u32,
    /// Geo mode latitude (degrees north positive).
    pub twilight_latitude: f32,
    /// Geo mode longitude (degrees east positive).
    pub twilight_longitude: f32,
    /// Manual-mode sunrise in seconds since local midnight.
    /// 0 ⇒ "unset, fall back to geo mode if mode = manual".
    pub twilight_sunrise_sec: u32,
    /// Manual-mode sunset in seconds since local midnight.
    pub twilight_sunset_sec: u32,
    /// Static-mode temperature override.
    pub twilight_static_temp: u32,
    /// Static-mode gamma percentage.
    pub twilight_static_gamma: u32,
    /// Schedule-mode directory. Holds `presets/<name>.toml`
    /// (each pinning `static_temp` + `static_gamma`) and a
    /// `schedule.conf` with `HH:MM PRESET_NAME` lines. Default
    /// is `~/.config/margo/twilight`. The first time the
    /// directory is touched, margo seeds it with a six-preset
    /// starter schedule the user can edit. Tilde expansion is
    /// handled at load time. Empty string = use the default.
    pub twilight_schedule_dir: String,

    // hot corners — niri pattern. Each corner names a dispatch action
    // (or empty string = off). Pointer enters the corner pixel and
    // dwell threshold (`hot_corner_dwell_ms`) fires the action.
    pub hot_corner_top_left: String,
    pub hot_corner_top_right: String,
    pub hot_corner_bottom_left: String,
    pub hot_corner_bottom_right: String,
    pub hot_corner_dwell_ms: u32,
    /// `session_end`: how long windows get to close after the close
    /// request before the "still open" countdown notification (ms).
    pub session_end_grace_ms: u32,
    /// `session_end`: countdown after that notification before the
    /// reboot / power-off / logout happens anyway (ms).
    pub session_end_countdown_ms: u32,
    /// Suppress hot-corner triggering while the focused window is
    /// fullscreen — a corner touch mid-video shouldn't interrupt it.
    pub hot_corner_disable_on_fullscreen: bool,

    // gaps / borders
    pub enable_gaps: bool,
    pub smartgaps: bool,
    /// "monly" (port of oniri): maximise the lone tiled window of a tag by
    /// arranging it as Monocle regardless of the active layout — so a single
    /// window fills the work area even in column layouts like scroller.
    pub monly: bool,
    pub gappih: u32,
    pub gappiv: u32,
    pub gappoh: u32,
    pub gappov: u32,
    pub borderpx: u32,

    // tags
    pub tag_carousel: bool,
    /// Compact this monitor's occupied tags to consecutive numbers
    /// starting at 1 on every arrange (e.g. windows on tags 1, 3, 9 move
    /// to 1, 2, 3; the current view follows). mango 0.16.1 `tag_gather`.
    pub tag_gather: bool,

    // scratchpad
    pub scratchpad_width_ratio: f32,
    pub scratchpad_height_ratio: f32,
    pub single_scratchpad: bool,

    // session restore (workspace restore)
    /// `session_load` (and crash recovery / login restore) also moves open
    /// windows back to their saved output + tag and relaunches saved apps
    /// that aren't open. Off: only tags and layouts are restored.
    pub session_restore_windows: bool,
    /// Restore `session.json` at login (5 s after start, once outputs are
    /// up) — the same as running `session_load`.
    pub session_restore_at_login: bool,
    /// Add a newly opened app that the saved session doesn't list yet, on
    /// the tag it opened on (only adds; flushed with the minute autosave).
    pub session_auto_add: bool,

    // minimize
    /// Where a minimized window comes back: `false` (default) onto the
    /// focused monitor's current tag, like a scratchpad summon; `true` to
    /// its own tag and monitor, switching the view there.
    pub minimize_restore_in_place: bool,

    /// Global wallpaper path (W6.1). Painted by margo's own renderer as
    /// the bottom-most element behind every window and layer surface.
    /// Resolution chain when this field is `None`:
    ///
    /// 1. `~/.local/share/margo/wallpapers/default.jpg` (user override)
    /// 2. `/usr/share/margo/wallpapers/default.jpg`     (package default)
    ///
    /// External shells (noctalia / swww / swaybg) are still free to
    /// paint on top via layer-shell — they win the z-fight either way
    /// since layer surfaces draw above the background.
    pub wallpaper: Option<String>,

    /// How the wallpaper image is fit into the output rectangle (see
    /// [`WallpaperFit`]). Read on every frame, so a reload applies it.
    pub wallpaper_fit: WallpaperFit,

    // colours
    pub rootcolor: Rgba,
    pub bordercolor: Rgba,
    pub focuscolor: Rgba,
    pub maximizescreencolor: Rgba,
    pub urgentcolor: Rgba,
    pub scratchpadcolor: Rgba,
    /// Border of the focused floating window. `None` (unset) keeps the
    /// plain `focuscolor`, so floats only stand out when asked to.
    pub floatingcolor: Option<Rgba>,
    /// `focuscolor_end` / `bordercolor_end`: a set end colour turns the
    /// focused / idle border into a gradient from `focuscolor` /
    /// `bordercolor` to it (Hyprland's `col.active_border = a b 45deg`).
    pub focuscolor_end: Option<Rgba>,
    pub bordercolor_end: Option<Rgba>,
    /// The gradient's direction in degrees: 0 runs left → right, 90 top →
    /// bottom. Default 45.
    pub border_gradient_angle: f32,
    /// `border_gradient_monitor = 1` spans the gradient over the whole
    /// monitor instead of each window, so neighbouring borders continue
    /// one another (Hyprland a1c7c0b32).
    pub border_gradient_monitor: bool,
    pub globalcolor: Rgba,
    pub overlaycolor: Rgba,
    pub shadowscolor: Rgba,

    // blur / shadows / visual effects
    pub blur: bool,
    pub blur_layer: bool,
    /// Accepted for config compatibility but a **no-op**. Blur is always
    /// damage-aware: the blur element is a smithay framebuffer effect, so
    /// the damage tracker redraws and re-captures the backdrop under it
    /// only when something behind it changed (`margo/src/render/blur.rs`).
    pub blur_optimized: bool,
    pub border_radius: i32,
    /// `border_radius_corners = 12 12 0 0`: each corner's radius — top
    /// left, top right, bottom right, bottom left (CSS order; Hyprland
    /// 814af9d57). Unset = `border_radius` on all four.
    pub border_radius_corners: Option<[i32; 4]>,
    pub blur_params: BlurParams,
    pub shadows: bool,
    pub shadow_only_floating: bool,
    pub layer_shadows: bool,
    pub shadows_size: u32,
    pub shadows_blur: f32,
    pub shadows_position_x: i32,
    pub shadows_position_y: i32,

    // tabbed window groups (`togglegroup`)
    /// Height in logical pixels of the tab strip drawn above a grouped
    /// tile. `0` disables the strip entirely (groups still work via
    /// keybinds; you just don't see the tabs). Default 0 — groups are
    /// opt-in, so the chrome is too.
    pub group_bar_height: u32,
    /// Horizontal gap in logical pixels between adjacent tab chips.
    pub group_bar_gap: u32,
    /// Fill colour of the active member's tab chip. Defaults to
    /// `focuscolor`; override via matugen `colors.conf`.
    pub group_active_color: Rgba,
    /// Fill colour of inactive members' tab chips. Defaults to
    /// `bordercolor`; override via matugen `colors.conf`.
    pub group_inactive_color: Rgba,

    // input
    pub repeat_rate: i32,
    pub repeat_delay: i32,
    pub numlock_on: bool,
    pub capslock: bool,
    pub disable_trackpad: bool,
    /// `internal_keyboard = <name>`: the built-in keyboard the
    /// `internal_keyboard` action turns off — its libinput device name
    /// (window-rule style regex) or exact `eventN` sysname. Empty (the
    /// default): the keyboard on the i8042 (PS/2) bus, where laptop
    /// keyboards live.
    pub internal_keyboard: String,
    /// Turn the internal keyboard off by itself when an external keyboard
    /// is plugged in. Off by default.
    pub internal_keyboard_auto: bool,
    pub tap_to_click: bool,
    pub tap_and_drag: bool,
    pub drag_lock: bool,
    pub mouse_natural_scrolling: bool,
    pub trackpad_natural_scrolling: bool,
    pub disable_while_typing: bool,
    pub left_handed: bool,
    pub middle_button_emulation: bool,
    /// Mouse (external pointer) acceleration profile. Renamed from
    /// the legacy unified `accel_profile`; the old key still parses
    /// and feeds this field for backward compat. See `parser/options.rs`.
    pub mouse_accel_profile: AccelProfile,
    /// Mouse acceleration speed, -1.0 .. 1.0. Renamed from
    /// `accel_speed`; legacy key still works.
    pub mouse_accel_speed: f64,
    /// Trackpad (touchpad) acceleration profile. New in 0.13 —
    /// margo defaults this to the same value as
    /// `mouse_accel_profile` so behaviour is unchanged when only
    /// the legacy `accel_profile` is set.
    pub trackpad_accel_profile: AccelProfile,
    /// Trackpad acceleration speed, -1.0 .. 1.0. Same fallback
    /// rule as `trackpad_accel_profile`.
    pub trackpad_accel_speed: f64,
    pub scroll_method: ScrollMethod,
    pub scroll_button: u32,
    pub click_method: ClickMethod,
    pub send_events_mode: u32,
    pub button_map: u32,
    /// Scroll multiplier for wheel (and other discrete) scrolling.
    pub axis_scroll_factor: f64,
    /// Scroll multiplier for touchpad (finger / continuous) scrolling.
    pub trackpad_scroll_factor: f64,
    pub axis_bind_apply_timeout: u32,
    pub tablet_map_to_mon: Option<String>,

    // touch
    pub touch_distance_threshold: f64,
    pub touch_degrees_leniency: f64,
    pub touch_timeout_ms: u32,
    pub touch_edge_size_left: f64,
    pub touch_edge_size_top: f64,
    pub touch_edge_size_right: f64,
    pub touch_edge_size_bottom: f64,

    // misc
    pub sloppyfocus: bool,
    /// When the cursor crosses into a new toplevel under sloppy focus,
    /// also re-run the layout so scroller mode re-centers on it. Off
    /// by default because in scroller layout this means every mouse
    /// move that flips focus between two columns kicks off a fresh
    /// 480 ms slide animation, and the user perceives the constant
    /// re-centering as window jitter. Enable explicitly if you really
    /// do want sloppy focus to drive the scroller.
    pub sloppyfocus_arrange: bool,
    /// `swallow_focus_click` (Hyprland c9f4350e8): the click that focuses
    /// a window only focuses it — the app doesn't get it, so clicking into
    /// a window can't also press whatever button sat under the cursor.
    pub swallow_focus_click: bool,
    pub warpcursor: bool,
    /// `cursor_open_warp` (mango ee8209eb): with `warpcursor`, a new window
    /// that takes the focus gets the pointer too.
    pub cursor_open_warp: bool,
    pub drag_corner: i32,
    pub drag_warp_cursor: bool,
    pub cursor_hide_timeout: u32,
    /// Pointer theme for margo's cursor, children's `XCURSOR_THEME` and
    /// XWayland. `None`: an `env = XCURSOR_THEME` line, else the inherited
    /// env. Applied at startup and on reload (`margo/src/cursor/settings.rs`).
    pub cursor_theme: Option<String>,
    /// Pointer size (logical px). Applied at startup and on reload.
    pub cursor_size: u32,
    /// `cursor_size` was set in the config (not the built-in 24): only then
    /// does it win over an `env = XCURSOR_SIZE` line / the inherited env.
    /// Not serialized, so `cursor_size = 24` still reads as the default.
    #[serde(skip)]
    pub cursor_size_set: bool,
    pub focus_on_activate: bool,
    pub idleinhibit_ignore_visible: bool,
    /// Keep idle timers inhibited while the focused window is fullscreen —
    /// covers fullscreen video apps that never request idle-inhibit
    /// themselves. See `MargoState::recompute_idle_inhibit`.
    pub idle_inhibit_when_fullscreen: bool,
    pub log_level: i32,
    pub syncobj_enable: bool,
    /// Offer Intel's aux-plane CCS (compressed) dmabuf modifiers to clients. Off by default: Mesa 26.3.1 makes such
    /// buffers too small for linux-dmabuf's bounds check (margo/src/backend/mod.rs `client_dmabuf_formats`).
    pub dmabuf_ccs: bool,
    /// Minimum ms between re-arranges while dragging / resizing a tiled
    /// (resp. floating) window. `0` (default) = one per frame of the
    /// grab's monitor, from its refresh rate (mango ca34a6ac).
    pub drag_tile_refresh_interval: f32,
    pub drag_floating_refresh_interval: f32,
    pub allow_tearing: TearingMode,
    pub allow_shortcuts_inhibit: ShortcutsInhibit,
    pub allow_lock_transparent: bool,
    /// Disable middle-click paste by not exposing `wp_primary_selection`
    /// to clients at all. Wayland apps only — X11 apps go through a
    /// separate selection mechanism and are unaffected. Restart apps
    /// after re-enabling (a client that already bound the global before
    /// this flipped keeps using it until it restarts).
    pub disable_middle_paste: bool,
    /// Watch the config file (and everything it currently `source`s /
    /// `include`s) for changes and reload automatically — no more manual
    /// `mctl reload` / `Super+Ctrl+R` after editing. Defaults on, matching
    /// mango. `MargoState::sync_config_watcher` starts/stops the actual
    /// filesystem watcher based on this.
    pub auto_reload_config: bool,
    /// Pace each output by its own refresh rate (per-output frame clock)
    /// instead of the single global render tick. Each output re-arms its own
    /// present timer off its last vblank and only the due output(s) render +
    /// animate.
    ///
    /// Defaults to `true`. Under the global tick, an animation on one monitor
    /// forces *every* output to rebuild its full render-element list each
    /// frame; smithay's damage diff then throws the result away, but the CPU
    /// was already spent. It also drags a 60 Hz panel along at a 144 Hz
    /// panel's cadence. Neither costs anything on a single-monitor setup,
    /// where the two paths are equivalent.
    ///
    /// Set `per_output_frame_clock = false` in `config.conf` to go back to the
    /// global tick.
    pub per_output_frame_clock: bool,
    pub key_mode: String,

    // xkb
    pub xkb_rules: XkbRules,

    // logging — file logging to ~/.local/state/margo/logs (last N sessions).
    // (`log_level` above is dwl's legacy numeric verbosity; the file logger
    // uses its own string level ladder error..trace.)
    pub log_to_file: bool,
    pub log_file_level: String,
    pub log_keep_sessions: u32,

    // rules / bindings
    pub window_rules: Vec<WindowRule>,
    pub monitor_rules: Vec<MonitorRule>,
    pub tag_rules: Vec<TagRule>,
    pub layer_rules: Vec<LayerRule>,
    pub keymode_rules: Vec<KeymodeRule>,
    pub key_bindings: Vec<KeyBinding>,
    pub mouse_bindings: Vec<MouseBinding>,
    pub axis_bindings: Vec<AxisBinding>,
    pub switch_bindings: Vec<SwitchBinding>,
    pub gesture_bindings: Vec<GestureBinding>,
    pub touch_gesture_bindings: Vec<TouchGestureBinding>,

    // startup
    pub envs: Vec<(String, String)>,
    pub exec: Vec<String>,
    pub exec_once: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            animations: true,
            layer_animations: false,
            animation_type_open: "slide_in".into(),
            animation_type_close: "slide_out".into(),
            layer_animation_type_open: "slide_in".into(),
            layer_animation_type_close: "slide_out".into(),
            animation_fade_in: true,
            animation_fade_out: true,
            tag_animation_direction: TagAnimDirection::Horizontal,
            zoom_initial_ratio: 0.4,
            zoom_end_ratio: 0.8,
            fadein_begin_opacity: 0.5,
            fadeout_begin_opacity: 0.5,
            animation_duration_move: 500,
            animation_duration_open: 400,
            animation_duration_tag: 300,
            animation_duration_close: 300,
            animation_duration_focus: 0,
            animation_curve_move: BezierCurve::default(),
            animation_curve_open: BezierCurve::default(),
            animation_curve_tag: BezierCurve::default(),
            animation_curve_close: BezierCurve::default(),
            animation_curve_focus: BezierCurve::default(),
            animation_curve_opafadein: BezierCurve::default(),
            animation_curve_opafadeout: BezierCurve([0.5, 0.5, 0.5, 0.5]),
            animation_clock_move: "bezier".into(),
            animation_clock_open: "bezier".into(),
            animation_clock_close: "bezier".into(),
            animation_clock_tag: "bezier".into(),
            animation_clock_focus: "bezier".into(),
            animation_clock_layer: "bezier".into(),
            animation_spring_stiffness: 800.0,
            animation_spring_damping_ratio: 1.0,
            animation_spring_mass: 1.0,

            scroller_structs: 20,
            scroller_default_proportion: 0.9,
            scroller_default_proportion_single: 1.0,
            scroller_ignore_proportion_single: true,
            scroller_focus_center: false,
            scroller_prefer_center: false,
            scroller_prefer_overspread: true,
            edge_scroller_pointer_focus: true,
            edge_scroller_focus_allow_speed: 0.0,
            scroller_proportion_presets: vec![],
            circle_layouts: vec![],

            new_is_master: false,
            color_management: false,
            default_layout: "tile".into(),
            taglayouts: Vec::new(),
            taglayout_force: false,
            default_mfact: 0.55,
            default_nmaster: 1,
            center_master_overspread: false,
            center_when_single_stack: true,
            auto_layout: false,
            focus_cross_monitor: false,
            exchange_cross_monitor: false,
            scratchpad_cross_monitor: false,
            focus_cross_tag: false,
            view_current_to_back: false,
            no_border_when_single: false,
            no_radius_when_single: false,
            monocle_no_radius: false,
            snap_distance: 30,
            enable_floating_snap: false,
            drag_tile_to_tile: false,
            drag_tile_small: true,
            mosaic_auto_overflow_tag: true,
            mosaic_overflow_stack: false,
            swipe_min_threshold: 1,
            focused_opacity: 1.0,
            unfocused_opacity: 1.0,

            dim_enable: false,
            dim_focused_color: Rgba([0.0, 0.0, 0.0, 0.0]),
            // 0x55 / 255 — about a third black over unfocused windows.
            dim_unfocused_color: Rgba([0.0, 0.0, 0.0, 85.0 / 255.0]),

            hotarea_size: 10,
            hotarea_corner: HotareaCorner::BottomLeft,
            enable_hotarea: false,

            ov_tab_mode: 0,
            overview_gap_inner: 5,
            overview_gap_outer: 30,
            overview_zoom: 0.5,
            jump_labels: "HJKLASDFGQWERTYUIOPZXCVBNM".to_string(),
            overview_transition_ms: 180,
            warmup_hidden_ms: 10000,
            overview_selected_border_multiplier: 1.6,
            overview_dim_alpha: 0.6,
            overview_cycle_order: OverviewCycleOrder::Mru,
            overview_style: OverviewStyle::Grid,
            scroller_overview_zoom: 0.5,
            scroller_overview_gap: 40,
            mru_thumb_height: 170,
            mru_scope: "all".to_string(),
            mru_filter: "all".to_string(),
            mru_show_labels: true,
            mru_max: 8,
            mru_thumb_gap: 16,
            mru_panel_padding: 22,
            mru_dim_alpha: 0.35,
            mru_accent_selection: true,
            scroller_overview_loop: false,
            overview_backdrop_color: Rgba([0.15, 0.15, 0.15, 1.0]),
            overview_backdrop_image: None,
            twilight: false,
            twilight_mode: TwilightMode::Geo,
            twilight_day_temp: 6500,
            twilight_night_temp: 3300,
            twilight_day_gamma: 100,
            twilight_night_gamma: 90,
            twilight_transition_s: 2700, // 45 min, sunsetr's documented default
            twilight_update_interval: 60,
            twilight_latitude: 0.0,
            twilight_longitude: 0.0,
            twilight_sunrise_sec: 0,
            twilight_sunset_sec: 0,
            twilight_static_temp: 4000,
            twilight_static_gamma: 95,
            twilight_schedule_dir: String::new(),
            hot_corner_top_left: String::new(),
            hot_corner_top_right: String::new(),
            hot_corner_bottom_left: String::new(),
            hot_corner_bottom_right: String::new(),
            hot_corner_dwell_ms: 100,
            session_end_grace_ms: 5000,
            session_end_countdown_ms: 15000,
            hot_corner_disable_on_fullscreen: true,

            wallpaper: None,
            wallpaper_fit: WallpaperFit::default(),

            enable_gaps: true,
            smartgaps: false,
            monly: false,
            gappih: 5,
            gappiv: 5,
            gappoh: 10,
            gappov: 10,
            borderpx: 4,

            tag_carousel: false,
            tag_gather: false,

            scratchpad_width_ratio: 0.8,
            scratchpad_height_ratio: 0.9,
            single_scratchpad: true,

            session_restore_windows: false,
            session_restore_at_login: false,
            session_auto_add: false,

            minimize_restore_in_place: false,

            rootcolor: Rgba([
                0x32_u8 as f32 / 255.0,
                0x32_u8 as f32 / 255.0,
                0x32_u8 as f32 / 255.0,
                1.0,
            ]),
            bordercolor: Rgba([
                0x44_u8 as f32 / 255.0,
                0x44_u8 as f32 / 255.0,
                0x44_u8 as f32 / 255.0,
                1.0,
            ]),
            focuscolor: Rgba([
                0xc6_u8 as f32 / 255.0,
                0x6b_u8 as f32 / 255.0,
                0x25_u8 as f32 / 255.0,
                1.0,
            ]),
            maximizescreencolor: Rgba([
                0x89_u8 as f32 / 255.0,
                0xaa_u8 as f32 / 255.0,
                0x61_u8 as f32 / 255.0,
                1.0,
            ]),
            urgentcolor: Rgba([
                0xad_u8 as f32 / 255.0,
                0x40_u8 as f32 / 255.0,
                0x1f_u8 as f32 / 255.0,
                1.0,
            ]),
            scratchpadcolor: Rgba([
                0x51_u8 as f32 / 255.0,
                0x6c_u8 as f32 / 255.0,
                0x93_u8 as f32 / 255.0,
                1.0,
            ]),
            floatingcolor: None,
            focuscolor_end: None,
            bordercolor_end: None,
            border_gradient_angle: 45.0,
            border_gradient_monitor: false,
            globalcolor: Rgba([
                0xb1_u8 as f32 / 255.0,
                0x53_u8 as f32 / 255.0,
                0xa7_u8 as f32 / 255.0,
                1.0,
            ]),
            overlaycolor: Rgba([
                0x14_u8 as f32 / 255.0,
                0xa5_u8 as f32 / 255.0,
                0x7c_u8 as f32 / 255.0,
                1.0,
            ]),
            shadowscolor: Rgba([0.0, 0.0, 0.0, 1.0]),

            blur: false,
            blur_layer: false,
            blur_optimized: false,
            border_radius: 0,
            border_radius_corners: None,
            blur_params: BlurParams::default(),
            shadows: false,
            shadow_only_floating: true,
            layer_shadows: false,
            // Subtle by default: a low-opacity matugen glow (set via
            // colors.conf) over a moderate blur that hugs the window —
            // ambient elevation that stays *below* the content, not a
            // dominant halo. See the `shadows_*` notes in
            // config.example.conf.
            shadows_size: 14,
            shadows_blur: 26.0,
            shadows_position_x: 0,
            shadows_position_y: 4,

            // Tabbed groups: strip hidden by default (groups are opt-in),
            // chips reuse the focus/border palette so they match the
            // active matugen theme out of the box.
            group_bar_height: 0,
            group_bar_gap: 4,
            group_active_color: Rgba([
                0xc6_u8 as f32 / 255.0,
                0x6b_u8 as f32 / 255.0,
                0x25_u8 as f32 / 255.0,
                1.0,
            ]),
            group_inactive_color: Rgba([
                0x44_u8 as f32 / 255.0,
                0x44_u8 as f32 / 255.0,
                0x44_u8 as f32 / 255.0,
                1.0,
            ]),

            repeat_rate: 25,
            repeat_delay: 600,
            numlock_on: false,
            capslock: false,
            disable_trackpad: false,
            internal_keyboard: String::new(),
            internal_keyboard_auto: false,
            tap_to_click: true,
            tap_and_drag: true,
            drag_lock: true,
            mouse_natural_scrolling: false,
            trackpad_natural_scrolling: false,
            disable_while_typing: true,
            left_handed: false,
            middle_button_emulation: false,
            mouse_accel_profile: AccelProfile::Adaptive,
            mouse_accel_speed: 0.0,
            trackpad_accel_profile: AccelProfile::Adaptive,
            trackpad_accel_speed: 0.0,
            scroll_method: ScrollMethod::TwoFinger,
            scroll_button: 274,
            click_method: ClickMethod::ButtonAreas,
            send_events_mode: 0,
            button_map: 0,
            axis_scroll_factor: 1.0,
            trackpad_scroll_factor: 1.0,
            axis_bind_apply_timeout: 100,
            tablet_map_to_mon: None,

            touch_distance_threshold: 50.0,
            touch_degrees_leniency: 15.0,
            touch_timeout_ms: 800,
            touch_edge_size_left: 50.0,
            touch_edge_size_top: 50.0,
            touch_edge_size_right: 50.0,
            touch_edge_size_bottom: 50.0,

            sloppyfocus: true,
            sloppyfocus_arrange: false,
            swallow_focus_click: false,
            warpcursor: true,
            cursor_open_warp: false,
            drag_corner: 3,
            drag_warp_cursor: true,
            cursor_hide_timeout: 0,
            cursor_theme: None,
            cursor_size: 24,
            cursor_size_set: false,
            focus_on_activate: true,
            idleinhibit_ignore_visible: false,
            idle_inhibit_when_fullscreen: false,
            log_level: 0,
            syncobj_enable: false,
            dmabuf_ccs: false,
            drag_tile_refresh_interval: 0.0,
            drag_floating_refresh_interval: 0.0,
            allow_tearing: TearingMode::Disabled,
            allow_shortcuts_inhibit: ShortcutsInhibit::Enable,
            allow_lock_transparent: false,
            disable_middle_paste: false,
            auto_reload_config: true,
            per_output_frame_clock: true,
            key_mode: "default".into(),

            xkb_rules: XkbRules::default(),

            log_to_file: true,
            log_file_level: "info".into(),
            log_keep_sessions: 3,

            window_rules: vec![],
            monitor_rules: vec![],
            tag_rules: vec![],
            layer_rules: vec![],
            keymode_rules: vec![],
            key_bindings: vec![],
            mouse_bindings: vec![],
            axis_bindings: vec![],
            switch_bindings: vec![],
            gesture_bindings: vec![],
            touch_gesture_bindings: vec![],

            envs: vec![],
            exec: vec![],
            exec_once: vec![],
        }
    }
}
