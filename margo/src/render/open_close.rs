//! Open/close animation render element.
//!
//! Used by both the toplevel-open animation (fade-in + scale-up around the
//! target slot's centre) and the toplevel-close animation (fade-out +
//! scale-down around the dying slot's centre, driven from a captured
//! `GlesTexture` snapshot since the live `wl_surface` is gone by the time
//! we draw the close animation).
//!
//! Why one element type covers both: the math is identical except for the
//! sign of the scale curve and the alpha curve. Caller picks a `progress`
//! in `[0, 1]` and a scaling preset, we compute the dst rect (centred on
//! `geometry`), pick the alpha, and run a single `render_texture_from_to`.
//!
//! Compared to dwl/mangowm's fadingout list, which only fades alpha, we
//! also scale around the centre — so the window doesn't just "vanish"
//! at a fixed rect, it pulls in to a point. Compared to niri's open-close
//! transition (which uses GLSL custom shaders for richer effects), we use
//! the existing `clipped_surface` rounded-corner shader so the corners
//! stay rounded throughout the transition. Niri's effect is configurable
//! per-window-rule; for now margo uses one preset set at config level.

use smithay::backend::renderer::Texture;
use smithay::backend::renderer::element::{Element, Id, Kind, RenderElement, UnderlyingStorage};
use smithay::backend::renderer::gles::{
    GlesError, GlesFrame, GlesRenderer, GlesTexProgram, GlesTexture, Uniform, UniformValue,
};
use smithay::backend::renderer::utils::{CommitCounter, DamageSet, OpaqueRegions};
use smithay::utils::user_data::UserDataMap;
use smithay::utils::{Buffer, Logical, Physical, Point, Rectangle, Scale, Size, Transform};

/// Visual flavour for open/close animations. Picked from config strings
/// `animation_type_open` / `animation_type_close`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenCloseKind {
    /// Scale + fade together. Window grows from `initial_scale` to 1.0
    /// (open) or shrinks from 1.0 to `final_scale` (close), with alpha
    /// matching. Pleasing default; what most modern compositors do.
    Zoom,
    /// Pure alpha fade, no scale change. Cheap and unobtrusive — good
    /// for clients that don't tolerate visual scaling well (legacy
    /// Java apps, some SDL games on close).
    Fade,
    /// Slide in from / out to a screen edge. Direction encoded in the
    /// `direction` parameter at draw time.
    Slide(SlideDirection),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlideDirection {
    Up,
    Down,
    Left,
    Right,
    /// Toward the closest edge of the output (`slide`), picked when the
    /// animation is drawn: a window or bar near the right edge slides
    /// right, one near the top slides up (mango `19fcff5f`).
    Nearest,
}

impl OpenCloseKind {
    /// Parse `animation_type_open` / `animation_type_close` config
    /// strings. Recognises:
    ///
    /// * `"zoom"` (default for both) → scale + alpha around centre.
    /// * `"fade"` → pure alpha.
    /// * `"slide_in_*"` / `"slide_out_*"` for `*` ∈ `{up, down, left, right}`.
    /// * `"slide"` → toward the output's closest edge.
    ///
    /// Anything unrecognised falls back to `Zoom`. The `_in_/_out_`
    /// distinction in the config is just naming; the slide direction
    /// is what actually matters and gets baked here.
    pub fn parse(s: &str) -> Self {
        let s = s.trim().to_lowercase();
        match s.as_str() {
            "fade" => OpenCloseKind::Fade,
            "zoom" => OpenCloseKind::Zoom,
            "slide" | "slide_nearest" => OpenCloseKind::Slide(SlideDirection::Nearest),
            "slide_in_up" | "slide_up" | "slide_out_up" => OpenCloseKind::Slide(SlideDirection::Up),
            "slide_in_down" | "slide_down" | "slide_out_down" => {
                OpenCloseKind::Slide(SlideDirection::Down)
            }
            "slide_in_left" | "slide_left" | "slide_out_left" => {
                OpenCloseKind::Slide(SlideDirection::Left)
            }
            "slide_in" | "slide_in_right" | "slide_right" | "slide_out" | "slide_out_right" => {
                OpenCloseKind::Slide(SlideDirection::Right)
            }
            _ => OpenCloseKind::Zoom,
        }
    }

    /// Resolve [`SlideDirection::Nearest`] for a surface at `rect` on an
    /// output of `size` (both output-local): the edge it has the least way
    /// to go to leave the output. Every other kind is returned as it is.
    pub fn facing(self, rect: Rectangle<i32, Logical>, size: Size<i32, Logical>) -> Self {
        if self != OpenCloseKind::Slide(SlideDirection::Nearest) {
            return self;
        }
        let (x, y, w, h) = (rect.loc.x, rect.loc.y, rect.size.w, rect.size.h);
        // How far it travels to leave through each edge; ties go to the
        // earlier one, so a centred surface slides down.
        let ways = [
            (SlideDirection::Down, size.h - y),
            (SlideDirection::Right, size.w - x),
            (SlideDirection::Up, y + h),
            (SlideDirection::Left, x + w),
        ];
        let (dir, _) = ways
            .into_iter()
            .fold(ways[0], |best, way| if way.1 < best.1 { way } else { best });
        OpenCloseKind::Slide(dir)
    }
}

#[derive(Debug)]
pub struct OpenCloseRenderElement {
    id: Id,
    /// Texture sampled across the entire transition. For open, this is
    /// captured on first buffer commit (we wait until the client has
    /// actually painted something before kicking off the animation —
    /// otherwise we'd zoom in an empty rectangle). For close, this is
    /// captured in `toplevel_destroyed` *before* the wl_surface is
    /// released, so it's the last visible frame the user saw.
    texture: GlesTexture,
    /// Target rect in logical coords. Open zooms toward this rect from
    /// a smaller centred rect; close zooms away from this rect to a
    /// smaller centred rect. Slide just translates this rect along its
    /// chosen axis.
    geometry: Rectangle<i32, Logical>,
    /// Output scale, for physical-pixel conversion.
    scale: Scale<f64>,
    /// Animation progress.
    ///   * Open:  0 = invisible (initial scale, alpha 0), 1 = fully open.
    ///   * Close: 0 = fully visible, 1 = invisible.
    /// In both cases the kind decides which direction `final_scale`
    /// refers to.
    progress: f32,
    /// Outer multiplier applied on top of the kind-derived alpha. Lets
    /// the caller layer a window-rule opacity hint over the transition.
    result_alpha: f32,
    /// Animation flavour.
    kind: OpenCloseKind,
    /// True for close (progress maps to "going away"); false for open
    /// (progress maps to "appearing"). Matters for the alpha + scale
    /// curve direction.
    is_close: bool,
    /// Initial / final scale ratio. For open, the start scale is this;
    /// for close, the end scale is this. Typically 0.5–0.8 — small
    /// enough to be visibly different from 1.0, large enough that the
    /// window doesn't visually pop out of nowhere.
    extreme_scale: f32,
    /// Bumped each frame so smithay's damage tracker re-damages the
    /// element while the transition is in flight.
    commit: CommitCounter,
    /// Optional rounded-corner clipping shader (reused from
    /// clipped_surface). When `radius > 0`, draw() installs this as the
    /// active texture program for one frame so the corners stay rounded
    /// throughout the transition.
    program: Option<GlesTexProgram>,
    /// Corner radius in logical pixels. 0 = no clipping.
    radius: f32,
    /// Each corner's share of `radius` (`border_radius_corners`).
    corners: crate::render::CornerShape,
    /// `Some(begin)`: alpha fades between `begin` and the fully-shown
    /// end (`animation_fade_in` / `_out` + `fade{in,out}_begin_opacity`).
    /// `None`: no alpha fade — zoom / slide run at full opacity.
    fade_begin: Option<f32>,
}

/// Transition alpha at `progress` (see `OpenCloseRenderElement::with_fade`).
/// mango: close = begin · (1 − progress), open = begin + (1 − begin) · progress.
fn fade_alpha(fade_begin: Option<f32>, kind: OpenCloseKind, is_close: bool, progress: f32) -> f32 {
    let visible = if is_close { 1.0 - progress } else { progress };
    let alpha = match (fade_begin, kind) {
        (Some(begin), _) if is_close => begin * visible,
        (Some(begin), _) => begin + (1.0 - begin) * visible,
        (None, OpenCloseKind::Fade) => visible,
        (None, _) => 1.0,
    };
    alpha.clamp(0.0, 1.0)
}

impl OpenCloseRenderElement {
    pub fn new(
        id: Id,
        texture: GlesTexture,
        geometry: Rectangle<i32, Logical>,
        scale: Scale<f64>,
        progress: f32,
        result_alpha: f32,
        kind: OpenCloseKind,
        is_close: bool,
        extreme_scale: f32,
        commit: CommitCounter,
        radius: f32,
        program: Option<GlesTexProgram>,
    ) -> Self {
        Self {
            id,
            texture,
            geometry,
            scale,
            progress: progress.clamp(0.0, 1.0),
            result_alpha,
            kind,
            is_close,
            extreme_scale: extreme_scale.clamp(0.05, 1.0),
            commit,
            program,
            radius,
            corners: crate::render::ROUND,
            fade_begin: Some(if is_close { 1.0 } else { 0.0 }),
        }
    }

    /// Round each corner by its share of the radius (`MargoState::corner_shape`).
    pub fn with_corner_shape(mut self, shape: crate::render::CornerShape) -> Self {
        self.corners = shape;
        self
    }

    /// Apply `animation_fade_in` / `animation_fade_out` (`enabled`) and
    /// the matching `fade*_begin_opacity` (`begin`): an opening window
    /// fades from `begin` to opaque, a closing one from `begin` to
    /// transparent. Disabled: zoom / slide keep full opacity; the pure
    /// `fade` kind still fades, since that is all it does.
    pub fn with_fade(mut self, enabled: bool, begin: f32) -> Self {
        self.fade_begin = enabled.then_some(begin.clamp(0.0, 1.0));
        self
    }

    /// Compute the alpha at the current progress.
    fn current_alpha(&self) -> f32 {
        let p = self.progress;
        // Map progress so alpha rises (open) or falls (close) from 0 to 1.
        fade_alpha(self.fade_begin, self.kind, self.is_close, p) * self.result_alpha
    }

    /// Compute the scale factor in [extreme_scale, 1.0] at the current
    /// progress. Open: linearly grows from extreme to 1; close: linearly
    /// shrinks from 1 to extreme.
    fn current_scale(&self) -> f32 {
        let p = self.progress;
        match self.kind {
            OpenCloseKind::Zoom => {
                let factor = if self.is_close { 1.0 - p } else { p };
                self.extreme_scale + (1.0 - self.extreme_scale) * factor
            }
            OpenCloseKind::Fade | OpenCloseKind::Slide(_) => 1.0,
        }
    }

    /// Compute a logical-pixel offset for slide animations.
    fn current_offset(&self) -> Point<i32, Logical> {
        let p = self.progress;
        // Distance to slide. We use the slot's diagonal as a generous
        // upper bound — guarantees the window starts/ends fully off-
        // screen relative to its slot.
        let dist = self.geometry.size.w.max(self.geometry.size.h);
        let frac = if self.is_close { p } else { 1.0 - p };
        let d = (dist as f32 * frac) as i32;
        match self.kind {
            OpenCloseKind::Slide(SlideDirection::Up) => Point::from((0, -d)),
            // An unresolved `Nearest` (no output size known) slides down.
            OpenCloseKind::Slide(SlideDirection::Down | SlideDirection::Nearest) => {
                Point::from((0, d))
            }
            OpenCloseKind::Slide(SlideDirection::Left) => Point::from((-d, 0)),
            OpenCloseKind::Slide(SlideDirection::Right) => Point::from((d, 0)),
            _ => Point::from((0, 0)),
        }
    }

    /// Destination rect in logical coords for the current frame.
    fn current_geometry(&self) -> Rectangle<i32, Logical> {
        let scale = self.current_scale();
        let offset = self.current_offset();
        // Scale around the centre of self.geometry.
        let cx = self.geometry.loc.x + self.geometry.size.w / 2;
        let cy = self.geometry.loc.y + self.geometry.size.h / 2;
        let w = (self.geometry.size.w as f32 * scale) as i32;
        let h = (self.geometry.size.h as f32 * scale) as i32;
        Rectangle::new(
            Point::from((cx - w / 2 + offset.x, cy - h / 2 + offset.y)),
            (w, h).into(),
        )
    }

    fn rounded_clip_uniforms(&self, dst: Rectangle<i32, Physical>) -> Vec<Uniform<'static>> {
        const MAT_IDENTITY: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let geo_size = (dst.size.w.max(1) as f32, dst.size.h.max(1) as f32);
        let radius_phys = self.radius * (self.scale.x as f32);
        vec![
            Uniform::new("geo_size", geo_size),
            Uniform::new(
                "corner_radius",
                crate::render::corner_radii(radius_phys, self.corners),
            ),
            Uniform {
                name: "input_to_geo".into(),
                value: UniformValue::Matrix3x3 {
                    matrices: vec![MAT_IDENTITY],
                    transpose: false,
                },
            },
        ]
    }
}

impl Element for OpenCloseRenderElement {
    fn id(&self) -> &Id {
        &self.id
    }

    fn current_commit(&self) -> CommitCounter {
        self.commit
    }

    fn src(&self) -> Rectangle<f64, Buffer> {
        let size = self.texture.size();
        Rectangle::new((0.0, 0.0).into(), (size.w as f64, size.h as f64).into())
    }

    fn geometry(&self, _scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.current_geometry()
            .to_physical_precise_round(self.scale)
    }

    fn transform(&self) -> Transform {
        Transform::Normal
    }

    fn damage_since(
        &self,
        scale: Scale<f64>,
        commit: Option<CommitCounter>,
    ) -> DamageSet<i32, Physical> {
        // Always damage the *current* full rect when our commit moves,
        // otherwise nothing — smithay redraws the cleared area itself.
        if commit != Some(self.commit) {
            DamageSet::from_slice(&[Rectangle::new(Point::default(), self.geometry(scale).size)])
        } else {
            DamageSet::default()
        }
    }

    fn opaque_regions(&self, _scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        // Transition is by definition translucent (alpha curve).
        OpaqueRegions::default()
    }

    fn alpha(&self) -> f32 {
        self.current_alpha()
    }

    fn kind(&self) -> Kind {
        Kind::Unspecified
    }
}

impl RenderElement<GlesRenderer> for OpenCloseRenderElement {
    fn draw(
        &self,
        frame: &mut GlesFrame<'_, '_>,
        _src: Rectangle<f64, Buffer>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        _opaque_regions: &[Rectangle<i32, Physical>],
        _cache: Option<&UserDataMap>,
    ) -> Result<(), GlesError> {
        let alpha = self.current_alpha();
        if alpha < 0.001 {
            return Ok(());
        }

        let install_override = |frame: &mut GlesFrame<'_, '_>| {
            if let Some(program) = self.program.as_ref().filter(|_| self.radius > 0.0) {
                frame
                    .override_default_tex_program(program.clone(), self.rounded_clip_uniforms(dst));
                true
            } else {
                false
            }
        };

        let overridden = install_override(frame);
        let size = self.texture.size();
        let src: Rectangle<f64, Buffer> =
            Rectangle::new((0.0, 0.0).into(), (size.w as f64, size.h as f64).into());

        smithay::backend::renderer::Frame::render_texture_from_to(
            frame,
            &self.texture,
            src,
            dst,
            damage,
            &[],
            Transform::Normal,
            alpha,
        )?;

        if overridden {
            frame.clear_tex_program_override();
        }
        Ok(())
    }

    fn underlying_storage(&self, _renderer: &mut GlesRenderer) -> Option<UnderlyingStorage<'_>> {
        // GPU-only texture; no associated wl_buffer → opt out of direct
        // scanout for the duration of the transition.
        None
    }
}

#[cfg(test)]
mod fade_tests {
    use super::{OpenCloseKind, fade_alpha};

    #[test]
    fn open_starts_at_begin_opacity_and_ends_opaque() {
        assert_eq!(fade_alpha(Some(0.6), OpenCloseKind::Zoom, false, 0.0), 0.6);
        assert_eq!(fade_alpha(Some(0.6), OpenCloseKind::Zoom, false, 1.0), 1.0);
        assert!((fade_alpha(Some(0.6), OpenCloseKind::Zoom, false, 0.5) - 0.8).abs() < 1e-6);
    }

    #[test]
    fn close_starts_at_begin_opacity_and_ends_transparent() {
        assert_eq!(fade_alpha(Some(0.5), OpenCloseKind::Zoom, true, 0.0), 0.5);
        assert_eq!(fade_alpha(Some(0.5), OpenCloseKind::Zoom, true, 1.0), 0.0);
    }

    #[test]
    fn disabled_fade_keeps_zoom_opaque_but_fade_kind_still_fades() {
        assert_eq!(fade_alpha(None, OpenCloseKind::Zoom, false, 0.1), 1.0);
        assert_eq!(fade_alpha(None, OpenCloseKind::Fade, true, 0.25), 0.75);
    }
}

#[cfg(test)]
mod slide_tests {
    use super::{OpenCloseKind, SlideDirection};
    use smithay::utils::{Rectangle, Size};

    const OUT: (i32, i32) = (1920, 1080);

    fn facing(x: i32, y: i32, w: i32, h: i32) -> OpenCloseKind {
        OpenCloseKind::parse("slide").facing(
            Rectangle::new((x, y).into(), (w, h).into()),
            Size::from(OUT),
        )
    }

    #[test]
    fn slide_picks_the_closest_edge() {
        let slide = OpenCloseKind::Slide;
        // A top bar slides up, a dock down, a right panel right.
        assert_eq!(facing(0, 0, 1920, 40), slide(SlideDirection::Up));
        assert_eq!(facing(400, 1020, 1120, 60), slide(SlideDirection::Down));
        assert_eq!(facing(1520, 40, 400, 900), slide(SlideDirection::Right));
        assert_eq!(facing(0, 100, 300, 800), slide(SlideDirection::Left));
        // Centred: every way is as long; down wins the tie.
        assert_eq!(facing(660, 290, 600, 500), slide(SlideDirection::Down));
    }

    #[test]
    fn fixed_kinds_are_left_alone() {
        let r = Rectangle::new((0, 0).into(), (100, 100).into());
        for s in ["slide_out_right", "slide_in_up", "zoom", "fade"] {
            let k = OpenCloseKind::parse(s);
            assert_eq!(k.facing(r, Size::from(OUT)), k, "{s}");
        }
    }

    #[test]
    fn slide_was_zoom_before_and_is_a_slide_now() {
        assert_eq!(
            OpenCloseKind::parse("slide"),
            OpenCloseKind::Slide(SlideDirection::Nearest)
        );
        assert_eq!(
            OpenCloseKind::parse(" Slide "),
            OpenCloseKind::Slide(SlideDirection::Nearest)
        );
        assert_eq!(
            OpenCloseKind::parse("slide_in"),
            OpenCloseKind::Slide(SlideDirection::Right)
        );
    }
}
