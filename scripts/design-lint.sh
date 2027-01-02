#!/usr/bin/env bash
# design-lint.sh — mechanical enforcement of DESIGN.md §15 (W1.7).
#
# Each rule is a "this pattern must NOT appear" grep over mshell-crates/;
# a clean tree prints nothing and exits 0. The rule text, rationale and
# the carved exceptions live in mshell-crates/mshell-frame/DESIGN.md §15 —
# if a rule false-positives on legitimate code, tighten the grep or carve
# the exception THERE first, then mirror it here. Don't loosen a rule to
# make CI green.
#
# Covered: L1–L7 + L10–L12 (all hard gates — the tree was audited clean when this
# gate shipped). L8 (main-thread blocking) is advisory-only per DESIGN.md
# (grep can't prove the thread) and L9 (fmt/clippy) already has its own
# CI steps.
set -uo pipefail
cd "$(dirname "$0")/.."

scss_styled="mshell-crates/mshell-style/scss/03-primitives mshell-crates/mshell-style/scss/04-components"
scss_all="mshell-crates/mshell-style/scss"
fail=0
# L10–L12 skip test-only items (cfg(test) modules/fns, #[test] fns) exactly
# the way panic-ratchet.sh does: just the item's span, never the rest of the file.
skip_cfg_test=$(< scripts/lib/skip-cfg-test.awk)

# Strip line comments (// … and single-line /* … */) so commented-out
# examples and rule discussions never trip the gates.
strip_comments() {
    sed -e 's|//.*||' -e 's|/\*.*\*/||'
}

report() { # $1 = rule id, $2 = rule title, $3 = violations (may be empty)
    if [ -n "$3" ]; then
        echo "FAIL $1 — $2"
        echo "$3" | sed 's/^/    /'
        echo "    (rule + exceptions: mshell-crates/mshell-frame/DESIGN.md §15)"
        fail=1
    fi
}

# L1 — no hardcoded hex outside 01-tokens (matugen owns colour).
# Exceptions: comments. Even var(--x, #fallback) is forbidden — matugen
# always defines the token.
hits=$(grep -rnE '#[0-9a-fA-F]{3,8}\b' $scss_styled 2>/dev/null \
    | strip_comments | grep -E '#[0-9a-fA-F]{3,8}\b' || true)
report "L1" "hardcoded hex colour (use a matugen token)" "$hits"

# L2 — no raw px for spacing / radius / font sizes.
# Exceptions: 0–3px hairline/sub-grid micro-insets, in shorthand too
# (the spacing scale starts at --space-1 = 4px, so there is no sub-4
# token); calc()/var() expressions anchored to a token; and dimension
# properties (min-width/height, -gtk-icon-size, …) which the grep
# doesn't target. The awk pass flags a line only if it carries a raw
# px value ≥ 4.
hits=$(grep -rnE '(padding|margin|gap|border-radius|font-size)[^;{]*:[^;{]*[0-9]+px' $scss_styled 2>/dev/null \
    | strip_comments \
    | grep -E '(padding|margin|gap|border-radius|font-size)[^;{]*:[^;{]*[0-9]+px' \
    | grep -v 'calc(' | grep -v 'var(' \
    | awk '{ bad = 0; line = $0
             while (match(line, /[0-9]+px/)) {
                 n = substr(line, RSTART, RLENGTH); sub(/px/, "", n)
                 if (n + 0 >= 4) bad = 1
                 line = substr(line, RSTART + RLENGTH)
             }
             if (bad) print $0 }' || true)
report "L2" "raw px spacing/radius/font ≥4 (use --space-*/--radius-*/--font-*)" "$hits"

# L3 — --radius-widget / --radius-window only in bar-widget / frame styles.
# Exceptions: *bar_widget* files (those ARE the .ok-bar-widget rules),
# _bar.scss / _frame.scss, and comments.
hits=$(grep -rn 'radius-widget\|radius-window' mshell-crates/mshell-style/scss/04-components 2>/dev/null \
    | grep -v 'bar_widget' | grep -vE '_(bar|frame)\.scss' \
    | strip_comments | grep -E 'radius-(widget|window)' || true)
report "L3" "--radius-widget/--radius-window outside bar/frame styles" "$hits"

# L4 — no literal transition duration; durations come from --motion-*.
# Exception: a trailing stagger *delay* after var(--ease…) is allowed,
# which is why the gate only fires on transition lines that never
# reference var(--motion at all.
hits=$(grep -rnE 'transition:[^;]*[0-9]+(ms|s)\b' $scss_all 2>/dev/null \
    | strip_comments | grep -E 'transition:' \
    | grep -v 'var(--motion' || true)
report "L4" "literal transition duration (use var(--motion-*))" "$hits"

# L5 — no gtk::Popover as a bar widget's primary surface (layer-shell
# menus only). Exception: right-click context menus via PopoverMenu.
hits=$(grep -rn 'Popover::new\|set_popover' mshell-crates/mshell-frame/src/bars/bar_widgets 2>/dev/null \
    | strip_comments | grep -E 'Popover::new|set_popover' \
    | grep -v 'PopoverMenu' || true)
report "L5" "gtk::Popover as a bar-widget primary surface (use a layer-shell menu)" "$hits"

# L6 — no add_css_class("") (use set_css_classes(&[]) for "none").
hits=$(grep -rnE 'add_css_class\(\s*""' --include='*.rs' mshell-crates mshell/src 2>/dev/null \
    | strip_comments | grep -E 'add_css_class\(\s*""' || true)
report "L6" 'add_css_class("") (use set_css_classes(&[]))' "$hits"

# L7 — no GtkDragSource/DropTarget for settings list reorder (use the
# shared reorder_dnd GestureDrag helper).
hits=$(grep -rn 'DragSource\|DropTarget' mshell-crates/mshell-settings/src 2>/dev/null \
    | strip_comments | grep -E 'DragSource|DropTarget' || true)
report "L7" "DragSource/DropTarget row reorder (use reorder_dnd)" "$hits"

# L10 — no hardcoded colours in mshell Rust (matugen owns colour; read the
# theme from CSS instead). Flags RGBA::new(<literal>…), "#rrggbb[aa]" string
# literals and cairo set_source_rgb[a](<literals>). Exceptions: the palette
# crates (mshell-matugen, mshell-style), test-only items (cfg(test)
# modules/fns and #[test] fns — their span only), comments, and lines carrying an explicit
# `design-lint: allow-colour <why>` marker (e.g. a black scrim over
# arbitrary screen content, a value written to another tool's config).
hits=$(find mshell-crates -path '*/target' -prune -o -name '*.rs' -print 2>/dev/null \
    | grep -vE '^mshell-crates/(mshell-matugen|mshell-style)/' \
    | xargs awk "$skip_cfg_test"'
        /design-lint: allow-colour/ { next }
        { line = $0; sub(/\/\/.*/, "", line) }
        line ~ /RGBA::new\([[:space:]]*[0-9]/ \
          || line ~ /"#[0-9a-fA-F]{6}([0-9a-fA-F]{2})?"/ \
          || line ~ /set_source_rgba?\([[:space:]]*[0-9.]+[[:space:]]*,/ {
            print FILENAME ":" FNR ":" $0
        }' || true)
report "L10" "hardcoded colour in mshell Rust (use a theme colour)" "$hits"

# L11 — no hand-rolled XDG base-dir lookups; use margo_fs::xdg (one rule:
# absolute + non-empty, else the $HOME default — the one margo uses too).
# Exceptions: margo-fs itself, test-only items (their span only),
# comments, a `design-lint: allow-xdg <why>` marker on the
# line above (testable `_from(var, home)` seams).
hits=$(find mshell-crates mshell mshellctl mshellshare -path '*/target' -prune -o -name '*.rs' -print 2>/dev/null \
    | xargs awk 'FNR == 1 { allow = 0 }'"$skip_cfg_test"'
        /design-lint: allow-xdg/ { allow = 1; next }
        { line = $0; sub(/\/\/.*/, "", line) }
        line ~ /env::var(_os)?\("XDG_(CONFIG_HOME|DATA_HOME|STATE_HOME|CACHE_HOME|RUNTIME_DIR)"/ {
            if (!allow) print FILENAME ":" FNR ":" $0
        }
        { allow = 0 }' || true)
report "L11" "hand-rolled XDG lookup (use margo_fs::xdg)" "$hits"

# L12 — an icon-only `Button::from_icon_name(…)` in mshell-frame needs an
# accessible name (DESIGN.md §13.8): `mshell_common::a11y::name(&btn, …)`
# within the next 8 lines. Bar pills are named centrally in bar.rs. Marker
# `design-lint: allow-unnamed <why>` on the line skips it.
hits=$(find mshell-crates/mshell-frame/src -name '*.rs' 2>/dev/null \
    | xargs awk 'FNR == 1 { if (pending > 0) print where; pending = 0 }'"$skip_cfg_test"'
        pending > 0 && /a11y::name/ { pending = 0 }
        pending > 0 { pending--; if (pending == 0) print where }
        /Button::from_icon_name\(/ && !/design-lint: allow-unnamed/ {
            pending = 8; where = FILENAME ":" FNR ":" $0
        }
        END { if (pending > 0) print where }' || true)
report "L12" "icon-only button without an accessible name (use a11y::name)" "$hits"

# L12 (view! form) — a `gtk::Button { … gtk::Image … }` block in a relm4
# view with no text child, tooltip or accessible property in it. Bar pills
# (bars/bar_widgets) are named centrally in bar.rs.
hits=$(find mshell-crates/mshell-frame/src -name '*.rs' 2>/dev/null \
    | grep -v 'bars/bar_widgets/' \
    | xargs awk '
        FNR == 1 { inb = 0 }
        !inb && /gtk::Button \{/ && !/design-lint: allow-unnamed/ {
            inb = 1; depth = 0; buf = ""; where = FILENAME ":" FNR
        }
        inb {
            buf = buf $0 "\n"
            line = $0
            depth += gsub(/\{/, "{", line) - gsub(/\}/, "}", line)
            if (depth <= 0) {
                inb = 0
                if (buf ~ /gtk::Image/ && buf !~ /tooltip|set_label|gtk::Label|accessible|a11y/)
                    print where
            }
        }' || true)
report "L12" "icon-only view! button without an accessible name (update_property Label + tooltip)" "$hits"

# L13 — no `#[watch] set_css_classes` on a bar pill's root widget: it
# replaces the whole class list on every update and drops the
# `.bar-pill-std` class bar.rs adds after init. Toggle state classes with
# `#[watch] set_class_active: (…)` or `pill_classes::set_state_classes`.
# The root's own properties are the lines between `#[root]` and its first
# child widget / named child.
hits=$(find mshell-crates/mshell-frame/src/bars/bar_widgets -name '*.rs' 2>/dev/null \
    | xargs awk '
        FNR == 1 { state = 0; watch = 0 }
        /#\[root\]/ { state = 1; watch = 0; next }
        state == 1 && /\{[[:space:]]*$/ { state = 2; next }
        state == 2 && (/^[[:space:]]*#\[(name|local_ref|template)/ || /^[[:space:]]*[A-Za-z_:]+[[:space:]]*\{[[:space:]]*$/) { state = 0 }
        state == 2 {
            if ($0 ~ /set_css_classes/ && watch) print FILENAME ":" FNR
            watch = ($0 ~ /#\[watch\]/)
        }' || true)
report "L13" "#[watch] set_css_classes on a bar pill root (drops .bar-pill-std; use set_class_active)" "$hits"

# L14 — menus don't borrow the Settings window's search class: a menu
# search is the compact `.menu-search` entry (§1), so restyling Settings
# can't restyle a menu.
hits=$(grep -rn '"settings-search"' mshell-crates/mshell-frame/src 2>/dev/null | strip_comments \
    | grep '"settings-search"' || true)
report "L14" "Settings' .settings-search used in a menu (use .menu-search)" "$hits"

# L15 — text is dimmed with --text-muted, never with opacity: `opacity: 0.6`
# on a 5.5:1 colour leaves 2.7:1. Exceptions (disabled, an icon, a dot, a
# drag, an animation) say so on the line.
hits=$(grep -rnE '(^|[^-])opacity: *0?\.[0-9]' $scss_styled 2>/dev/null \
    | grep -v 'design-lint: allow-opacity [a-z]' \
    | strip_comments | grep -E 'opacity: *0?\.[0-9]' || true)
report "L15" "opacity as a text dimmer (use color: var(--text-muted))" "$hits"

# L16 — text and glyph colours come from the measured roles: --error-text,
# not the fill --error; --text-muted, not the border --outline.
hits=$(grep -rnE '(^|[^-])color: *var\(--(error|outline|outline-variant)\)' $scss_styled 2>/dev/null \
    | grep -v 'design-lint: allow-role [a-z]' \
    | strip_comments | grep -E '(^|[^-])color: *var\(--(error|outline|outline-variant)\)' || true)
report "L16" "a fill/border role as a text colour (use --error-text / --text-muted)" "$hits"

# L17 — GTK's own button classes: they bring GTK's grey theme back into the
# shell. Use ok-button-flat / -error / -primary (§21).
hits=$(grep -rnE '(css_class|css_classes).*"(flat|destructive-action|suggested-action)"' \
    mshell-crates/*/src --include='*.rs' 2>/dev/null \
    | strip_comments | grep -E '"(flat|destructive-action|suggested-action)"' || true)
report "L17" "a GTK button class (use ok-button-flat / -error / -primary)" "$hits"

# L18 — `add_css_class` followed by `set_css_classes` on the same widget in a
# view! block: the second replaces the first, silently (it once took the
# launcher's autofocus marker, so typing went nowhere).
hits=$(find mshell-crates -name '*.rs' -path '*/src/*' 2>/dev/null \
    | xargs awk '
        FNR == 1 { split("", seen) }
        /^[[:space:]]*$/ { next }
        {
            match($0, /^ */); ind = RLENGTH
            for (k in seen) if (k + 0 > ind) delete seen[k]
        }
        /^ *add_css_class:/ { seen[ind] = 1; next }
        /^ *set_css_classes:/ && (ind in seen) { print FILENAME ":" FNR ":" $0 }
        /^ *}/ { delete seen[ind] }' || true)
report "L18" "set_css_classes after add_css_class drops the added class" "$hits"

# L19 — a settings row is built by mshell-settings/src/row.rs (the `Row`
# template, `row::with`, `row::item`, …), never by hand.
hits=$(grep -rn '"action-row"' mshell-crates/mshell-settings/src --include='*.rs' 2>/dev/null \
    | grep -v 'mshell-settings/src/row\.rs:' \
    | strip_comments | grep '"action-row"' || true)
report "L19" "a hand-built settings row (use crate::row)" "$hits"

# L20 — no percentages in the components: `tone(role, step)` or `@include
# wash(step)`. The steps live in 01-tokens/_tones.scss.
hits=$(grep -rn 'color-mix(' mshell-crates/mshell-style/scss 2>/dev/null \
    | grep -vE 'scss/(01-tokens|02-functions)/' \
    | strip_comments | grep 'color-mix(' || true)
report "L20" "a colour mixed by hand (use tone() / wash())" "$hits"

# L21 — animation lengths come from mshell_common::motion.
hits=$(grep -rnE 'transition_duration(_ms)?(: |\()[1-9][0-9]*' mshell-crates/*/src --include='*.rs' 2>/dev/null \
    | strip_comments | grep -E 'transition_duration(_ms)?(: |\()[1-9][0-9]*' || true)
report "L21" "a literal animation length (use mshell_common::motion)" "$hits"

# L22 — inside a settings `Row` a list or a text field takes its width from the
# stylesheet (--control-*); a field for something short says `short`.
hits=$(find mshell-crates/mshell-settings/src -name '*.rs' 2>/dev/null \
    | xargs awk '
        FNR == 1 { row = -1; ctl = -1 }
        /^[[:space:]]*$/ { next }
        { match($0, /^ */); ind = RLENGTH }
        row >= 0 && ind <= row && !/^ *Row \{/ { row = -1 }
        ctl >= 0 && ind <= ctl { ctl = -1 }
        /^ *Row \{$/ { row = ind; next }
        row >= 0 && /gtk::(DropDown|Entry|PasswordEntry) \{/ { ctl = ind }
        ctl >= 0 && /set_width_request:/ { print FILENAME ":" FNR ":" $0 }' || true)
report "L22" "a control width in a settings row (see --control-* in _components.scss)" "$hits"

# L23 — the header of a menu is kit::Header (or PanelHeader, built on it).
hits=$(grep -rnE '"panel-(header|header-icon|header-meta|title|status)"' mshell-crates/mshell-frame/src --include='*.rs' 2>/dev/null \
    | grep -v 'mshell-frame/src/menus/kit\.rs:' \
    | strip_comments | grep '"panel-' || true)
report "L23" "a hand-built menu header (use kit::Header)" "$hits"

# L24 — the fixed-width face is the user's: --font-family-monospace. Figures
# don't need it, `font-variant-numeric: tabular-nums` keeps their columns.
hits=$(grep -rnE 'font-family:[^;]*monospace' $scss_styled 2>/dev/null \
    | strip_comments | grep -E 'font-family:[^;]*monospace' \
    | grep -v 'var(--font-family-monospace)' || true)
report "L24" "a fixed-width face by hand (use var(--font-family-monospace))" "$hits"

# L25 — a ring in the colour of accent text belongs to an accent fill, in the same
# rule: `ring-on-accent`. Kept apart, the fill went and the ring stayed, in the
# colour of the panel.
hits=$(grep -rnE -- '--focus-ring:[^;]*--on-primary' $scss_all 2>/dev/null \
    | grep -v 'scss/02-functions/_index\.scss:' \
    | strip_comments | grep -E -- '--focus-ring:' || true)
report "L25" "a focus ring for an accent fill, set by hand (use ring-on-accent)" "$hits"

# L26 — a keycap looks like a button. In a menu the keys are one `.ok-hint` line;
# the caps belong to the on-screen key list (keymode_strip.rs).
hits=$(grep -rnE '"kbd-(chip|key|caption)"' mshell-crates/mshell-frame/src --include='*.rs' 2>/dev/null \
    | grep -v 'mshell-frame/src/keymode_strip\.rs:' \
    | strip_comments | grep '"kbd-' || true)
report "L26" "keycaps in a menu (write the keys as an .ok-hint line)" "$hits"

# L27 — the search of a menu wears `.menu-search`: the class stands within a few
# lines of the placeholder. The launcher has the one search of its own.
hits=$(find mshell-crates/mshell-frame/src/menus -name '*.rs' ! -path '*/app_launcher/*' 2>/dev/null \
    | xargs awk '
        function flush() { if (at && !seen) print at }
        FNR == 1 { flush(); at = ""; seen = 0; class = -99 }
        /"menu-search"/ { class = FNR; if (at && FNR - from <= 6) seen = 1 }
        at && FNR - from > 6 { flush(); at = "" }
        /placeholder_text[:(]* *(Some)?\(?"(Search|Filter|Find)/ {
            flush(); at = FILENAME ":" FNR ":" $0; from = FNR; seen = (FNR - class <= 6)
        }
        END { flush() }' || true)
report "L27" "a search field without .menu-search" "$hits"

# L28 — the button of a bar pill fills the pill. The pill is wider than an icon
# and its button, so without this the icon stands left of the middle.
hits=$(find mshell-crates/mshell-frame/src/bars/bar_widgets -name '*.rs' 2>/dev/null \
    | xargs awk '
        FNR == 1 { at = "" }
        /set_css_classes: &\["ok-button-flat"\]/ { at = FILENAME ":" FNR ":" $0; from = FNR; next }
        at && /set_hexpand: true/ { at = "" }
        at && FNR - from >= 2 { print at; at = "" }' || true)
report "L28" "the button of a bar pill without set_hexpand: true" "$hits"

if [ "$fail" -ne 0 ]; then
    exit 1
fi
echo "design-lint OK: L1–L7, L10–L28 clean."
