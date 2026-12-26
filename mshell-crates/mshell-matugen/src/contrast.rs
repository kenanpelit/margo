//! Text colours that stay readable on every palette.
//!
//! A palette names its colours; it does not promise that one can be read on
//! another. The shell used to dim secondary text with `opacity`, which turned
//! a legible 5.5:1 into 2.7:1 on the user's own cards. The roles below are
//! computed from the palette instead, against the surfaces text sits on
//! (DESIGN.md §1 "Text roles").

/// WCAG AA for body text.
pub const MIN_TEXT: f64 = 4.5;

type Rgb = [f64; 3];

fn parse(hex: &str) -> Option<Rgb> {
    let h = hex.trim().trim_start_matches('#');
    if h.len() < 6 || !h.is_ascii() {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok().map(f64::from);
    Some([byte(0)?, byte(2)?, byte(4)?])
}

fn hex(c: Rgb) -> String {
    let b = c.map(|v| v.round().clamp(0.0, 255.0) as u8);
    format!("#{:02x}{:02x}{:02x}", b[0], b[1], b[2])
}

fn luminance(c: Rgb) -> f64 {
    let l = c.map(|v| {
        let v = v / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2]
}

fn ratio(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `to` at `t` = 1, `from` at 0.
fn mix(from: Rgb, to: Rgb, t: f64) -> Rgb {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t)
}

/// As it will be written: rounding can cost the last hundredth of contrast.
fn rounded(c: Rgb) -> Rgb {
    c.map(f64::round)
}

fn worst(text: Rgb, surfaces: &[Rgb]) -> f64 {
    surfaces
        .iter()
        .map(|s| ratio(text, *s))
        .fold(f64::INFINITY, f64::min)
}

/// The contrast of two `#rrggbb` colours; 1 when either is not one.
pub fn contrast(a: &str, b: &str) -> f64 {
    match (parse(a), parse(b)) {
        (Some(a), Some(b)) => ratio(a, b),
        _ => 1.0,
    }
}

/// The accent steps that hold text, `hover` / `press` / `selected` of
/// `01-tokens/_tones.scss`.
pub(crate) const TEXT_TONES: [f64; 3] = [0.14, 0.22, 0.32];

/// `strength` (0..=1) of `colour` over `surface`: what `tone()` paints.
pub(crate) fn tint(colour: &str, surface: &str, strength: f64) -> String {
    match (parse(colour), parse(surface)) {
        (Some(colour), Some(surface)) => hex(mix(surface, colour, strength)),
        _ => surface.to_string(),
    }
}

/// `text` itself when it reads on all `surfaces`, else the nearest tint
/// (towards white on dark surfaces, black on light ones) that does.
pub fn readable(text: &str, surfaces: &[&str]) -> String {
    let (Some(colour), Some(under)) = (parse(text), parse_all(surfaces)) else {
        return text.trim().to_string();
    };
    if worst(colour, &under) >= MIN_TEXT {
        return text.trim().to_string();
    }
    let ends = [[255.0; 3], [0.0; 3]];
    let end = if worst(ends[0], &under) >= worst(ends[1], &under) {
        ends[0]
    } else {
        ends[1]
    };
    (1..=100)
        .map(|i| rounded(mix(colour, end, f64::from(i) / 100.0)))
        .find(|c| worst(*c, &under) >= MIN_TEXT)
        .map_or_else(|| hex(end), hex)
}

/// What a filled button hovers with: white under dark words, black under light
/// ones. The fill moves away from its text, so it only gets easier to read.
pub(crate) fn lift(text: &str) -> &'static str {
    match parse(text) {
        Some(c) if luminance(c) < 0.18 => "#ffffff",
        _ => "#000000",
    }
}

/// `text` pulled towards `surface` as far as it still reads on all
/// `surfaces`, and never further than 40 %: a quieter rank, not a fainter one.
pub fn muted(text: &str, surface: &str, surfaces: &[&str]) -> String {
    let base = readable(text, surfaces);
    let (Some(colour), Some(back), Some(under)) =
        (parse(&base), parse(surface), parse_all(surfaces))
    else {
        return base;
    };
    (1..=40)
        .rev()
        .map(|i| rounded(mix(colour, back, f64::from(i) / 100.0)))
        .find(|c| worst(*c, &under) >= MIN_TEXT)
        .map_or(base, hex)
}

fn parse_all(colours: &[&str]) -> Option<Vec<Rgb>> {
    colours.iter().map(|c| parse(c)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contrast_matches_the_wcag_examples() {
        assert!((contrast("#000000", "#ffffff") - 21.0).abs() < 0.01);
        assert!((contrast("#777777", "#ffffff") - 4.48).abs() < 0.01);
        assert_eq!(contrast("red", "#ffffff"), 1.0);
    }

    #[test]
    fn a_readable_colour_is_left_alone() {
        assert_eq!(readable("#ABB2BF", &["#282A36", "#34374a"]), "#ABB2BF");
    }

    #[test]
    fn an_unreadable_one_moves_away_from_the_surface() {
        let on_dark = readable("#FF5555", &["#34374a"]);
        assert!(contrast(&on_dark, "#34374a") >= MIN_TEXT);
        assert!(luminance(parse(&on_dark).unwrap()) > luminance(parse("#FF5555").unwrap()));
        let on_light = readable("#e0af68", &["#fafafa"]);
        assert!(contrast(&on_light, "#fafafa") >= MIN_TEXT);
        assert!(luminance(parse(&on_light).unwrap()) < luminance(parse("#e0af68").unwrap()));
    }

    #[test]
    fn muted_is_quieter_and_still_reads() {
        let m = muted("#ffffff", "#101010", &["#101010", "#202020"]);
        assert!(contrast(&m, "#202020") >= MIN_TEXT);
        assert!(contrast(&m, "#202020") < contrast("#ffffff", "#202020"));
        // No room to give up: it keeps the colour's own contrast.
        let tight = muted("#ABB2BF", "#282A36", &["#34374a"]);
        assert!(contrast(&tight, "#34374a") >= MIN_TEXT);
    }

    #[test]
    fn what_is_not_a_colour_passes_through() {
        assert_eq!(readable("inherit", &["#000000"]), "inherit");
        assert_eq!(muted("rgb(1,2,3)", "#000000", &["#000000"]), "rgb(1,2,3)");
    }
}
