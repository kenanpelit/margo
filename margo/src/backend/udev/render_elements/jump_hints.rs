//! Overview jump-mode hints (`state::jump`): the window's character on a
//! rounded pill in the focus colour, centred on its overview card.

use super::*;
use smithay::utils::Size;

/// Pushes the jump hint of `client`, if jump mode gave it one. Pushed
/// before the window's own surfaces, so it is drawn over them.
pub(super) fn push_jump_hint(
    renderer: &mut GlesRenderer,
    state: &MargoState,
    client: Option<&MargoClient>,
    output_geo: Rectangle<i32, Logical>,
    output_scale: f64,
    elements: &mut Vec<MargoRenderElement>,
) {
    let Some(client) = client else { return };
    let Some(label) = state.jump_hint(client.id) else {
        return;
    };
    let card = client.geom;
    if card.width <= 0 || card.height <= 0 {
        return;
    }
    // A pill a quarter of the card's height, at most 56 px, at least 20.
    let pill_h = (f64::from(card.height) / 4.0).clamp(20.0, 56.0) * output_scale;
    let text_h = (pill_h * 0.62).round() as i32;
    let text = label.to_string();
    let Some(text_w) = crate::render::text::label_width(&text, text_h, (pill_h * 4.0) as i32)
    else {
        return;
    };
    let pill_w = (f64::from(text_w) + pill_h * 0.8).max(pill_h);
    let cx = (f64::from(card.x - output_geo.loc.x) + f64::from(card.width) / 2.0) * output_scale;
    let cy = (f64::from(card.y - output_geo.loc.y) + f64::from(card.height) / 2.0) * output_scale;
    let bg = state.config.focuscolor.0;
    let lum = 0.299 * bg[0] + 0.587 * bg[1] + 0.114 * bg[2];
    let rgb = if lum > 0.55 {
        [0u8, 0, 0]
    } else {
        [255u8, 255, 255]
    };
    // The label is about 1.2 x its pixel height tall; centre it in the pill.
    let pos =
        Point::<f64, Physical>::from((cx - f64::from(text_w) / 2.0, cy - f64::from(text_h) * 0.6));
    if let Some(el) =
        crate::render::text::label_element(renderer, &text, text_h, (pill_h * 4.0) as i32, rgb, pos)
    {
        elements.push(MargoRenderElement::Cursor(el));
    }
    if let Some(prog) = crate::render::rounded_solid::shader(renderer) {
        let rect = Rectangle::new(
            Point::<i32, Physical>::from((
                (cx - pill_w / 2.0).round() as i32,
                (cy - pill_h / 2.0).round() as i32,
            )),
            Size::<i32, Physical>::from((pill_w.round() as i32, pill_h.round() as i32)),
        );
        let pill = crate::render::rounded_solid::RoundedSolidElement::new(
            smithay::backend::renderer::element::Id::new(),
            rect,
            (pill_h * 0.3) as f32,
            [bg[0], bg[1], bg[2], 1.0],
            prog.0,
        );
        elements.push(MargoRenderElement::RoundedSolid(pill));
    }
}
