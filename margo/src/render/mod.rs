//! Custom render elements (shader-based) used by margo's renderer.

pub mod blur;
pub mod clipped_surface;
pub mod config_error_overlay;
pub mod damage_band;
pub mod drag_highlight;
pub mod group_tabs;
pub mod hdr_metadata;
pub mod icc_lut;
pub mod linear_composite;
pub mod namespaced;
pub mod offscreen_pool;
pub mod open_close;
pub mod resize_render;
pub mod rounded_border;
pub mod rounded_solid;
pub mod shader_cache;
pub mod shadow;
pub mod text;
pub mod window_capture;

/// A configured colour as the renderer blends it. Config colours carry
/// straight alpha, smithay blends `src + dst * (1 - a)`: without the
/// multiplication a colour at 10 % adds ten times its light.
pub fn premultiplied([r, g, b, a]: [f32; 4]) -> [f32; 4] {
    [r * a, g * a, b * a, a]
}

/// Each corner's share of an element's radius (top left, top right,
/// bottom right, bottom left) — `MargoState::corner_shape`.
pub type CornerShape = [f32; 4];

/// Evenly rounded corners.
pub const ROUND: CornerShape = [1.0; 4];

/// The per-corner radii a shader gets: `radius` scaled by `shape`.
pub fn corner_radii(radius: f32, shape: CornerShape) -> [f32; 4] {
    shape.map(|s| radius * s)
}
