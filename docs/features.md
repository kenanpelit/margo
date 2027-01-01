# Features

A tour of what margo ships. margo is a Rust-native Wayland compositor **plus** a
complete first-party desktop stack — there is no GNOME/KDE underneath. This page
is the map; each section links to the detailed guide.

## Compositor

The [Smithay](https://github.com/Smithay/smithay)-based tiling compositor, in
the dwl/mango tradition — **tags instead of workspaces**, driven by `mctl`.

- **9 tiling layouts** — tile, scroller (PaperWM-style, the default), grid,
  monocle, deck, dwindle, and more; each tag remembers its own. Set with
  `setlayout <name>`, cycle with `switch_layout`. See
  [Configuration → Layouts](configuration.md#layouts).
- **Floating layout** — `setlayout floating` (or `taglayout` / `default_layout`)
  gives a classic stacking desktop: the tag's windows auto-float with a cascade
  and re-tile when you switch back to a tiling layout.
- **Mosaic layout** — `setlayout mosaic`, [GNOME's content-aware self-arranging
  concept](https://blogs.gnome.org/tbernard/2023/07/26/rethinking-window-management/):
  windows keep their own size (honouring each app's real min/max hints) instead
  of a fixed grid, reflowing automatically as you open and close them. Drag one
  window onto another to swap places (`drag_tile_to_tile`); a window that no
  longer fits even at its own minimum size moves itself to the first empty tag
  (`mosaic_auto_overflow_tag`), or, if you'd rather it stay put, shrinks to a
  small always-visible "peek" in the corner instead (`mosaic_overflow_stack`).
- **Dispatch actions** — the full keybind/IPC verb catalogue (focus, move,
  resize, scratchpad, overview, summon/focusapp, …). Always-current list:
  `mctl actions --verbose`.
- **Animations** — spring / bezier window + layer motion, pre-baked into LUTs.
- **Twilight** — built-in blue-light filter with geo/schedule phases
  (`mctl twilight`).
- **Built-in xdg-desktop-portal** — native ScreenCast backend (window + monitor
  share). See [Built-in portal](portal-design.md).
- **HDR + colour management** — see [HDR + colour management](hdr-design.md).
- **XWayland**, output hotplug, and a [Wayland protocol matrix](protocol-matrix.md)
  / [comparison](protocol-comparison.md) against the other compositors.
- **Window / tag / layer rules** — regex matching to place, float,
  size, or tag clients. See [Configuration → rules](configuration.md#window-rules).
- **Scripting engine** — Rhai scripting hooks. See
  [Scripting](scripting.md) and the [design notes](scripting-design.md).

## Desktop shell (mshell)

The GTK4 + relm4 shell hosting the bars, menus, settings, and dashboard.

- **Bars + widgets** — top/bottom bars with 50+ pills. Full reference:
  **[Bar widgets](widgets.md)**.
- **mdash dashboard** — a tabbed dashboard at the top centre: a header with
  one power button and chips for what wants something, and **Today**
  (calendar, weather, events + unread notifications, media, timers),
  **Controls** (sliders + the quick settings that can act), **System** (CPU /
  memory / temperature / disk, battery and power profile, network, updates,
  whether the AI plans last) and **Tools** (menu launchers by kind). `mshellctl menu mdash [today|controls|system|tools]`; see
  [Bar widgets → mdash](widgets.md#mdash-dashboard).
- **Control Center** — quick-settings menu (sliders + toggle grid).
- **Settings** — in-shell GTK settings for the whole stack (Appearance, Bar,
  Widgets, Network, Bluetooth, Power, Sound, Animations, Keybinds, Calendar, AI,
  Toasts, and more).
- **Notifications** — first-party center with history, inline reply, sounds,
  progress, and Do Not Disturb.
- **Toasts** — corner cards announcing *state changes* (power, audio device,
  network, Bluetooth, VPN, power profile, keyboard layout, DND, Game Mode, …),
  separate from app notifications. Per-event switches in Settings → Toasts;
  `mshellctl toast` is the `notify-send` equivalent.
- **OSD** — volume / brightness value pulses.
- **Launcher** — app / calc / ssh / sysinfo / emoji providers, plus prefix
  providers such as `yt` (YouTube search, Watch later, favourite channels,
  history and resume, played in the mpv companion), `case <text>`
  (naming-convention converter), `nv` (reopen Neovim sessions / projects
  in the terminal), `fs` (file search over home, home plus extra folders
  or the whole system, optionally USB disks — see
  [Configuration](configuration.md#launcher-file-search-fs)) and `timer`
  (one-line timers and reminders — `timer 10m tea`, `timer 14:30 meeting`,
  `timer yarın 9:00 kahve` — with a live "Rings at …" preview), `.`
  (symbols: ~200 curated characters plus ~2900 math symbols from the
  mathsym plugin, found by description, LaTeX command — `.\leq`,
  `.mathbb{R}` —, Lean input name — `.le`, `.Ga` —, code point —
  `.U+2264`, `.8804` — or a pasted character; Enter copies), `dl <link>`
  (download a video or its audio with yt-dlp into the Downloads queue);
  type `;` in
  the launcher for the full prefix list.
- **Material You theming** — matugen palette extraction from the wallpaper,
  applied across the shell, the compositor border, and the login screen.
- **Game Mode** — one toggle drops compositor effects, enables Do Not Disturb,
  and holds the idle inhibitor (`mshellctl gamemode toggle`). Opt-in extras
  (Settings → Game Mode): a power profile while it is on (restored after,
  unless you changed it by hand meanwhile), hide the bars / standalone dock,
  no volume / brightness OSD, no shell wallpaper windows, pause media and
  clear notification pop-ups on enter, and `on_enter` / `on_exit` hook
  commands (`sh -c`). Leaving puts back exactly what entering changed.
- **WASM plugins** — capability-sandboxed plugin runtime (wasmtime). See
  [WASM plugins](mplugins-wasm-design.md).
- **Music player (`mtune`)** — a folder-first player with its own bar pill +
  menu (seek bar, transport, speed, playlists), MPRIS + tray, internet
  radio (radio-browser.info, starred + custom stations) and podcasts
  (iTunes / RSS, played state, resume), and a `mshellctl mtune` CLI. See [Companion tools → mtune](companion-tools.md#mtune).

## Companion binaries

Standalone tools that ship with margo. Full guide:
[Companion tools](companion-tools.md).

| Tool | Role |
| --- | --- |
| `mctl` | Compositor IPC client — control + introspect margo. |
| `mshellctl` | Shell IPC client — toggle menus, query state, media control, mpv companion + video wallpaper, `mtune`. |
| `mvpn` | Mullvad VPN control (CLI + GTK panel). |
| `mcal` | Calendar — local + remote ICS (read-only), CLI + Settings → Calendar. |
| `mtune` | Folder-first music player — GTK4 + GStreamer, MPRIS, tray, own bar pill + menu. |
| `mkeys` | On-screen keyboard. |
| `mpicker` | Screen colour picker. |
| `mscreenshot` | Screenshot CLI (region / window / output). |
| `mpower` | Automatic power-profile manager (CPU + AC/battery aware). |
| `mdikte` | Dictation into the window in front; audio files, meetings, a spoken assistant. |
| `mlock` | Lock screen (PAM + ext-session-lock-v1). |
| `mlogind` | Login / display manager (PAM); GTK4 multi-monitor greeter by default. |
| `mgreet` | GTK4 graphical login greeter for `mlogind` — per-output, matugen-themed. |
| `mlayout` | Saved tiling-layout snapshots. |
| `mdots` | Declarative Arch package + dotfiles manager (pacman/AUR/Flatpak/Nix, SOPS/age secrets). |
| `start-margo` | Hang-aware session supervisor (systemd watchdog, restart backoff). |

## Configuration & IPC

- **[Configuration](configuration.md)** — the `config.conf` guide (layouts,
  dispatch actions, keybindings, gestures, rules) and the
  [full annotated reference](config-reference.md).
- **[IPC](ipc.md)** — the `mctl ↔ margo` Unix socket (`get` / `watch` /
  `dispatch`) and the `mshellctl ↔ mshell` D-Bus surface.
- **[Scripting](scripting.md)** — automating the desktop.
- **[Install](install.md)** — packaged installer + manual build.

> The website (<https://kenanpelit.github.io/margo/>) is the canonical,
> always-current documentation.
