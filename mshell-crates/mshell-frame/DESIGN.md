# mshell UI Design Language

> **How to use this doc.** This is the binding spec for every mshell
> bar pill, menu, and dashboard tile. When a task says "build widget X"
> or "make a menu for Y", follow these rules without being re-told
> them. Point at this file (`mshell-crates/mshell-frame/DESIGN.md`) and
> it's the contract. If a request conflicts with a rule here, the
> request wins for that one widget — but flag the divergence.

The goal: every surface reads as one coherent system — same accent,
same card chrome, same severity colours, same interaction grammar —
so a new widget looks like it always belonged.

### Contents

- **§0** Design philosophy — the *intent* behind everything below.
- **§1** Design tokens — colours, tones, surface tiers, radius, spacing, motion, fonts.
- **§2** Severity ladder — calm / warn / danger.
- **§3** Active-state tinting — live/on = `--primary`.
- **§4** Bar pills — the thin status-chip contract.
- **§5** Menus — layer-shell surfaces, the menu skeleton (the kit), widths, rows, lists.
- **§6** Bar → menu wiring checklist — the 11 touch-points.
- **§7** Dashboard & container layout — homogeneous / fill.
- **§8** Settings registration — movable surfaces **and** sidebar pages.
- **§9** Config schema conventions — serde defaults, the two `Config`s.
- **§10** IPC verb convention.
- **§11** Build / SCSS / verify loop.
- **§12** Panel archetype — spacious browse-and-filter surfaces.
- **§13** Interaction philosophy — how the system should *feel*.
- **§14** Visual restraint & Margo identity.
- **§15** Design lint — the quality gate (CI-checkable rules + grep recipes).
- **§16** Component state matrix — rest/hover/pressed/focus/selected/disabled/loading/error per component.
- **§17** Async states — loading / empty / error / no-permission / no-service.
- **§18** Reusable component registry — what to reuse, where it lives, when (not) to.
- **§19** Surface decision tree — pill vs menu vs panel vs tile vs page.
- **Quick checklists** — condensed recipes per surface kind.

§0 and §1–§12 are the *visual* contract; §13 is the *behavioural*
contract; §15–§19 are the *enforcement & reuse* contract (how a rule is
checked, and which prebuilt part satisfies it). All are binding.

**Reorderable rows** (grip + drag standard) live in §5; **settings-page
layout** in §8b; **config migration** in §9; **performance budget**,
**state-continuity matrix**, **operational accessibility**, and
**focus/keyboard navigation** in §13.

---

## 0. Design philosophy

Margo should feel **calm, intelligent, adaptive, composable, and
keyboard-first** — workstation-grade, not flashy. Fast and breathable;
focused and distraction-free. Margo **adopts GNOME HIG / libadwaita
metrics and component anatomy** — a proven, calm system — as its
geometric language; its identity lives in matugen adaptivity, the
severity ladder, keyboard-first interaction, and layer-shell surfaces,
not in bespoke geometry.

Guiding rules (these set the *intent*; §1–§14 are the binding details):

1. **Surfaces over borders.** Express grouping and depth with layered
   tonal surfaces + subtle shadow, not hard outlines or boxed layouts.
   A border is a fallback for when two adjacent surface tones are too
   close to separate on their own (see §1 Surface elevation).
2. **Tonal elevation.** Raise an element by shifting it to a brighter
   surface container, not by stacking heavy drop shadows.
3. **Typography creates hierarchy.** Titles SemiBold; secondary text
   regular at reduced opacity; metadata dimmest. Don't lean on many
   font weights.
4. **Adaptive density.** Density scales with context — launcher medium,
   menus compact, settings relaxed, notifications comfortable (§1).
5. **Calm motion.** Motion explains spatial relationships and
   reinforces focus; it never bounces, never plays. Prefer fades, soft
   springs, shared-axis (§1 Motion).
6. **One icon family.** Symbolic, consistent optical size + stroke.
   Never mix flat / skeuomorphic / symbolic in one surface.
7. **State on every interactive element.** hover / focus / pressed /
   disabled, expressed via opacity overlays + tonal shifts, never a
   sudden colour swap (§3, §5).
8. **Spacing scale: 4 / 8 / 12 / 16 / 24 / 32 / 48.** Use it
   consistently; align content; avoid floating, uneven, crowded
   layouts.
9. **Accessibility:** ≥34px interactive targets (the Adwaita standard;
   icon-only circular actions ≥40px), WCAG-AA text contrast,
   keyboard-first is mandatory.

The launcher is the heart of the desktop: it must open instantly, feel
lightweight, stay visually calm, and keep search primary.

These rules set the *visual* intent; §1–§12 are the binding detail. The
**behavioural** intent — how Margo should feel in use (cognitive load,
attention, spatial memory, responsiveness, restraint) — lives in §13–§14
and is **equally binding**: design for *mental efficiency*, not for the
screenshot.

---

## 1. Design tokens (never hardcode — always use the CSS variable)

All colours come from matugen at runtime (`:root` overridden by the
style manager). The baseline lives in
`mshell-style/scss/01-tokens/_colors.scss`. **Never hardcode a hex
colour** in a widget's SCSS — reference the variable so the widget
re-themes with the wallpaper.

### Colour roles
| Variable | Use |
|---|---|
| `--primary` | Accent. Active state, sliders, highlights, "this is live" tint. |
| `--on-primary` | Text/icon on a primary-filled surface. |
| `--primary-container` / `--on-primary-container` | Soft accent fill: a Control Center tile that is on (§22), one's own chat bubble. |
| `--surface` | Window/frame background. |
| `--surface-container` | Default card background. |
| `--surface-container-high` / `--highest` | Raised card / slider trough. |
| `--on-surface` | Primary text. |
| `--on-surface-variant` | Icons and quiet text next to a stronger one. |
| `--text-muted` | Secondary text: subtitles, captions, section labels, metadata. |
| `--outline` / `--outline-variant` | Borders, inset hairlines. Never text. |
| `--error` / `--error-container` / `--on-error-container` | Danger **fills**. |
| `--error-text` | Danger **text** and glyphs. |
| `--text-on-tag` | Neutral words on the calm `--secondary-container` fill: chip, badge. `--on-secondary-container` is for a colour that means something (a key's modifier). |
| `--text-on-tone` / `--text-muted-on-tone` | Words on an accent step (a hovered, pressed or chosen row). `@include wash(…)` puts them in; never set by hand. |
| `--<fill>-lift` | What `--primary` / `--secondary` / `--tertiary` / `--error` hover with: white under dark words, black under light ones. |
| `--warning` / `--success` | Status hues, the same under every wallpaper. |

### Text roles

A palette names its colours; it doesn't promise that one can be read on
another. `mshell-matugen/src/contrast.rs` therefore **measures** the text
roles when a theme is built and moves a colour only as far as it must:
`--text-muted`, `--error-text`, `--text-on-tag`, `--text-on-tone`, `--warning`, `--success`
and every `--on-*`
reach **4.5:1** (WCAG AA) on the page and on a card. A test holds every
built-in theme to it, and the first-paint baseline (`_colors.scss`) to the
Margo theme.

- Text is dimmed with `color: var(--text-muted)` (class `dim-label`), **never
  with `opacity`**: 0.6 on a 5.5:1 colour leaves 2.7:1 (L15).
- Red text is `--error-text`; `--error` is for fills (L16).
- A raised card (`--surface-container-high`) needs lighter text than the page
  does. `@include raised` (02-functions) sets the fill **and** swaps in the
  pair measured for it; don't write the bare background under text.
- `opacity` stays for what isn't text: disabled controls, a drag, an
  animation, a decorative icon. Say which on the line.

### Tones (`01-tokens/_tones.scss`) — THE only place a percentage stands

A hover, a selection, an outline is a tint of a role over the surface below.
How strong it may be is a **step with a job**, not a number in a component
(there used to be 26 different ones):

| Step | | For |
|---|---|---|
| `tint` | 8% | a quiet zone; hover on something already filled |
| `hover` | 14% | the pointer is on it; the calm fill of a badge |
| `press` | 22% | pressed; the chosen one in a list that also hovers |
| `selected` | 32% | the chosen one where hover and choice show side by side |
| `line` | 40% | an outline |
| `strong` | 65% | a mark: a bar, a ring, a dot |
| `veil` | 80% | a cover that keeps text readable over a picture |

- `@include wash(hover)` for a row or button that holds text: the accent step
  **and** the text colours measured for it. Without them a selected row reads
  at 3.2:1 on the Margo theme. `wash(hover, surface-container)` gives the same
  tint as an opaque fill.
- `tone(role, step)` / `tone(role, step, surface)` for everything else.
- A filled button moves away from its own text: `tone(primary-lift, tint,
  primary)` (`state-layer-selected` does it).
- What can't be used is `--disabled-bg` / `--disabled-fg`.
- `color-mix()` in a component fails L20. If no step fits, the design needs a
  look, not a new number.

### Surface elevation (tonal layering, not borders)
Express depth by stepping up the surface tier, darkest → brightest:

| Tier | Use |
|---|---|
| `--surface` | window / frame background |
| `--surface-container-lowest` / `--low` | inset "well" (result list card) |
| `--surface-container` | default card / tile |
| `--surface-container-high` | a raised card (`@include raised`), never "chosen": that is a wash (§5) |
| `--surface-container-highest` | slider trough, top-most chip |
| `--secondary-container` | chips: a key, a code to copy |

Prefer one tier of separation between a container and its parent. **Add
a border only when the runtime palette's two adjacent tiers are too
close to read** (the static Margo baseline collapses several tiers — at
runtime matugen separates them, so a border that looks needed in the
first-paint baseline is often redundant once themed; verify before
adding `--outline-variant`).

### Shape scale (`01-tokens/_sizing.scss`) — THE radius rule

There are **two corner systems and they don't overlap.** Don't mix them.

**1. Widget interiors → the fixed Adwaita scale.** Everything you see
*inside* a menu / dashboard / popup — buttons, rows, cards, tiles,
entries, the menu surface itself — picks one of these by component
kind. These are fixed (not config-driven); they are the design
language and never change at runtime:

| Token | px | Use |
|---|---|---|
| `--radius-xs` | 6 | nested image/thumb inside a card, inline badge, inner segment |
| `--radius-sm` | 9 | **buttons, list rows, entries, spins, dropdowns, calendar cells** (= Adwaita `$button_radius`) |
| `--radius-md` | 12 | cards, tiles, boxed-lists, hero panels (= Adwaita `$card_radius`) |
| `--radius-lg` | 15 | menu / panel surfaces (= Adwaita `$window_radius`) |
| `--radius-xl` | 18 | the launcher window / largest hero surfaces only |
| `--radius-pill` | 999 | switches, progress bars, category chips, the segmented control, the launcher's search (§12), prominent CTAs |

The scale is Adwaita-tight: buttons read compact and precise, cards
clearly rounded, large surfaces calm. A search field in a menu is a
`--radius-sm` entry like every Adwaita entry — only the launcher's
search (§12) is a pill. `button-base` reads the central component
layer (below), so **every `.ok-button-*` is 9px / 34px by default** —
don't re-declare button geometry per component.

### Component tokens (`01-tokens/_components.scss`) — THE central source

Component *geometry and colour roles* live in one place. Primitives
(`03-primitives/`) read **only** these tokens; widgets read primitives.
Tune a component here — never per-widget — and every surface follows:

| Token | Value | Drives |
|---|---|---|
| `--button-radius` | `--radius-sm` (9) | every `.ok-button-*` corner |
| `--button-min-height` | 34px | every button's target height |
| `--button-min-width` | 80px | labelled action buttons in a row (**size equality**: buttons sharing a row share exactly this geometry) |
| `--button-padding` | `--space-1 --space-3` | button inner padding |
| `--button-bg` / `--button-fg` | surface-container-high / on-surface | resting fill on page surfaces |
| `--button-circle-size` | 40px | icon-only circular actions (panel header, media) |
| `--row-min-height` / `-compact` | 48 / 28 | boxed-list rows (relaxed / compact density; the compact one is 44 with its padding) |
| `--row-padding` | `--space-2 --space-3` | boxed-list row inset |
| `--list-radius` / `--list-separator` | `--radius-md` / `--outline-variant` | boxed-list card corner + hairlines |
| `--card-radius` / `--card-bg` / `--card-padding` | `--radius-md` / surface-container / `--space-4` | cards & tiles |
| `--entry-radius` / `--entry-min-height` | `--radius-sm` / 34px | entries, spins, dropdowns: as tall as the button beside them |
| `--field-bg` / `--field-bg-hover` / `--field-border` | tints of `--on-surface` / `--primary` | everything that holds a value, on any tier |
| `--control-list-width` / `-field-width` (`-wide`) / `-slider-width` / `-number-width` | 180 / 240 (400) / 240 / 72px | the controls of a settings row, so they line up down a page (L22) |
| `--button-small-height` / `--icon-button-size` | 28px / 32px | in-row actions / in-row icon tools |

**Nesting (concentric corners).** Two boxes are only stepped down a
notch when one is *physically inside* the other with padding (e.g. a
thumbnail in a card: card `--radius-md`, image `--radius-xs`/`sm`).
**Siblings stacked in a column share the same radius** — a hero card
and the button rows below it are siblings, so they match (see
`_power.scss`). Don't invent a step where there's no nesting.

**2. Frame / bar chrome → config-driven `--radius-widget` /
`--radius-window`.** These are the *only* runtime-tunable corners
(Settings → Theme → Sizing). They apply **exclusively** to the
window frame (`--radius-window`) and the bar pills
(`--radius-widget`, re-applied by the high-specificity `.ok-bar-widget`
rule). They must **never** appear inside a menu/widget — if you reach
for `--radius-widget` in a `04-components/*` or `03-primitives/*` rule
that isn't a bar pill, you've picked the wrong system; use the scale.

**Not a radius at all:** `general.screen_corner_radius` ("Corner
radius (px)" in Settings → General) only sizes the *screen-edge*
rounded-corner overlay mask (and only when `show_screen_corners` is
on). It has zero effect on any widget, button, or menu.

### Spacing scale (`01-tokens/_sizing.scss`)
Use `--space-N` for all padding and gaps — **never a raw `px` value**
(the one exception: a 1–2px hairline/sub-grid micro-inset, since no
token is finer than `--space-1` = 4px — see §15 L2). Component
*dimensions* — `min-width`/`min-height`/icon size — are not on this
scale and take a px value directly.

| Token | px | Use |
|---|---|---|
| `--space-1` | 4 | tightest inset (badge padding, row gap) |
| `--space-2` | 8 | compact padding (dense row, icon gap) |
| `--space-3` | 12 | moderate gap / inset |
| `--space-4` | 16 | default card padding (`≈ --padding-lg`) |
| `--space-5` | 24 | generous padding (`≈ --padding-xl`) |
| `--space-6` | 32 | section gap / outer margin |

### Sizing / padding / icons
- Padding scale: `--padding-sm` 4, `--padding-md` 8, `--padding-lg` 16,
  `--padding-xl` 24. Spacing always snaps to **4 / 8 / 12 / 16 / 24 /
  32 / 48**.
- Icon scale: `--icon-sm` 16, `--icon-md` 24, `--icon-lg` 32.

### Units (bytes and rates)
One convention for every number the user reads, through
`mshell_utils::units` — never a local `format!("{} GB", …)`:

- **Sizes** (memory, disks, drives, files, packages, images): IEC,
  1024-based — `B`, `KiB`, `MiB`, `GiB`, `TiB` (`units::bytes`,
  `units::kib` for `/proc` values). A "32 GB" stick reads `29.8 GiB`.
- **Rates** (network / disk throughput): SI, 1000-based — `B/s`,
  `kB/s`, `MB/s`, `GB/s` (`units::rate`); the bar pill's width-stable
  form is `units::rate_compact` (`4.2k`, same prefixes). Bit rates
  (speed test, link speed) stay SI too (`Mbit/s`).
- Precision: one decimal below 100 of a unit (`4.2 MiB`, `96.0 MiB`),
  whole from 100 up (`217 MiB`), plain bytes always whole (`512 B`).

### Density tiers
Density adapts to context (philosophy §4). Tune row/control padding,
not a magic height: keep the vertical rhythm legible without inflating
a results-heavy surface.

| Surface | Density |
|---|---|
| Launcher / clipboard | **medium** (compact rows, scannable; do not balloon list-item height — many results must stay visible) |
| Menus (QS, dashboards) | compact |
| Settings | relaxed |
| Notifications | comfortable |

### Motion (`01-tokens/_sizing.scss`)
Calm, responsive motion only (philosophy §5). CSS transitions use:
- Durations: `--motion-fast` 120ms (hover/state-layer),
  `--motion-medium` 200ms (selection/focus glow), `--motion-slow` 320ms
  (surface expand/reveal).
- Easing: `--ease-standard` (most), `--ease-decelerate` (enter/expand),
  `--ease-accelerate` (exit/collapse).

In Rust the same lengths are `mshell_common::motion::{FAST_MS, MEDIUM_MS,
SLOW_MS}` (a test keeps the two equal), plus `MENU_REVEAL_MS` for a menu and
`PAGE_MS` for a page of Settings. A literal number fails L21.

Always animate `background-color` / `color` / `border-color` / `opacity`
on state change — never a hard swap. Heavier choreography (staggered
list fade, shared-axis open) belongs in Rust `scoped_effects`, kept
minimal; the bar/menu must never bounce or feel playful.

### Fonts (`01-tokens/_font.scss`)
- **Hierarchy via size and colour, one step each** (philosophy §3): a
  row's **title** is `--on-surface`; its **subtitle / description** and
  its **metadata** (counts, hints) are one size down in `--text-muted`.
  Never dimmer than that: `--outline` is for lines and never for text.
  Weight is kept for the title of a surface, a section label and the row
  in use.
- **Size scale — use the token, never a raw `px`.** `--font-2xs` 11 /
  `--font-xs` 12 / `--font-sm` 14 / `--font-md` 16 / `--font-lg` 18 /
  `--font-xl` 26 / `--font-xxl` 32 / `--font-xxxl` 48. Caption/value/chip
  text in dense menus lives at `--font-2xs`/`--font-xs`; body at
  `--font-sm`/`md`. Bespoke hero display sizes (e.g. the clock hero) are
  the only place a literal px is acceptable.
- Bar pill text: **`--font-bar`** (single knob for every status pill —
  always use it for bar labels so they stay in step).
- Section labels in menus: `.ok-section` (`kit::Section`, §5): `--font-sm`,
  `font-weight: 600`, `--text-muted`, written as a sentence. No capitals, no
  letter-spacing, no class of its own per menu.
- Numeric readouts: `font-variant-numeric: tabular-nums` so digits
  don't jitter as values change.

---

## 2. Severity ladder (calm / warn / danger)

Any metric with thresholds (CPU, temp, battery, RAM) uses the same
three-step ladder. The Rust side computes the class name; SCSS owns
the colour — the Rust side never knows hex values.

```rust
fn severity_class(value: u32) -> &'static str {
    if value >= DANGER { "danger" } else if value >= WARN { "warn" } else { "calm" }
}
```

- **calm** → no override (inherits `--on-surface-variant`).
- **warn** → `var(--warning)` — amber; intentionally stable (not matugen-tinted) for instant recognition.
- **danger** → `var(--error-text)` for words and glyphs, `var(--error)` for a fill (a bar).
- **positive** → `var(--success)` — green; same stability guarantee as `--warning`.

`--warning` (#e0af68) and `--success` (#9ece6a) are declared in `_colors.scss` and are **wallpaper-independent** — matugen never re-declares these keys, so they survive every theme regeneration. This keeps status signals recognisable regardless of the current palette.

Thresholds are tuned high so the UI reads calm at idle (e.g. CPU
warn 70 / danger 90; temp warn 80 / danger 90; battery low 25 /
critical 10). Apply the class to the figure, its icon and its bar: the
number says it. A whole card takes a tint only when the user has to do
something about it (`.ok-note.warn` / `.danger`).

---

## 3. Active-state tinting

A bar pill or a dashboard tile that can be "live / connected / on" tints
its icon (and, on a tile, its name) with `--primary` when active. The Rust
side toggles a CSS class; SCSS paints it. Precedent: bar Bluetooth pill
adds `.connected` to its root → `.bluetooth-bar-widget.connected
image { color: var(--primary); }`; the dashboard's Connectivity tile adds
`.bt-connected` to the label → primary + `font-weight: 600`.

Rule: **active = primary tint, never a size change.** Inactive falls
through to default styling. In a menu's list the one in use is marked by
`kit::mark_active` (a wash and a check, §5), and a state worth a word is a
badge in the header or the row (`kit::set_badge`).

---

## 4. Bar pills

A bar pill is a thin status chip that lives in a bar slot. It must:

1. Root `gtk::Box` with classes
   `&["<name>-bar-widget", "ok-button-surface", "ok-bar-widget"]`,
   `set_hexpand: false`, `set_vexpand: false`.
2. Wrap the clickable content in an inner
   `gtk::Button { set_css_classes: &["ok-button-flat"], … }` with
   `set_hexpand: true` and `set_vexpand: true`, or a lone icon stands
   left of the middle (lint L28) — the
   bar's transparent-surface + 14%-primary-hover wash comes from
   `.ok-bar-widget` automatically (`_bar_widget.scss`). Do **not**
   paint your own pill background/outline.
3. Left-click → emit a `…Output::Clicked` (opens the widget's menu).
   Right-click → a `gtk::GestureClick` on `BUTTON_SECONDARY` that
   cycles a display mode or toggles a detail (e.g. CPU pill toggles
   RAM%, Audio pill cycles Both/Out/In). Right-click is **ephemeral
   in-memory state**, not persisted.
4. Multi-metric clusters carry the `severity_class` on the inner
   cluster Box (so label + icon tint together), not the outer pill.
5. State classes on the root (`active`, `connected`, `error`, …) are
   toggled one at a time — `#[watch] set_class_active: ("active", cond)`
   or `set_state_classes` — never by a `#[watch] set_css_classes`, which
   would drop the `.bar-pill-std` class `bar.rs` adds (lint L13).
6. Tooltip = at-a-glance summary + the interaction hints
   ("Click: open …  ·  Right-click: …").
7. Icons are symbolic (`*-symbolic`). Volume/mic/bluetooth/battery
   pick the icon by level/state via the `mshell_utils` helpers.

Settling on whether a pill *opens a menu*: if yes it's registered as
a **Menu** in Settings (see §8), not a bar-only Pill.

---

## 5. Menus (layer-shell, anchored to the bar)

Menus are `MenuType` surfaces in the frame's menu stack — they open
**contiguous with the bar**, never as a free-floating `gtk::Popover`.
(If you find a Popover inside a bar widget, that's legacy — convert
it to a menu.)

### The menu skeleton
Every menu and every plugin panel is the same thing with other words in it:

```
[icon]  Title                    badge  (tools) (⟳) (⚙) (switch)
        what it is about right now
( tab | tab | tab )
Section
┌ card: rows, or a graph, or a form ┐
[ tile ] [ tile ] [ tile ]
hint
```

The parts are in `menus/kit.rs`, their look in `03-primitives/_menu_kit.scss`.
A menu picks parts and fills in words; its own file in `04-components` only
styles what no other menu has (a graph, a cover, a dial).

| Part | For |
|---|---|
| `kit::Header` (`view!`), `PanelHeader` (code) | the top, on the panel and not in a card. The title is `MenuWidget::display_name()`, so the menu and Settings use one name. The slots have a fixed order: the same action is in the same place everywhere |
| `kit::Tabs`, `Segmented` | views of one menu, as wide as the menu |
| `kit::Section` | the name of a card, a sentence and not capitals |
| `kit::LIST` / `kit::list()` | the one flat card of rows. Never a card in a card |
| `kit::Row`, `kit::row_button`, `kit::mark_active` | icon, title, detail, value. The row is the button. The one in use has a wash **and** a check |
| `kit::more` | "⋯": what is done rarely |
| `.ok-card` | a card that is not a list: a graph, a form, a question |
| `kit::tile`, `kit::tile_with_value` | equal choices side by side |
| `kit::key_cursor` | a stop of the menu's own keyboard walk: filled with the accent while the keys stand on it (§13.9) |
| `kit::Note` | nothing here yet, or a line of advice (`.warn`, `.danger`) |
| `.ok-hint` | keys and small print under the last block: "Enter apply · Space random". Never keycaps, they look like buttons |
| `kit::reveal` | a part that opens; closed it takes no gap. An empty list hides its scroller too (`mark_menu_list` sees to it) |

- **One rhythm**: `kit::GAP` (12) between blocks, `kit::TILE_GAP` (8) between
  equal things side by side. The menu gives the outer inset, a menu's root has
  none.
- **Say it once**: what the header says is not repeated in a row, and a tab is
  not followed by a section of the same name. The clock menu says the date in
  one place; the agenda under it says "Today".
- **Another menu's subject is one row** that opens that menu: the weather in the
  clock menu (`weather/summary.rs`), not a small copy of the Weather menu.
- **Set once, then in the way**: how a wallpaper is fitted and coloured stands
  behind one row that says how it is set ("Cover · no filter"). What is moved by
  the day stays in view: the brightness of the wallpaper has its slider at the
  top. When in doubt, look into the profile: a value that is not the default is
  in use.
- **A strip opens on the one in use** (`place_when_laid_out`): a choice that is
  scrolled out of sight reads as no choice. The one in use has a frame **and** a
  check, a picture as well as a colour scheme. The strip ends at the edge of the
  cards; what is cut off there says that it goes on, so it needs no shadow.
- **A menu stays short**: the first view holds what is worth a glance, the rest
  has a tab (the CPU dashboard keeps cores, GPU and fan on "Hardware").
- **Figures** are `.numeric` (tabular) in the interface font. The fixed-width
  face, `--font-family-monospace`, is for text that is read letter by letter:
  code, a path, a version, a key.
- **A label that may be cut** (`ellipsize`) has no `letter-spacing`: GTK leaves
  it out of the measure, and the word loses its end in a box that fits it
  ("Hotsp…").

**Plugin panels** name roles (`plugin-card`, `plugin-row`, `plugin-tile`), never
a look. `mshell-plugin-ui/src/kit.rs` maps the roles onto the classes above, so
an old plugin follows the design without a rebuild. A class it does not know is
the plugin's own and stays.

### Widths
Three (`width::{NARROW, NORMAL, WIDE}` in the config schema), so menus opened
one after the other keep their edges:

| Width | For |
|---|---|
| 420 | a few short rows or tiles |
| 540 | the usual one |
| 720 | two columns, long lines, a timeline |

Large panels (launcher, mdash, wallpaper, the wizard) have their own. The user
can change each width in Settings. Content that does not fit makes GTK widen the
menu; the log then names the part (`menu content is wider than the menu`), and
the part is fixed, not the width.

### A walk through pages (the setup wizard)
`menu_widgets/wizard/` asks for several things in a row. It is a menu like the
others (`kit::Header`, sections, one card per group) with these rules on top:

- **A page is a subject, not a question.** Two or three cards that belong
  together share a page; a page with one switch is a row of another page. What
  the machine has no hardware for is not shown.
- **It opens on what is in force** and writes only what differs. Walking to the
  end without a touch changes no file.
- **A pick is seen at once and saved at the end** (`ConfigManager::preview`,
  `keep_preview`, `end_preview`). Cancel takes all of it back. What rebuilds the
  surface it stands on (another profile) waits until the last page was seen.
- The header says where one is ("2 of 6"). The footer stays in place while the
  page scrolls: Cancel at the left, Back and Next at the right. Next is the one
  solid accent and has the keys, so Enter walks through.
- The last page lists what changed, old → new; a row leads back to its page.

### Several menu widgets on one surface (the dashboard)
A menu needs no class to look right: the kit does that. `quick-settings-menu`
on a menu's `css_class` (`menus/menu.rs`) is for a host that shows several menu
widgets as tiles, like mdash: it gives each of them its card. A menu with one
widget of its own doesn't need it.

### The revealer-row pattern (a row that opens)
A row that expands to its options is
`common_widgets/revealer_row/revealer_row.rs`:

- **icon button** (left): an action, or only the row's sign.
- **content** (middle): a label (`RevealerRowLabelModel`, in the look of
  `.ok-row-title`) or a slider+% (`RevealerRowSliderModel`).
- **chevron** (right): opens a `gtk::Revealer` with the options, in the row's
  own card.

Screenshot, Screen Record and Network use it. **When asked for "rows that open
to show details", reuse these components — don't rebuild the row.** What is
always wanted is not hidden behind one: the Audio menu lists its devices
openly.

### Device / list rows
- A row is a button in the card (`kit::row_button`); hover is the usual wash.
- The **active** entry has a wash and a trailing `object-select-symbolic` check
  (`kit::mark_active`). Clicking a row makes it the active one.

### Boxed-lists (the Adwaita grouped-row standard)
A set of *related* rows (form rows, switch rows, device lists, revealer
details) is grouped in **one** card, not floated as N separate cards —
the Adwaita `.boxed-list`. Shared primitive:
`03-primitives/_boxed_list.scss`, class **`.ok-boxed-list`** on the row
container (a `gtk::ListBox` or vertical `gtk::Box` whose direct
children are the rows):

- The container is one `--card-bg` card at `--list-radius` (12).
- Rows inside are **square-cornered**, separated by 1px
  `--list-separator` hairlines; the first/last row inherit the card's
  top/bottom corners automatically (`:first-child`/`:last-child`).
- Row anatomy = Adwaita ActionRow: title `--on-surface`, dim
  subtitle `--text-muted`, control trailing,
  `--row-min-height` 48 (Settings, relaxed) or `.compact` 44 (menus: 28 and the
  padding).
- In a menu the name of a row and its value are `--font-md` (`.ok-row-title`,
  `.ok-row-value`), the second line is `--font-sm` (`.ok-row-detail`), in every
  menu alike. Only a dense table keeps a smaller column (the versions in System
  Update).
- Hover keeps the canonical wash (`wash(hover)`); the one in use has the
  same wash at rest, a SemiBold title and a check glyph (above).

**A settings page uses its relaxed twin, and every row comes from
`mshell-settings/src/row.rs`** (L19: the `action-row` class stands nowhere
else):

| Part | For |
|---|---|
| `#[template] Row { … }` in a `view!` | one setting: `title`, `desc`, optional `icon`, then the control. `text` takes a third line (chips) |
| `row::with(title, desc, &control)` | the same in code; `row::tagged(…)` when it marks a setting |
| `row::item(icon, name, status)` | a device, a network, a folder; append its buttons |
| `#[template] Note`, `row::empty("…")` | a line that is only text; a list that has nothing yet |
| `row::slider(lo, hi, step)` | a slider for a row |
| `row::bare()` / `row::stacked()` | a row that lays out several controls itself |
| `row::card()` | the card around rows built in code |

**Every** setting sits in such a card, a lone one too. The name of the setting
is the title, one short sentence on what it does is the description; never one
long dim sentence that hides the name. Controls take `set_valign:
gtk::Align::Center`, or they stretch with the row. They don't take a width: a
list, a text field, a slider and a number are as wide as `--control-*` says.
A field for something short (a time, a code) has the class `short` and its
length in characters; one for something long (a pattern, a command) is `wide`.

Use it whenever rows form a related group; a free-form tile is not a
boxed-list. Rows already *inside* a card (a revealer-row's
revealed device list, a menu tile's body) keep the flat device-row
treatment — a card-in-card is wrong. Don't hand-roll separators or
per-row card chrome.

### Scrollable lists & footers (the "dark band" rule)
A `gtk::ListBox` inside a `gtk::ScrolledWindow` (ufw rules, podman
rows, …) has TWO traps. Both must be handled or a short list paints a
dark block of slack between the last card and the footer:

- **Keep the list + its scroller transparent.** A bare `GtkListBox`
  paints the theme's default opaque `list` / view background. Any
  reserved scroll height the rows don't fill then reads as a dark band.
  Always add `.<name>-list, .<name>-menu scrolledwindow {
  background-color: transparent; }` so slack reads as the panel
  surface. The rows lie in their one card (`kit::LIST`).
- **Size to content, don't reserve a floor.** `set_min_content_height:
  0` + `set_propagate_natural_height: true` + a `set_max_content_height`
  cap. The list then ends right after the last row (`kit::GAP` before the
  next block) and only scrolls once it passes the max. A fixed
  `min_content_height` (180/240/…) reserves empty height = the band.
  `mark_menu_list` also hides the scroller of an empty (hidden) list. A
  scroller that is a page behind the menu's own tabs is marked with
  `mark_menu_page`: only the tabs show and hide it.
- **A menu's main list follows the menu's height.** Mark the list
  scroller from the widget's `init` with
  `list_fit::mark_menu_list(&sw, <built-in cap>)`; never cap it at the
  menu's height yourself. The menu's outer scroller is capped at the
  configured height and GTK squeezes the list (a tiny
  `min_content_height`), so the header/tabs/footer stay put and only the
  list scrolls; the built-in cap only applies when no height is set, or
  when the list is embedded in a host (Control Center, mdash). Don't
  give a menu list a large `min_content_height`: the outer scroller then
  has to scroll and the header scrolls away.
- **Footer is its own region.** Buttons and hints under a list are the
  next block of the menu (`kit::GAP` below it), never inside the scroller —
  so the list visibly ends and the footer reads as separate. Refresh is in
  the header.

### Buttons that toggle their own label
If a button swaps its label between states (`Apply` ⇄ `Active`,
`Connect` ⇄ `Connected`), pin a fixed `min-width` (CSS class) so it
doesn't reflow when the text length changes — otherwise a column of
them ends up ragged.

### Read / unread markers
Bar status that has a "new vs. seen" distinction (notifications) uses a
three-state corner dot via `gtk::Overlay`, not just an icon swap:
unread → solid `--error` dot; seen-history → small dim
`--on-surface-variant` dot; empty → no dot. Track `total` vs an
acknowledged `seen` count (bump `seen = total` when the user opens the
surface). See `bars/bar_widgets/notifications.rs`.

### Reorderable rows (the drag-to-reorder standard)
Any list the user can reorder (bar-widget sections, menu-widget lists,
quick-actions, control-center tiles) follows ONE pattern — use
`mshell-settings/src/reorder_dnd.rs`, don't hand-roll DnD per list:

- **Grip handle, always present.** A leading `list-drag-handle-symbolic`
  ≡ icon with class `.reorder-grip`. The gesture binds to the grip, so
  it needs a real hit area: `.reorder-grip` is **≥28×28 px** with a
  `cursor: grab`. A bare symbolic icon (~16 px) is too small to grab —
  pad it, don't ship the raw icon.
- **Gesture, not GTK DnD.** Use a `gtk::GestureDrag` (primary button,
  Capture phase). **Do not use `GtkDragSource`/`GtkDropTarget` for rows
  inside a `GtkListBox`** — the ListBox swallows DnD motion/drop before
  the row sees it, so the drag starts but never lands. (Plain
  `gtk::Box`-hosted rows don't have this problem, but use the gesture
  everywhere for consistency.)
- **Threshold is a fixed pixel step, never the row's own height.** Rows
  with an expanded inline config area are tall; dividing travel by row
  height rounds every normal drag to zero "and nothing moves". Use a
  constant (`STEP_PX`, 32) so one step ≈ one position regardless of row
  height.
- **Visible feedback on `drag-begin`.** Add `.dragging` (a **global**
  rule: `opacity: 0.4`) to the row root so the grabbed row dims
  immediately — feedback within a frame (§13.4), not only on release.
- **Keyboard stays.** The ↑/↓ (and remove) buttons remain for
  keyboard/accessibility (§13.8) — drag is additive, never the only way.
- **Apply through the existing path.** The gesture only reports a signed
  delta; the owning list turns it into one move and clamps to its
  length (bar rewrites config directly; relm4 lists use a `Reorder`
  input → `FactoryVecDeque::move_to`).

### Positioning (multi-monitor, scale, overflow)
Menus open **contiguous with the bar pill that owns them** and must
behave under real multi-head setups:

- **Same output as the pill.** A menu opens on the monitor whose bar was
  clicked / targeted by IPC — never always on the primary.
- **Slide direction follows the bar edge.** Top bar → menu slides *down*;
  bottom bar → *up*; a vertical edge slides inward. The revealer
  transition is chosen from the bar position, not hardcoded.
- **Fractional scale aware.** Sizes come from §1 tokens (logical px); never
  bake a device-pixel size. Verify at 1.0, 1.25, 1.5, 2.0.
- **Edge overflow clamps, never clips.** A menu taller/wider than the
  output is capped to the work area and scrolls internally (§5 scrollable
  lists), staying fully on-screen — it does not run under the screen edge.
- **One menu at a time** per frame; opening another closes the previous
  (the stack is single-occupant).

---

## 6. Bar → menu wiring checklist

Adding a pill that opens its own menu touches these, in order. Miss
one and it silently routes to the wrong menu or doesn't build.

1. **`bars/bar_widgets/<name>.rs`** — pill emits `…Output::Clicked`.
2. **`bars/bar.rs`** — `BarOutput::<Name>Clicked` variant + dispatch
   `.forward(sender.output_sender(), |msg| …)` (not `.detach()`).
3. **`menus/menu.rs`** — `MenuType::<Name>` variant + a match arm
   that sets `css_class` and pushes the widgets / minimum_width /
   maximum_height effects from `config.menus().<name>_menu()`.
4. **`menus/menu_widgets/<name>/…`** — the menu content component
   (+ `mod.rs`, + `menu_widgets/mod.rs` entry).
5. **`menus/builder.rs`** — `MenuWidget::<Name>` → build the widget.
6. **`mshell-config/.../menu_widgets.rs`** — `MenuWidget::<Name>`
   enum variant + `display_name()` + `all_defaults()`.
7. **`mshell-config/.../config.rs`** — `<name>_menu: Menu` field on
   `Menus` with `#[serde(default = "default_<name>_menu")]` + the
   default fn + an entry in `Default for Menus`.
8. **`frame.rs`** — `<NAME>_MENU` const, `Controller<MenuModel>`
   field, `Toggle<Name>Menu` FrameInput, `build_menu(…)` call,
   struct-init entry, the toggle handler, `add_to_stack(…)` with the
   position read from config, and the
   `BarOutput::<Name>Clicked => FrameInput::Toggle<Name>Menu` map.
9. **`mshell-core/.../relm_app.rs`** — `Toggle<Name>Menu(Option<String>)`
   ShellInput + handler that emits `FrameInput::Toggle<Name>Menu`.
10. **`mshell-core/.../ipc.rs`** — `IPCCommand::<Name>` + dispatch +
    the `async fn <name>` interface method.
11. **`mshellctl/.../subcommands/menu.rs`** — `MenuCommands::<Name>`
    + `bus_command("<Name>")`.

Use bluetooth / cpu_dashboard / audio_dashboard as the reference
implementation — copy that shape exactly.

---

## 7. Dashboard & container layout

The dashboard is a `Container` tree (`menu_widgets/container.rs`,
config `ContainerConfig`). Layout flags:

- **`homogeneous: true`** on a horizontal container → children get
  identical widths regardless of natural content. Use it on any
  multi-column body so columns are symmetric.
- **`fill: true`** → the **last** child stretches to claim the
  container's remaining space; children above keep natural sizes and
  stack from the top. Use it on each column so the bottom anchor card
  fills down to a shared bottom edge.

**The two-column dashboard rule:** equal width (`homogeneous` on the
horizontal parent) + equal length (`fill` on each vertical column, so
each column's bottom card — Weather left, MediaPlayer right — grows to
the same bottom edge). The "anchor" card (the big visual one: weather,
media) goes **last** in its column; quiet status tiles stack above.

**mdash** (`menu_widgets/mdash/`) is the tabbed dashboard, built from its own
cards (`card.rs`). Its rules:

- The header's chips (`strip.rs`) are for what wants something from the user,
  the most pressing first, at most three. A healthy value never gets a chip:
  the bar shows it.
- A fact stands on one tab. What a slider or the System tab has gets no tile
  on Controls; what the header has is no tool.
- A tile that can do nothing here (no device, no service, no command) is left
  out (`dash_layout::can_act`), here and in the Control Center (§22).
- The accent on the Today card marks now and next, nothing else. What is over
  folds into one quiet line.
- Whether the AI plans last is said by `agents/verdict.rs`, here and in the
  AI Agents menu. A limit is coloured by its forecast, not by how full it is,
  and has a word for it (`limits::state_word`): colour alone says nothing to
  somebody who does not see it.
- A launcher grid has its kinds as named rows, each of them full.
- A menu without a typing field that listens to keys marks its own root for
  the focus (`autofocus::mark`), or the keys reach nobody.

**Always-on readouts vs alerts:** a persistent metric (e.g. CPU temp)
is always visible with severity wording that escalates ("CPU
temperature 52°C" → "CPU running hot (85°C)"). Don't hide a readout
the user asked to always see behind a threshold — only true *alerts*
(notifications, low battery) are conditionally shown.

---

## 8. Settings registration

### 8a. Movable surfaces (pills & menus)
A new *surface* must appear in Settings → so the user can move/resize
it. Two kinds, mutually exclusive:

- **Opens a menu** → `WidgetEntry::Menu` + a `MenuKind` variant.
  Add the variant to `widget_menu_settings.rs` (`MenuKind` enum,
  `display_name`, `all()`, and **all 12 dispatch match arms**:
  read/tracked/write × position/min_width/max_height + read/tracked/
  write widgets) and a `WidgetEntry::Menu { … }` row in `settings.rs`.
- **Bar-only pill, no menu** → `WidgetEntry::Pill` + a `BarPillKind`
  variant with a `display_name` + a `description`.

Never register the same surface as both. When a former bar-only pill
gains a menu, move it from Pill → Menu and delete the dead
`BarPillKind` variant.

### 8b. Settings *pages* (a new sidebar entry)
A page is a section in the Settings window itself (Idle, Power,
Tiling Layout, …) — distinct from §8a, which registers a *bar/menu
surface* for placement. A page is a standard relm4 component
(`#[relm4::component(pub)] impl Component`) with a `…-page` root box;
**copy `idle_settings.rs` for the shape** — same tokens (§1), a
`settings-hero` header, `.ok-button-primary` actions.

Wiring, all in `mshell-settings/src`:

1. **`lib.rs`** — `mod <page>_settings;`, and its `use` in `settings.rs`.
2. **`settings/sidebar.rs`** — a `Page { route, icon, label }` row in
   `SIDEBAR`, in the right group, with an icon no other row has. Title and
   icon of the page's hero follow it.
3. **`settings/pages.rs`** — the route in `build_top_page`; the page is built
   when it is first opened.
4. **`settings/search.rs`** — `PAGE_KEYWORDS` under the lowercased label, and
   `SEARCH_ALIASES` for other names of the page. The label itself is found
   without either.
5. **`build.rs`** — a row in `PAGES`, if the page gets "N changed" and
   Defaults.

A subject that fills more than about one screen becomes a **group**: a second
sidebar with a page for each part (Theme, Dictation). `settings/sub_group.rs`
builds it from a `Group { route, title, pages, … }`; its routes are
`<group>/<page>`, for `open_settings_at_section` too. Names that say little
alone ("General", "Files") set `qualified`, and the search shows them as
"Dictation › Files". Pages that show what is not in the shell's own settings
give `outside`, a number that changes with it, so that they are built anew.

**Where the data lives — pick the right backend:**

- **Shell-owned setting** (a `mshell-config` YAML-profile field) → read
  and write through the **`config_manager()` reactive store**; the live
  profile updates and every surface re-reads. This is the default
  (`idle_settings`, animations, …).
- **Compositor-owned setting** (a margo `.conf` directive) → mshell
  **cannot** reach margo's config through the store; they are separate
  worlds (§9, CLAUDE.md). The page instead **writes a managed fragment**
  `~/.config/margo/<name>.conf`, ensures the user's `config.conf`
  `source`s it (append-once, whitespace-tolerant check), then runs
  **`mctl reload`**. margo seeds itself from the fragment on (re)start.
  Reference: the Tiling Layout page (`tag_layout_settings.rs` →
  `taglayouts.conf`); same shape as the plugin-binds and Keybinds-editor
  fragments. Caveat: mshell runs under `systemd --user` and does **not**
  inherit shell-rc env — `mctl` lives in `/usr/bin` so it still resolves,
  but any env-dependent shell-out from a page must set its env explicitly.

**Settings-page layout standard.** Every page is built from the same
vertical vocabulary, top to bottom — reuse these, don't invent per-page
chrome:

| Region | Shape |
|---|---|
| **Hero** | `settings-hero` header — icon + SemiBold title + dim subtitle. One per page, at the top. |
| **Section** | A labelled group: a `label-large-bold` label over a card of rows (`row.rs`, §5). Group related rows; don't free-float controls. |
| **Form row** | Label left (`--on-surface`), control right, baseline-aligned. A dim helper line under it when needed (`--on-surface-variant`). |
| **Switch row** | Form row whose control is a `gtk::Switch`. Title + optional helper left, switch right-aligned, vertically centered. |
| **Reorder row** | The §5 reorderable-row standard (grip + ↑/↓). |
| **Danger zone** | Destructive actions (reset, delete profile) in their own section at the **bottom**, visually separated; buttons use the danger ladder (§2), and irreversible ones confirm first. |
| **Action / footer bar** | Page-level Apply/Save/Reset as `.ok-button-primary` in a trailing row, not scattered inline. Prefer live-apply (write through the store) over an explicit Save where possible. |

Relaxed density (§1). Copy `idle_settings.rs` for the hero + section
shape; copy a Net/BT page for form/switch rows.

---

## 9. Config schema conventions

- Every **new** field on an existing config struct gets
  `#[serde(default)]` (or `#[serde(default = "fn")]`) so older saved
  YAML profiles still parse. **Critical caveat:** `#[serde(default)]`
  defaults a *missing* field to its type default (e.g. `bool` →
  `false`), **not** to the value in the struct's `Default` impl. So a
  user with a saved profile won't pick up a new flag's intended value
  by changing the Rust `Default` alone — their YAML must be migrated
  (add the key) or the block removed to fall back to defaults.
- Both `margo-config` (compositor) and `mshell-config` (shell) export
  types named `Config`/`Menu`/`Position` — verify the import path.

**Versioned migration (when a serde default is the wrong answer).** A
`#[serde(default)]` only protects *parsing*; it can't give an existing
user the *intended* value of a new field (see the caveat above) or
rename/reshape an existing one. When the correct value isn't the type
default, treat it as a migration, not a default:

1. Add the field with `#[serde(default = "fn")]` returning the intended
   value, so fresh installs and missing keys both land on it.
2. If the desired value differs from the type default for *existing*
   profiles (e.g. a new `bool` that should be `true`), run a one-shot
   migration on load that fills the key when absent and rewrites the
   profile — don't rely on the `Default` impl reaching saved YAML.
3. For a rename/reshape, read the old key, write the new one, drop the
   old — keep the old alias readable for one release.
4. **Write the round-trip test:** an old-shape fixture YAML parses, the
   migration applies, and re-serialising yields the new shape with the
   intended values. A field added without this test is a latent
   "works-on-my-fresh-config" bug.

**Where this lives (shell profiles).** `mshell-config/src/migration.rs` owns
the machinery: `CONFIG_VERSION`, a stepped `migrate_yaml` (load pre-pass that
rewrites an older profile up to current, once), and `stamp_version` (save
pins the version). `config_version` is a **file-format meta key**, not a
`Config` field — serde ignores the extra key on read, so the reactive
`Store`/`Patch` derives on `Config` stay untouched. A new migration = bump
`CONFIG_VERSION`, add an `apply_step` arm, add a round-trip test (the steps
above, mechanised). The compositor `.conf` has no analogue (it is parsed, not
serde-round-tripped); see §9 of `docs/config-conventions.md` for that side.

---

## 10. IPC verb convention

`mshellctl menu <name>` toggles a menu; the verb name matches the
`IPCCommand`/`MenuType` name where possible (kebab-case on the CLI,
PascalCase on the bus: `mshellctl menu cpu-dashboard` →
`ShellProxy::cpu_dashboard()` → `CpuDashboard`).

A new verb touches three places: the `#[interface]` method on `IPCService`
(`mshell-core/src/ipc.rs`), the matching declaration in the shared
`#[zbus::proxy]` trait (`mshell-crates/mshell-ipc`), and the CLI. The
`proxy_matches_server_interface` test fails if the first two drift. Methods
return `zbus::fdo::Result`: validate arguments in the bus method and reject
unknown verbs / missing files with `InvalidArgs` (never fall back silently) so
`mshellctl` exits non-zero.

---

## 11. Build / SCSS / verify loop

- **SCSS is baked at compile time** (`mshell-style/build.rs` →
  `include_str!`). Editing `.scss` requires a **recompile + restart**
  of mshell to show — it is *not* hot-loaded.
- Build & install the shell:
  ```bash
  cargo build --release -p mshell && sudo install -m755 target/release/mshell /usr/bin/mshell
  systemctl --user restart mshell
  ```
  (or `./install.sh`, which builds and installs the pushed HEAD).
- **Verify before claiming done:** after restart, confirm mshell is
  healthy with *instantaneous* CPU (`top -bn2 -d 1 -p $(pgrep -x
  mshell)` — the second sample; `ps`'s %CPU is a cumulative average
  and reads high right after a heavy startup, which is **not** a
  hang). Then open the surface (`mshellctl menu <name>`, toggle
  twice) and check `journalctl --user-unit mshell` for panics. For
  layout/visual changes, screenshot it (`grim` + crop with
  `magick`) and actually look — config in the user's saved profile
  can silently override code defaults (see §9).

---

## 12. Panel archetype (spacious surfaces)

Most menus are *compact* status surfaces (§5). A **panel** is the
roomier sibling — a self-contained, app-like surface you scan and
search rather than glance at: clipboard history, and any future
"browse + filter a list" surface. It is still a layer-shell menu
anchored to the bar (§5 holds — never a free-floating popover);
"panel" is its *visual* self-containment (own header, generous
padding, soft elevation), not a detached window.

Everything in §0–§11 still applies — same tokens, same spacing /
radius / motion scales (§1), same severity (§2), same active-tint rule
(§3). This section only adds the patterns a panel layers on top.

### Panel surface
- Background: `--surface` — the panel reads as one calm tonal sheet.
  Never pure black, never a hardcoded hex (§1).
- Outer radius: `--radius-lg` (15), the menu/panel-surface corner (§1).
- Padding: the 16 every menu gives its content (`menus/menu.rs`).
- Elevation: one soft, wide, low-opacity shadow ("hovering surface").
  Never a hard drop shadow, glow, or neumorphism (§0, §14).
- Depth *inside* the panel is tonal, not bordered (§0.1 / §1):
  `--surface` (panel) → `--card-bg` (cards); hover and selection are washes
  on top, not another tier.

### Header region
A panel opens with a real header, not just a section label:

```
[icon]  Clipboard History                    ( ⌫ )  ( ⚙ )
 leading   SemiBold title (hexpand)            circular actions
```

- **Title**: SemiBold (`font-weight: 600`), `--on-surface`, `--font-lg` (18):
  one step over the rows (`--font-md`), *not* a display banner.
- **Leading icon**: symbolic, outline family, same stroke as the rest
  (§0.6) — never a filled glyph.
- **Action buttons** (trailing): icon-only, **perfect circle**
  (`--radius-pill`, equal padding, `--button-circle-size` ≥40×40 —
  §0.9 target), resting
  transparent, hover = the canonical 14% primary state-layer (§4/§5).
  Never a naked floating icon, never raised button chrome.
- **Reuse the widget, don't rebuild it** (L23). In a `view!` it is
  `kit::Header`; in code it is `PanelHeader::new(icon, title)`
  (`menu_widgets/panel_header.rs`) with `.subtitle()`, `.meta()`,
  `.action(icon, name, on_click)` and `.refresh(name, on_click)`, always with an
  accessible name; put `header.root()` at the top of the panel.
  Title = the menu's `MenuWidget::display_name()`, so the header and
  Settings → Menus agree. The `MenuWidget::PanelHeader { title }` config
  widget is built on it: leading glyph + title + a live date as metadata
  + the ⚙ gear. Drop it at the top of any panel's widget list (the
  dashboard does — in place of its old Clock hero). The action buttons
  are `all: unset`, so `.panel-action-btn` restores the focus ring
  (inset 2px `--primary` on `:focus-visible`).
  The gear calls `open_settings()` with **no** CloseMenu emit — the
  frame's `toggle_menu` already hides the panel, so a CloseMenu after
  would slam Settings shut.

### Segmented control
A single unified capsule that switches between list categories
(clipboard: All · Text · Images · Favorites) — it must read as **one
track**, not N separate buttons, and it is as wide as the menu.

- **Track**: `--radius-pill` (999) capsule with a `--surface-container-low`
  fill and `--space-1` (4) inset around the segments. That fill
  collapses into `--surface` on palettes where the two tiers coincide
  (the Margo baseline does — both `#282A36`), so the capsule also carries
  a `--outline-variant` hairline (`--border-width`) to read as one unit
  on any palette. This is the §1-sanctioned "border when adjacent tiers
  are too close" case. The 4px inset keeps the active fill clear of the
  ring.
- **Active segment**: chosen the way everything is chosen (`choice-selected`:
  a tint and a hairline, `--on-surface` text); a pill, like the track it sits
  in.
  A calm selection, **not** a `--primary` flood (controlled saturation, no
  neon) and **not** the §3 live-state icon tint (that's for
  "connected / on"; a segmented choice is a *selection*).
- **Inactive segments**: transparent, `--on-surface-variant` text;
  hover = 14% primary wash.
- **No font-weight bump between states** — a weight change reflows the
  segment widths and makes the strip twitch on switch. Carry state on
  fill + colour only.
- Border: the capsule's `--outline-variant` hairline (above) is the
  *only* resting outline a panel carries — the segments themselves never
  get borders; inactive vs. active is fill + colour alone.
- **Focus**: the shared ring (§13.8).
- **`gtk::StackSwitcher`** is the same control built by GTK and wears the
  same look (its active button is `:checked`); nothing to add.
- **Reuse it**: `common_widgets::segmented::Segmented` (or, in a
  `view!` with `#[watch]`, `TRACK_CLASS` + `segment_classes`). Never a
  per-menu copy of the track SCSS.

### Search
- **In a menu**: `.menu-search` (`03-primitives/_entries.scss`): a calm entry
  with `--entry-radius` and a quiet tonal fill, the focus ring its only border.
  A `gtk::SearchEntry`, so every search has the same glass and the same clear
  button (the clipboard's is a `gtk::Entry`: Esc empties it first). Never with
  `.ok-entry` beside it, which makes it taller. All menus use it (lint L27).
- **The launcher's** is the one pill (`--radius-pill`, 44 high): there the query
  is the surface's whole purpose, and it lights up while it holds the focus.
- Icon and placeholder are `--text-muted`: low-emphasis, never unreadably faint.

### The launcher
The one menu that is a search field first. It has no header, the capsule is its
title. Below it: the categories (`Segmented`), one card of results, and one
`.ok-hint` line with the count, Enter and Tab. Every other key is a row of the
Help tab.

- A row is a `kit::Row` in `button.launcher-row`. Its end holds, in this order,
  the ★ of a pinned one, the source, and the digit that opens it with Ctrl. The
  digit keeps its place where there is none, so the column stands still.
- The source is named only in a mixed list, and never for an app.
- The selected row is one fill (`wash(selected)`), without a frame or a bar.
  Matched letters are bold, and in the accent only where that reads: not on the
  selected row.
- The card is as tall as its rows. Nothing found is a line on the panel, without
  a card.
- `DynamicBox` wraps each row in a revealer, so the rows are not the card's
  children: they take the look of a card's row from the mixin `list-row`, which
  the kit uses too.

### Content rows (the clipboard)
Rows of somebody's own content — a copied text, a picture — are lighter than a
list card:

- At rest no fill, `--card-radius`; hover is the canonical 14% wash.
- **Selected** (the keyboard cursor) is a stronger wash (`wash(press)`), never
  another surface tier.
- The copied text is the content: `--font-md`, `--on-surface`. What stands
  around it (time, type, pin, trash) is smaller and muted; pin and trash show
  on hover and on the selected row.
- **Density still wins.** Clipboard is **medium** density (§1) — many
  rows must stay on screen. Do *not* inflate rows to a fixed 64–72px;
  a panel's roominess lives in its header / search / padding, not in
  ballooned list items.

### A history (notifications, the clipboard)
What came in over time is cut into days, newest first: Today, Yesterday, This
week, Earlier (`menus/day.rs`). The section names the day, so a row under it says
only the time.

- A notification is a line in the card of its day: small icon, program and time,
  summary, body. A critical one keeps its mark in the history too, as an icon and
  not by colour alone. "×" shows on hover and on the row the keys stand on.
- "Copy code" is offered only when a word for "code" stands near the number
  (`mshell_common::otp`): a year, a pull request and a song title have four
  digits too.
- A search folds case and Turkish letters (`mshell_text`): `ayse` finds "Ayşe".

### Emotional tone
A panel should feel **composed, intentional, fast, readable,
cohesive** — never playful, flashy, "riced", toy-like, or
gamer-themed. (This is §0 + §14 restated for the archetype.) Accent
shows up only on the live / selected / active element, never as
decoration.

**Reference implementation:** the clipboard menu
(`menu_widgets/clipboard/`, `04-components/_clipboard.scss`) and the
dashboard, whose header is the reusable `MenuWidget::PanelHeader`
(`menu_widgets/panel_header.rs`, `03-primitives/_menu_kit.scss`).

---

## 13. Interaction philosophy (how the system should *feel*)

§0–§12 define how Margo *looks*; this section defines how it should
*behave in the user's mind*. Tokens and components are the "how"; this is
the "why" — and it is **binding intent**, checkable in review. When a
component rule and a principle here conflict, the component rule is the
one that's wrong.

Margo's benchmark is not "more components". It is the quiet competence of
GNOME HIG + Material 3, whose real strength is not how they look but that
**they do not tax the user's attention.** Margo is designed to be *used*,
for hours, not admired for a screenshot.

**Precedence (resolve tensions in this order):**

1. **Clarity of feedback** — the user must always know what just happened.
2. **Calm** — never raise visual intensity to win attention.
3. **Continuity** — preserve the user's place and orientation.
4. **Polish** — refinement comes last; it never costs the three above.

A "smoother" animation that delays feedback (1) or breaks calm (2) is a
regression, not an improvement.

### 13.1 Cognitive load

Margo prioritises sustained focus and low mental overhead: minimise the
interpretation an interface demands. The user should rarely have to ask
*where do I look? · what changed? · which element is active? · is this
interactive? · why is this moving? · why is this highlighted?*

1. Prefer **recognition over interpretation** — reuse known shapes (the
   menu skeleton, §5); don't invent a per-surface idiom.
2. Prefer **consistency over novelty**.
3. Prefer **calm over density**.
4. Prefer **structure over decoration**.
5. Prefer **predictable interaction over clever interaction**.
6. **Visual emphasis is a finite budget.** Every accent, animation, and
   highlight must justify itself or be removed.

### 13.2 Attention hierarchy

Attention is directed on purpose. Every surface must make plain what
matters most, what is secondary, what is contextual, and what can be
ignored.

- **One dominant focus region per surface** — no two regions compete.
- **One accent region at a time.** The solid accent (`--primary` as a fill)
  is for the one main action of a surface; what is live, selected or in use
  has a tint of it (§3, `choice-selected`, `kit::mark_active`). Accent never
  decorates space.
  Any escalation beyond that single accent goes through the severity
  ladder (§2) — wording + a glyph — not more colour.
- **Motion reinforces hierarchy, never competes with it.**
- Secondary metadata recedes to `--text-muted` (§1 Fonts), and no further.
- Decoration disappears before content does: when space is tight, drop
  ornament first, data last.

> If everything is emphasised, nothing is.

### 13.3 Spatial logic

Surfaces must be spatially predictable so the user builds spatial memory.

- Similar surfaces open from similar places; a menu inherits its slide
  direction from its anchor pill (§5).
- Expanded content stays visually connected to its trigger — the
  revealer-row (§5) is the canonical example.
- **Surfaces never teleport**; large layout shifts are avoided.
- Context stays anchored *during* interaction: opening a menu must not
  reflow the bar, and a dashboard column must not jump when one tile
  updates (the left/right columns stay height-matched — §7).

The interface should feel physically coherent.

### 13.4 Responsiveness

Perceived responsiveness beats decorative smoothness. A fast interface
feels lighter than an impressive one.

- **Feedback begins within one frame.** A hover/click registers
  immediately; never gate the *first* response on an animation or on data
  arriving.
- **Menus appear at once** — the surface and its layout paint together.
  Lazily built content (content is built on first reveal) must never leave
  a menu visibly empty or reflowing: paint the frame, then fill it.
- **Motion is a budget**, bound to the §1 Motion tokens:

  | Interaction | Token | Budget |
  |---|---|---|
  | hover / state layer | `--motion-fast` | ≤ 120 ms |
  | selection / focus | `--motion-medium` | ≤ 200 ms |
  | surface reveal / expand | `--motion-slow` | ≤ 320 ms |

  The more frequent the interaction, the *shorter* the duration — never
  lengthen a hover for drama.
- **Heavy work never blocks input.** Polling, decoding, and IPC run off
  the interaction path (the menu pollers' lazy/visible gating is the
  pattern: a closed menu does nothing — not even a timer wakeup:
  `RevealPoll` for GTK-thread ticks, `RevealGate::tick` instead of
  `sleep` in async poll loops, `SharedPoll` subscriptions for pills).

**Measurable budget (treat as acceptance criteria, not vibes):**

| Rule | Target | How to check |
|---|---|---|
| Menu first paint | frame painted on the open frame; no empty/reflow | open the menu; it never flashes blank then fills |
| Hover/press feedback | ≤ 1 frame (state layer is CSS, not data-gated) | hover never waits on a poll |
| Closed surface is idle | a hidden menu/poller does **no** work | `top`/tracy shows no per-tick CPU while closed; pollers gate on visible/reveal |
| No blocking call on the GTK main thread | never | grep the interaction path for sync `recv()` / `block_on` / `.output()` of a blocking shell-out; all must be off-thread (`spawn` / `command`) and delivered via channel |
| No synchronous shell-out / socket read on the main loop | never | a sync IPC/socket read on the main thread is a freeze risk — bound it with a timeout or move it off-thread |
| Config writes | coalesced | a burst of edits collapses to one profile write, not one per keystroke |

The launcher is the strictest case: it must open instantly and stay
calm under rapid typing (§0).

### 13.5 Surface ownership

Each surface type owns exactly one interaction role; they must not compete
for it.

| Surface | Owns | Interaction |
|---|---|---|
| **Bar pill** (§4) | glanceable status, immediate state | minimal — a click toggles its menu |
| **Menu** (§5) | quick, transient controls | short-lived focus; closes on outside-click |
| **Panel** (§12) | browsing + filtering | extended; search + lists |
| **Dashboard** (§7) | ambient overview | persistent; multi-widget coordination |

When a surface starts doing another's job — a pill growing panel-grade
controls, a menu becoming a dashboard — split it instead.

### 13.6 Density (deepening §1)

Density optimises **scanning speed**, not information count.

- Compact ≠ cramped; spacious ≠ oversized.
- Density emerges from the **4/8/12/16/24 rhythm** (§0.8), not arbitrary
  padding.
- Frequently scanned surfaces (launcher, clipboard) prioritise alignment
  consistency; browsing surfaces (panels) prioritise breathing room.
- **Long-lived surfaces** (dashboard, clipboard history) must stay
  visually sustainable after hours of continuous use — no shimmer, no
  per-update churn, no fatigue.

### 13.7 State continuity

State changes preserve orientation; continuity reduces fatigue.

- Preserve context across interactions — **filters, selections, scroll
  position, and the active tab survive a refresh.**
- Avoid unnecessary resets: a data update repaints the *values that
  changed*, not the whole surface. (This is why the compositor→shell
  mirror is set-if-changed and `state.json` writes are coalesced — the
  shell sees stable updates, not thrash.)
- Layout changes feel progressive, never abrupt. The user never loses
  their place without cause.

**What survives what** (the continuity contract; preserve unless the
row below says otherwise):

| State | Survives a data refresh | Survives close→reopen |
|---|---|---|
| Scroll position | yes | menu: reset to top; panel/dashboard: keep |
| Selected row / active tab | yes | yes |
| Active filter / segmented choice | yes | yes |
| Expanded revealer rows | yes | menu: collapse; panel: keep |
| Search query + results | yes | launcher: clear on close; panel: keep while session lives |

A transient menu may reset scroll/expansion on reopen (it's a glance);
a panel/dashboard is a workspace and keeps it. Never reset a *filter*
or *selection* on a mere value update.

### 13.8 Accessibility (deepening §0.9)

Accessibility is part of interaction quality, not an optional compliance
layer — accessible systems are more usable for *everyone*.

- **Never rely on colour alone.** Pair an accent with a glyph, label, or
  position (the severity ladder §2 already does this).
- **Focus is always visible**; keyboard navigation is mandatory — dense
  layouts included. The ring is drawn **once**, for every widget, by
  `scss/07-focus`: components never draw their own and never remove it. A
  widget with an accent fill takes `ring-on-accent` in the rule that fills it
  (L25).
- Motion stays comfortable over long sessions; a **reduced-motion**
  preference collapses motion to opacity-only cross-fades while keeping
  every state legible — drop the *animation*, never the *information* it
  carried.
- The UI stays understandable under reduced attention: a glance suffices.

**Operational rules (per interactive widget — not aspirational):**

- **Accessible name on every control.** An icon-only button MUST set an
  `accessible_label` / `set_tooltip_text` that says the *action*
  ("Move up", "Remove"), not the glyph. A tooltip is **not** a
  substitute for the accessible name — set both when they differ. In
  code: `mshell_common::a11y::name(&btn, "Remove")` (label + tooltip if
  none); in a view! block `set_tooltip_text` plus
  `update_property: &[gtk::accessible::Property::Label("Remove")]`. Bar
  pills are named once, from their display name, where `bar.rs` mounts
  them (`a11y::name_pill`). Gated by L12 (§15).
- **Accessible description for state** the label doesn't carry (e.g. a
  toggle's on/off, a slider's value/unit).
- **Tab order matches reading order** (top→bottom, left→right). Don't let
  GTK's default focus chain wander; group related controls.
- **Don't make decorative widgets focusable.** The `.reorder-grip`, pure
  icons, and separators set `can_target=false`/non-focusable so they
  don't pollute the Tab chain.
- **Screen-reader label ≠ visual label** only when necessary; keep them
  in sync otherwise.

### 13.9 Focus & keyboard navigation

Keyboard-first (§0) is a concrete contract, not a slogan:

- **On open, focus the primary affordance.** A search-first panel
  (launcher, panel §12) focuses the search field; a controls menu
  focuses the first actionable row.
- **`Esc` closes** the current surface and **returns focus** to the bar
  pill / element that opened it (focus never gets stranded).
- **Arrow keys move within a list**; `Tab`/`Shift+Tab` move between
  regions (search → list → footer). `Enter` activates the focused row.
- **A menu that is walked with the keys shows where they stand by a fill**, not
  by a ring: `kit::key_cursor` on every stop of the walk (session, layouts). It
  is the one solid accent of that menu, and it is where `Enter` acts at once.
  The one in use keeps its wash and check beside it.
- **Search-first panels** keep typing routed to the query even when a
  result is focused — typing refines, arrows select.
- **Every drag/reorder has a keyboard equivalent** (§5: the ↑/↓ buttons
  stay). Nothing is mouse-only.

## 14. Visual restraint & Margo identity

(This is the tone §12's "Emotional tone" refers back to.)

### 14.1 Visual restraint

Margo avoids unnecessary visual intensity. The interface should feel
**composed and intentional**, not expressive or decorative. Restraint is
what keeps a desktop usable for years — and Margo's defence against the
slow entropy of rice culture.

**Avoid:** excessive saturation · glow · oversized headers · ornamental
animation · gratuitous borders · multiple accent regions · floating
decorative elements · exaggerated shadows · decorative gradients · visual
gimmicks.

**Prefer:** tonal layering (§1) · spacing rhythm · typographic hierarchy ·
subtle motion · predictable alignment · restrained colour.

> Restraint creates longevity.

### 14.2 Margo identity

Margo is not built to impress at first glance. It is built to get *better
over time, through prolonged use.* It should feel **calm · reliable ·
focused · lightweight · intentional · efficient · spatially coherent.**

Margo favours sustained usability over novelty. **The desktop supports
work; it never competes with it.**

---

## 15. Design lint — the quality gate

A rule no one checks is a suggestion. These are the mechanically
**checkable** invariants of §1–§14; wire them into CI (a small
grep/script step over `mshell-crates/`) so a violation fails the build
instead of waiting for review. Each is phrased as "this pattern must
NOT appear" with the grep that finds it.

| # | Rule (§) | Forbidden pattern → grep |
|---|---|---|
| # | Conf | Rule (§) | Forbidden pattern → grep, with the exceptions that keep it false-positive-free |
|---|---|---|---|
| L1 | hard | No hardcoded hex (§1) | `grep -rnE '#[0-9a-fA-F]{3,8}\b' …/scss/0[34]-*` — a hex in a *rule*. Exceptions: comments, and **no `var(--x, #fallback)`** (drop the hex fallback — matugen always defines the token). Only `01-tokens/_colors.scss` may hold hex. |
| L2 | hard | No raw `px` for **spacing / radius / font** (§1) | `grep -rnE '(padding|margin|gap|border-radius|font-size)[^;{]*:\s*-?[0-9]+px'`. Exceptions: **`0px`, `1px`, `2px`** hairline/sub-grid micro-insets are allowed (the spacing scale starts at `--space-1` = 4 px, so there is no sub-4 token). A raw `px ≥ 4` here is a real miss → use `--space-*` / `--radius-*` / `--font-*`. **Not** linted: `min-width`/`min-height`/`-gtk-icon-size`/`min-content-*` — those are component dimensions with no token scale (a bespoke offset like a `30px` avatar inset is fine). |
| L3 | hard | `--radius-widget` / `--radius-window` only on bar/frame (§1) | `grep -rn 'radius-widget\|radius-window' …/scss/04-components` then **exclude `_bar_widget.scss`, `*_bar_widget.scss` (those *are* the `.ok-bar-widget` rules) and comments**. A hit in any other component file = wrong system. |
| L4 | hard | No literal motion **duration** (§1) | `grep -rnE 'transition:[^;]*\bvar\(--motion' must be present; a duration like `200ms` in the duration slot is forbidden. A trailing stagger **delay** (`… var(--ease) 50ms`) is allowed — it's a delay, not a duration, and has no token. |
| L5 | hard | No `gtk::Popover` as a bar widget's **primary** surface (§5) | `grep -rn 'Popover::new\|set_popover' …/bars/bar_widgets` (a click-to-open panel must be a layer-shell menu). **Allowed:** a **right-click context menu** via `PopoverMenu::from_model(_full)` fed a `gio::Menu` (dock item, system-tray item) — that's the correct GTK pattern, not a primary surface. |
| L6 | hard | No `add_css_class("")` (empty class) | `grep -rnE 'add_css_class\(\s*""' …/src` — use `set_css_classes(&[])` for the empty case. |
| L7 | hard | No `GtkDragSource`/`DropTarget` for ListBox row reorder (§5) | `grep -rn 'DragSource\|DropTarget' …/mshell-settings/src` (comments excluded) — reorder uses `reorder_dnd` (GestureDrag). |
| L8 | warn | No sync shell-out / blocking read on the GTK main thread (§13.4) | grep-assisted **manual** review (`block_on` / `.recv()` / `Stdio::inherit` / sync socket read reachable from a widget callback). Not a hard gate — grep can't prove the thread; keep it advisory. |
| L9 | hard | fmt/clippy clean (§11) | `cargo fmt --all -- --check` (exit 0, **not** piped) + `cargo clippy --workspace --all-targets -- -D warnings`. |
| L10 | hard | No hardcoded colour in mshell **Rust** (§1) | `RGBA::new(<literal>`, a `"#rrggbb[aa]"` literal or cairo `set_source_rgb[a](<literals>)` outside `mshell-matugen` / `mshell-style`. Exceptions: unit tests, comments, and a same-line `// design-lint: allow-colour <why>` marker for colours that must not theme (a neutral scrim over arbitrary screen content, a value written to another tool's config). Read theme colours from CSS instead. |
| L11 | hard | No hand-rolled XDG base-dir lookup in mshell Rust | `env::var[_os]("XDG_{CONFIG,DATA,STATE,CACHE}_HOME" / "XDG_RUNTIME_DIR")` outside `margo-fs`. Use `margo_fs::xdg` (one rule for margo and mshell; see docs/config-conventions.md §1). Exceptions: unit tests, comments, a `// design-lint: allow-xdg <why>` marker on the line above (testable `_from(var, home)` seams). |
| L12 | hard | Icon-only buttons have an accessible name (§13.8) | `Button::from_icon_name(` in mshell-frame with no `mshell_common::a11y::name(&btn, …)` within 8 lines, and a view! `gtk::Button { … gtk::Image … }` block with no text child, tooltip or `update_property: &[gtk::accessible::Property::Label(…)]`. Bar pills are named centrally (`a11y::name_pill` with the pill's display name in `bar.rs`). Exception: a same-line `// design-lint: allow-unnamed <why>`. |
| L13 | hard | A bar pill root never re-applies its whole class list (§4) | `#[watch] set_css_classes` among a `bars/bar_widgets` view's `#[root]` properties: it replaces every class on each update and drops the `.bar-pill-std` class `bar.rs` adds after init (the pill then loses the standard height / hover / islands surface after its first state change). Toggle state classes instead: `#[watch] set_class_active: ("active", cond)`, or `bars::pill_classes::PillClasses::set_state_classes` for a set. |
| L14 | hard | A menu search is the menu's own compact entry (§1) | `"settings-search"` anywhere in `mshell-frame/src`: menus use `.menu-search` (`03-primitives/_entries.scss`), never the Settings window's class, so restyling Settings can't restyle a menu. |

| L15 | hard | Text is dimmed with `--text-muted`, not `opacity` (§1 "Text roles") | `opacity: 0.x` in styled SCSS. Exception: a same-line `// design-lint: allow-opacity <why>` (disabled, icon, dot, drag, animation). |
| L16 | hard | Text colours come from the measured roles (§1 "Text roles") | `color: var(--error)` / `var(--outline[-variant])`. Exception: a same-line `// design-lint: allow-role <why>`. |
| L17 | hard | No GTK button classes (§21) | `"flat"` / `"destructive-action"` / `"suggested-action"` as a CSS class in mshell Rust: they bring GTK's grey look back. |
| L18 | hard | No class set over an added one | in a `view!` block, `set_css_classes:` after `add_css_class:` on the same widget: it replaces the list, so the added class is lost without a word. |
| L19 | hard | A settings row comes from `row.rs` (§5) | `"action-row"` in `mshell-settings/src` outside `row.rs`. |
| L20 | hard | No colour mixed by hand (§1 "Tones") | `color-mix(` outside `01-tokens` / `02-functions`: use `tone()` / `wash()`. |
| L21 | hard | Animation lengths have a name (§1 "Motion") | a number in `set_transition_duration` / `transition_duration(…)` in mshell Rust. |
| L22 | hard | Controls of a settings row share their width (§5) | `set_width_request` on a list or text field inside `Row { … }`. |
| L23 | hard | A menu's header comes from the kit (§5 "The menu skeleton") | `"panel-header"`, `"panel-title"`, `"panel-status"`, … in `mshell-frame/src` outside `menus/kit.rs`. |
| L24 | hard | One fixed-width face, the user's (§5 "Figures") | `font-family: monospace` in a component: use `var(--font-family-monospace)`; for figures `tabular-nums` is enough. |
| L25 | hard | The ring on an accent fill goes with the fill (§13.8) | `--focus-ring: var(--on-primary)` by hand: `@include ring-on-accent` in the rule that fills. |
| L26 | hard | Keys of a menu are an `.ok-hint` line (§5 "The menu skeleton") | `"kbd-chip"`, `"kbd-key"`, `"kbd-caption"` in `mshell-frame/src` outside `keymode_strip.rs`: a cap looks like a button that does nothing. |
| L27 | hard | A menu search is `.menu-search` (§5 "Search") | a `Search…` / `Filter…` / `Find…` placeholder in `mshell-frame/src/menus` without `"menu-search"` within six lines (the launcher excepted). |
| L28 | hard | The button of a bar pill fills the pill (§3) | `"ok-button-flat"` in `bars/bar_widgets` without `set_hexpand: true` in the next two lines. |

"hard" = fails CI; "warn" = reported, doesn't block. Every hard rule's
grep is written so a clean tree returns **zero** matches — if it
false-positives on legitimate code, tighten the grep (or carve the
exception here), don't loosen the rule. An audit of the current tree
against these passes (the one real hit, an `--error` hex fallback, was
removed).

Run `cargo fmt --all -- --check` **without a pipe** and check its exit
code directly — `cargo fmt … | tail` masks the failure behind `tail`'s
exit 0 (this has bitten CI here). Same for any `&&`-chained gate.

**Do / Don't (the rules that bite most):**

| Do | Don't |
|---|---|
| `background-color: var(--surface-container)` | `background-color: #1e1e2e` |
| `border-radius: var(--radius-sm)` on a button | `border-radius: 12px` / re-declaring a button radius |
| `set_css_classes(&[])` for "no class" | `add_css_class("")` |
| `--radius-md` for a card inside a menu | `--radius-widget` inside a menu |
| reuse `revealer_row` / `reorder_dnd` | a bespoke row / per-list DnD copy |
| poll only while the menu is revealed | a timer that ticks while closed |
| the row in use = `kit::mark_active` (wash + check) | selected row = raw colour swap, or another surface tier |
| `kit::Header`, `kit::LIST`, `kit::Section` in a menu | a header, a card or a section label of its own |

## 16. Component state matrix

Every interactive component defines the same state set; "I only styled
hover" is the usual gap. A blank cell = inherits the row above / no
distinct treatment. Build with these in mind and verify each visually.

| Component | rest | hover | pressed | focus | selected / active | disabled | loading | error |
|---|---|---|---|---|---|---|---|---|
| **Button** (`.ok-button-*`) | tonal surface | +`--motion-fast` state-layer wash | brief darker wash | visible focus ring | n/a | 38% opacity, no hover | spinner in place of label, width pinned | danger ladder (§2) if it's a failed action |
| **Bar pill** (§4) | glanceable status | subtle wash | — | ring | live = `--primary` tint (§3) | dim | — | warn/danger glyph + tint (§2) |
| **List / device row** (§5) | transparent | 14% primary wash | — | ring | wash + `object-select-symbolic` check in `--primary` (`kit::mark_active`) | dim, non-activatable | skeleton/placeholder row | inline error line (§17) |
| **Reorder row** (§5) | row + grip | grip → grab cursor, full opacity | `.dragging` (0.4) | ring on row | — | ↑/↓ disabled at ends | — | — |
| **Segmented control** (§12) | capsule, dim segments | wash | — | ring | active = a tint and a hairline (`choice-selected`) | dim | — | — |
| **Search field** (§12) | calm entry, muted placeholder | — | — | ring | has-query state | — | inline "searching…" if async | "no results" empty state (§17) |
| **Card / tile** (§5/§7) | `--card-bg` | wash if interactive | — | ring if focusable | a tint and a hairline (`choice-selected`) | reduced opacity | placeholder content | severity tint (§2) |
| **Toggle / switch** | pill track | wash | — | ring | on = `--primary` | dim | — | — |
| **Notification** | comfortable card | wash | — | ring | unread dot (§5) | — | — | error = danger card |

Focus ring + disabled (≥ here, 38% opacity, pointer-inert) are
**mandatory** on every interactive component, not optional polish.

**See them all at once:** Settings → Guide → **Components** shows every shared
part in every state, painted by the live theme, with the measured contrast of
each text role. Open it after a palette or a primitive changes. A new `.ok-*`
class in `03-primitives` must be added there (a test fails otherwise).

## 17. Async states (loading / empty / error / no-permission / no-service)

Any surface that reads async data (network, bluetooth, weather, podman,
ufw, plugins) must define all five non-happy states — a blank or
reflowing menu (§13.4) is a bug. Standard visuals:

| State | Looks like |
|---|---|
| **Loading** | Frame paints immediately (§13.4); content area shows a calm placeholder (skeleton rows or a single centered spinner) — **never** an empty box that fills late. |
| **Empty** (loaded, nothing to show) | Centered dim line stating the situation ("No devices found", "No updates"), `--on-surface-variant`, optional small icon. No error styling. |
| **Error** (operation failed) | Inline message in the content area using the danger ladder (§2) + a Retry affordance where it makes sense. Don't blank the surface. What a service answers is not the message: say in one sentence what it means ("The quota is used up. Try again in 29 s."), the whole of it is the tooltip and what "Copy" takes (`mshell_ai::failure`). |
| **No permission** (auth/polkit needed) | A neutral prompt explaining what's needed + the action that grants it ("Authenticate to view rules"), not an error. (UFW's read-only fallback is the reference.) |
| **No service** (daemon/binary absent) | Calm "not available" line naming what's missing ("UFW not installed") — informational, dim, not red. |

Pick the right tone: *error* (red, something broke) vs *empty/no-service*
(dim, nothing to show) vs *no-permission* (neutral, action available).
Mislabelling "nothing here" as an error is itself a defect.

## 18. Reusable component registry

Before building a row/header/control, check this — most "new" UI is an
existing part. Reuse keeps the system coherent (§0) and is faster.

| Component | Lives in | Use when | Don't use when |
|---|---|---|---|
| **RevealerRow** | `common_widgets/revealer_row/` | status row that expands to details/devices (§5) | a plain non-expanding row (use a device row) |
| **The menu kit** | `menus/kit.rs` + `03-primitives/_menu_kit.scss` (§5 "The menu skeleton") | every menu: header, tabs, section, list card, row, tile, note, "⋯" | a settings page (`row.rs`) |
| **PanelHeader** | `menus/menu_widgets/panel_header.rs` (§12) | `kit::Header` for a menu that is built in code | a `view!` (use `kit::Header`); never a hand-written header |
| **Plugin roles** | `mshell-plugin-ui/src/kit.rs` | what a plugin names → the kit's classes | styling one plugin: its own class, in `_plugins.scss` |
| **Slider, level bar** | `03-primitives/_scale.scss`, `_progress_bar.scss` | every `gtk::Scale` and `gtk::ProgressBar`: styled as elements, nothing to add; `.warn` / `.danger` on a bar for the severity (§2) | a per-menu slider or bar look; a thinner line is the one exception (a toast's timeout, the media line) |
| **Segmented control** | `common_widgets/segmented.rs` + `03-primitives/_segmented.scss` (`.ok-segmented` / `.ok-segment`) | `Capsule`: 2–4 mutually exclusive views in a panel (clipboard, agents, GitHub, crashes); `ButtonRow`: a compact value picker (CPU sort / protocol / fan level) | many options (use a list/dropdown); never a per-menu `*-tabs` SCSS copy |
| **Split button, action list** | `common_widgets/split_button.rs` (`arrow`, `action_list`) | variants of one action (System Update); a popover of plain actions (todo export) | unrelated actions beside a main one |
| **Settings row** | `mshell-settings/src/row.rs` (§5) | every row of a settings page | a menu row (`.ok-boxed-list`) |
| **Menu search** | `.menu-search` in `03-primitives/_entries.scss` (§12) | filtering what a menu lists | the launcher (its own pill) |
| **Reorder DnD** | `mshell-settings/src/reorder_dnd.rs` | any user-reorderable list (§5) | non-reorderable list |
| **Device / list row** | §5 row pattern | selectable item in a list | expandable row (use RevealerRow) |
| **Boxed-list** | `03-primitives/_boxed_list.scss` (`.ok-boxed-list[.compact]`) | a group of related form/switch/device rows (§5) | a lone row or a free-form tile |
| **Dynamic box** | `mshell-common/.../dynamic_box` | animated add/remove/reorder in a `Box` (dock) | a static or relm4-factory list |
| **Day sections** | `menus/day.rs` (`day_section`, `row_time`) | a list that is a history (§12) | a list with an order of its own |
| **`mshell_text::{fold, contains}`** | `mshell-text/src/lib.rs` | every search field: case and Turkish letters folded, one character for one, so a match can be marked in the text as it is | — never `to_lowercase().contains()` for what somebody types |
| **`place_when_laid_out`** | `mshell-utils/src/scroll_extensions.rs` | setting a scroll position after filling or showing a list | — never `set_value` right after a rebuild: the size is still the old one |
| **Severity class** | Rust `severity_class` + §2 SCSS | any thresholded metric | binary on/off (use §3 active tint) |
| **`spawn_reaped`** | `mshell-process` (`SpawnReaped` trait) | any fire-and-forget `std::process::Command` (xdg-open, a terminal, `sh -c`) — the child is reaped when it exits | you need its output/status (`.output()` / `.status()` / tokio) |
| **`margo_fs::path::on_path` / `find_in_path`** | `margo-fs/src/path.rs` | "is this tool installed?" — an executable file on `$PATH` (a stat walk, no fork) | — never fork `which` / `sh -c "command -v"`, never a hand-rolled `split_paths` loop |
| **`margo_fs::atomic_write`** | `margo-fs/src/atomic_write.rs` | every config / state / cache file write (fsynced unique tmp + rename, symlink-preserving, tmp removed on failure) | — never `fs::write` a file a crash must not truncate, never a local tmp+rename copy |
| **`mshell_process::terminal::command`** | `mshell-process/src/terminal.rs` | open the user's terminal running a command: `$TERMINAL`, else the first installed of kitty/alacritty/foot/wezterm/ghostty/konsole/gnome-terminal/xterm; the per-emulator lead-in (`-e`, `--`, `start --`) lives there; spawned in its own scope so it outlives a shell restart | — never a local candidate list or a hard-coded `-e` |
| **`mshell_utils::netstat`** | `mshell-utils/src/netstat.rs` | interface byte counters: the one `/proc/net/dev` parser, `is_virtual` (no `/sys/class/net/<if>/device` = tunnel/bridge/veth/lo), `physical_totals` (machine traffic, each byte once), `busiest_rates`, per-interface sysfs `iface_counters` | — never sum tunnels with the link that carries them |
| **`mshell_process::desktop::{notify, open}`** | `mshell-process/src/desktop.rs` | a fire-and-forget notification (`Notice::new(app, summary, body)` + icon / urgency / timeout / replace tag; D-Bus off the calling thread) and opening a URL / file / folder in the default app (`xdg-open` in its own scope) | a notification with actions you wait on (use `notify_rust` directly on a thread); never fork `notify-send` or a bare `xdg-open` |
| **`mshell_margo_client::ctl`** | `mshell-margo-client/src/ctl.rs` | compositor control from the shell: `dispatch`, `reload_config_detached`, `twilight_status` | — never fork `mctl` / `mshellctl` from inside mshell |
| **OSD window / level OSD** | `mshell-osd/src/osd_window.rs`, `level_osd.rs` | a new on-screen capsule: `osd_window` for the layer-shell window + auto-hide, `LevelOsdModel<S: LevelSource>` for an icon + bar + value readout (volume / mic / brightness) | a persistent surface (use a menu or toast) |
| **Audio device row** | `menus/menu_widgets/audio_device_revealer_button.rs` | a sink/source row: the row is the button (click = use it, a check marks the one in use), name and cycling behind the trailing "more" — implement `AudioDeviceKind` for the side | non-audio device lists |
| **`contrast::{readable, muted}`** | `mshell-matugen/src/contrast.rs` | deriving a text colour that must read on given surfaces | picking one by eye |
| **`CssVars`** | `mshell-common/src/css_vars.rs` | reading a theme colour (`--surface`, `--frame-bg`, …) in Rust for cairo or a colour-picker seed (§15 L10) | styling a widget (use SCSS tokens) |
| **Managed `.conf` fragment** | §8b pattern (`tag_layout_settings`) | a Settings page writing compositor config | a shell-owned setting (use the store) |

If a needed part doesn't exist, build it as a shared component here, not
inline in one widget.

## 19. Surface decision tree

"Is this new thing a bar pill, a menu, a panel, a dashboard tile, or a
Settings page?" Answer once, up front — picking the wrong surface is
expensive to undo. Walk it top to bottom; first match wins:

1. **Is it a persistent system preference** (not glance-or-toggle, lives
   in its own configuration screen)? → **Settings page** (§8b).
2. **Is it always-on ambient overview**, coordinating several widgets at
   once (clock + calendar + QS)? → **Dashboard tile/section** (§7).
3. **Is its main job browsing + filtering** a list (search, scroll,
   segmented views)? → **Panel** (§12).
4. **Does it need transient controls** beyond a glance (sliders,
   toggles, a device list) shown on demand? → **Menu** (§5), with a bar
   pill to open it (§6).
5. **Is it pure glanceable status / a one-click toggle**, no surface of
   its own? → **Bar pill** (§4).

Cross-checks: a pill that grows sliders/lists wants a menu (§13.5). A
menu that gains search + long lists wants the panel archetype (§12). A
menu doing multi-widget coordination wants a dashboard (§7). When in
doubt, the smaller surface that still fits the role wins — split before
you overload one.

---

## 20. Translucency (`--surface-opacity`)

The painted shell surfaces — the bar and every menu/panel — can frost so the
wallpaper shows through, the way ashell's `opacity` does. One user knob drives
it: **Settings → Theme → Surface opacity** (`theme.attributes.sizing.surface_opacity`,
a percentage 60–100, default 100 = fully opaque).

**The matugen-alpha rule.** Translucency only ever scales a surface's **alpha**
— never recolours it. Colours stay matugen tokens; opacity is a separate
multiplier so the palette still tracks the wallpaper. Two application points,
because margo paints surfaces two ways:

- **Framed (default):** `FrameDrawWidget` fills the bar+menu shape; it reads
  `--surface-opacity` and scales its fill alpha (border stays at full alpha
  for definition). So bar and menus frost together as one connected shape.
  The shape is painted by several layer surfaces that each own a disjoint part
  of it (bar strips, thin side strips, and a menu overlay that is only mapped
  while a menu is open; see `frame/pieces.rs`). Keep it that way: a
  full-output surface that stays mapped costs four output-sized GPU buffers.
- **Frameless (`.frame-disabled`):** each bar/menu paints its own background —
  `color-mix(in srgb, var(--surface-container) var(--surface-opacity), transparent)`.

`--surface-opacity` is injected on `:root` by the style manager
(`attributes_css_provider`, alongside `--radius-widget` etc.), so it is live
and reactive — no rebuild. **Never** frost a surface that must stay legible
over arbitrary content: the lock screen, modal dialogs, and notification toasts
stay opaque regardless of the knob.

## 21. Button taxonomy

Every button resolves on three axes — don't invent one-off button styles:

- **Kind and rank** — one class, by what the button does:

  | Class | For |
  |---|---|
  | `ok-button-primary` | the one thing the surface is for. At most **one** (§13.2); many pages have none |
  | `ok-button-surface` | every other action. `.selected` = the chosen one: a tint and a hairline, so the accent stays with the one filled button |
  | `ok-button-surface ok-tile` | one of a few equal choices side by side: a profile, a mode, a preset (`kit::tile`) |
  | `ok-button-error` | the answer to a question asked in red ("Delete?"). Red text on a red wash; solid only under the pointer. Never `primary` |
  | `ok-button-surface danger` | the same kind of action among other buttons or rows, before it is asked: red words on the usual ground |
  | `ok-button-flat` | tools in a header or a row, text or icon; no fill until hover |
  | `+ ok-button-small` | an action inside a list row ("Connect") |
  | `ok-icon-button` | an in-row tool with no words; needs an accessible name |
  | `ok-split` (box) | **Split**: `ok-button-primary` for the usual way, an arrow (`common_widgets/split_button.rs`) with the other ways to do *the same thing*. Different actions are a plain menu button |

  Tiles of equal rank side by side (capture targets, power profiles) are
  surface tiles in one even row, not a wall of `primary`.

  GTK's own `flat`, `destructive-action` and `suggested-action` are not used,
  and no button goes without a class: both bring GTK's grey look back.
- **State** — rest → hover (canonical state-layer wash, `@include state-layer`)
  → active/pressed → disabled (drop to ~30 % alpha, never a new grey). All four
  transition with `--motion-fast` `--ease-standard`; never snap.

Radius + size — **all from the central component tokens (§1), never
re-declared per widget.** Every button is the Adwaita button:
`--button-radius` (9), `--button-min-height` (34), `--button-padding`.
A **menu action button** (the `.ok-button-cell` family — power
profile/control, session, DNS, UFW footer, network, …) additionally
pins `--button-min-width` (80) so a short label never shrinks to a
sliver. **Size equality is the contract:** buttons sharing a row share
*exactly* this geometry — one family, no per-widget sizes; a row of
Apply / Cancel / Refresh always reads as equal siblings. The pill shape
(`--radius-pill`) is reserved for: switches, progress bars, category
chips, the launcher's search (§12), and **prominent CTAs** (the Adwaita
`.pill` — e.g. `wizard-button` onboarding nav). An action button is
never a pill. Tall content-filled toggle **tiles** (control center,
§22) are a separate kind at `--card-radius`; tiny inline icon buttons
and bar pills (§4) keep their own radii.

**Settings-window buttons skip the min-width pin.** The Settings pages
(`mshell-settings`) use the plain button — `.ok-button-surface` /
`.ok-button-primary` with **no** `.ok-button-cell` (button-base
default: `--button-radius`, `--button-padding`, content width).
Reference: the Privacy page's "Open Lock settings". Do not put
`.ok-button-cell` on a Settings action button — the 80px min-width is
a menu-row convention, out of place in dense Settings rows. (The one
exception is the Users page's selectable user *card*, which uses
`.ok-button-cell` as a card shape, not as a button.)

**Surface buttons on a settings page are tinted + outlined.** A plain
`.ok-button-surface` is filled with `--surface` — the same colour as the
`.settings-page` background — so at rest it vanishes and reads as flat text.
`_settings.scss` therefore gives `.settings-page button.ok-button-surface` a
tint of the text colour + a hairline: page, card and raised row are three
tiers, and a fixed fill vanishes on the one it matches. So every secondary action ("Open log folder",
"Add … binding", "Refresh", "Browse", "Connect home network now", the
twilight/layout Preview buttons, …) clearly reads as a button. Primary actions
stay filled (`.ok-button-primary`); the rule is scoped to `.settings-page` so
menus / dashboards / bar widgets are untouched. Don't reintroduce a bare
`--surface` action button on a settings page.

## 21b. mdock — the dual-mode dock

**mdock** is one dock core with two display modes, driven by `config.dock`
(serde key stays `dock`; user-facing name is "mdock"):

- **Bar widget** — `BarWidget::MargoDock`, the pill embedded in a bar
  (`margo_dock.rs` strip + `margo_dock_item.rs` items).
- **Standalone surface** — `mdock_surface.rs`: a per-output layer-shell window
  (`namespace = "mdock"`) hosting the *same* `MargoDockModel` strip inside a
  `Revealer`. Three behaviours (`config.dock.behavior`): **Always** (visible,
  `auto_exclusive_zone_enable`), **AutoHide** (hidden; a 1px
  `namespace = "mdock-trigger"` edge strip reveals it on pointer-enter, a
  `leave` controller hides it — hydock pattern; no exclusive zone), **Toggle**
  (hidden; `mshellctl dock toggle|show|hide` → `Dock*` D-Bus → `ShellInput::Dock*`
  → the per-output `Controller<MdockSurface>`). Edge from `config.dock.position`.

Spawned per-output in `relm_app.rs` (`WindowGroup.mdock`, `make_mdock`), rebuilt
on a `standalone`/`behavior`/`position` change (`ShellInput::RebuildDocks`).
Pure layer-shell mapping in `mdock_layout.rs` (edge/orientation/zone/trigger),
unit-tested. Pins use the `pinned_apps_store` cache (not config). Click focuses
the exact window by `Address` → `dispatch focuswindow <idx>` →
`activate_window_idx` (jumps to the window's tag); `focus_command` returns
`Option` (no dead Hyprland fallback). Hover preview = a Pango-markup tooltip
card (app name + window titles); live pixel thumbnails are deferred (need margo
per-toplevel capture). Settings → Widgets → mdock owns every knob. Port of
hydock (GPL-3.0).

## 22. Control-center tile anatomy

The quick-settings tile (`control_center/tile.rs`) is the canonical toggle.
Three shapes, one grammar:

- **Normal** — flat `--surface-container` card (`--radius-md`): leading icon,
  then a `title` + a **live `subtitle`** (the current state — "Wi-Fi · MyNet",
  "Twilight · 4000 K", "Bluetooth · 2 devices"; keep it current via
  `set_subtitle`, never leave it static).
- **Expandable** — same, plus a trailing `>` chevron (`go-next-symbolic`) that
  opens the detail/sub-page inline.
- **Small** — icon-only (`.small`), for dense rows.

**Eight, then "More"**: the first eight tiles in the user's order stand open, the
rest unfold behind one row (`tiles/fold.rs`; never for a single tile). A tile that
can do nothing here (no device, no command) is not shown, except in edit mode.
What a slider or the header already has (output, microphone) gets no tile.

**Active = the whole tile, softly** (not a coloured chip): it takes a
`--primary-container` fill and icon/title/subtitle flip to
`--on-primary-container`, so several tiles that are on don't flood the panel.
The fill **animates** (`transition: background --motion-fast`) so toggling
morphs rather than snaps. Right-click a tile to jump to its Settings page where
one exists. Reuse this tile for any new quick toggle — don't hand-roll a button.

---

## Quick checklists

**New bar pill (opens a menu):** §4 pill shape → §6 all 11 wiring
points → §8 register as Menu → §10 IPC verb → §11 build+verify.

**New menu content:** §5 "The menu skeleton": `kit::Header`, then sections
with one card each → §3 active tint if stateful → §1 tokens only. Related
rows? group them in `kit::LIST` (§5). Scrollable list? §5 keep
the ListBox + scroller transparent and size-to-content (no dark band).
Async data? define all five §17 states (loading/empty/error/no-perm/
no-service). Define every §16 state (esp. focus + disabled).

**Reorderable list (any surface):** §5 reorderable-row standard — reuse
`reorder_dnd` (GestureDrag, fixed `STEP_PX`), `.reorder-grip` ≥28px grip,
`.dragging` feedback, keep ↑/↓ for keyboard (§13.9). Never `DragSource`/
`DropTarget` on `GtkListBox` rows (L7).

**New dashboard tile:** drop into a column's widget list; if it's the
big "anchor" put it last (§7 `fill`); keep quiet tiles compact above;
always-on metrics use escalating severity wording (§7).

**New panel (browse + filter a surface):** the menu skeleton (§5) with a
search and content rows (§12): `kit::Header`, the segmented control as wide
as the menu, `.menu-search`, rows without a fill. Still a layer-shell menu;
tokens only (§1); keep list density medium — don't balloon rows.

**New Settings page (a sidebar entry):** §8b — copy `idle_settings.rs`
for the component shape (`settings-hero` header, §1 tokens); group
form/switch rows in `.ok-boxed-list` cards (§5); wire all 9
points (`mod` in `lib.rs` + use / field / sidebar `ToggleButton` /
builder / section-table row / `ComponentParts` assign / `add_titled` /
`ActivateSection` arm in `settings.rs`). Backend: shell-owned setting →
`config_manager()` store; compositor-owned `.conf` → write a managed
`~/.config/margo/<name>.conf`, `source` it from `config.conf`, run
`mctl reload`.

**Philosophy self-check (every new surface):** §13 — at a glance, can the
user answer *where to look · what changed · what's active · what's
interactive*? Exactly **one** accent region (§13.2)? Feedback within a
frame and motion inside the §13.4 budget (§1 tokens)? Does it own a single
role (§13.5) and keep the user's place across updates (§13.7)? If a "cool"
idea fails any of these it is noise — cut it (§14).

**Pre-merge lint (every PR):** §15 — no hardcoded hex / raw px / literal
motion (L1/L2/L4), `--radius-widget` only on bar/frame (L3), no Popover
in a bar widget (L5), no empty css class (L6), no `DragSource`/
`DropTarget` reorder (L7), no blocking call on the main thread (L8),
`cargo fmt --all -- --check` (un-piped, exit 0) + clippy clean (L9).
