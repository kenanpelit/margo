# Wayland protocols: margo, niri, Hyprland and mango

What each compositor offers to its clients, counted the same way for all four.

> **Counted 2026-12-28** at the latest releases: margo 6.5.1, niri 26.04,
> Hyprland 0.57.2, mango 0.19.22.

> **Companion:** [`protocol-matrix.md`](protocol-matrix.md) is the internal view:
> for each protocol margo offers, whether it is implemented and how it is tested.

## The count

| Compositor | Globals | Shared protocols | Its own | Built on |
|---|:---:|:---:|:---:|---|
| **Hyprland** 0.57.2 | 73 | 62 | 11 | C++, own implementation |
| **margo** 6.5.1 | 58 (60 with the opt-in ones) | 58 | — | Rust, smithay |
| **mango** 0.19.22 | 56 | 56 | — | C, wlroots 0.20 + SceneFX |
| **niri** 26.04 | 44 | 43 | 1 | Rust, smithay |

One line of the count is one **global**: an interface name a client finds in the
registry. It assumes a session with the default configuration, on hardware that
supports everything, with XWayland where the compositor runs it itself.

Earlier versions of this page counted macros for margo and niri, source files for
Hyprland and constructor calls for mango. Those numbers (58, 41, 69, ~55) can't be
compared with each other or with the ones above.

A bigger number is not a better compositor. Forty globals are in all four, and they
carry nearly everything a desktop does.

## Where they differ

✅ offered · **opt-in** offered after a setting · — not offered. The names follow
[wayland.app](https://wayland.app/protocols/).

### Frame timing, colour and buffers

| Protocol | margo | niri | Hyprland | mango | What it is for |
|---|:---:|:---:|:---:|:---:|---|
| linux-drm-syncobj | opt-in | — | ✅ | ✅ | Explicit sync, mostly for NVIDIA. margo: `syncobj_enable = 1` |
| color-management | opt-in | — | ✅ | — | Colour management. margo: `color_management = 1`, see below |
| color-representation | ✅ | — | — | ✅ | Alpha mode and YCbCr matrix of a buffer |
| fifo | ✅ | — | ✅ | — | Frames shown in order, without a busy loop |
| commit-timing | ✅ | — | ✅ | — | A frame shown at a given time |
| tearing-control | — | — | ✅ | ✅ | Lowest latency in games, at the price of tearing |
| content-type | ✅ | — | ✅ | — | A window says it is a game, a video or a photo |
| alpha-modifier | ✅ | — | ✅ | ✅ | Opacity of a whole surface |
| single-pixel-buffer | ✅ | — | ✅ | ✅ | Solid colours without a buffer |
| background-effect | — | ✅ | ✅ | — | A window asks for blur behind it |

### Capture

| Protocol | margo | niri | Hyprland | mango | What it is for |
|---|:---:|:---:|:---:|:---:|---|
| image-copy-capture | ✅ | — | ✅ | ✅ | The successor of `wlr-screencopy` |
| capture source: monitor | ✅ | — | ✅ | ✅ | What to capture: a whole monitor |
| capture source: window | ✅ | — | ✅ | ✅ | What to capture: a single window |
| wlr-export-dmabuf | — | — | — | ✅ | Older capture path |

### Windows and session

| Protocol | margo | niri | Hyprland | mango | What it is for |
|---|:---:|:---:|:---:|:---:|---|
| security-context | ✅ | ✅ | ✅ | — | Sandboxed apps get fewer rights |
| xdg-dialog | ✅ | — | ✅ | — | Modal dialogs |
| xdg-toplevel-tag | ✅ | — | ✅ | — | A stable name for a window, for rules |
| xdg-toplevel-icon | ✅ | — | — | — | A window brings its own icon |
| xdg-system-bell | ✅ | — | ✅ | — | The terminal bell |
| wlr-output-power | ✅ | — | ✅ | ✅ | Monitors off and on from outside |
| xdg-foreign v1 (two globals) | — | — | — | ✅ | The older version; all four have `v2` |

### Input

| Protocol | margo | niri | Hyprland | mango | What it is for |
|---|:---:|:---:|:---:|:---:|---|
| tablet v2 | — | ✅ | ✅ | ✅ | Pen tablets |
| pointer-warp | ✅ | — | ✅ | — | An app moves the pointer |
| text-input v1 | — | — | ✅ | — | The older version; all four have `v3` |

### XWayland and upkeep

| Protocol | margo | niri | Hyprland | mango | What it is for |
|---|:---:|:---:|:---:|:---:|---|
| xwayland-shell | ✅ | — | ✅ | ✅ | X11 windows matched to surfaces. niri leaves X11 to xwayland-satellite |
| xwayland-keyboard-grab | ✅ | — | — | — | Keyboard grabs of X11 apps such as VM viewers |
| wl_fixes | — | — | — | ✅ | Lets a client drop its registry |
| wl_drm | — | — | ✅ | ✅ | Mesa's old buffer path. niri asks Mesa for it, so it depends on the Mesa version there |

margo shows its two XWayland globals to XWayland only, so `wayland-info` doesn't
list them.

### Their own

- **Hyprland:** `hyprland_ctm_control`, `hyprland_focus_grab`, `hyprland_global_shortcuts`,
  `hyprland_input_capture`, `hyprland_lock_notifier`, `hyprland_surface`,
  `hyprland_toplevel_export`, `hyprland_toplevel_mapping`,
  `hyprland_workspace_image_capture_source`, and the hotkey protocols
  `vicinae_hotkey` and `xx_hotkey`.
- **niri:** `mutter_x11_interop`.

## In all four

- **Core:** `wl_compositor`, `wl_subcompositor`, `wl_shm`, `wl_seat`, `wl_output`,
  `wl_data_device_manager`
- **Windows:** `xdg_wm_base`, `xdg_activation_v1`, `zxdg_decoration_manager_v1`,
  `org_kde_kwin_server_decoration_manager`, `zxdg_exporter_v2`, `zxdg_importer_v2`,
  `zwlr_layer_shell_v1`
- **Buffers and scaling:** `zwp_linux_dmabuf_v1`, `wp_viewporter`, `wp_presentation`,
  `wp_fractional_scale_manager_v1`
- **Input:** `zwp_pointer_constraints_v1`, `zwp_relative_pointer_manager_v1`,
  `zwp_pointer_gestures_v1`, `wp_cursor_shape_manager_v1`, `zwp_text_input_manager_v3`,
  `zwp_input_method_manager_v2`, `zwp_virtual_keyboard_manager_v1`,
  `zwlr_virtual_pointer_manager_v1`, `zwp_keyboard_shortcuts_inhibit_manager_v1`
- **Clipboard:** `zwp_primary_selection_device_manager_v1`, `ext_data_control_manager_v1`,
  `zwlr_data_control_manager_v1`
- **Bars and tools:** `ext_workspace_manager_v1`, `ext_foreign_toplevel_list_v1`,
  `zwlr_foreign_toplevel_manager_v1`, `zwlr_screencopy_manager_v1`
- **Monitors:** `zxdg_output_manager_v1`, `zwlr_output_manager_v1`,
  `zwlr_gamma_control_manager_v1`, `wp_drm_lease_device_v1`
- **Session:** `ext_session_lock_manager_v1`, `ext_idle_notifier_v1`,
  `zwp_idle_inhibit_manager_v1`

## What margo lacks

- **Pen tablets.** The global is withdrawn on purpose: margo doesn't pass tablet
  events on yet, and offering it made apps believe there was a tablet
  (`road_map.md`, W2.3).
- **Tearing.** smithay's DRM backend has no asynchronous page flip yet; the pull
  requests are open upstream. `allow_tearing` is accepted for mango configurations
  and does nothing.
- **HDR output.** With `color_management = 1` clients can describe their colours, but
  margo still puts out SDR ([design notes](hdr-design.md)).
- **Background effect.** margo blurs by its own window and layer rules; a client can't
  ask for it.

mango has HDR on a separate branch without SceneFX. In the release its renderer has no
colour transforms, so `wp_color_manager_v1` never appears.

## Merged, but not in a release yet

- **niri:** `ext_image_copy_capture`, `wp_pointer_warp_v1`, `xx_hotkey`.
- **Hyprland:** `wp_color_representation_manager_v1`.

## Counting again

- **margo:** `wayland-info` in a running session, plus the two XWayland globals.
- **niri:** the `*State::new` calls in `src/niri.rs` and `src/backend/tty.rs`. Leave out
  what stands behind `#[cfg(test)]`.
- **Hyprland:** the `&…_interface` arguments in `ProtocolManager.cpp` and
  `ImageCaptureSource.cpp`, and the defaults of the settings around them.
- **mango:** the `wlr_*_create` calls in `src/main.c` and the files it starts, read with
  the renderer's `features` in mind.
