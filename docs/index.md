---
hide:
  - navigation
---

# margo

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="assets/margo-banner.svg">
    <img src="assets/margo-banner-dark.svg" alt="margo" width="600">
  </picture>
</p>

<p align="center">
  <em>A Rust Wayland compositor <strong>and</strong> a full desktop shell — batteries included.</em>
</p>

<p align="center">
  <a href="https://github.com/kenanpelit/margo/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg" alt="License"></a>
  <a href="roadmap/"><img src="https://img.shields.io/badge/status-daily%20driver-success" alt="Status"></a>
  <a href="https://github.com/kenanpelit/margo"><img src="https://img.shields.io/badge/built%20on-Smithay-blueviolet" alt="Smithay"></a>
  <a href="https://github.com/kenanpelit/margo/actions"><img src="https://github.com/kenanpelit/margo/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
</p>

<blockquote align="center">
  <p><em>Margo is a deeply personal Linux desktop environment built by a single
  human amplified by AI — an experiment in whether one person can design,
  implement, and maintain a complete modern desktop stack alone.</em></p>
</blockquote>

**margo** is a Wayland compositor in the dwl/dwm tradition — Rust + [Smithay],
tags instead of workspaces, an 11-layout tiling catalogue. But margo ships
something the others don't: **[mshell](#the-shell-mshell)**, a complete GTK4
desktop shell — bars, 70 widgets, an app launcher, a dashboard,
quick-settings, notifications, OSD, a lock screen, and a settings app — all
recoloured from your wallpaper with Material You. Plus a **native, GNOME-free
screen-share and screenshot portal**.

You don't assemble a desktop around margo. You install it and you have one.

![The margo desktop with the mshell top bar](assets/showcase-desktop.webp){ loading=lazy }

[Smithay]: https://github.com/Smithay/smithay
[mango]: https://github.com/mangowm/mango

---

## Why margo?

niri, Hyprland, and mango are excellent **compositors**, but each leaves the
desktop to you: pick a bar, a launcher, a notification daemon, a lock screen, an
OSD, a portal and a theming pipeline, or put a separate shell such as
[DankMaterialShell](https://github.com/AvengeMedia/DankMaterialShell) or
[Noctalia](https://github.com/noctalia-dev/noctalia-shell) on top. margo is a
compositor **and** the desktop, designed as one piece and themed as one piece.

| | **margo + mshell** | niri | Hyprland | mango |
|---|:---:|:---:|:---:|:---:|
| Language | Rust | Rust | C++ | C |
| **The desktop** | | | | |
| **Shell from the same project** | ✅ mshell | — | —¹ | — |
| Bar | ✅ 70 widgets | waybar | waybar | waybar |
| App launcher | ✅ 30 providers | fuzzel | hyprlauncher | rofi |
| Dashboard + quick settings | ✅ | BYO | BYO | BYO |
| Notifications + OSD | ✅ | BYO | BYO | BYO |
| Lock screen | ✅ mlock | swaylock | hyprlock | swaylock |
| Blue-light filter | ✅ twilight | BYO | hyprsunset | wlsunset |
| Material You from the wallpaper | ✅ matugen | BYO | BYO | BYO |
| Screen + window sharing | margo-portal | xdp-gnome | xdph | xdpw |
| **The compositor** | | | | |
| Tags or workspaces | 9 tags, multi-select | dynamic workspaces | workspaces | 9 tags, multi-select |
| Tiling layouts | 11 | scrolling + tabs | 4 + your own in Lua | 14 |
| Embedded scripting | ✅ Rhai | — | ✅ Lua | — |
| Hot-reload | ✅ | ✅ | ✅ | ✅ |
| Gradient borders | ✅ | ✅ | ✅ | — |
| Back after a monitor is replugged | tags, layouts, windows | workspaces | workspaces | windows |
| Variable refresh rate | ✅ | ✅ | ✅ | ✅ |
| 10-bit output | ✅ | — | ✅ | —² |
| HDR output | — | — | ✅ | —² |
| Tearing for games | — | — | ✅ | ✅ |
| Monitors on a second GPU | — | ✅ | ✅ | ✅ |
| Pen tablets | — | ✅ | ✅ | ✅ |
| [Wayland protocols](protocol-comparison.md)³ | 58 | 44 | 73 | 56 |
| Automated tests³ | 5.0k, 1.3k of them for the compositor | 216 + 5.3k snapshots | 1.1k | — |

<small>BYO: bring your own. A program named in another column is the one that project's own default configuration or guide uses.</small><br>
<small>¹ Hyprland has a family of separate `hypr*` programs that you install and configure one by one.</small><br>
<small>² mango has both on a separate branch without its window effects.</small><br>
<small>³ Counted 2026-12-28 in the source of margo 6.5.1, niri 26.04, Hyprland 0.57.2 and mango 0.19.22.</small>

The honest pitch: niri's scrolling and Hyprland's ecosystem are great, and if you
need HDR, a drawing tablet or monitors on two graphics cards, margo isn't there yet.
margo's bet is **one integrated, modern, Rust stack**: compositor, shell, login
(`mlogind` with the GTK4 `mgreet` greeter) and portals that look polished and work
out of the box.

---

## The compositor

- **Tags, not workspaces.** Nine multi-select tags, dwm-style: press the same tag twice to bounce back, view a union of several at once, pin tags to a home monitor, or regex-match windows into tags at map time.
- **Layouts that remember.** Tile, scroller, grid, monocle, deck, dwindle, center / right mirrors, a tile-grid mix, a global overview with a jump mode — a **floating** layout for a classic stacking desktop, and **mosaic**, [GNOME's content-aware self-arranging concept](https://blogs.gnome.org/tbernard/2023/07/26/rethinking-window-management/): windows keep their own size instead of a fixed grid, drag one onto another to swap places, and one that no longer fits moves itself to an empty tag. Each tag keeps its own layout; switch tags and the layout follows.
- **Animations done right.** Niri-style spring physics with mid-flight retarget for window movement; tuned bezier curves for open / close / tag / focus / layer transitions. Drop shadows, rounded corners, focus-fade opacity, optional rounded screen corners.
- **Modern protocol stack.** DMA-BUF screencopy, `pointer_constraints` + `relative_pointer` for FPS games, `xdg_activation` with anti-focus-steal, runtime `wlr_output_management` (mode + position apply live), VBlank-accurate `presentation-time`, `wp_color_management_v1` for HDR-aware clients (opt-in, `color_management = 1`). See the [protocol comparison](protocol-comparison.md).
- **Window rules by regex.** Float password prompts, pin apps to tags, blackout password managers from screencasts, force CSD per-app, or switch margo's shortcuts off inside a VM viewer — all by `app_id` / `title`.
- **Keymodes that explain themselves.** One key opens a family of shortcuts; the bar, or a strip on screen, lists what each key does.
- **Displays.** Variable refresh rate (always, or only while a game is fullscreen) and 10-bit output per monitor. A monitor that is plugged in again gets its tags, layouts and windows back.
- **Embedded scripting.** Drop `~/.config/margo/init.rhai`; call any compositor action from a sandboxed Rhai interpreter and hook `on_focus_change` / `on_tag_switch` / `on_window_open` / `on_window_close`. Plugins via `~/.config/margo/plugins/<name>/`.
- **Hot-reload + DRM hotplug.** `mctl reload` (or Super+Ctrl+R) re-applies rules, keybinds, monitor topology, animation curves, and gestures with no logout. Dock / undock and multi-monitor hotplug work cleanly.
- **Scriptable Unix-socket IPC.** A single control socket (`$MARGO_SOCKET`) speaks `get` / `watch` / `dispatch` as newline-delimited JSON — drive or observe the compositor from any language (`mctl`, `socat`, a script), no Wayland client needed. Third-party bars (sfwbar, ironbar) still get the standard `ext-workspace` + `foreign-toplevel-list` protocols. (The legacy `dwl-ipc-v2` + the polled `state.json` were removed.)

## The shell (mshell)

A GTK4 + relm4 desktop shell that subscribes to margo's IPC socket (`watch state`) and mirrors
its state live. Everything below is configured from a single YAML profile — no
scripting glue.

- **Top/bottom bars with 70 widgets.** Tags, layout switcher, active window, media player, clock, a rich **dashboard**, notifications, twilight, keybind cheatsheet, network console with traffic graphs, combined CPU / audio / power pills, Bluetooth, a Mullvad **VPN** pill (with a built-in DNS / Blocky section), a native **AI** assistant (multi-provider streaming chat with live model discovery), system-update count, clipboard history, screenshot/recording, wallpaper, SSH sessions, UFW, Podman, IP, notes, tray — arrange any of them in any slot.
- **App launcher with 30 providers.** Apps (fuzzy + frecency), calculator, window switcher, SSH, clipboard, emoji, symbols, web search, Arch packages, audio devices, Bluetooth, power actions, scripts, settings deep-links — with Tab provider cycling, pin/unpin, exact-match toggle, and quick-activate keys.
- **Dashboard + quick-settings.** Four tabs: Today (calendar, weather, what is next, notifications, media, timers), Controls (the sliders and the quick settings this machine has), System and Tools. The header names only what wants something.
- **One design.** Every menu, settings page and plugin panel is built from the same parts, and text keeps a contrast of at least 4.5:1 on every built-in theme.
- **Material You theming.** matugen extracts a palette from your wallpaper and recolours the whole shell **and** the compositor's window borders. Wallpaper rotation, dark/light, and a live theme picker are built in.
- **Built-in twilight.** A blue-light filter with Auto / Manual / Static / Schedule modes, live temperature preview, and schedule presets — no `wlsunset`/`hyprsunset` needed.
- **The essentials, integrated.** Corner-toast notifications with history, volume/brightness OSD pulses, a PAM lock screen, idle management (dim → lock → suspend), clipboard history with pinning, polkit auth dialogs, and a native settings window.
- **A folder-first music player.** `mtune` — an Amberol fork re-themed to the margo look: point it at folders, MPRIS + tray + a dedicated bar pill and menu (seek bar, speed, playlists), pitch-preserving speed, and a `mshellctl mtune` CLI. See [Companion tools → mtune](companion-tools.md#mtune).

## Screen sharing & screenshots — GNOME-free

margo ships **`margo-portal`**, its own `xdg-desktop-portal` backend, so a
margo session needs **no `xdg-desktop-portal-gnome`** at all:

- **Window & full-screen sharing** in Helium / Chromium / Firefox meeting
  clients (Meet, Jitsi, …). The source picker is mshell's own chooser; capture
  runs through the compositor's PipeWire pipeline.
- **A native Screenshot portal** — apps that ask the portal for a screenshot
  get one straight from the compositor.
- Plus the standalone tools: `mscreenshot` (region / window / output → file +
  clipboard + satty/swappy), `mpicker` (a zoom-lens colour picker), `mpower`
  (an automatic power-profile manager — CPU + AC/battery aware, configurable
  from Settings → Power), and a screenshot widget with RGB readout, magnifier,
  and inline annotation.

## Install

Arch / CachyOS — straight from the AUR:

```bash
paru -S margo-git        # or: yay -S margo-git
```

Any distro — the bundled installer:

```bash
git clone https://github.com/kenanpelit/margo
cd margo
./install.sh            # detects your distro: Arch/CachyOS or Ubuntu/Debian
```

One installer builds, installs, and uninstalls margo. See the
[install guide](install.md) for the per-distro details (and the GTK ≥ 4.20
requirement on Debian/Ubuntu).

## Where to next

<div class="grid cards" markdown>

-   :material-download:{ .lg .middle } **Install**

    ---

    `install.sh` for Arch/CachyOS or Ubuntu, source build, or Nix flake.

    [:octicons-arrow-right-24: Install guide](install.md)

-   :material-cog:{ .lg .middle } **Configure**

    ---

    `~/.config/margo/config.conf` — tags, rules, keys, animations.

    [:octicons-arrow-right-24: Configuration](configuration.md) · [Full reference](config-reference.md)

-   :material-tools:{ .lg .middle } **Companion tools**

    ---

    `mctl`, `mlayout`, `mscreenshot`, `mpicker` — drive margo from the shell.

    [:octicons-arrow-right-24: Companion tools](companion-tools.md)

-   :material-language-rust:{ .lg .middle } **Scripting**

    ---

    Embedded Rhai engine + plugin packaging.

    [:octicons-arrow-right-24: Scripting](scripting.md)

-   :material-compare:{ .lg .middle } **vs niri / Hyprland**

    ---

    Side-by-side Wayland protocol surface.

    [:octicons-arrow-right-24: Protocol comparison](protocol-comparison.md)

-   :material-map-marker-path:{ .lg .middle } **Roadmap**

    ---

    What's shipped, what's queued.

    [:octicons-arrow-right-24: Roadmap](roadmap.md) · [Changelog](changelog.md)

</div>

---

## Showcase

Everything here comes with the default install, except Breathing and Ambient
Sound, two official plugins you add from Settings → Plugins. The whole shell recolours itself from your wallpaper.

<div class="grid" markdown>

![Tiling layouts — 11 layouts, remembered per tag](assets/layout.webp){ loading=lazy }

![System monitor — CPU, memory, and the top processes](assets/cpu.webp){ loading=lazy }

![Ambient sounds — focus soundscapes](assets/ambient_sound.webp){ loading=lazy }

![DNS / VPN — one-tap switching between presets](assets/dnsvpn.webp){ loading=lazy }

![Lyrics — synced, scrolling lyrics for the current track](assets/lyrics.webp){ loading=lazy }

![Control Center — quick toggles, sliders, and session controls](assets/control.webp){ loading=lazy }

![Network — Wi-Fi, wired, and VPN connections](assets/network.webp){ loading=lazy }

![Breathing — a guided wind-down exercise](assets/breathing.webp){ loading=lazy }

![Screenshot editor — select a region, annotate, and copy](assets/screenshot.webp){ loading=lazy }

![App launcher — fuzzy apps with frecency, plus 30 providers and category tabs](assets/launcher.webp){ loading=lazy }

![Twilight — the built-in blue-light filter with schedule presets](assets/twilight.webp){ loading=lazy }

![Weather — current conditions plus an hourly and daily forecast](assets/weather.webp){ loading=lazy }

![Audio mixer — per-app volume and output device ports](assets/audio.webp){ loading=lazy }

![Dashboard — clock, calendar, weather, media, and quick-settings in one panel](assets/dashboard.webp){ loading=lazy }

![Alarms — alarms and a stopwatch](assets/alarm.webp){ loading=lazy }

![Podman — containers, images, and pods at a glance](assets/podman.webp){ loading=lazy }

![Media — now-playing controls for any MPRIS player](assets/spotify.webp){ loading=lazy }

![Notes Hub — scratchpad, notes, and todos](assets/notes.webp){ loading=lazy }

![Settings — the shell and the compositor's config.conf, with a flat name search](assets/settings.webp){ loading=lazy }

![KDE Connect — phone integration via Valent](assets/valent.webp){ loading=lazy }

![Keep Awake — a temporary idle inhibitor with a duration grid](assets/keep_awake.webp){ loading=lazy }

</div>

---

## Acknowledgements

Built on [Smithay] (compositor toolkit). Patterns and inventory borrowed from [niri](https://github.com/YaLTeR/niri) (focus oracle, hotplug, screencast portal, transactional resize), [mango](https://github.com/mangowm/mango) (feature inventory, IPC surface, default keybinds), [dwl](https://codeberg.org/dwl/dwl) (the original dwm-on-wlroots), [anvil](https://github.com/Smithay/smithay/tree/master/anvil) (Smithay's reference compositor), and [Hyprland](https://hypr.land) (color-management protocol shape).

Derived portions of mango, dwl, dwm, OkShell, niri, and noctalia are preserved under their respective licenses (see `licenses/`). margo is a pure-Smithay Rust compositor — it carries no wlroots, tinywl, or sway code.
