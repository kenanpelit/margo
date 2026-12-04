//! Anti-aliased rounded-rectangle border, drawn as a single ring via a
//! custom GLES pixel shader.
//!
//! One [`RoundedBorderShader`] is compiled per `GlesRenderer` (lazy, on
//! first use). For each visible client we emit a single
//! [`RoundedBorderElement`] sized to the *outer* bounding box of the
//! border frame. The fragment shader does an SDF rounded-rect minus an
//! inner SDF rounded-rect to produce the ring shape with smooth edges.
//!
//! Visual model (matches CSS `border-radius`):
//! ```text
//!   outer corner radius  = `radius`            (configurable)
//!   inner corner radius  = max(radius - bw, 0) (derived)
//!   border thickness     = `bw`
//! ```

use crate::render::shader_cache::ShaderSlot;
use std::cell::RefCell;

use smithay::backend::renderer::{
    element::{Element, Id, Kind, RenderElement, UnderlyingStorage},
    gles::{
        GlesError, GlesFrame, GlesPixelProgram, GlesRenderer, Uniform, UniformName, UniformType,
    },
    utils::{CommitCounter, DamageSet, OpaqueRegions},
};
use smithay::utils::{Buffer as BufferCoord, Logical, Physical, Rectangle, Scale, Size, Transform};

/// Compiled shader program — shared across all `RoundedBorderElement`
/// instances drawn on the same `GlesRenderer`.
#[derive(Debug, Clone)]
pub struct RoundedBorderShader(pub GlesPixelProgram);

impl RoundedBorderShader {
    /// Compile the program once. Call again is fine — the GLES driver
    /// will return the same handle after the first link.
    pub fn compile(renderer: &mut GlesRenderer) -> Result<Self, GlesError> {
        let program = renderer.compile_custom_pixel_shader(
            FRAG_SRC,
            &[
                UniformName::new("u_color", UniformType::_4f),
                UniformName::new("u_color_end", UniformType::_4f),
                UniformName::new("u_angle", UniformType::_1f),
                UniformName::new("u_grad_origin", UniformType::_2f),
                UniformName::new("u_grad_size", UniformType::_2f),
                UniformName::new("u_radii", UniformType::_4f),
                UniformName::new("u_border_width", UniformType::_1f),
            ],
        )?;
        Ok(Self(program))
    }
}

thread_local! {
    /// Renderer-scoped (GLES context lives on a single thread) compile cache.
    /// Smithay's `GlesPixelProgram` is `Arc`-backed so cloning is cheap.
    static CACHED: RefCell<ShaderSlot<RoundedBorderShader>> = const { RefCell::new(ShaderSlot::Pending) };
}

/// Get the program, compiling it if not yet built. Must be called from
/// the render thread (where the GLES context is current).
pub fn shader(renderer: &mut GlesRenderer) -> Option<RoundedBorderShader> {
    CACHED.with(|slot| {
        slot.borrow_mut()
            .get_or_compile("rounded_border", || RoundedBorderShader::compile(renderer))
            .cloned()
    })
}

/// One per visible window. `geometry` is the *outer* logical rect of the
/// border frame (i.e. window-geom expanded by `border_width` on each side).
#[derive(Debug, Clone)]
pub struct RoundedBorderElement {
    id: Id,
    /// Outer logical rect of the border frame.
    geometry: Rectangle<i32, Logical>,
    color: [f32; 4],
    /// Gradient end colour (== `color` for a solid border), its angle in
    /// radians, and the box it spans relative to this element (logical).
    color_end: [f32; 4],
    angle: f32,
    gradient_frame: Rectangle<i32, Logical>,
    /// Outer corner radius in logical pixels (the largest corner's; the
    /// damage band is sized by it).
    radius: f32,
    /// Each corner's outer radius (top left, top right, bottom right,
    /// bottom left), logical pixels.
    radii: [f32; 4],
    /// Border thickness in logical pixels.
    border_width: f32,
    alpha: f32,
    commit: CommitCounter,
    program: GlesPixelProgram,
}

impl RoundedBorderElement {
    pub fn new(
        id: Id,
        geometry: Rectangle<i32, Logical>,
        color: [f32; 4],
        radius: f32,
        border_width: f32,
        alpha: f32,
        commit: CommitCounter,
        program: GlesPixelProgram,
    ) -> Self {
        Self {
            id,
            geometry,
            color,
            color_end: color,
            angle: 0.0,
            gradient_frame: Rectangle::from_size(geometry.size),
            radius,
            radii: [radius; 4],
            border_width,
            alpha,
            commit,
            program,
        }
    }
}

impl RoundedBorderElement {
    /// Round each corner by its own outer radius (top left, top right,
    /// bottom right, bottom left; none above the element's `radius`).
    pub fn with_corners(mut self, radii: [f32; 4]) -> Self {
        self.radii = radii.map(|r| r.min(self.radius));
        self
    }

    /// Paint `color` → `end` along `angle` (radians; 0 = left → right)
    /// across `frame`, relative to this element in logical pixels.
    pub fn with_gradient(
        mut self,
        end: [f32; 4],
        angle: f32,
        frame: Rectangle<i32, Logical>,
    ) -> Self {
        self.color_end = end;
        self.angle = angle;
        self.gradient_frame = frame;
        self
    }
}

impl Element for RoundedBorderElement {
    fn id(&self) -> &Id {
        &self.id
    }

    fn current_commit(&self) -> CommitCounter {
        self.commit
    }

    fn src(&self) -> Rectangle<f64, BufferCoord> {
        Rectangle::from_size(
            self.geometry
                .size
                .to_f64()
                .to_buffer(1.0, Transform::Normal),
        )
    }

    fn transform(&self) -> Transform {
        Transform::Normal
    }

    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.geometry.to_physical_precise_round(scale)
    }

    fn opaque_regions(&self, _scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        // Conservative: a rounded ring has anti-aliased corners → not opaque.
        OpaqueRegions::default()
    }

    fn alpha(&self) -> f32 {
        self.alpha
    }

    fn kind(&self) -> Kind {
        Kind::Unspecified
    }

    fn damage_since(
        &self,
        scale: Scale<f64>,
        commit: Option<CommitCounter>,
    ) -> DamageSet<i32, Physical> {
        // If the caller knows about the current commit, nothing changed since
        // last frame — emit no damage so the renderer can skip this element
        // entirely. We bump `commit` whenever geometry / color / radius
        // actually change (see `border.rs::ClientBorder::update`).
        if commit == Some(self.commit) {
            return DamageSet::default();
        }
        // Only the ring changes: the interior is transparent, and damaging
        // it made a border colour fade re-composite the whole window.
        let (edge, corner) = crate::render::damage_band::border_band(
            self.border_width * scale.x as f32,
            self.radius * scale.x as f32,
        );
        DamageSet::from_slice(&crate::render::damage_band::ring_rects(
            self.geometry.size.to_physical_precise_round(scale),
            edge,
            corner,
        ))
    }
}

impl RenderElement<GlesRenderer> for RoundedBorderElement {
    fn draw(
        &self,
        frame: &mut GlesFrame<'_, '_>,
        _src: Rectangle<f64, BufferCoord>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        _opaque_regions: &[Rectangle<i32, Physical>],
        _cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), GlesError> {
        // We override `src`/`size` so that smithay's `build_texture_mat`
        // produces a tex_matrix that maps `dst` pixels to `v_coords ∈ [0, 1]²`
        // — required for our SDF shader to read position correctly. The
        // `_src` parameter passed in (from `Element::src()`) is ignored.
        let buf_size: Size<i32, BufferCoord> = Size::from((dst.size.w, dst.size.h));
        let src = Rectangle::from_size(buf_size.to_f64());

        // Logical → physical scale factor for converting border thickness
        // and corner radius (stored in logical pixels) to the pixel-space
        // SDF math the shader runs in.
        let scale = if self.geometry.size.w > 0 {
            dst.size.w as f32 / self.geometry.size.w as f32
        } else {
            1.0
        };
        let physical_radius = self.radius * scale;
        let physical_border = self.border_width * scale;

        // Shade only the ring: the interior comes out fully transparent, so
        // running the SDF over it (once more per damaged window pixel) is
        // wasted fill.
        let (edge, corner) =
            crate::render::damage_band::border_band(physical_border, physical_radius);
        let ring = crate::render::damage_band::ring_rects(dst.size, edge, corner);
        let damage = crate::render::damage_band::clip_damage(damage, &ring);
        if damage.is_empty() {
            return Ok(());
        }

        frame.render_pixel_shader_to(
            &self.program,
            src,
            dst,
            buf_size,
            Some(&damage),
            self.alpha,
            &[
                Uniform::new("u_color", self.color),
                Uniform::new("u_color_end", self.color_end),
                Uniform::new("u_angle", self.angle),
                Uniform::new(
                    "u_grad_origin",
                    [
                        self.gradient_frame.loc.x as f32 * scale,
                        self.gradient_frame.loc.y as f32 * scale,
                    ],
                ),
                Uniform::new(
                    "u_grad_size",
                    [
                        (self.gradient_frame.size.w.max(1) as f32) * scale,
                        (self.gradient_frame.size.h.max(1) as f32) * scale,
                    ],
                ),
                Uniform::new("u_radii", self.radii.map(|r| r * scale)),
                Uniform::new("u_border_width", physical_border),
            ],
        )
    }

    fn underlying_storage(&self, _renderer: &mut GlesRenderer) -> Option<UnderlyingStorage<'_>> {
        None
    }
}

/// SDF-based rounded-rectangle ring fragment shader.
///
/// `size` and `vert_position` are provided automatically by smithay's
/// pixel-shader scaffold. We compute the signed-distance to the outer
/// rounded rect minus the signed-distance to the inner rounded rect to
/// get a ring with smooth (1-pixel) anti-aliased edges.
const FRAG_SRC: &str = r#"
precision mediump float;

uniform float alpha;
uniform vec2 size;
uniform vec4 u_color;
uniform vec4 u_color_end;
uniform float u_angle;
uniform vec2 u_grad_origin;
uniform vec2 u_grad_size;
uniform vec4 u_radii;
uniform float u_border_width;

varying vec2 v_coords;

// The radius of the corner nearest `p` (centred, y down); r = (top left,
// top right, bottom right, bottom left).
float pick_corner(vec2 p, vec4 r) {
    return p.x < 0.0 ? (p.y < 0.0 ? r.x : r.w) : (p.y < 0.0 ? r.y : r.z);
}

float sd_rounded_rect(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + vec2(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2(0.0))) - r;
}

void main() {
    // Fragment position in pixels, centered.
    vec2 p = v_coords * size - size * 0.5;
    vec2 outer_b = size * 0.5;

    float radius = pick_corner(p, u_radii);
    float outer_d = sd_rounded_rect(p, outer_b, radius);

    // Inner geometry (the hole).
    vec2 inner_b = outer_b - vec2(u_border_width);
    float inner_r = max(radius - u_border_width, 0.0);
    float inner_d = sd_rounded_rect(p, inner_b, inner_r);

    // Anti-aliased ring mask: inside outer (negative outer_d) AND outside
    // inner (positive inner_d). 1px transition each.
    float aa = 1.0;
    float outer_a = 1.0 - smoothstep(-aa, aa, outer_d);
    float inner_a = 1.0 - smoothstep(-aa, aa, inner_d);
    float ring = outer_a * (1.0 - inner_a);

    // Gradient: project the pixel (in the gradient frame, centred) on the
    // angle's direction, normalised so the frame's extreme corners map to
    // 0 and 1. A solid border has u_color_end == u_color.
    vec2 dir = vec2(cos(u_angle), sin(u_angle));
    vec2 q = v_coords * size - u_grad_origin - u_grad_size * 0.5;
    float reach = abs(dir.x) * u_grad_size.x * 0.5 + abs(dir.y) * u_grad_size.y * 0.5;
    float t = clamp(dot(q, dir) / max(reach, 1.0) * 0.5 + 0.5, 0.0, 1.0);
    vec4 color = mix(u_color, u_color_end, t);

    // Pre-multiplied alpha output.
    float a = color.a * alpha * ring;
    gl_FragColor = vec4(color.rgb * a, a);
}
"#;

/// Draws the ring on a real GPU (skipped without a render node): a solid
/// border is one colour all round; a 0° gradient runs from `color` on the
/// left edge to `end` on the right.
#[cfg(test)]
mod gpu_tests {
    use super::*;
    use smithay::backend::allocator::Fourcc;
    use smithay::backend::renderer::{Bind, ExportMem, Frame, Offscreen, Renderer};

    const SIZE: i32 = 64;

    fn draw(renderer: &mut GlesRenderer, element: &RoundedBorderElement) -> Vec<u8> {
        let size = Size::<i32, Physical>::from((SIZE, SIZE));
        let mut tex: smithay::backend::renderer::gles::GlesTexture = renderer
            .create_buffer(Fourcc::Abgr8888, (SIZE, SIZE).into())
            .expect("offscreen buffer");
        let mut fb = renderer.bind(&mut tex).expect("bind");
        {
            let mut frame = renderer
                .render(&mut fb, size, Transform::Normal)
                .expect("render");
            frame
                .clear(
                    smithay::backend::renderer::Color32F::new(0.0, 0.0, 0.0, 1.0),
                    &[Rectangle::from_size(size)],
                )
                .expect("clear");
            let dst = Rectangle::from_size(size);
            element
                .draw(&mut frame, element.src(), dst, &[dst], &[], None)
                .expect("draw");
            let _ = frame.finish().expect("finish");
        }
        let mapping = renderer
            .copy_framebuffer(
                &fb,
                Rectangle::from_size((SIZE, SIZE).into()),
                Fourcc::Abgr8888,
            )
            .expect("copy");
        renderer.map_texture(&mapping).expect("map").to_vec()
    }

    fn pixel(px: &[u8], x: i32, y: i32) -> [u8; 3] {
        let i = ((y * SIZE + x) * 4) as usize;
        [px[i], px[i + 1], px[i + 2]]
    }

    #[test]
    fn a_gradient_border_runs_from_its_colour_to_its_end() {
        let Some(mut renderer) = crate::render::blur::gpu_tests::renderer() else {
            eprintln!("no render node: skipped");
            return;
        };
        let program = RoundedBorderShader::compile(&mut renderer)
            .expect("shader")
            .0;
        let red = [1.0, 0.0, 0.0, 1.0];
        let blue = [0.0, 0.0, 1.0, 1.0];
        let element = |end| {
            RoundedBorderElement::new(
                Id::new(),
                Rectangle::from_size((SIZE, SIZE).into()),
                red,
                0.0,
                8.0,
                1.0,
                CommitCounter::default(),
                program.clone(),
            )
            .with_gradient(end, 0.0, Rectangle::from_size((SIZE, SIZE).into()))
        };

        let solid = draw(&mut renderer, &element(red));
        assert_eq!(pixel(&solid, 3, 32), [255, 0, 0]);
        assert_eq!(pixel(&solid, SIZE - 4, 32), [255, 0, 0]);
        assert_eq!(pixel(&solid, 32, 32), [0, 0, 0], "the inside stays clear");

        let gradient = draw(&mut renderer, &element(blue));
        let left = pixel(&gradient, 3, 32);
        let right = pixel(&gradient, SIZE - 4, 32);
        assert!(left[0] > 200 && left[2] < 55, "left edge is red: {left:?}");
        assert!(
            right[2] > 200 && right[0] < 55,
            "right edge is blue: {right:?}"
        );
        let top = pixel(&gradient, 32, 3);
        assert!(
            (100..=155).contains(&top[0]) && (100..=155).contains(&top[2]),
            "the middle of the top edge is half way: {top:?}"
        );
    }

    #[test]
    fn each_corner_takes_its_own_radius() {
        let Some(mut renderer) = crate::render::blur::gpu_tests::renderer() else {
            eprintln!("no render node: skipped");
            return;
        };
        let program = RoundedBorderShader::compile(&mut renderer)
            .expect("shader")
            .0;
        let red = [1.0, 0.0, 0.0, 1.0];
        let element = RoundedBorderElement::new(
            Id::new(),
            Rectangle::from_size((SIZE, SIZE).into()),
            red,
            24.0,
            8.0,
            1.0,
            CommitCounter::default(),
            program,
        )
        .with_corners([24.0, 0.0, 0.0, 0.0]);
        let px = draw(&mut renderer, &element);
        // Read back in GL row order: find which row is the top by the
        // rounded corner — only one of the four corner pixels is clear.
        let corners = [
            pixel(&px, 1, 1),
            pixel(&px, SIZE - 2, 1),
            pixel(&px, SIZE - 2, SIZE - 2),
            pixel(&px, 1, SIZE - 2),
        ];
        let clear: Vec<usize> = (0..4).filter(|&i| corners[i] == [0, 0, 0]).collect();
        assert_eq!(clear.len(), 1, "one rounded corner: {corners:?}");
        // Which read-back row is the output's top: draw a strip there.
        let top_first = {
            let size = Size::<i32, Physical>::from((SIZE, SIZE));
            let mut tex: smithay::backend::renderer::gles::GlesTexture = renderer
                .create_buffer(Fourcc::Abgr8888, (SIZE, SIZE).into())
                .expect("offscreen buffer");
            let mut fb = renderer.bind(&mut tex).expect("bind");
            {
                let mut frame = renderer
                    .render(&mut fb, size, Transform::Normal)
                    .expect("render");
                let black = smithay::backend::renderer::Color32F::new(0.0, 0.0, 0.0, 1.0);
                frame
                    .clear(black, &[Rectangle::from_size(size)])
                    .expect("clear");
                let strip = Rectangle::from_size((SIZE, 4).into());
                let white = smithay::backend::renderer::Color32F::new(1.0, 1.0, 1.0, 1.0);
                frame.draw_solid(strip, &[strip], white).expect("strip");
                let _ = frame.finish().expect("finish");
            }
            let mapping = renderer
                .copy_framebuffer(
                    &fb,
                    Rectangle::from_size((SIZE, SIZE).into()),
                    Fourcc::Abgr8888,
                )
                .expect("copy");
            let rows = renderer.map_texture(&mapping).expect("map").to_vec();
            pixel(&rows, 0, 0) == [255, 255, 255]
        };
        let top_left = if top_first { 0 } else { 3 };
        assert_eq!(
            clear,
            [top_left],
            "the top-left corner is the round one: {corners:?}"
        );
    }
}
