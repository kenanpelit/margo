//! The indicator's colours: the shell's own, moved apart where a theme has them
//! too close to be told from each other, and Dikte's for what is going on.

use mshell_common::css_vars::CssVars;
use relm4::gtk;
use relm4::gtk::prelude::IsA;

use super::shape::{Kind, Scene};

pub type Color = (f64, f64, f64);

/// What small text needs against its ground, and a hair more for the rounding
/// to whole colours.
const READABLE: f64 = 4.6;
/// And what a mark without text needs.
const VISIBLE: f64 = 3.0;

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub base: Color,
    pub border: Color,
    pub text: Color,
    /// The marked word while the recording is held.
    pub text_held: Color,
    pub muted: Color,
    pub accent: Color,
    /// Behind the words that can be picked, and its edge.
    pub track: Color,
    pub edge: Color,
    /// The marked word's fill, and while the recording is held.
    pub mark: Color,
    pub mark_held: Color,
    /// A word under the pointer.
    pub lit: Color,
    pub recording: Color,
    pub asking: Color,
    /// The other side of a meeting.
    pub others: Color,
    pub done: Color,
    pub warning: Color,
    pub error: Color,
}

/// What is taken from the shell's theme, and what stands in for it.
const THEME: [(&str, u32); 5] = [
    ("--surface", 0x282A36),
    ("--surface-container", 0x34374A),
    ("--outline-variant", 0x44475A),
    ("--on-surface", 0xABB2BF),
    ("--primary", 0xBD93F9),
];

impl Default for Palette {
    fn default() -> Self {
        let [base, surface, border, text, accent] = THEME.map(|(_, color)| rgb(color));
        Palette::new(base, surface, border, text, accent)
    }
}

fn rgb(color: u32) -> Color {
    let part = |shift: u32| f64::from((color >> shift) & 0xff) / 255.0;
    (part(16), part(8), part(0))
}

pub fn mix(a: Color, b: Color, share: f64) -> Color {
    let part = |a: f64, b: f64| a + (b - a) * share;
    (part(a.0, b.0), part(a.1, b.1), part(a.2, b.2))
}

/// Relative luminance, as WCAG counts it.
fn light(color: Color) -> f64 {
    let part = |p: f64| {
        if p <= 0.04045 {
            p / 12.92
        } else {
            ((p + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * part(color.0) + 0.7152 * part(color.1) + 0.0722 * part(color.2)
}

fn is_light(ground: Color) -> bool {
    light(ground) >= 0.18
}

pub fn contrast(a: Color, b: Color) -> f64 {
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `color`, moved away from `ground` only as far as it takes.
fn apart(color: Color, ground: Color, ratio: f64) -> Color {
    let away = if is_light(ground) {
        (0.0, 0.0, 0.0)
    } else {
        (1.0, 1.0, 1.0)
    };
    (0..=20)
        .map(|step| mix(color, away, f64::from(step) / 20.0))
        .find(|found| contrast(*found, ground) >= ratio)
        .unwrap_or(away)
}

/// The accent washed into `base`, from `share` on until it stands out from
/// each of `others` by what is asked.
fn fill(base: Color, accent: Color, share: f64, others: &[(Color, f64)]) -> Color {
    let mut share = share;
    while share < 1.0 {
        let found = mix(base, accent, share);
        if others
            .iter()
            .all(|(other, least)| contrast(found, *other) >= *least)
        {
            return found;
        }
        share += 0.02;
    }
    accent
}

impl Palette {
    pub fn new(base: Color, surface: Color, border: Color, text: Color, accent: Color) -> Palette {
        let track = mix(base, surface, 0.7);
        let lit = mix(track, accent, 0.10);
        let mark = fill(base, accent, 0.28, &[(track, 1.37), (lit, 1.27)]);
        let mark_held = fill(base, accent, 0.18, &[(track, 1.14)]);
        let text = apart(text, mark, READABLE);
        let muted = apart(mix(text, base, 0.35), track, READABLE);
        // The state is read from the corner of the eye, so these are the same
        // in every theme but for a light one.
        let state = |dark: u32, on_light: u32| {
            let color = if is_light(base) { on_light } else { dark };
            apart(rgb(color), base, VISIBLE)
        };
        Palette {
            base,
            border,
            text,
            text_held: apart(mix(muted, text, 0.4), mark_held, READABLE),
            muted,
            accent: apart(accent, base, VISIBLE),
            track,
            edge: mix(surface, text, 0.06),
            mark,
            mark_held,
            lit,
            recording: state(0xF04E52, 0xD52E3F),
            asking: state(0x968CFF, 0x7048B4),
            others: state(0x6EBEFF, 0x2460A0),
            done: state(0x50CD8C, 0x187B4B),
            // The clock is written in this one.
            warning: apart(state(0xF0B450, 0x946000), base, READABLE),
            error: state(0xF0645A, 0xBD2735),
        }
    }

    /// From the theme that is on. `widget` has to be realized.
    pub fn of_widget(widget: &impl IsA<gtk::Widget>) -> Palette {
        let vars = CssVars::of_widget(widget);
        let [base, surface, border, text, accent] = THEME.map(|(name, fallback)| {
            vars.color(name).map_or_else(
                || {
                    tracing::warn!("the theme has no colour {name}");
                    rgb(fallback)
                },
                |(r, g, b, _)| (r, g, b),
            )
        });
        Palette::new(base, surface, border, text, accent)
    }

    /// The colour of what is going on.
    pub fn state(&self, scene: &Scene) -> Color {
        if scene.held() {
            return self.warning;
        }
        match scene.kind {
            Kind::Recording | Kind::Meeting => self.recording,
            Kind::Asking => self.asking,
            Kind::Busy => self.accent,
            Kind::Done => self.done,
            Kind::Warning => self.warning,
            Kind::Error => self.error,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_can_be_read_whatever_the_theme() {
        for (name, [base, surface, border, text, accent]) in [
            ("margo", [0x282A36, 0x34374A, 0x44475A, 0xABB2BF, 0xBD93F9]),
            ("light", [0xFFFFFF, 0xF1F2F6, 0xC8CAD2, 0x24262E, 0x6750A4]),
            ("nord", [0x2E3440, 0x3B4252, 0x4C566A, 0xD8DEE9, 0x88C0D0]),
            (
                "a dull accent",
                [0x1E1E1E, 0x262626, 0x333333, 0x9A9A9A, 0x555555],
            ),
        ] {
            let p = Palette::new(rgb(base), rgb(surface), rgb(border), rgb(text), rgb(accent));
            for (what, color, ground, least) in [
                ("text", p.text, p.base, 4.5),
                ("marked", p.text, p.mark, 4.5),
                ("marked, held", p.text_held, p.mark_held, 4.5),
                ("word", p.muted, p.track, 4.5),
                ("hovered", p.text, p.lit, 4.5),
                ("countdown", p.warning, p.base, 4.5),
                ("dot", p.recording, p.base, 3.0),
                ("failure", p.error, p.base, 3.0),
                ("mark", p.mark, p.track, 1.3),
            ] {
                let found = contrast(color, ground);
                assert!(found >= least, "{name}: {what} has {found:.2}");
            }
        }
    }
}
