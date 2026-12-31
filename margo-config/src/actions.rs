//! Structured catalogue of every dispatch action margo accepts over
//! the IPC socket `dispatch` verb (and from `bind = …,…,<action>` in
//! the config file).
//!
//! This is *the* single source: `mctl actions` and the completion
//! generators render it, the config `validator` checks every bind's
//! action against it (W005), and a test in `margo` asserts
//! `dispatch_action`'s match arms cover every entry here (and vice
//! versa) so the list can't silently drift from the dispatcher.
//!
//! It lives in `margo-config` — the leaf crate `margo`, `mctl` and the
//! shell all already depend on — because config validation needs it
//! and `margo-config` can't depend on `margo` (the compositor binary)
//! or `mctl` without a workspace cycle.
//!
//! Aliases are concrete strings the dispatcher accepts as synonyms
//! (e.g. `tag-view` and `tag_view` for `tagview`); they're emitted
//! into completion scripts so users can tab-complete whichever
//! spelling they prefer.

#[derive(Debug, Clone, Copy)]
pub struct Action {
    /// Canonical name (the spelling shown in help / completion
    /// menus). The dispatcher accepts this plus any of `aliases`.
    pub name: &'static str,
    /// Alternative spellings that route to the same handler.
    pub aliases: &'static [&'static str],
    /// Argument-shape hint, displayed alongside the description.
    /// Empty string for actions that take no args.
    pub args: &'static str,
    /// Logical grouping — used by `mctl actions` to print sections
    /// instead of one giant alphabetic list.
    pub group: Group,
    /// One-line description.
    pub summary: &'static str,
    /// Optional longer explanation / example, rendered after the
    /// summary when the user runs `mctl actions --verbose`.
    pub detail: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Tag,
    Focus,
    Layout,
    Scroller,
    Window,
    Scratchpad,
    Overview,
    System,
}

impl Group {
    pub const fn label(self) -> &'static str {
        match self {
            Group::Tag => "Tag / Workspace",
            Group::Focus => "Focus",
            Group::Layout => "Layout",
            Group::Scroller => "Scroller",
            Group::Window => "Window",
            Group::Scratchpad => "Scratchpad",
            Group::Overview => "Overview",
            Group::System => "System",
        }
    }
}

pub const ACTIONS: &[Action] = &[
    // ── Tag / Workspace ─────────────────────────────────────────────
    Action {
        name: "view",
        aliases: &[],
        args: "<MASK> [no_animation]",
        group: Group::Tag,
        summary: "Switch to tag(s) by bitmask.",
        detail: "Pressing the same tag twice toggles to the previously \
                 active tag when `view_current_to_back = 1` (dwl/mango \
                 alt-tab-for-tags pattern). Mask is 1<<(tag-1) → tag 1=1, tag 8=128. \
                 A trailing `no_animation` (also on `tagall`, `viewtoleft`, \
                 `viewtoright`, `view_insert`, `tagview`) switches instantly, \
                 skipping the tag slide (niri `skip-animation`).",
    },
    Action {
        name: "toggleview",
        aliases: &[],
        args: "<MASK>",
        group: Group::Tag,
        summary: "Add or remove a tag from the active set (multi-tag view).",
        detail: "",
    },
    Action {
        name: "tag",
        aliases: &["tagsilent"],
        args: "<MASK>",
        group: Group::Tag,
        summary: "Move the focused window to tag(s); user stays on the current tag.",
        detail: "dwm/dwl style. Use `tagview` to follow the window to its new tag.",
    },
    Action {
        name: "tagview",
        aliases: &["tag_view", "tag-view", "movetagview"],
        args: "<MASK> [no_animation]",
        group: Group::Tag,
        summary: "Move the focused window AND switch to that tag (Hyprland follow).",
        detail: "",
    },
    Action {
        name: "toggletag",
        aliases: &[],
        args: "<MASK>",
        group: Group::Tag,
        summary: "Add or remove a tag from the focused window's mask.",
        detail: "",
    },
    Action {
        name: "tagall",
        aliases: &[],
        args: "[no_animation]",
        group: Group::Tag,
        summary: "Show every tag at once (mask = 2^32-1).",
        detail: "",
    },
    Action {
        name: "viewtoleft",
        aliases: &["viewtoleft_have_client"],
        args: "[no_animation]",
        group: Group::Tag,
        summary: "Cycle view to the previous occupied tag on the focused monitor.",
        detail: "",
    },
    Action {
        name: "viewtoright",
        aliases: &["viewtoright_have_client"],
        args: "[no_animation]",
        group: Group::Tag,
        summary: "Cycle view to the next occupied tag on the focused monitor.",
        detail: "",
    },
    Action {
        name: "view_insert",
        aliases: &[],
        args: "<prev|next> [no_animation]",
        group: Group::Tag,
        summary: "View the adjacent tag if empty, else insert a fresh empty tag and switch to it.",
        detail: "Ported from mango 0.16.1. If the neighbouring tag already has \
                 windows, a new empty tag is inserted before (`prev`) or after \
                 (`next`) the current one — every later tag's clients and \
                 per-tag layout state shift up by one — and you land on it. \
                 No-op if the current view isn't a single tag, or there's no \
                 room to shift into (the last tag is already occupied).",
    },
    Action {
        name: "tagtoleft",
        aliases: &[],
        args: "",
        group: Group::Tag,
        summary: "Move the focused window to the previous tag.",
        detail: "",
    },
    Action {
        name: "tagtoright",
        aliases: &[],
        args: "",
        group: Group::Tag,
        summary: "Move the focused window to the next tag.",
        detail: "",
    },
    Action {
        name: "settagset",
        aliases: &[],
        args: "<MASK>",
        group: Group::Tag,
        summary: "Set the focused monitor's active tagset to a raw bitmask (arg 1).",
        detail: "Tag N is bit `1 << (N-1)`. Arg 2 nonzero writes the \
                 *inactive* tagset slot instead. Low-level — `view` / \
                 `toggleview` are the usual verbs.",
    },
    Action {
        name: "setclienttags",
        aliases: &[],
        args: "<AND-MASK> <XOR-MASK>",
        group: Group::Tag,
        summary: "Rewrite the focused window's tags as `(tags & arg1) ^ arg2`.",
        detail: "Low-level bit surgery behind `tag` / `toggletag`. No-op if \
                 the result would be 0 (a window on no tag).",
    },
    // ── Focus ───────────────────────────────────────────────────────
    Action {
        name: "focusstack",
        aliases: &[],
        args: "<DIRECTION|stack_next|stack_prev>",
        group: Group::Focus,
        summary: "Cycle keyboard focus through the stack: next (1) / previous (-1).",
        detail: "The direction may be a signed integer or one of \
                 `left right up down prev next` (left/up = previous). \
                 `stack_next` / `stack_prev` cycle the same way but skip the \
                 master area in master-stack layouts (tile, right_tile, deck, \
                 center_tile, tgmix).",
    },
    Action {
        name: "focusdir",
        aliases: &[],
        args: "<left|right|up|down>",
        group: Group::Focus,
        summary: "Focus the nearest window in a direction.",
        detail: "Spatial, like mango: monocle steps the stack on left/right. \
                 At the edge `focus_cross_tag` jumps to the nearest occupied \
                 tag, else `focus_cross_monitor` to the adjacent monitor \
                 (which also lets the search include other monitors). A \
                 numeric argument cycles the stack like `focusstack`.",
    },
    Action {
        name: "focuslast",
        aliases: &["focus_last", "focus-last"],
        args: "",
        group: Group::Focus,
        summary: "Toggle focus back to the previously-focused window on this monitor.",
        detail: "dwl's `focuslast`: jumps to the window you were on before \
                 the current one; press again to return. No-op when there is \
                 no prior window, or it has since closed or left the tag.",
    },
    Action {
        name: "focus_window_or_workspace",
        aliases: &["focuswindoworworkspace"],
        args: "<DIRECTION>",
        group: Group::Focus,
        summary: "Focus the window in a direction, or switch to the adjacent workspace if there is none that way.",
        detail: "Spatial directional focus with an edge fallback (mango \
                 0.15.5): if a window lies `left`/`right`/`up`/`down` of the \
                 focused one it gains focus; otherwise the compositor views \
                 the previous tag (left/up) or next tag (right/down). Unlike \
                 `focusdir` (which cycles the stack and never runs out), this \
                 uses true geometry so it can fall through at a tag edge.",
    },
    Action {
        name: "exchange_client",
        aliases: &["smartmovewin"],
        args: "<DIRECTION>",
        group: Group::Focus,
        summary: "Swap the focused window with the next/previous one in stacking order.",
        detail: "Despite the `<DIRECTION>` argument this is list-order \
                 cycling (`direction_arg` collapses left/up to prev, \
                 right/down to next), not true spatial neighbour \
                 selection — see `move_client` for that.",
    },
    Action {
        name: "move_client",
        aliases: &[],
        args: "<DIRECTION>",
        group: Group::Focus,
        summary: "Move the focused window toward a direction, displacing its neighbour.",
        detail: "True spatial neighbour selection (same geometry \
                 `focus_window_or_workspace` uses), unlike \
                 `exchange_client`'s list-order cycling. Removes the \
                 focused window from its slot in the layout's client \
                 order and re-inserts it next to the neighbour in that \
                 direction, shifting whatever was in between — every \
                 margo layout (dwindle included) derives its geometry \
                 purely from that order, so one reorder covers all of \
                 them. No-op on a floating/fullscreen focus or when \
                 there's no neighbour that way (mango 0.17 port, \
                 c844a107; no cross-monitor edge case — margo has no \
                 directional monitor-selection primitive to jump \
                 through).",
    },
    Action {
        name: "focusmon",
        aliases: &[],
        args: "<DIRECTION>",
        group: Group::Focus,
        summary: "Move keyboard focus to another monitor.",
        detail: "Direction: left/right/up/down or 1/-1.",
    },
    Action {
        name: "zoom",
        aliases: &[],
        args: "",
        group: Group::Focus,
        summary: "Promote the focused window to the layout's master slot (dwm zoom).",
        detail: "",
    },
    Action {
        name: "focuswindow",
        aliases: &["activatewindow", "focusclient"],
        args: "<INDEX>",
        group: Group::Focus,
        summary: "Focus a window by its positional index (arg 1).",
        detail: "The index is the client's slot in the state snapshot's \
                 `clients` array. Racy if a window closes between the \
                 snapshot and the dispatch — prefer `focuswindowid`.",
    },
    Action {
        name: "focuswindowid",
        aliases: &[],
        args: "<ID>",
        group: Group::Focus,
        summary: "Focus a window by its stable, session-monotonic id (arg 1).",
        detail: "Race-free variant of `focuswindow` — the id doesn't shift \
                 when another window closes.",
    },
    Action {
        name: "mru_next",
        aliases: &["mruwindow"],
        args: "<SCOPE> <FILTER>",
        group: Group::Focus,
        summary: "Cycle forward through the most-recently-used window stack (niri Super+Tab).",
        detail: "Arg 1 = scope (`all` / `output` / `workspace`), arg 2 = \
                 filter (`all` / `appid`). Release the modifier to commit \
                 the pick.",
    },
    Action {
        name: "mru_prev",
        aliases: &[],
        args: "<SCOPE> <FILTER>",
        group: Group::Focus,
        summary: "Cycle backward through the most-recently-used window stack.",
        detail: "Same scope / filter args as `mru_next`.",
    },
    // ── Layout ──────────────────────────────────────────────────────
    Action {
        name: "setlayout",
        aliases: &[],
        args: "<NAME>",
        group: Group::Layout,
        summary: "Switch the current tag's layout by name.",
        detail: "Names: tile, scroller, grid, monocle, deck, center_tile, \
                 right_tile, tgmix, dwindle, floating, mosaic.",
    },
    Action {
        name: "switch_layout",
        aliases: &[],
        args: "",
        group: Group::Layout,
        summary: "Cycle through the `circle_layout` config list.",
        detail: "",
    },
    Action {
        name: "setlayoutindex",
        aliases: &[],
        args: "<INDEX>",
        group: Group::Layout,
        summary: "Switch the current tag's layout by 0-based index (arg 1).",
        detail: "Same index space as `mctl layout <N>` and the `layouts` \
                 array in the state snapshot. `setlayout <name>` is more \
                 stable across config changes.",
    },
    Action {
        name: "incnmaster",
        aliases: &[],
        args: "<DELTA>",
        group: Group::Layout,
        summary: "Change the master-slot count (+1 / -1) for the current tag.",
        detail: "",
    },
    Action {
        name: "setmfact",
        aliases: &[],
        args: "<DELTA>",
        group: Group::Layout,
        summary: "Adjust the master factor for the current tag (e.g. 0.05 / -0.05).",
        detail: "Floating-point delta — clamped to [0.05, 0.95].",
    },
    Action {
        name: "resetmfact",
        aliases: &["reset_mfact", "resetsplit", "reset_split"],
        args: "[MONITOR]",
        group: Group::Layout,
        summary: "Reset the current tag's master factor (split ratio) to its configured value.",
        detail: "Restores the tag rule's `mfact` for this tag, else `default_mfact`. \
                 An optional output name targets that monitor instead of the \
                 focused one (what the shell's layout menu sends).",
    },
    Action {
        name: "togglegaps",
        aliases: &[],
        args: "",
        group: Group::Layout,
        summary: "Toggle layout gaps on/off.",
        detail: "",
    },
    Action {
        name: "incgaps",
        aliases: &[],
        args: "<DELTA>",
        group: Group::Layout,
        summary: "Resize gaps by `delta` pixels (positive widens, negative tightens).",
        detail: "",
    },
    // ── Scroller ────────────────────────────────────────────────────
    Action {
        name: "set_proportion",
        aliases: &[],
        args: "<RATIO>",
        group: Group::Scroller,
        summary: "Set the focused window's scroller width ratio (0.1 – 1.0).",
        detail: "",
    },
    Action {
        name: "switch_proportion_preset",
        aliases: &[],
        args: "[next|prev]",
        group: Group::Scroller,
        summary: "Cycle through `scroller_proportion_preset` values.",
        detail: "`prev` walks the list backwards.",
    },
    // ── Window ──────────────────────────────────────────────────────
    Action {
        name: "togglefloating",
        aliases: &[],
        args: "",
        group: Group::Window,
        summary: "Toggle the focused window between tiled and floating.",
        detail: "",
    },
    Action {
        name: "togglegroup",
        aliases: &["toggle_group", "togglegroupmerge"],
        args: "",
        group: Group::Window,
        summary: "Group/ungroup the focused window with its layout neighbour (tabbed group).",
        detail: "Hyprland-style window groups. Grouping collapses the windows \
                 into ONE tile that shows one member at a time, with a tab strip \
                 across the top (`group_bar_height`). If the focused window is \
                 already grouped, this pulls it back out; the group dissolves \
                 when only one member remains. No-op while `lockgroups` is on. \
                 Bind: `bind = super,g,togglegroup`.",
    },
    Action {
        name: "changegroupactive",
        aliases: &["change_group_active", "groupcycle"],
        args: "<next|prev>",
        group: Group::Window,
        summary: "Cycle which member of the focused window's group is displayed.",
        detail: "Wraps at the ends; moves keyboard focus to the newly-shown \
                 member. No-op if the focused window isn't grouped. Defaults to \
                 `next` when no arg. Binds: \
                 `bind = super,Tab,changegroupactive,next` / \
                 `bind = super+shift,Tab,changegroupactive,prev`.",
    },
    Action {
        name: "movegroupwindow",
        aliases: &["move_group_window", "movewindowingroup"],
        args: "<next|prev>",
        group: Group::Window,
        summary: "Reorder the focused window within its group's tab strip (no wrap).",
        detail: "Swaps the focused member with the adjacent one in tab order. \
                 No-op at the ends or if the focused window isn't grouped.",
    },
    Action {
        name: "movewindowtogroup",
        aliases: &["move_window_to_group"],
        args: "",
        group: Group::Window,
        summary: "Absorb the focused window into its layout neighbour's group.",
        detail: "Like `togglegroup` but only ever ADDS to a group — never \
                 ungroups. Useful for 'pull the next window into my tabs'.",
    },
    Action {
        name: "lockgroups",
        aliases: &["lock_groups"],
        args: "<on|off|toggle>",
        group: Group::Window,
        summary: "Freeze group/ungroup operations (existing groups still cycle).",
        detail: "Hyprland `lockgroups`. While locked, `togglegroup` / \
                 `movewindowtogroup` / auto-group windowrules are no-ops, so you \
                 can rearrange windows without accidentally merging them. \
                 Defaults to `toggle`. Bind: `bind = super+alt,g,lockgroups,toggle`.",
    },
    Action {
        name: "togglefullscreen",
        aliases: &[],
        args: "[on|off|toggle]",
        group: Group::Window,
        summary: "Toggle work-area fullscreen (bar stays visible).",
        detail: "Window resizes to the monitor's work_area — i.e. everything below the bar / above an overlay. Layer-shell surfaces (noctalia bar, notifications) keep rendering on top. Standard `F11` feel. `on` / `off` set the state instead of flipping it.",
    },
    Action {
        name: "togglefullscreen_exclusive",
        aliases: &["togglefullscreen-exclusive", "togglefullscreenexclusive"],
        args: "[on|off|toggle]",
        group: Group::Window,
        summary: "Toggle exclusive fullscreen (bar hidden, full panel).",
        detail: "Window covers the entire output (`monitor_area`) and the render path suppresses every layer-shell surface for that monitor — the bar literally disappears while exclusive fullscreen is active. Right behaviour for mpv / browser fullscreen movie / fullscreen games. `on` / `off` set the state instead of flipping it.",
    },
    Action {
        name: "sticky_window",
        aliases: &["togglesticky", "toggle_sticky", "sticky"],
        args: "",
        group: Group::Window,
        summary: "Pin the focused window to every tag on its monitor.",
        detail: "Saves the current tag mask, then sets tags = u32::MAX so the \
                 window appears across every tag of its current monitor. \
                 A second press restores the saved tag set. Equivalent to \
                 niri-float-sticky's per-window sticky, built into the \
                 compositor — no external daemon needed. Skipped silently \
                 for windows currently in scratchpad state.",
    },
    Action {
        name: "killclient",
        aliases: &[],
        args: "",
        group: Group::Window,
        summary: "Close the focused window (xdg `close` / X11 `WM_DELETE_WINDOW`).",
        detail: "",
    },
    Action {
        name: "smartkillclient",
        aliases: &[],
        args: "",
        group: Group::Window,
        summary: "Remove the focused window from the current tag(s) if it's on \
                   more than one tag; otherwise close it.",
        detail: "A window pinned across several tags (e.g. `sticky_window`, or \
                  manually tagged onto more than one) disappears from just the \
                  tag(s) you're viewing instead of closing outright — it's still \
                  open on its other tags. Falls back to a normal `killclient` \
                  when it's on a single tag, or when removing the viewed tag(s) \
                  would leave it on none.",
    },
    Action {
        name: "movewin",
        aliases: &[],
        args: "<DX> <DY>",
        group: Group::Window,
        summary: "Move the focused window by `dx` × `dy` pixels.",
        detail: "Forces the window to floating. Bind multiple binds to step \
                 around (e.g. super+ctrl+h/j/k/l, ±40 px).",
    },
    Action {
        name: "resizewin",
        aliases: &[],
        args: "<DW> <DH>",
        group: Group::Window,
        summary: "Resize the focused window by `dw` × `dh` pixels.",
        detail: "Forces the window to floating; min size 50 × 50.",
    },
    Action {
        name: "moveresize",
        aliases: &[],
        args: "<curmove|curresize>",
        group: Group::Window,
        summary: "Start an interactive pointer grab to move (`curmove`) or resize (`curresize`).",
        detail: "Intended for `mousebind` lines. Example: \
                 `mousebind = super,lmb,moveresize,curmove`.",
    },
    Action {
        name: "tagmon",
        aliases: &[],
        args: "<DIRECTION>",
        group: Group::Window,
        summary: "Move the focused window to an adjacent monitor.",
        detail: "",
    },
    Action {
        name: "disable_output",
        aliases: &["disable-output"],
        args: "<NAME>",
        group: Group::Window,
        summary: "Soft-disable an output (migrates clients off it).",
        detail: "Marks the named output (e.g. eDP-1) as disabled — \
                 clients on it are migrated to the first remaining \
                 enabled output, arrange + render skip it from then \
                 on. The smithay Output stays alive so a later \
                 `enable_output` resumes without a hotplug. The DRM \
                 panel itself is NOT powered down here (follow-up). \
                 Refused if it would leave zero active outputs.",
    },
    Action {
        name: "enable_output",
        aliases: &["enable-output"],
        args: "<NAME>",
        group: Group::Window,
        summary: "Re-enable a previously soft-disabled output.",
        detail: "Reverse of `disable_output`. Existing clients aren't \
                 automatically pulled back; they stay on whichever \
                 output the disable pass migrated them to.",
    },
    Action {
        name: "toggle_output",
        aliases: &["toggle-output"],
        args: "<NAME>",
        group: Group::Window,
        summary: "Toggle disable/enable on an output by name.",
        detail: "Convenience for dock/undock keybinds: \
                 `bind = super+ctrl,F12,toggle_output,eDP-1`.",
    },
    Action {
        name: "mirror_output",
        aliases: &["mirror-output", "mirror"],
        args: "[SOURCE] [TARGET]",
        group: Group::Window,
        summary: "Mirror one output onto another (presentation mode).",
        detail: "Shows SOURCE's picture on TARGET, scaled to fit and \
                 letterboxed; TARGET leaves the layout (its windows move, the \
                 pointer can't enter it) until `stop_mirror` or either output \
                 unplugs. No args: the laptop panel onto the first external \
                 output. `mctl mirror eDP-1 DP-3`.",
    },
    Action {
        name: "toggle_mirror",
        aliases: &["toggle-mirror"],
        args: "[SOURCE] [TARGET]",
        group: Group::Window,
        summary: "Stop mirroring, or start it like `mirror_output`.",
        detail: "`bind = super,p,toggle_mirror`.",
    },
    Action {
        name: "stop_mirror",
        aliases: &["stop-mirror", "unmirror"],
        args: "",
        group: Group::Window,
        summary: "Stop output mirroring; the target returns to the layout.",
        detail: "No-op when nothing is mirrored.",
    },
    // ── Scratchpad ─────────────────────────────────────────────────
    Action {
        name: "toggle_named_scratchpad",
        aliases: &["togglenamedscratchpad", "toggle-named-scratchpad"],
        args: "<APPID> <TITLE|none> <SPAWN>",
        group: Group::Scratchpad,
        summary: "Show / hide a named scratchpad (mango pattern); spawn if absent.",
        detail: "First press launches the spawn-cmd if no client matches the \
                 appid+title regex; subsequent presses toggle hide/show. \
                 Works with windowrule `isnamedscratchpad:1`.",
    },
    Action {
        name: "togglescratchpadid",
        aliases: &["toggle_scratchpad_id"],
        args: "<ID>",
        group: Group::Scratchpad,
        summary: "Show / hide one scratchpad window by its stable id (arg 1).",
        detail: "What the shell's scratchpad chips send. Only acts on a window \
                 that is already a scratchpad; honours `single_scratchpad`.",
    },
    Action {
        name: "minimize",
        aliases: &["minimize_window", "minimizewindow"],
        args: "[ID]",
        group: Group::Scratchpad,
        summary: "Minimize the focused window, or the window with stable id ID.",
        detail: "The window leaves every tag until restored (`restore_last`, \
                 `restore_all`, `restore_window`, a click in the Scratchpads \
                 pill or a dock, or any activation). A shown scratchpad is \
                 tucked away instead. Apps' own minimize buttons and taskbars \
                 (wlr-foreign-toplevel) do the same.",
    },
    Action {
        name: "restore_last",
        aliases: &["restorelast", "restore-last", "unminimize"],
        args: "",
        group: Group::Scratchpad,
        summary: "Restore the most recently minimized window.",
        detail: "Onto the focused monitor's current tag, or back to its own tag \
                 with `minimize_restore_in_place = 1`. No-op when nothing is \
                 minimized.",
    },
    Action {
        name: "restore_all",
        aliases: &["restoreall", "restore-all"],
        args: "",
        group: Group::Scratchpad,
        summary: "Restore every minimized window.",
        detail: "Oldest first, so the most recently minimized one ends up \
                 focused.",
    },
    Action {
        name: "restore_window",
        aliases: &["restorewindow", "restore-window"],
        args: "<ID>",
        group: Group::Scratchpad,
        summary: "Restore one minimized window by its stable id (arg 1).",
        detail: "What the shell's Scratchpads pill sends. No-op unless that \
                 window is minimized.",
    },
    Action {
        name: "summon",
        aliases: &["taghere", "tag_here", "tag-here", "bring_here", "bringhere"],
        args: "<APPID> <TITLE|none> <SPAWN> [OP]",
        group: Group::Scratchpad,
        summary: "Bring an app to the current tag, or launch it if not running.",
        detail: "mango-here equivalent. Searches every monitor/tag for a window \
                 matching the appid (and optional title) regex. If found, moves \
                 it to the focused monitor's active tag and focuses it. If not, \
                 spawns the SPAWN command. When several windows match, repeated \
                 presses cycle through them (run-or-raise style). The optional \
                 4th field OP combines appid+title: `and` (default), `or`, or \
                 `difference` (appid but not title). Hidden scratchpads are \
                 skipped — use `toggle_named_scratchpad` for those. Bind: \
                 `bind = alt,1,summon,^firefox$,none,firefox`.",
    },
    Action {
        name: "focusapp",
        aliases: &["raiseapp", "runorraise", "run_or_raise", "focus_app"],
        args: "<APPID> <TITLE|none> <SPAWN> [OP]",
        group: Group::Scratchpad,
        summary: "Focus an app where it is (switch to its tag), or launch it.",
        detail: "Run-or-raise: the counterpart to `summon`. Instead of bringing \
                 the window to the current tag, it goes TO the window — switches \
                 to the window's tag/monitor and focuses it. Same matching as \
                 `summon` (appid/title regex, cycling on repeat, optional OP \
                 operator); spawns SPAWN if no instance is running. Bind: \
                 `bind = super,b,focusapp,^firefox$,none,firefox`.",
    },
    Action {
        name: "toggle_scratchpad",
        aliases: &["togglescratchpad"],
        args: "",
        group: Group::Scratchpad,
        summary: "Toggle every anonymous scratchpad on the focused monitor.",
        detail: "",
    },
    Action {
        name: "unscratchpad",
        aliases: &["unscratchpad_focused", "exit_scratchpad"],
        args: "",
        group: Group::Scratchpad,
        summary: "Reset the focused window's scratchpad / floating / fullscreen state.",
        detail: "Emergency recovery — clears in_scratchpad, scratchpad_show, \
                 named_scratchpad, minimized, floating, fullscreen, \
                 maximized_screen so the next arrange treats it as a normal tile.",
    },
    // ── Overview ────────────────────────────────────────────────────
    Action {
        name: "toggle_overview",
        aliases: &[],
        args: "",
        group: Group::Overview,
        summary: "Enter / leave the zoom-out overview of all tags.",
        detail: "Geometric Grid arrangement of every visible client across all tags inside the zoomed work area (`overview_zoom`, default 0.5). Each window keeps a deterministic spot — Mango/Hypr-style spatial continuity. Trigger via keybind, hot corner (`hot_corner_top_left = toggle_overview`), or 4-finger touchpad swipe up (`gesture = swipe, 4, up, toggle_overview`). Pair with `overview_focus_next/_prev` for niri-style alt+Tab keyboard MRU cycling.",
    },
    Action {
        name: "togglejump",
        aliases: &["toggle_jump"],
        args: "[1]",
        group: Group::Overview,
        summary: "Open the overview with a jump hint on each window, or close it.",
        detail: "Press a window's character to focus it and leave the overview; \
                 Escape leaves without a choice. `1` gives hints only to the \
                 windows on each monitor's current tags. Hints come from \
                 `jump_labels` (mango's jump mode).",
    },
    Action {
        name: "overview_focus_next",
        aliases: &[],
        args: "",
        group: Group::Overview,
        summary: "alt+Tab next thumbnail (opens overview if closed).",
        detail: "Cycles forward through visible thumbnails. If overview is closed, opens it first and lands on the first thumbnail. Each step calls `focus_surface` so the border + smithay keyboard focus track the selection — overview stays open until `overview_activate` (or close keybind) commits the choice.",
    },
    Action {
        name: "overview_focus_prev",
        aliases: &[],
        args: "",
        group: Group::Overview,
        summary: "alt+shift+Tab previous thumbnail (opens overview if closed).",
        detail: "Reverse direction of `overview_focus_next`. Same auto-open behaviour and same focus-follows-cycle semantics.",
    },
    Action {
        name: "overview_activate",
        aliases: &[],
        args: "",
        group: Group::Overview,
        summary: "Close overview keeping the currently-selected thumbnail focused.",
        detail: "Bind to Enter (or Esc) to commit the keyboard-cycle's selection. Without a hover/focus target, falls through to `close_overview(None)` and restores the pre-overview tag.",
    },
    Action {
        name: "toggle_grid_overview",
        aliases: &[],
        args: "",
        group: Group::Overview,
        summary: "Enter / leave the grid overview specifically (ignores `overview_style`).",
        detail: "`toggle_overview` picks grid or scroller per the config; \
                 this always drives the grid one. The `grid_overview_*` \
                 navigation verbs pair with it.",
    },
    Action {
        name: "open_grid_overview",
        aliases: &[],
        args: "",
        group: Group::Overview,
        summary: "Open the grid overview (no-op if already open).",
        detail: "",
    },
    Action {
        name: "close_grid_overview",
        aliases: &[],
        args: "",
        group: Group::Overview,
        summary: "Close the grid overview (no-op if already closed).",
        detail: "",
    },
    Action {
        name: "grid_overview_focus_next",
        aliases: &[],
        args: "",
        group: Group::Overview,
        summary: "Grid overview: cycle to the next thumbnail.",
        detail: "Grid-only counterpart of `overview_focus_next`.",
    },
    Action {
        name: "grid_overview_focus_prev",
        aliases: &[],
        args: "",
        group: Group::Overview,
        summary: "Grid overview: cycle to the previous thumbnail.",
        detail: "Grid-only counterpart of `overview_focus_prev`.",
    },
    Action {
        name: "grid_overview_activate",
        aliases: &[],
        args: "",
        group: Group::Overview,
        summary: "Grid overview: commit the selected thumbnail and close.",
        detail: "Grid-only counterpart of `overview_activate`.",
    },
    Action {
        name: "toggle_scroller_overview",
        aliases: &[],
        args: "",
        group: Group::Overview,
        summary: "Enter / leave the niri-style scroller overview.",
        detail: "Separate surface from the grid overview. `open_scroller_overview` \
                 / `close_scroller_overview` are the one-shot halves for \
                 press-to-open / Esc-to-close binds.",
    },
    Action {
        name: "open_scroller_overview",
        aliases: &[],
        args: "",
        group: Group::Overview,
        summary: "Open the scroller overview (no-op if already open).",
        detail: "",
    },
    Action {
        name: "close_scroller_overview",
        aliases: &[],
        args: "",
        group: Group::Overview,
        summary: "Close the scroller overview (no-op if already closed).",
        detail: "",
    },
    Action {
        name: "scroller_overview_focus_next",
        aliases: &[],
        args: "",
        group: Group::Overview,
        summary: "Scroller overview: select the next column.",
        detail: "",
    },
    Action {
        name: "scroller_overview_focus_prev",
        aliases: &[],
        args: "",
        group: Group::Overview,
        summary: "Scroller overview: select the previous column.",
        detail: "",
    },
    Action {
        name: "scroller_overview_activate",
        aliases: &[],
        args: "",
        group: Group::Overview,
        summary: "Scroller overview: commit the selected column and close.",
        detail: "",
    },
    // ── System ──────────────────────────────────────────────────────
    Action {
        name: "spawn",
        aliases: &[],
        args: "<COMMAND>",
        group: Group::System,
        summary: "Run a shell command (passes through `sh -c`).",
        detail: "",
    },
    Action {
        name: "sendkey",
        aliases: &[],
        args: "<COMBO>[,<APPID-REGEX>][,<FALLBACK>]",
        group: Group::System,
        summary: "Inject a synthetic key combo into the focused window.",
        detail: "COMBO is `+`-joined modifiers + one key (xkb names): \
                 `ctrl+Tab`, `ctrl+shift+Tab`, `ctrl+Page_Up`. With an \
                 optional anchored APPID-REGEX the combo is sent only when \
                 the focused window's app_id matches; otherwise the optional \
                 FALLBACK action (`action[:arg]`, e.g. `focusdir:up`) runs. \
                 Handy on a touchpad gesture for browser tab switching. \
                 Layout-independent keys only (Tab, Page_Up/Down, arrows, \
                 F-keys, Home/End, Esc, Return, Space, digits).",
    },
    Action {
        name: "run_script",
        aliases: &["run-script", "rhai-eval"],
        args: "<PATH>",
        group: Group::System,
        summary: "Evaluate a Rhai script against the live compositor (W3.2).",
        detail: "Same binding surface + sandbox as ~/.config/margo/init.rhai; \
                 works whether or not init.rhai exists. Hooks registered \
                 inside the script persist after the run. User-facing \
                 wrapper: `mctl run <file>`.",
    },
    Action {
        name: "dpms",
        aliases: &[],
        args: "<on|off|toggle> [OUTPUT]",
        group: Group::System,
        summary: "Real panel power off / on via DPMS.",
        detail: "Arg 1 defaults to `toggle`; arg 2 is an optional connector \
                 name (`eDP-1`), otherwise all outputs. Any input afterwards \
                 wakes the screen, so an off is always recoverable. \
                 `mctl dispatch dpms off eDP-1`.",
    },
    Action {
        name: "force_send_frame_callbacks",
        aliases: &["force-send-frame-callbacks"],
        args: "",
        group: Group::System,
        summary: "Send every window and layer surface a frame callback now.",
        detail: "For an app that seems frozen because it waits for a frame \
                 callback (niri's action of the same name): a quick way to tell \
                 a compositor stall from an app bug. \
                 `mctl dispatch force_send_frame_callbacks`.",
    },
    Action {
        name: "loglevel",
        aliases: &["log_level"],
        args: "<LEVEL>",
        group: Group::System,
        summary: "Set the file-log level live (error / warn / info / debug / trace).",
        detail: "Wrapper: `mctl log level <lvl>`. Defaults to `info`.",
    },
    Action {
        name: "logenabled",
        aliases: &["log_enabled"],
        args: "<BOOL>",
        group: Group::System,
        summary: "Turn file logging on / off live.",
        detail: "Accepts 1/true/on/yes/enable(d) or their negatives. \
                 Wrapper: `mctl log enable` / `mctl log disable`.",
    },
    Action {
        name: "twilight_toggle",
        aliases: &[],
        args: "",
        group: Group::System,
        summary: "Toggle the built-in blue-light filter (twilight) on / off.",
        detail: "Resets to the configured schedule and resamples on the \
                 next frame.",
    },
    Action {
        name: "twilight_preview",
        aliases: &[],
        args: "<KELVIN> [GAMMA%]",
        group: Group::System,
        summary: "Preview a fixed twilight colour temperature until reset.",
        detail: "Arg 1 = Kelvin (default 4000), arg 2 = gamma % (default \
                 keep current).",
    },
    Action {
        name: "twilight_test",
        aliases: &[],
        args: "[SECONDS]",
        group: Group::System,
        summary: "Sweep twilight day→night over a few seconds, then restore.",
        detail: "Arg 1 = duration in seconds (default 5, CLI clamps 1–60).",
    },
    Action {
        name: "twilight_reset",
        aliases: &[],
        args: "",
        group: Group::System,
        summary: "Drop any twilight preview/test and return to the schedule.",
        detail: "",
    },
    Action {
        name: "twilight_set",
        aliases: &[],
        args: "<field=value>",
        group: Group::System,
        summary: "Live-tweak a twilight config field (e.g. `day_temp=5500`).",
        detail: "Not persisted — lasts until the next `mctl reload`.",
    },
    Action {
        name: "global_shortcuts_bind",
        aliases: &[],
        args: "<SPEC>",
        group: Group::System,
        summary: "Register an xdg-desktop-portal GlobalShortcuts binding.",
        detail: "Sent by margo-portal over the control socket — not meant \
                 for a `bind =` line.",
    },
    Action {
        name: "global_shortcuts_unbind",
        aliases: &[],
        args: "<SPEC>",
        group: Group::System,
        summary: "Drop an xdg-desktop-portal GlobalShortcuts binding.",
        detail: "Portal-internal, like `global_shortcuts_bind`.",
    },
    // ── Screenshot ──────────────────────────────────────────────────
    // All screenshot actions delegate to the `mscreenshot`
    // shell helper, which orchestrates grim + slurp + wl-copy +
    // an optional editor (swappy / satty). Required tools live in
    // PKGBUILD `depends`; the editor is `optdepends`.
    Action {
        name: "screenshot",
        aliases: &["screenshot-screen", "screenshot_screen"],
        args: "[window] [no_notify]",
        group: Group::System,
        summary: "Capture the focused output → editor → file.",
        detail: "Spawns `mscreenshot screen` (or `window` when arg is \
                 `window`). Saves under $SCREENSHOT_SAVE_DIR or \
                 $XDG_PICTURES_DIR/Screenshots as screenshot_TIMESTAMP.png. \
                 If swappy/satty is installed, the saved file opens for \
                 quick edits before being committed. `no_notify` leaves out \
                 the notification at the end, here and in the actions below.",
    },
    Action {
        name: "screenshot-window",
        aliases: &["screenshot_window"],
        args: "[no_notify]",
        group: Group::System,
        summary: "Capture the focused window → editor → file.",
        detail: "Spawns `mscreenshot window`.",
    },
    Action {
        name: "screenshot-region",
        aliases: &["screenshot_region"],
        args: "[no_notify]",
        group: Group::System,
        summary: "Drag a region → editor → file.",
        detail: "Spawns `mscreenshot area`. Uses `slurp` for selection.",
    },
    Action {
        name: "screenshot-output",
        aliases: &["screenshot_output"],
        args: "[no_notify]",
        group: Group::System,
        summary: "Alias of `screenshot` — capture the focused output.",
        detail: "Spawns `mscreenshot screen`. The `[NAME]` arg from \
                 earlier revisions is no longer honoured; the helper \
                 captures whatever is focused.",
    },
    Action {
        name: "screenshot-ocr",
        aliases: &["screenshot_ocr"],
        args: "[LANGS] [no_notify]",
        group: Group::System,
        summary: "Drag a region → OCR (tesseract) → copy the text.",
        detail: "Spawns `mscreenshot ocr`. Optional arg = tesseract \
                 languages joined with `+` (e.g. `eng+tur`); default is \
                 $MSCREENSHOT_OCR_LANG, else eng+tur narrowed to the \
                 installed tesseract-data-* packs.",
    },
    Action {
        name: "screenshot-qr",
        aliases: &["screenshot_qr"],
        args: "[no_notify]",
        group: Group::System,
        summary: "Drag a region → decode QR codes / barcodes → copy.",
        detail: "Spawns `mscreenshot qr` (needs `zbarimg`, package zbar). \
                 A single http(s) link gets an \"Open link\" notification \
                 button; other payloads are only copied.",
    },
    Action {
        name: "screenshot-palette",
        aliases: &["screenshot_palette"],
        args: "[no_notify]",
        group: Group::System,
        summary: "Drag a region → extract its dominant colours → copy.",
        detail: "Spawns `mscreenshot palette`: 8 colours by median cut, \
                 copied as hex codes (one per line) with a swatch strip \
                 in the notification.",
    },
    Action {
        name: "reload",
        aliases: &["reload_config"],
        args: "[force]",
        group: Group::System,
        summary: "Reload `~/.config/margo/config.conf`.",
        detail: "Re-reads keybinds, animation params, window rules, layer rules. Also invalidates the runtime theme baseline so `theme default` resets to the freshly-parsed values. A config with errors (`mctl check-config`) is refused and the running one kept; `force` applies it anyway (not saved as the last-good generation, banner stays up). A file that can't be read is always refused.",
    },
    Action {
        name: "theme",
        aliases: &["set_theme"],
        args: "<preset>",
        group: Group::System,
        summary: "Live-swap the visual theme preset (no config reload).",
        detail: "Built-in presets: `default` (restore the values from config.conf), `minimal` (no shadows/blur, thin square borders), `gaudy` (chunky rounded borders, deep drop shadows). Borders, shadows, blur all re-render on the next frame.",
    },
    Action {
        name: "session_save",
        aliases: &["save_session"],
        args: "",
        group: Group::System,
        summary: "Save per-monitor tag/layout state and per-tag app lists to disk.",
        detail: "Writes a JSON snapshot to `$XDG_STATE_HOME/margo/session.json` (defaults to `~/.local/state/margo/session.json`). Captures every monitor's seltags, tagset, and per-tag layout/mfact/nmaster, plus every open window's app id, output, tags and launch command (`/proc/<pid>/cmdline`) — the app lists `session_restore_windows` restores.",
    },
    Action {
        name: "session_load",
        aliases: &["load_session"],
        args: "",
        group: Group::System,
        summary: "Restore per-monitor tag/layout state from disk.",
        detail: "Reads `$XDG_STATE_HOME/margo/session.json` and re-applies it to whatever monitors are present today (matched by output name). Snapshot entries for monitors that aren't connected get skipped (logged, not an error). Triggers an arrange + repaint so the new state is visible on the next frame. With `session_restore_windows = 1` it also moves open windows back to their saved output and tag and relaunches saved apps that aren't open (each window they open lands on its saved tag). Never closes windows. `session_restore_at_login = 1` runs this at startup.",
    },
    Action {
        name: "session_end",
        aliases: &[],
        args: "<reboot|poweroff|logout|cancel>",
        group: Group::System,
        summary: "Close every window gracefully, then reboot / power off / log out.",
        detail: "Windows get a normal close request so browsers exit cleanly. \
                 Windows still open after `session_end_grace_ms` get a \
                 notification with a Cancel button; the action runs after \
                 `session_end_countdown_ms` or as soon as they close. \
                 `cancel` aborts a pending one.",
    },
    Action {
        name: "quit",
        aliases: &[],
        args: "",
        group: Group::System,
        summary: "Exit the compositor cleanly.",
        detail: "",
    },
    Action {
        name: "setkeymode",
        aliases: &[],
        args: "<MODE>",
        group: Group::System,
        summary: "Switch keymode (per-mode bind sets, like vim's modes).",
        detail: "",
    },
    Action {
        name: "cyclekblayout",
        aliases: &["cycle_kb_layout", "cycle-kb-layout"],
        args: "",
        group: Group::System,
        summary: "Cycle the keyboard to the next configured xkb layout.",
        detail: "No-op when a single `xkb_rules_layout` is configured. \
                 Wraps at the end of the list. The active layout name is \
                 published in the state snapshot (`keyboard_layout`) for the shell's \
                 keyboard-layout pill.",
    },
    Action {
        name: "internal_keyboard",
        aliases: &["internalkeyboard", "toggle_internal_keyboard"],
        args: "[on|off|toggle]",
        group: Group::System,
        summary: "Turn the built-in keyboard off / on (default: toggle).",
        detail: "For typing on an external keyboard over a laptop's own. The \
                 device is `internal_keyboard = <name>` (default: the i8042 \
                 keyboard). Turning it off is refused while it is the only \
                 keyboard, and unplugging the last other keyboard turns it back \
                 on. `internal_keyboard_auto = 1` turns it off when an external \
                 keyboard is plugged in. TTY consoles are not affected.",
    },
    Action {
        name: "toggle_touchpad",
        aliases: &["toggletouchpad", "touchpad"],
        args: "[on|off|toggle]",
        group: Group::System,
        summary: "Turn the touchpad off / on (default: toggle).",
        detail: "Every touchpad, until the next toggle or a reload that changes \
                 `disable_trackpad` (the configured state). Bind it to \
                 `XF86TouchpadToggle` with `bindl` so it also works on the lock \
                 screen (niri `toggle-touchpad`).",
    },
    Action {
        name: "force_unlock",
        aliases: &["force-unlock"],
        args: "",
        group: Group::System,
        summary: "Restart a crashed lock screen (never unlocks).",
        detail: "With the session locked and the locker gone, starts `mlock` \
                 again; the session stays locked until the password is typed. \
                 Ignored while a locker lives and while unlocked. margo also \
                 restarts a dead locker on its own. The only unlock without \
                 the locker is `loginctl unlock-session` from a TTY or ssh. \
                 Not bound by default.",
    },
    Action {
        name: "chvt",
        aliases: &[],
        args: "<vt>",
        group: Group::System,
        summary: "Switch to virtual terminal <vt> (default bind: Ctrl+Alt+F1…F12).",
        detail: "Bound automatically on every config; the session pauses \
                 and resumes through logind/seatd. Ignored when margo runs \
                 nested (winit).",
    },
    Action {
        name: "debug_dump",
        aliases: &["debug-dump", "diagnose"],
        args: "",
        group: Group::System,
        summary: "Dump compositor state (clients, monitors, layouts) to the log.",
        detail: "",
    },
    Action {
        name: "wallpaper_set",
        aliases: &[],
        args: "<*|OUTPUT[,…]> [fit=…] [bg=#rrggbb[aa]|none] [fade=MS] [owner=TAG] <PATH>",
        group: Group::System,
        summary: "Draw an image as the compositor wallpaper on some or every output.",
        detail: "Replaces the configured `wallpaper` there until `wallpaper_clear`. \
                 PATH is absolute: a headed `.raw` is read before the reply, other \
                 images decode in the background. fit is cover|contain|fill|center|\
                 scale-down; bg paints around a contained image; fade crossfades \
                 from the previous image. `get wallpaper` shows what is set.",
    },
    Action {
        name: "wallpaper_update",
        aliases: &[],
        args: "<*|OUTPUT[,…]> [fit=…] [bg=#rrggbb[aa]|none]",
        group: Group::System,
        summary: "Change the fit or background of a runtime wallpaper.",
        detail: "Fails when nothing was set there with `wallpaper_set`.",
    },
    Action {
        name: "wallpaper_clear",
        aliases: &[],
        args: "[*|OUTPUT[,…]] [owner=TAG]",
        group: Group::System,
        summary: "Drop runtime wallpapers; the configured `wallpaper` shows again.",
        detail: "No argument or `*` clears every entry; owner= only those set \
                 with that owner.",
    },
];

/// Whether `name` is a canonical action name or one of its aliases —
/// i.e. something `dispatch_action` will actually handle. Used by the
/// config validator (W005). Case-sensitive, matching the dispatcher's
/// own `match action`.
pub fn is_known(name: &str) -> bool {
    ACTIONS
        .iter()
        .any(|a| a.name == name || a.aliases.contains(&name))
}

/// Every spelling the dispatcher accepts (canonical names + aliases),
/// flattened. Used by completion scripts to feed both names and
/// aliases into the user's tab-completion pool.
pub fn all_names() -> Vec<&'static str> {
    let mut out = Vec::with_capacity(ACTIONS.len() * 2);
    for action in ACTIONS {
        out.push(action.name);
        for alias in action.aliases {
            out.push(alias);
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// Canonical names of the tag-switch actions that accept the trailing
/// `no_animation` flag (niri `17111dbd`'s `skip-animation`): with it the
/// tag changes instantly — no slide/fade, any in-flight tag animation on
/// that monitor snapped to its end. Aliases resolve through [`ACTIONS`].
pub const SKIP_ANIMATION_ACTIONS: &[&str] = &[
    "view",
    "tagall",
    "viewtoleft",
    "viewtoright",
    "view_insert",
    "tagview",
];

/// Every spelling of the skip-animation flag. The `--` forms are what
/// `mctl dispatch NAME ARGS… --no-animation` forwards when clap's trailing
/// var-arg swallows the option.
pub const SKIP_ANIMATION_FLAGS: &[&str] = &[
    "no_animation",
    "no-animation",
    "skip_animation",
    "skip-animation",
    "--no-animation",
    "--skip-animation",
];

/// Whether `arg` (trimmed) is one of [`SKIP_ANIMATION_FLAGS`].
pub fn is_skip_animation_flag(arg: &str) -> bool {
    SKIP_ANIMATION_FLAGS.contains(&arg.trim())
}

/// Whether `action` (canonical name or alias) honours the skip-animation
/// flag — i.e. is in [`SKIP_ANIMATION_ACTIONS`].
pub fn supports_skip_animation(action: &str) -> bool {
    ACTIONS.iter().any(|a| {
        SKIP_ANIMATION_ACTIONS.contains(&a.name)
            && (a.name == action || a.aliases.contains(&action))
    })
}

/// Remove every skip-animation flag token from `args` when `action`
/// supports it, returning whether one was present. The single parse point
/// shared by `bind` lines, the IPC `dispatch` verb and `init.rhai`, so the
/// flag never leaks into a numeric / string slot. For any other action the
/// args are left untouched (the token is not a flag there — the config
/// validator warns about it instead, W013).
pub fn take_skip_animation_flag(action: &str, args: &mut Vec<String>) -> bool {
    if !supports_skip_animation(action) {
        return false;
    }
    let before = args.len();
    args.retain(|a| !is_skip_animation_flag(a));
    args.len() != before
}

/// Static list of layout names accepted by `setlayout`.
pub const LAYOUT_NAMES: &[&str] = &[
    "tile",
    "scroller",
    "grid",
    "monocle",
    "deck",
    "center_tile",
    "right_tile",
    "tgmix",
    "dwindle",
    "floating",
    "mosaic",
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn every_spelling_routes_to_exactly_one_action() {
        let mut owner: HashMap<&str, &str> = HashMap::new();
        for a in ACTIONS {
            for spelling in std::iter::once(&a.name).chain(a.aliases) {
                if let Some(prev) = owner.insert(spelling, a.name) {
                    panic!("`{spelling}` is claimed by both `{prev}` and `{}`", a.name);
                }
            }
        }
    }

    #[test]
    fn spellings_are_single_lowercase_tokens() {
        // The IPC grammar splits on whitespace and the dispatcher matches
        // case-sensitively, so anything else could never be invoked.
        for a in ACTIONS {
            for spelling in std::iter::once(&a.name).chain(a.aliases) {
                assert!(!spelling.is_empty(), "empty spelling on `{}`", a.name);
                assert!(
                    spelling.chars().all(|c| c.is_ascii_lowercase()
                        || c.is_ascii_digit()
                        || c == '_'
                        || c == '-'),
                    "`{spelling}` (on `{}`)",
                    a.name
                );
            }
            assert!(!a.aliases.contains(&a.name), "`{}` aliases itself", a.name);
        }
    }

    #[test]
    fn skip_animation_actions_are_real_and_resolve_aliases() {
        for name in SKIP_ANIMATION_ACTIONS {
            assert!(is_known(name), "`{name}` is not a catalogued action");
        }
        for spelling in [
            "view",
            "tagall",
            "viewtoleft",
            "viewtoleft_have_client",
            "viewtoright",
            "viewtoright_have_client",
            "view_insert",
            "tagview",
            "tag-view",
            "movetagview",
        ] {
            assert!(supports_skip_animation(spelling), "`{spelling}`");
        }
        for spelling in ["toggleview", "tag", "killclient", "spawn", "", "View"] {
            assert!(!supports_skip_animation(spelling), "`{spelling}`");
        }
    }

    #[test]
    fn take_skip_animation_flag_strips_only_on_tag_switches() {
        let strings = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for flag in SKIP_ANIMATION_FLAGS {
            let mut args = strings(&["4", flag]);
            assert!(take_skip_animation_flag("view", &mut args), "{flag}");
            assert_eq!(args, strings(&["4"]));
        }
        let mut args = strings(&[" no_animation "]);
        assert!(take_skip_animation_flag("viewtoleft", &mut args));
        assert!(args.is_empty());
        // No flag → untouched, reported absent (backwards compatible).
        let mut args = strings(&["4"]);
        assert!(!take_skip_animation_flag("view", &mut args));
        assert_eq!(args, strings(&["4"]));
        // Other actions keep the token as data.
        let mut args = strings(&["no_animation"]);
        assert!(!take_skip_animation_flag("spawn", &mut args));
        assert_eq!(args, strings(&["no_animation"]));
        assert!(!is_skip_animation_flag("no_animations"));
        assert!(!is_skip_animation_flag("NO_ANIMATION"));
    }

    #[test]
    fn every_action_is_documented() {
        for a in ACTIONS {
            assert!(!a.summary.trim().is_empty(), "`{}` has no summary", a.name);
            assert_eq!(a.args.trim(), a.args, "`{}` args padding", a.name);
        }
    }

    #[test]
    fn is_known_accepts_names_and_aliases_only() {
        let table: &[(&str, bool)] = &[
            ("view", true),
            ("tagview", true),
            ("tag_view", true),
            ("tag-view", true),
            ("movetagview", true),
            ("tagsilent", true),
            ("chvt", true),
            ("cycle-kb-layout", true),
            ("View", false),
            ("TAGVIEW", false),
            (" view", false),
            ("view ", false),
            ("", false),
            ("tag view", false),
            ("viewx", false),
            ("definitely_not_an_action", false),
        ];
        for (name, known) in table {
            assert_eq!(is_known(name), *known, "{name:?}");
        }
    }

    #[test]
    fn all_names_is_sorted_complete_and_unique() {
        let names = all_names();
        assert!(
            names.windows(2).all(|w| w[0] < w[1]),
            "sorted, no duplicates"
        );
        let expected: usize = ACTIONS.iter().map(|a| 1 + a.aliases.len()).sum();
        assert_eq!(names.len(), expected);
        for a in ACTIONS {
            assert!(names.binary_search(&a.name).is_ok(), "{}", a.name);
            for alias in a.aliases {
                assert!(names.binary_search(alias).is_ok(), "{alias}");
            }
        }
        assert!(names.iter().all(|n| is_known(n)));
    }

    #[test]
    fn every_group_has_actions_and_a_label() {
        for g in [
            Group::Tag,
            Group::Focus,
            Group::Layout,
            Group::Scroller,
            Group::Window,
            Group::Scratchpad,
            Group::Overview,
            Group::System,
        ] {
            assert!(!g.label().is_empty());
            assert!(ACTIONS.iter().any(|a| a.group == g), "{g:?} is empty");
        }
    }

    #[test]
    fn layout_names_are_unique_tokens() {
        let mut seen = std::collections::HashSet::new();
        for l in LAYOUT_NAMES {
            assert!(seen.insert(l), "duplicate layout {l}");
            assert!(!l.is_empty() && !l.contains(char::is_whitespace), "{l:?}");
        }
        assert!(is_known("setlayout"));
    }
}
