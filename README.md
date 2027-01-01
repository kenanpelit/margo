<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/margo-banner.svg">
    <img src="docs/assets/margo-banner-dark.svg" alt="margo" width="600">
  </picture>
</p>

<p align="center">
  <em>A Wayland tiling compositor — Rust + Smithay, tag-based, with a complete first-party desktop: GTK4 shell, lock screen, login manager, monitor profiles and CLI tooling.</em>
</p>

<p align="center">
  <a href="https://github.com/kenanpelit/margo/releases/latest"><img src="https://img.shields.io/github/v/release/kenanpelit/margo?label=release" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg" alt="License"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/rust-1.93%2B-orange?logo=rust" alt="Rust"></a>
  <a href="https://github.com/Smithay/smithay"><img src="https://img.shields.io/badge/built%20on-Smithay-blueviolet" alt="Smithay"></a>
  <a href="https://kenanpelit.github.io/margo/"><img src="https://img.shields.io/badge/docs-online-blue" alt="Docs"></a>
</p>

---

<blockquote align="center">
  <p><em>Margo is a deeply personal Linux desktop environment built by a single
  human amplified by AI — an experiment in whether one person can design,
  implement, and maintain a complete modern desktop stack alone.</em></p>
</blockquote>

---

**margo** is a Wayland compositor in the dwl/mango tradition — a Rust + [Smithay] port of [mango] with tags instead of workspaces, a deep tiling layout catalogue, and a complete first-party stack for everyday use: a GTK4 desktop shell (`mshell`) with bar / menus / notifications / OSD / settings UI, a control CLI (`mctl`), a screen locker (`mlock`), a login manager (`mlogind`) with a GTK4 greeter (`mgreet`), monitor profiles (`mlayout`), a screenshot helper (`mscreenshot`), an automatic power-profile manager (`mpower`), dictation (`mdikte`), an on-screen keyboard (`mkeys`), Mullvad VPN control (`mvpn`), a calendar (`mcal`), a folder-first music, radio and podcast player (`mtune`) and a tmux session manager (`mtm`). The whole stack ships from one workspace and one release. The compositor exposes a scriptable Unix control socket (`get` / `watch` / `dispatch`) plus the standard `ext-workspace` + `foreign-toplevel-list` protocols, so third-party bars (sfwbar, ironbar) work too — but you don't need one.

[Smithay]: https://github.com/Smithay/smithay
[mango]: https://github.com/mangowm/mango
[noctalia]: https://github.com/noctalia-dev/noctalia-shell

## Screenshots

<p align="center">
  <img src="docs/assets/showcase-desktop.webp" width="820" alt="The margo desktop with the mshell top bar">
</p>

Everything below comes with the default install, except Breathing, an official
plugin you add from Settings → Plugins. The whole shell recolours itself from
your wallpaper with Material You.

<table>
<tr>
<td align="center" width="25%"><img src="docs/assets/layout.webp" alt="Tiling layouts"><br><sub><b>Tiling layouts</b><br>11 layouts, per-tag</sub></td>
<td align="center" width="25%"><img src="docs/assets/cpu.webp" alt="System monitor"><br><sub><b>System monitor</b><br>CPU · memory · top processes</sub></td>
<td align="center" width="25%"><img src="docs/assets/dnsvpn.webp" alt="DNS / VPN"><br><sub><b>DNS / VPN</b><br>one-tap preset switching</sub></td>
<td align="center" width="25%"><img src="docs/assets/lyrics.webp" alt="Lyrics"><br><sub><b>Lyrics</b><br>synced, scrolling</sub></td>
</tr>
<tr>
<td align="center" width="25%"><img src="docs/assets/control.webp" alt="Control Center"><br><sub><b>Control Center</b><br>toggles · sliders · session</sub></td>
<td align="center" width="25%"><img src="docs/assets/network.webp" alt="Network"><br><sub><b>Network</b><br>Wi-Fi · wired · VPN</sub></td>
<td align="center" width="25%"><img src="docs/assets/breathing.webp" alt="Breathing"><br><sub><b>Breathing</b><br>guided wind-down (plugin)</sub></td>
<td align="center" width="25%"><img src="docs/assets/screenshot.webp" alt="Screenshot editor"><br><sub><b>Screenshot</b><br>region → annotate → copy</sub></td>
</tr>
<tr>
<td align="center" width="25%"><img src="docs/assets/launcher.webp" alt="App launcher"><br><sub><b>App launcher</b><br>fuzzy apps + 30 providers</sub></td>
<td align="center" width="25%"><img src="docs/assets/twilight.webp" alt="Twilight"><br><sub><b>Twilight</b><br>blue-light filter + schedule</sub></td>
<td align="center" width="25%"><img src="docs/assets/weather.webp" alt="Weather"><br><sub><b>Weather</b><br>forecast + hourly details</sub></td>
<td align="center" width="25%"><img src="docs/assets/audio.webp" alt="Audio mixer"><br><sub><b>Audio mixer</b><br>per-app volume + device ports</sub></td>
</tr>
<tr>
<td align="center" width="25%"><img src="docs/assets/dashboard.webp" alt="Dashboard"><br><sub><b>Dashboard</b><br>calendar · weather · what is next · media</sub></td>
<td align="center" width="25%"><img src="docs/assets/alarm.webp" alt="Alarms"><br><sub><b>Alarms</b><br>alarms · timers · stopwatch</sub></td>
<td align="center" width="25%"><img src="docs/assets/podman.webp" alt="Podman"><br><sub><b>Podman</b><br>containers · images · pods</sub></td>
<td align="center" width="25%"><img src="docs/assets/spotify.webp" alt="Media player"><br><sub><b>Media</b><br>now-playing controls</sub></td>
</tr>
<tr>
<td align="center" width="25%"><img src="docs/assets/notes.webp" alt="Notes Hub"><br><sub><b>Notes Hub</b><br>notes · todos · kanban · habits</sub></td>
<td align="center" width="25%"><img src="docs/assets/settings.webp" alt="Settings"><br><sub><b>Settings</b><br>shell + compositor, searchable</sub></td>
<td align="center" width="25%"><img src="docs/assets/valent.webp" alt="KDE Connect"><br><sub><b>KDE Connect</b><br>phone integration (Valent)</sub></td>
<td align="center" width="25%"><img src="docs/assets/keep_awake.webp" alt="Keep Awake"><br><sub><b>Keep Awake</b><br>temporary idle inhibitor</sub></td>
</tr>
</table>

<sub>A selection: the bar has 70 widgets, and most of them open a menu. More on the <a href="https://kenanpelit.github.io/margo/">documentation site</a>.</sub>

## Binaries

Each binary lives in its own top-level directory — the name links to it.

| Binary | Role |
| --- | --- |
| [`margo`](margo/) | Wayland compositor — DRM/KMS, tags, layout engine |
| [`start-margo`](start-margo/) | Watchdog supervisor — restart-on-crash, sd_notify, signal forwarding |
| [`mctl`](mctl/) | Compositor IPC + control CLI |
| [`mshell`](mshell/) | GTK4 desktop shell — bar, menus, OSD, in-app Settings |
| [`mshellctl`](mshellctl/) | Shell IPC CLI — menus, audio, cross-player media (MPRIS + MPD), mpv companion + video wallpaper, session, notifications |
| [`mlock`](mlock/) | Screen locker — `ext-session-lock-v1` + PAM |
| [`mlogind`](mlogind/) | Login / display manager — PAM, matugen-themed, TUI or GTK4 greeter |
| [`mgreet`](mgreet/) | Optional GTK4 graphical greeter for `mlogind` — per-output layer-shell |
| [`mpower`](mpower/) | Automatic power-profile manager — CPU + AC/battery aware |
| [`mdikte`](mdikte/) | Dictation — speech to text into the window in front, on this computer or by a service; files, meetings, a spoken assistant |
| [`mlayout`](mlayout/) | Named monitor profiles |
| [`mscreenshot`](mscreenshot/) | Screen / region / window capture |
| [`mkeys`](mkeys/) | On-screen keyboard — live xkb-derived legends, floating mode, function row + numpad, `zwp_virtual_keyboard` |
| [`mvpn`](mvpn/) | Mullvad VPN control — CLI + GTK4 layer-shell panel |
| [`mcal`](mcal/) | Calendar — local + remote ICS, CLI + in-shell UI |
| [`mtune`](mtune/) | Folder-first music player with internet radio and podcasts — GTK4 + GStreamer, MPRIS, tray, own bar pill + menu |
| [`mtm`](mtm/) | Native tmux session / layout / buffer / clipboard manager (Rust port of `tm.sh`) |
| [`mpicker`](mpicker/) | Native colour picker — frozen screencap + zoom lens |
| [`mdots`](mdots/) | Declarative package + dotfiles manager, Nix-aware TUI |
| [`mwizard`](mwizard/) | First-launch setup wizard launcher |
| [`mvisual`](mvisual/) | Interactive layout previewer — every tiling layout side by side, per-tag pinning rehearsal |
| [`margo-portal`](margo-portal/) | xdg-desktop-portal screencast / screenshot backend (D-Bus-activated, installed under `/usr/lib/margo/`) |
| [`mshell-privileged`](mshell-crates/mshell-privileged/) | mshell's one root helper — a fixed set of verbs, each with its own polkit action, every argument validated as root (installed under `/usr/lib/mshell/`) |
| [`mshellshare`](mshellshare/) | Portal screencast helper |

Library-only crates (`margo-config`, `margo-layouts`, `margo-fs`, `margo-logging`, `mlogind-proto`, `mvpn-proto`, `mplugin-sdk`, and the `mshell-crates/*` family) keep their descriptive prefix.

## Compositor highlights

- **Tags, not workspaces.** Nine multi-select tags; press the same tag twice to bounce back, several together to view a union, pin tags to a home monitor, regex-match windows into tags at map time.
- **Layouts that remember.** Eleven of them: tile, scroller, grid, monocle, deck, dwindle, center / right mirrors, a tile-grid mix (`tgmix`), a **floating** layout for a classic stacking desktop, and **mosaic**, [GNOME's content-aware self-arranging concept](https://blogs.gnome.org/tbernard/2023/07/26/rethinking-window-management/): windows keep their own size instead of a fixed grid, drag one onto another to swap places, and one that no longer fits moves itself to an empty tag. Each tag holds its own layout choice. On top sits an overview of all windows, with a jump mode that puts a letter on each one (`togglejump`).
- **Spring + bezier animations.** Niri-style spring physics with mid-flight retarget for window movement; bezier curves for open / close / tag / focus / layer transitions. SDF drop shadows, rounded corners (a radius per corner if you like), gradient borders, focus-fade opacity. Tag switches can skip the slide with `no_animation`.
- **Modern protocol stack.** `ext-session-lock-v1`, `ext-idle-notify-v1`, DMA-BUF screencopy, `pointer_constraints` + `relative_pointer`, `xdg_activation` with anti-focus-steal, runtime `wlr_output_management`, VBlank-accurate `presentation-time`, and `wp_color_management_v1` as an opt-in (`color_management = 1`).
- **Window rules by regex.** Float password prompts, pin apps to tags, screencast-blackout password managers, swallow terminal children, force CSD per-app, give one window its own border colours, or switch margo's shortcuts off inside a VM viewer (`shortcuts_inhibit:1`) — all by `app_id` / `title`, in Rust [`regex`](https://docs.rs/regex/latest/regex/#syntax) syntax. Sizes are pixels or fractions of the monitor (`width:50%`).
- **Keymodes that explain themselves.** One key opens a family of shortcuts; the bar, or a strip on screen, lists what each key does. `keymoderule` decides whether the normal shortcuts stay live, and whether the mode ends after one key or after a while.
- **Touchpad and keyboard.** Swipe and pinch gestures from two fingers up, held keys that repeat their bind, a touchpad toggle, separate acceleration for mouse and trackpad.
- **Displays.** Variable refresh rate (always, or only while a game is fullscreen) and 10-bit output per monitor. A monitor that is plugged in again gets its tags, layouts and windows back.
- **In step with its relatives.** New features of [mango] (up to 0.19.17), niri and Hyprland are ported regularly; the [changelog](CHANGELOG.md) names the source of each.
- **Twilight blue-light filter.** Static / Geo (sunrise-aware) / Manual / Schedule modes. Schedule mode reads sunsetr-compatible TOML presets from `~/.config/margo/twilight/` and interpolates in mired space between consecutive presets across the day; first run seeds a six-preset starter set the user can edit by hand or via `mctl twilight preset {list,set,remove,schedule}`.
- **Screen sharing without GNOME.** `margo-portal` serves ScreenCast (single windows and whole screens), Screenshot and GlobalShortcuts, with mshell's own source picker. No `xdg-desktop-portal-gnome` is needed.
- **Embedded scripting.** Drop `~/.config/margo/init.rhai`; call any compositor action from a sandboxed Rhai interpreter, hook `on_focus_change` / `on_tag_switch` / `on_window_open` / `on_window_close`.
- **Wallpaper drawn by the compositor.** `wallpaper_set` / `wallpaper_update` / `wallpaper_clear` actions and a `get wallpaper` topic: per output or `*`, every fit mode, a background colour and a crossfade. mshell hands its wallpaper to margo instead of keeping its own full-screen layer surfaces (about 100 MiB less GPU memory), and falls back to them if margo refuses.
- **Output mirroring.** `mirror_output` / `toggle_mirror` / `stop_mirror` show one monitor's picture on another (presentations, a projector); screencopy of a mirror target shows the mirrored picture and DPMS follows the source.
- **Minimize and restore.** Windows can be minimized and brought back, with per-tag application restore; `session_end reboot|poweroff|logout` closes every window gracefully before the session ends.
- **Hot reload.** `mctl reload` (or `Super+Ctrl+R`) re-applies window rules, key binds, monitor topology, animation curves, gestures — no logout.
- **DRM hotplug and scaled outputs.** Dock / undock, plug a second monitor mid-session; outputs come and go cleanly. Every monitor is kept in logical coordinates, so scaled and rotated outputs place windows, blur and captures correctly, and `wlr-output-management` mode changes (custom modes too) really apply.
- **Scriptable Unix-socket IPC.** A single control socket (`$MARGO_SOCKET`) speaks `get` / `watch` / `dispatch` as newline-delimited JSON — drive or observe the compositor from `mctl`, `socat`, or any script, no Wayland client needed. `mshell` subscribes to it for live state; third-party bars (sfwbar, ironbar) get the standard `ext-workspace` + `foreign-toplevel-list` protocols. (The legacy `dwl-ipc-v2` + the polled `state.json` were removed.)

## Supervisor (`start-margo`)

A small Rust watchdog launcher. Start your session through it instead of calling `margo` directly:

```bash
# DM session line (e.g. /usr/share/wayland-sessions/margo.desktop)
Exec=start-margo

# Or under uwsm, replacing the compositor leaf:
uwsm app -a start-margo -- start-margo
```

Three improvements over Hyprland's `start-hyprland`:

1. **Crash budget.** `--max-restarts 3 --restart-window-secs 60` by default — after that many crashes in the window the supervisor exits non-zero, returning the user to the DM instead of pinning a CPU on a respawn loop with a broken config. `start-hyprland` will respawn indefinitely.
2. **systemd `sd_notify`.** Emits `READY=1` after spawn and `STOPPING=1` on shutdown, so a `Type=notify` unit (uwsm's `wayland-wm@.service` template) sees the session as active without polling.
3. **Signal forwarding preserves the signal.** SIGTERM / SIGINT / SIGHUP are forwarded as-is, so margo's own teardown (Wayland surface destruction, ext-session-lock cleanup, `session.json` snapshot) runs end-to-end. `start-hyprland` always sends SIGTERM regardless of what it received.

Shared with `start-hyprland`: `PR_SET_PDEATHSIG(SIGKILL)` so a `kill -9 start-margo` cannot leave an orphaned compositor; `--path` for dev/staging margo builds; `--` to forward everything after it to margo.

Ready-to-copy session glue (a Wayland-session `.desktop`, a uwsm wrapper, the `margo-session` launcher, and a systemd drop-in) lives in [`contrib/sessions/`](contrib/sessions/) — see its README for the quick install.

## Lock highlights

- **`mlock`** uses `ext-session-lock-v1`, so the compositor cooperates: locked sessions stay locked across mlock crashes: margo starts mlock again (the `force_unlock` bind restarts it on demand, it never unlocks), and `loginctl unlock-session` from a TTY is the only unlock without the password prompt. Renders a blurred wallpaper, large clock, time-of-day greeting, avatar (`~/.face` or AccountsService), frosted password card with shake-on-fail and an attempt counter. Authenticates the session owner via PAM. Battery indicator and `F1/F2/F3` power keys with a two-press confirmation banner.

## Login manager (`mlogind` + `mgreet`)

- **`mlogind`** is a first-party **login / display manager**, forked from [lemurs](https://github.com/coastalwhite/lemurs) (MIT/Apache-2.0) and brought under the workspace. It runs as a systemd service on a bare VT — no compositor needed to log in — presenting a greeter (user field + session switcher + password) that is GTK4 and multi-monitor (`mgreet`) by default or a built-in `ratatui` TUI, authenticating through PAM, and launching the chosen X11 / Wayland session (margo included). Themed from the margo **matugen** palette via `$`-variables in `/etc/mlogind/variables.toml`; `sudo mlogind sync-theme` repaints it from the active wallpaper so the greeter matches the desktop. Power controls (`F1` Shutdown / `F2` Reboot / `F3` Suspend) and opt-in fingerprint login (`pam_fprintd`). The package ships its config + PAM + systemd unit to `/etc` (inert until you `systemctl enable mlogind`); it never auto-replaces your current display manager.
- **`mgreet`** is the default **GTK4 graphical greeter** for `mlogind` (`[display] host = "gui"` in `/etc/mlogind/config.toml`). It renders as a per-output `gtk4-layer-shell` surface under a throwaway root `margo` instance — so a login card lands on *every* connected monitor at its own native mode, which the older `cage`-based greeter couldn't do — carrying the same matugen theme, the wallpaper as a blurred backdrop, and the `~/.face` avatar so the login screen matches the desktop across all screens. Privileged PAM auth stays in `mlogind`; `mgreet` is the unprivileged front-end that hands captured credentials back over a one-shot socket. If `margo` / `mgreet` / `mctl` can't start it falls back to `cage`, then to the in-process `ratatui` TUI on the bare VT — so it can never lock you out. Preview it non-destructively (no PAM, power keys inert) with `mgreet --preview`.

## Shell (`mshell`)

A first-party GTK4 + relm4 + gtk4-layer-shell desktop shell that subscribes to margo's Unix IPC socket (`watch state`) for live compositor state. No need to wire up an external shell unless you want one — `mshell` ships with everything below preconfigured, and Settings opens as a panel under the bar, like the menus.

- **One design.** Every menu, settings page and plugin panel is built from the same parts: one header, flat lists, three widths, one way to mark what is chosen. Red deletes, amber warns. Text keeps a contrast of at least 4.5:1 on every built-in theme. Settings → Guide → Components shows the parts live; the rules are in [`DESIGN.md`](mshell-crates/mshell-frame/DESIGN.md).
- **Bar with 70 widgets.** Tags with focused, occupied and urgent states, the layout switcher, active window, clock, media, a **Tune** pill (`mtune`), lyrics, network throughput, CPU, audio, power and battery, Bluetooth, VPN, tray, notifications, a privacy light for mic, camera and screen, lock keys, the active keymode and more. Any of them goes in any slot of the top or bottom bar, and hidden groups unfold on hover. The full list is in [Bar widgets](https://kenanpelit.github.io/margo/widgets/).
- **Tabbed dashboard (`mdash`).** The header names only what wants something: a low battery, a waiting agent session, an AI limit that runs out, updates. Below it are Today (calendar, weather, what runs now and what is next, notifications, media, timers), Controls (the sliders and every quick setting this machine has), System and Tools. `mshellctl menu mdash <today|controls|system|tools>` opens a given tab; Settings → Widgets → Mdash sets the tab order and cards.
- **Menus for the basics.** A clock menu with a calendar and world clocks, a session menu (`super+delete`) for lock, logout, suspend, reboot and shutdown with a 3-second countdown on its number keys, and a notification center with history and Do Not Disturb.
- **OSD.** Volume, brightness and network changes, and the keys of the active keymode. Position and size are yours to set.
- **Wallpaper.** Per-tag wallpapers, an optional rotation timer, a picture of the day from Bing or NASA, a brightness slider and video wallpapers; `mshellctl wallpaper next/prev/random` for scripts. margo draws it (see above).
- **Idle.** Dim, lock and suspend after times you set. The **Keep Awake** menu holds them off for as long as you say; its **sleep timer** pauses your players and then suspends.
- **Launcher.** Type as soon as it opens (every menu with a text field takes your typing at once); fuzzy or exact matching, hidden apps, and 30 providers, many behind a prefix: `fs` finds files and `fc` searches inside them, `dl <link>` downloads a video, `.` finds symbols, `timer 10m tea` timers and reminders (English and Turkish), `cc` Claude Code sessions and `ai` to ask Claude, `svc` systemd units, `pass` with OTP and autotype, `case`, `nv` Neovim projects, `yt`, a calculator and more.
- **System tools.** A Storage menu that shows what fills your disks and frees space safely, UFW firewall (rules, presets, boot state), System Updates (Arch news first, background upgrade with a live log, per-package rollback, `.pacnew` review), USB drives (mount, LUKS), SMART health, a CPU dashboard (processes, pause/resume, per-app grouping, hardware, pinned systemd services), Podman, Host Monitor and SSH port forwards, crash and journal investigation, and a dock (`mdock`) as a pill or a standalone per-output strip. Root actions ask through polkit. Most go through `mshell-privileged`, whose prompts name exactly what root will do; Storage clean-up and service switches run fixed commands with `pkexec`.
- **Everyday helpers.** An AI chat (Gemini, OpenAI, Anthropic, Ollama or your own endpoint) with a prompt library, AI Agents (whether your Claude, Codex and Antigravity plans last, what Claude Code and Hermes used, and their sessions to go on with), GitHub and Discord voice panels, a Notes Hub with todos, Kanban boards and habits, alarms, timers and Pomodoro, an Eye Care break reminder, Screen Time, a download queue, a drag-and-drop file Shelf, translate (select text, press a key), OCR, QR sharing and synced lyrics.
- **Settings UI.** Categories in the KDE System Settings way, with **Bar** and **Widgets** exposing every pill and menu as its own page. Each page shows what you changed and has a Defaults button; search lands on the matching row. **Display profiles** remember a layout for each set of monitors and put it back when you dock. A profile kept in a dotfiles repo is followed live. Live preview, debounced reload — slider drags don't thrash the compositor.
- **Theming.** Optional matugen-style palette (`mshell-matugen`) generates wallpaper-derived themes that drive both the shell and the compositor border / focus colours.
- **WASM plugins.** Declarative, sandboxed widgets — a `manifest.toml` describes a bar pill (or a full WASM-rendered panel) that any git repo can ship. [margo-plugins](https://github.com/kenanpelit/margo-plugins) holds the official ones (Breathing, Ambient Sound and more); installs go through Settings → Plugins with per-plugin capability grants (process / network / clipboard, deny by default). Author one with [`mplugin-sdk`](mplugin-sdk/).

## Music player (`mtune`)

A native **folder-first** music player — point it at one or more roots and it
plays everything under them; there is no library database to curate. A
de-branded fork of [Amberol](https://gitlab.gnome.org/World/amberol), vendored
into the workspace and re-themed to the margo look with a live matugen palette.

- **Radio and podcasts** — internet radio station discovery, saved stations and
  custom stream URLs; podcast search and RSS subscriptions with episode resume
  and played state. Dropped streams reconnect with a short backoff.
- **Folder library** with an off-thread recursive scanner, an on-disk tag index
  (mtime-invalidated), and a debounced inotify watcher that keeps the queue live
  as files come and go. Config: `~/.config/margo/mtune.toml` or Settings → Tune.
- **Full interop** — MPRIS + MPRIS `TrackList`, a `StatusNotifierItem` tray, and
  a supplementary `org.margo.Tune` D-Bus interface for the library / queue.
- **Dedicated shell surface** — a **Tune bar pill** (queue position + elapsed /
  total, scroll to skip) and a panel with **Queue / Library / Radio** tabs, a
  draggable seek bar, transport, shuffle / repeat, a speed control and the
  folder / playlist actions. Not the generic MPRIS pill.
- **`mshellctl media`** — cross-player control (MPRIS + native MPD, weighted
  auto-pick or an explicit target) drives mtune like any other player; the
  `org.margo.Tune` D-Bus interface above covers what's mtune-specific.
- Playback speed with **pitch held constant** (`scaletempo`), **playlists**
  (m3u / pls, open + save), **resume** on launch (volume included), compact **mini / strip**
  window skins, **desktop notifications** on track / setting change, and a
  **start-hidden-in-tray** mode (`mtune --hidden`).

## Install

The repository ships a single installer, [`install.sh`](install.sh), that
detects your distribution and does the right thing — build, install, and
uninstall. Clone the repo and run it:

```bash
git clone https://github.com/kenanpelit/margo
cd margo
./install.sh            # build + install (detects distro)
./install.sh uninstall  # remove margo
./install.sh --help
```

It installs every binary (compositor + shell + helpers), the
`margo-portal` screencast/screenshot backend, the Wayland session entry,
example configs and layouts, and shell completions.

### Arch / CachyOS

**From the AUR** (recommended) — [`margo-git`](https://aur.archlinux.org/packages/margo-git)
builds the full stack from GitHub HEAD; any AUR helper resolves the
dependencies and builds it:

```bash
paru -S margo-git        # or: yay -S margo-git
```

It's a VCS (`-git`) package — re-running the same command rebuilds against
the latest `main`. Uninstall with `pacman -Rns margo-git`.

**From the repo** — `./install.sh` runs the bundled `PKGBUILD` through
`makepkg` + `pacman` (handy when working on the tree locally):

```bash
./install.sh            # makepkg build + pacman install
./install.sh uninstall  # pacman -R margo-git
```

### Ubuntu / Debian

> **Requires GTK ≥ 4.20.** margo's GTK4 bindings need GTK 4.19+, so
> **Ubuntu 24.04 LTS (GTK 4.14) is not supported** — and `apt upgrade`
> won't help, because an LTS keeps the same GTK for its lifetime. Use
> **Ubuntu 25.10+ / 26.04 LTS** (or any distro with GTK 4.20+). The
> installer verifies the GTK version up front and stops early with a
> clear message on older releases.

The Ubuntu path installs the build dependencies via `apt`, bootstraps a
current Rust toolchain with `rustup` if the system one is too old (margo
is Rust edition 2024), builds `gtk4-layer-shell` from source when it
isn't packaged, then compiles and installs to `/usr`. Every installed
path is recorded in `/usr/local/share/margo/install-manifest.txt`, so
`uninstall` removes exactly what was added.

```bash
./install.sh deps       # install build dependencies only (optional)
./install.sh            # deps + Rust + build + install
./install.sh uninstall  # remove (reads the install manifest)
```

### Manual (any distro)

```bash
# three builds, not one: with `--workspace` margo panics at startup (cargo would share the shell's features with it)
./scripts/build-groups.sh run compositor cargo build --release --locked
./scripts/build-groups.sh run shell cargo build --release --locked --features mshell/wasm-plugins
./scripts/build-groups.sh run mtune cargo build --release --locked

for bin in margo start-margo mctl mshell mshellctl mshellshare mlock mlogind mgreet \
           mpower mdikte mlayout mscreenshot mkeys mvpn mcal mtune mtm mpicker mdots mvisual mwizard; do
  sudo install -Dm755 target/release/$bin /usr/bin/$bin
done
sudo install -Dm644 margo.desktop /usr/share/wayland-sessions/margo.desktop
# mshell's root helper and its polkit policy (fixed paths, required for most privileged actions)
sudo install -Dm755 target/release/mshell-privileged /usr/lib/mshell/mshell-privileged
sudo install -Dm644 mshell-crates/mshell-privileged/data/org.margo.mshell.privileged.policy \
  /usr/share/polkit-1/actions/org.margo.mshell.privileged.policy
```

The screencast portal (`margo-portal`, its `.portal` file, D-Bus service and user unit) is easiest to take from the
`PKGBUILD`'s `package()` or `./install.sh`, which install everything above.

System dependencies: `wayland`, `libinput`, `libxkbcommon`, `seatd`, `mesa`, `libdrm`, `pixman`, `pipewire`, `cairo`, `pango`, `pam`, `gtk4` (≥ 4.20), `gtk4-layer-shell`, `libadwaita`, `gstreamer` + `gst-plugins-base` / `gst-plugins-good` (`mtune`), `xorg-xwayland` (optional). Runtime: `grim`, `slurp`, `wl-clipboard` for screenshots; `wlr-randr` for live monitor re-layout; `notify-send` (libnotify) for `mscreenshot`'s notification action buttons and media notifications; `mpv` (libmpv, build- and runtime-required) for `mshellctl play`'s mpv companion window control + video wallpaper, with optional `yt-dlp` for its `play`/`download` commands; optional `gst-libav` / `gst-plugins-bad` for `mtune` playback of AAC / M4A / ALAC / WMA and extra containers.

### Nix flake

```bash
nix run github:kenanpelit/margo
```

The flake exposes `packages.default` (the whole stack, built in the PKGBUILD's three feature-isolated cargo groups), a `devShells.default` with `rust-analyzer` + `clippy`, `nixosModules.margo` (`programs.margo.enable`: the UWSM session entry, portal, mshell/mpower/mdikte user services and the lock screen's PAM service) and `homeManagerModules.margo` (`wayland.windowManager.margo`: `~/.config/margo/config.conf` from Nix, checked with `mctl check-config`). See [docs/install.md](docs/install.md#nix-flake).

## Configure

All user config lives in `~/.config/margo/`:

```
~/.config/margo/
├── config.conf        # margo — compositor
├── init.rhai          # margo — optional startup script (see Scripting)
├── mtune.toml         # mtune — music player settings
├── layout_*.conf      # mlayout — monitor profiles
├── twilight/          # mshell / mctl — blue-light filter
│   ├── schedule.conf  #   HH:MM → preset name lines
│   └── presets/       #   <name>.toml (static_temp + static_gamma)
└── mshell/            # mshell — shell config, themes, wallpapers
```

Start with the **[Configuration guide](https://kenanpelit.github.io/margo/configuration/)**; every option is documented in the **[full key reference](https://kenanpelit.github.io/margo/config-reference/)**, and a complete annotated `config.conf` ships at [`margo/src/config.example.conf`](margo/src/config.example.conf). Hot-reloadable — `mctl reload` (or `Super+Ctrl+R`) re-applies window rules, key binds, monitor topology, animation curves. Saving the file does it too, unless `auto_reload_config` is off.

```ini
# config.conf — small excerpt
borderpx          = 3
border_radius     = 12
focused_opacity   = 1.0
unfocused_opacity = 0.9

tagrule = id:1, layout_name:scroller, monitor_name:DP-3
tagrule = id:7, layout_name:scroller, monitor_name:eDP-1

windowrule = tags:1, appid:^Kenp$
windowrule = isfloating:1, width:640, height:260, title:^(Authentication Required|Unlock Keyring)$

animation_clock_move = spring
animation_clock_tag  = bezier
animation_curve_open = 0.16,1.0,0.30,1.0

bind = super,       Return, spawn, kitty
bind = super,       q,      killclient
bind = super+ctrl,  s,      sticky_window
bind = super+ctrl,  r,      reload_config
bind = alt,         l,      spawn, mlock
bind = NONE,        Print,  spawn, mshellctl screenshot region
```

Validate before reloading:

```bash
mctl check-config
```

## At a glance

A quick taste — the full CLI surface is in **[Companion tools](https://kenanpelit.github.io/margo/companion-tools/)** (or `<tool> --help`).

```bash
# Compositor inspection
mctl status                          # per-output: focused / tags / layout
mctl clients --tag 2                 # every window on tag 2 (table)
mctl outputs --json | jq '.[].name'
mctl focused                         # `app_id · title`, scriptable

# Compositor control
mctl dispatch togglefullscreen
mctl dispatch view 4                 # tag bitmask 4 = tag 3
mctl reload

# Twilight (built-in blue-light filter)
mctl twilight status                 # current temp / phase / source
mctl twilight set mode=schedule      # switch to preset schedule
mctl twilight preset list            # all presets + the active schedule
mctl twilight preset set evening 2300 92
mctl twilight preset schedule set 19:00 evening

# Layout profiles
mlayout suggest                      # propose & activate a preset
mlayout set vertical-ext-top         # apply a saved profile

# Screenshots & recording — one front door, the shell's own engine
mshellctl screenshot region          # in-shell selector → file + clipboard
mshellctl screenshot region --save   # region → file only
mshellctl screenshot window          # focused window
mshellctl screenshot full --delay 3  # whole layout, 3-second countdown in the bar
mshellctl screenshot cancel          # call a delayed shot off
mshellctl screenrecord toggle full   # start/stop recording the whole layout
mshellctl menu screenshot            # the GUI front of the same engine

# Shell
mshellctl menu mdash                 # bring up the tabbed dashboard
mshellctl menu mdash controls        # …straight on its quick-settings tab
mshellctl timer add 10m tea          # a reminder (also "14:30 meeting", "yarın 09:00 kahve")
mshellctl ufw status                 # firewall state and numbered rules
mshellctl sleep-timer start 30       # pause the players in 30 minutes, then suspend
mshellctl session lock               # lock the session
mshellctl wallpaper next             # cycle wallpaper

# Media (any MPRIS player + native MPD, mtune included)
mshellctl media next                 # skip track on the best-scoring active player
mshellctl media toggle mtune         # play/pause, targeting mtune specifically
mshellctl media status               # name, state, track — scriptable
```

## Scripting

Drop `~/.config/margo/init.rhai`; margo evaluates it at startup.

```rhai
// Auto-tag Spotify into tag 8
on_window_open(|| {
    if focused_appid() == "spotify" {
        dispatch("tagview", [tag(8)]);
    }
});

// Cycle the wallpaper when you land on tag 9
on_tag_switch(|| {
    if current_tag() == 9 {
        spawn("mshellctl wallpaper next");
    }
});
```

Engine: [Rhai] (pure Rust, sandboxed by default). Guide: **[Scripting](https://kenanpelit.github.io/margo/scripting/)** — every hook + callable action; engine internals in [`docs/scripting-design.md`](docs/scripting-design.md).

[Rhai]: https://rhai.rs

## Documentation

- **[Documentation site](https://kenanpelit.github.io/margo/)** — install, configuration, scripting, design notes (mkdocs-material).
- [`CHANGELOG.md`](CHANGELOG.md) — release-by-release history (Keep-a-Changelog).
- [`road_map.md`](road_map.md) — what's shipped, what's queued, design trade-offs.
- [`docs/`](docs/) — design notes for in-flight features and the post-install validation checklist.
- `mctl --help`, `mctl actions --verbose`, `mshellctl --help`, `mlock --help`, `mlayout --help`, `mscreenshot --help` — generated from source, always current.

## Acknowledgements

Built on [Smithay]. The compositor is a Rust rewrite of [mango](https://github.com/mangowm/mango) (which forked [dwl](https://codeberg.org/dwl/dwl), itself a dwm-on-wlroots descendant) — the tag model, pertag, and layout algorithms trace back through that line. The shell (mshell) is a fork of OkShell. Wayland protocol code is ported from [niri](https://github.com/YaLTeR/niri) (foreign-toplevel write-side, ext-workspace, virtual-pointer), and mshell widgets reimplement patterns from [noctalia](https://github.com/noctalia-dev/noctalia-shell). margo additionally borrows architectural patterns (not code) from niri (focus oracle, hotplug, screencast portal, transactional resize), [anvil](https://github.com/Smithay/smithay/tree/master/anvil) (Smithay's reference compositor) and [Hyprland](https://hypr.land) (color-management protocol shape). `mlock` follows the architecture of [nlock](https://github.com/OldUser101/nlock) and [waylock](https://codeberg.org/ifreund/waylock).

Derived portions are preserved under their respective licenses — see `licenses/`: mango, dwl, OkShell, niri (GPL-3.0-or-later), dwm and noctalia (MIT). margo is **GPL-3.0-or-later**. (margo is a pure-Smithay Rust compositor; it carries no wlroots, tinywl or sway code, so those upstream licenses are not included.)

## License

GPL-3.0-or-later. See [`LICENSE`](LICENSE).

<p align="center">
  <img src="docs/assets/margo-icon.svg" alt="margo" width="48"><br>
  <sub>GPL-3.0-or-later</sub>
</p>
