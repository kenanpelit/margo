//! Per-window border rendering.
//!
//! Uses `RoundedBorderElement` (a GLES pixel shader) to draw anti-aliased
//! rounded rectangles.

use smithay::{
    backend::renderer::element::Id,
    backend::renderer::utils::CommitCounter,
    utils::{Logical, Point, Rectangle, Scale},
};

use crate::{
    layout::Rect,
    render::rounded_border::RoundedBorderElement,
    state::{MargoClient, MargoState},
};

#[derive(Debug)]
pub struct ClientBorder {
    id: Id,
    commit: CommitCounter,
    geom: Rect,
    width: f32,
    radius: f32,
    /// Each corner's outer radius (`border_radius_corners`); `radius` is
    /// the largest.
    corners: [f32; 4],
    color: [f32; 4],
    gradient: Gradient,
}

/// A border's gradient: `color` → `end` along `angle`, over `frame` (the
/// window's own border box, or with `border_gradient_monitor` its
/// monitor, in global logical coordinates). `end == color` is solid.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Gradient {
    pub end: [f32; 4],
    /// Radians; 0 runs left → right, π/2 top → bottom.
    pub angle: f32,
    pub frame: Option<Rect>,
}

impl Default for ClientBorder {
    fn default() -> Self {
        Self {
            id: Id::new(),
            commit: CommitCounter::default(),
            geom: Rect::default(),
            width: 0.0,
            radius: 0.0,
            corners: [0.0; 4],
            color: [0.0; 4],
            gradient: Gradient::default(),
        }
    }
}

impl ClientBorder {
    pub fn update(
        &mut self,
        geom: Rect,
        width: f32,
        corners: [f32; 4],
        color: [f32; 4],
        gradient: Gradient,
    ) {
        let radius = corners.into_iter().fold(0.0, f32::max);
        if self.geom != geom
            || self.width != width
            || self.corners != corners
            || self.color != color
            || self.gradient != gradient
        {
            self.geom = geom;
            self.width = width;
            self.radius = radius;
            self.corners = corners;
            self.color = color;
            self.gradient = gradient;
            self.commit.increment();
        }
    }
}

/// The border colour a client settles on (no focus crossfade running).
pub(crate) fn color_for(state: &MargoState, client_idx: usize, focused: bool) -> [f32; 4] {
    colors_for(state, client_idx, focused).0
}

/// The border's start and end colour a client settles on: the end is the
/// start unless a gradient end (`focuscolor_end` / `bordercolor_end`) is
/// set for the colour picked.
pub(crate) fn colors_for(
    state: &MargoState,
    client_idx: usize,
    focused: bool,
) -> ([f32; 4], [f32; 4]) {
    let c = &state.clients[client_idx];
    let cfg = &state.config;
    let solid = |color: margo_config::Rgba| (color.0, color.0);
    let lit = focused || c.is_overview_hovered;
    if c.is_urgent {
        solid(cfg.urgentcolor)
    } else if let Some(color) = c.focus_color.filter(|_| lit) {
        // Window rule colours (Hyprland 599ff9042) beat the role colours.
        solid(color)
    } else if let Some(color) = c.border_color.filter(|_| !lit) {
        solid(color)
    } else if focused && c.is_in_scratchpad {
        // mango `scratchpadcolor`: the focused scratchpad window.
        solid(cfg.scratchpadcolor)
    } else if c.is_overlay {
        solid(cfg.overlaycolor)
    } else if c.is_global {
        solid(cfg.globalcolor)
    } else if c.is_fullscreen {
        solid(cfg.maximizescreencolor)
    } else if let Some(color) = cfg.floatingcolor.filter(|_| focused && c.is_floating) {
        // The focused floating window, so a float over the tiled stack is
        // told apart at a glance. Unset → falls through to `focuscolor`.
        solid(color)
    } else if lit {
        // Overview hover reuses focuscolor so the user can see at a
        // glance which thumbnail a click would activate without
        // shifting actual keyboard focus on every cursor wiggle.
        (
            cfg.focuscolor.0,
            cfg.focuscolor_end.unwrap_or(cfg.focuscolor).0,
        )
    } else {
        (
            cfg.bordercolor.0,
            cfg.bordercolor_end.unwrap_or(cfg.bordercolor).0,
        )
    }
}

/// How far a crossfade has come from `initial` to `target`, judged by the
/// channel that changes most (1 when nothing changes).
fn crossfade_progress(initial: [f32; 4], current: [f32; 4], target: [f32; 4]) -> f32 {
    let (i, span) = (0..4)
        .map(|i| (i, target[i] - initial[i]))
        .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
        .unwrap_or((0, 0.0));
    if span.abs() < 1e-4 {
        1.0
    } else {
        ((current[i] - initial[i]) / span).clamp(0.0, 1.0)
    }
}

fn lerp(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

pub fn refresh(state: &mut MargoState) {
    let focused = state.focused_client_idx();
    let n = state.clients.len();
    for idx in 0..n {
        refresh_client(state, idx, focused);
    }
}

/// Recompute the border for a single client. The per-surface commit
/// handler uses this: only the committing window's geometry can have
/// changed on a commit, so re-deriving *every* client's border — each a
/// `window.geometry()` `with_states` lock — on every commit was O(n)
/// waste under video/typing load (n windows committing → n² geometry
/// reads per second).
pub fn refresh_one(state: &mut MargoState, idx: usize) {
    if idx >= state.clients.len() {
        return;
    }
    let focused = state.focused_client_idx();
    refresh_client(state, idx, focused);
}

fn refresh_client(state: &mut MargoState, idx: usize, focused: Option<usize>) {
    let (geom, width, hide) = {
        let c = &state.clients[idx];
        let mon_idx = c.monitor;
        let visible = mon_idx < state.monitors.len()
            && c.is_visible_on(mon_idx, state.monitors[mon_idx].current_tagset());
        // Hide the border for the duration of an open transition.
        // The OpenCloseRenderElement is drawing the surface scaled
        // around `c.geom`'s centre, so a full-slot border around it
        // would visibly precede the window into existence by ~180 ms.
        // Letting the border pop in at the end of the open
        // animation matches niri/Hyprland behaviour and is far less
        // jarring than the alternative.
        let hide = c.no_border
            || c.is_fullscreen
            || !visible
            || c.opening_animation.is_some()
            || state.hide_border_when_single(idx);

        // The border has to wrap the *actual* on-screen content,
        // not the layout-reserved rect: Electron clients (Helium
        // browser, Spotify, Discord) silently clamp our
        // `xdg_toplevel.configure(size)` against their internal
        // min-size and render narrower than we asked, leaving a
        // wallpaper strip between the visible window and the
        // border drawn at `c.geom`.
        //
        // Three cases:
        //
        //   1. A resize-snapshot is in flight. The renderer is
        //      drawing a captured texture *scaled to `c.geom`* and
        //      hiding the live surface, so the visible content
        //      fills the interpolated slot exactly. Border tracks
        //      `c.geom`.
        //
        //   2. A move/spring animation is running with no snapshot
        //      (pure translate, dimensions unchanged). The slot's
        //      `width/height` already match the buffer; tracking
        //      `c.geom` is the same as tracking the buffer. Either
        //      works, but `c.geom` is cheaper.
        //
        //   3. Steady state OR mid-animation when the buffer
        //      doesn't match the slot. Always clamp the border
        //      box to `min(actual, slot)`. This is the case the
        //      old `!anim.running` gate left uncovered: when
        //      Helium/Spotify settle at a buffer size smaller
        //      than the slot we requested, the post-settle frame
        //      would draw the border at the slot rect even though
        //      the live surface only covered a sub-rectangle.
        // Read the client-declared geometry rect. `loc` is the
        // offset of the "drawable area" within the wl_buffer
        // (Electron clients sometimes report a non-zero loc to
        // exclude shadow / titlebar). `size` is the declared
        // visible size — what the client thinks is on-screen.
        let geom_rect = c.window.geometry();
        let actual = geom_rect.size;
        // `snapshot_pending` covers the gap between
        // arrange_monitor flagging a resize transition and the
        // renderer actually capturing a texture for it: arrange
        // runs `border::refresh` synchronously, but the snapshot
        // capture only fires on the next render. Without rolling
        // `pending` into `active`, the arrange-time refresh would
        // shrink the border to `actual` while the next render's
        // `ResizeRenderElement` paints the snapshot stretched to
        // the full slot — that's the "border ve pencere bağımsız
        // haraket ediyor" mismatch the user sees on Spotify
        // during super+r.
        let snapshot_active = c.resize_snapshot.is_some() || c.snapshot_pending;
        // Clamp to the visible bounds: a buffer rendered at
        // c.geom.loc covers (c.geom.loc, geometry.size); the
        // rest is clipped to the slot anyway. Clipping the
        // border to `min(actual, slot)` makes the frame hug
        // whatever the user actually sees.
        let g = if snapshot_active {
            c.geom
        } else {
            c.geom.clamped_to_actual_size(actual.w, actual.h)
        };
        let border_shrunk_to_actual = g != c.geom;

        // Diagnostic — fires when something interesting is
        // happening (deviation from slot, mid-flight animation,
        // non-zero geometry offset, or active snapshot). Includes
        // `loc` so we can spot Electron-style buffer offsets that
        // would otherwise be invisible to the existing
        // `slot vs actual` summary.
        if border_shrunk_to_actual
            || c.animation.running
            || snapshot_active
            || geom_rect.loc.x != 0
            || geom_rect.loc.y != 0
            || (actual.w != 0 && actual.w != c.geom.width)
            || (actual.h != 0 && actual.h != c.geom.height)
        {
            tracing::trace!(
                "border[{}]: slot={}x{}+{}+{} geom_loc={}+{} geom_size={}x{} drawn={}x{} \
                     anim={} snap={} shrunk={}",
                c.app_id.as_str(),
                c.geom.width,
                c.geom.height,
                c.geom.x,
                c.geom.y,
                geom_rect.loc.x,
                geom_rect.loc.y,
                actual.w,
                actual.h,
                g.width,
                g.height,
                c.animation.running,
                snapshot_active,
                border_shrunk_to_actual,
            );
        }

        (g, c.border_width as f32, hide)
    };
    let is_focused = focused == Some(idx);
    let (color, end) = if hide {
        ([0.0; 4], [0.0; 4])
    } else if state.clients[idx].opacity_animation.running
        && state.clients[idx].opacity_animation.current_border_color != [0.0, 0.0, 0.0, 0.0]
    {
        // Focus crossfade is in flight — use the interpolated
        // colour from `tick_animations`. Reading directly off the
        // animation struct keeps the cross-fade visible *between*
        // arrange passes too (every render driven by an
        // animation tick refreshes this). A gradient's end colour
        // crossfades alongside, from the other focus state's end.
        let oa = &state.clients[idx].opacity_animation;
        let t = crossfade_progress(
            oa.initial_border_color,
            oa.current_border_color,
            oa.target_border_color,
        );
        let (from_start, from_end) = colors_for(state, idx, !is_focused);
        let (to_start, to_end) = colors_for(state, idx, is_focused);
        let current = oa.current_border_color;
        if from_start == from_end && to_start == to_end {
            // Solid on both sides: the end is the interpolated colour.
            (current, current)
        } else {
            (current, lerp(from_end, to_end, t))
        }
    } else {
        colors_for(state, idx, is_focused)
    };
    let gradient = Gradient {
        end,
        angle: state.config.border_gradient_angle.to_radians(),
        frame: if end != color && state.config.border_gradient_monitor {
            state
                .monitors
                .get(state.clients[idx].monitor)
                .map(|m| m.monitor_area)
        } else {
            None
        },
    };
    // Overview-selected thumbnail gets a thicker border so the
    // keyboard / pointer pick reads at a glance even at small
    // thumbnail sizes. Multiplier is config-driven, default 1.6
    // (clamped 1.0–4.0). Hidden borders stay at 0.
    let mut effective = if hide { 0.0 } else { width };
    if !hide && state.is_overview_open() && state.clients[idx].is_overview_hovered {
        let mul = state
            .config
            .overview_selected_border_multiplier
            .clamp(1.0, 4.0);
        effective *= mul;
    }
    // The border is a concentric ring around the (rounded) window: its
    // INNER edge must match the window's corner radius (`border_radius`)
    // so it hugs the content with no gap, and its OUTER edge is that
    // radius plus the border width. The shader derives the inner radius as
    // `radius - border_width`, so pass `border_radius + width` as the outer
    // radius → inner == the window's radius. A square window
    // (border_radius 0) keeps a square border.
    // Per corner (`border_radius_corners`): a square corner stays square.
    let corners = crate::render::corner_radii(state.client_radius(idx), state.corner_shape())
        .map(|base| if base > 0.0 { base + effective } else { 0.0 });
    state.clients[idx]
        .border
        .update(geom, effective, corners, color, gradient);
}

pub fn render_elements(
    state: &MargoState,
    output_loc: Point<i32, Logical>,
    _scale: Scale<f64>,
    program: smithay::backend::renderer::gles::GlesPixelProgram,
) -> Vec<RoundedBorderElement> {
    let mut out = Vec::with_capacity(state.clients.len());
    for client in state.clients.iter() {
        if let Some(element) = render_element_for_client(client, output_loc, program.clone()) {
            out.push(element);
        }
    }
    out
}

pub fn render_element_for_client(
    client: &MargoClient,
    output_loc: Point<i32, Logical>,
    program: smithay::backend::renderer::gles::GlesPixelProgram,
) -> Option<RoundedBorderElement> {
    if client.border.width <= 0.0 || client.border.color[3] <= 0.0 {
        return None;
    }

    let b = &client.border;
    let w = b.width.ceil() as i32;

    let geom = Rectangle::new(
        (b.geom.x - w - output_loc.x, b.geom.y - w - output_loc.y).into(),
        (b.geom.width + 2 * w, b.geom.height + 2 * w).into(),
    );

    // The gradient frame relative to the element: its own box, or the
    // monitor (`border_gradient_monitor`) so neighbours line up.
    let frame = match b.gradient.frame {
        Some(m) => Rectangle::new(
            (m.x - (b.geom.x - w), m.y - (b.geom.y - w)).into(),
            (m.width, m.height).into(),
        ),
        None => Rectangle::from_size(geom.size),
    };
    Some(
        RoundedBorderElement::new(
            b.id.clone(),
            geom,
            b.color,
            b.radius,
            b.width,
            1.0,
            b.commit,
            program,
        )
        .with_corners(b.corners)
        .with_gradient(b.gradient.end, b.gradient.angle, frame),
    )
}
