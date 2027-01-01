//! Drawing the indicator, stroke by stroke the way Dikte does.

use std::f64::consts::{PI, TAU};

use relm4::gtk::prelude::{IsA, WidgetExt};
use relm4::gtk::{self, cairo, pango};

use super::palette::{Color, Palette, mix};
use super::shape::{
    BAR_WIDTH, BARS, CHOICE_HEIGHT, Font, HEIGHT, Kind, Marked, NOTE_HEIGHT, Pick, Ruler, Scene,
    Segment, Shape, TEXT_LEFT, opening_line,
};

type Drawn = Result<(), cairo::Error>;

/// The end of a recording that had choices: they stay for a moment, faint, and
/// then the bar draws in over them.
#[derive(Debug, Clone)]
pub struct Leaving {
    pub shape: Shape,
    pub marked: Marked,
    pub opacity: f64,
    /// How much of the bar is there, and whether it has begun to draw in.
    pub across: f64,
    pub drawing_in: bool,
}

/// What is on screen.
#[derive(Debug, Clone)]
pub struct View {
    pub scene: Scene,
    pub shape: Shape,
    pub colors: Palette,
    /// The colours are to be read again. Only a window that is being drawn has
    /// the theme's.
    pub repaint: bool,
    pub leaving: Option<Leaving>,
    /// Just clicked off: plain until the pointer leaves it.
    pub cleared: Option<Pick>,
    /// It sits in a corner on the right, and draws in towards it.
    pub on_right: bool,
}

/// The shell's font in the sizes of the bar.
pub struct Text {
    layout: pango::Layout,
    font: pango::FontDescription,
}

#[derive(Clone, Copy)]
struct Place {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
    align: pango::Alignment,
}

impl Text {
    pub fn of(widget: &impl IsA<gtk::Widget>) -> Text {
        let font = widget.pango_context().font_description();
        Text {
            layout: widget.create_pango_layout(None),
            font: font.unwrap_or_default(),
        }
    }

    fn set(&self, text: &str, font: Font) {
        let (points, weight) = match font {
            Font::Label => (10.5, pango::Weight::Normal),
            Font::Note => (9.0, pango::Weight::Normal),
            Font::Choice => (9.5, pango::Weight::Normal),
            Font::Marked => (9.5, pango::Weight::Semibold),
            Font::Clock => (10.0, pango::Weight::Normal),
        };
        let mut description = self.font.clone();
        description.set_size((points * f64::from(pango::SCALE)) as i32);
        description.set_weight(weight);
        if font == Font::Clock {
            description.set_family("monospace");
        }
        self.layout.set_font_description(Some(&description));
        self.layout.set_text(text);
    }

    /// One line in the middle of `place`'s height, cut off where it ends.
    fn write(&self, cr: &cairo::Context, text: &str, font: Font, color: Color, place: Place) {
        self.set(text, font);
        let scale = f64::from(pango::SCALE);
        self.layout.set_width((place.width.max(0.0) * scale) as i32);
        self.layout.set_ellipsize(pango::EllipsizeMode::End);
        self.layout.set_alignment(place.align);
        let (_, height) = self.layout.pixel_size();
        paint_with(cr, color, 1.0);
        let top = place.top + (place.height - f64::from(height)) / 2.0;
        cr.move_to(place.left, top.round());
        pangocairo::functions::show_layout(cr, &self.layout);
    }
}

impl Ruler for Text {
    fn width(&self, text: &str, font: Font) -> f64 {
        self.set(text, font);
        self.layout.set_width(-1);
        let (width, _) = self.layout.size();
        f64::from(width) / f64::from(pango::SCALE)
    }
}

fn paint_with(cr: &cairo::Context, color: Color, alpha: f64) {
    cr.set_source_rgba(color.0, color.1, color.2, alpha);
}

fn rounded(cr: &cairo::Context, left: f64, top: f64, width: f64, height: f64, radius: f64) {
    let r = radius.min(width / 2.0).min(height / 2.0).max(0.0);
    cr.new_sub_path();
    cr.arc(left + width - r, top + r, r, -PI / 2.0, 0.0);
    cr.arc(left + width - r, top + height - r, r, 0.0, PI / 2.0);
    cr.arc(left + r, top + height - r, r, PI / 2.0, PI);
    cr.arc(left + r, top + r, r, PI, PI * 1.5);
    cr.close_path();
}

fn circle(cr: &cairo::Context, x: f64, y: f64, radius: f64) {
    cr.new_sub_path();
    cr.arc(x, y, radius, 0.0, TAU);
}

/// Draw `view` into a window `width` wide.
pub fn draw(cr: &cairo::Context, view: &View, text: &Text, width: f64) -> Drawn {
    let (scene, shape, colors) = (&view.scene, &view.shape, &view.colors);
    let across = view.leaving.as_ref().map_or(shape.width, |l| l.across);
    if view.on_right {
        cr.translate(width - across, 0.0);
    }
    let outline = || rounded(cr, 0.5, 0.5, across - 1.0, shape.height - 1.0, 12.0);
    outline();
    paint_with(cr, colors.base, 1.0);
    cr.fill_preserve()?;
    paint_with(cr, colors.border, 1.0);
    cr.set_line_width(1.0);
    cr.stroke()?;

    let pen = Pen { cr, text, view };
    pen.sign()?;
    if scene.kind.live() {
        if scene.opening {
            pen.message(opening_line(scene, shape, text), shape.ribbon - TEXT_LEFT);
        } else {
            pen.waveform()?;
            pen.clock();
        }
        if let Some(marked) = scene.marked.as_ref().filter(|_| scene.choosing()) {
            pen.choices(shape, marked)?;
        }
        for (index, line) in shape.note.iter().enumerate() {
            let place = Place {
                left: 16.0,
                top: HEIGHT - 8.0 + index as f64 * NOTE_HEIGHT,
                width: shape.width - 32.0,
                height: NOTE_HEIGHT,
                align: pango::Alignment::Left,
            };
            text.write(cr, line, Font::Note, colors.muted, place);
        }
        return Ok(());
    }
    match &view.leaving {
        Some(leaving) => {
            // The words share the bar with the choices until it draws in.
            let end = if leaving.drawing_in {
                across - 14.0
            } else {
                leaving.shape.ribbon
            };
            pen.message(&scene.message, end - TEXT_LEFT);
            cr.save()?;
            outline();
            cr.clip();
            cr.push_group();
            pen.choices(&leaving.shape, &leaving.marked)?;
            cr.pop_group_to_source()?;
            cr.paint_with_alpha(leaving.opacity)?;
            cr.restore()?;
        }
        None => pen.message(&scene.message, shape.width - TEXT_LEFT - 14.0),
    }
    Ok(())
}

struct Pen<'a> {
    cr: &'a cairo::Context,
    text: &'a Text,
    view: &'a View,
}

impl Pen<'_> {
    fn message(&self, message: &str, width: f64) {
        // In the colour of text; the sign on the left carries the red or the
        // amber.
        let place = Place {
            left: TEXT_LEFT,
            top: 0.0,
            width,
            height: HEIGHT,
            align: pango::Alignment::Left,
        };
        let color = self.view.colors.text;
        self.text.write(self.cr, message, Font::Label, color, place);
    }

    /// What is going on, by its shape as well as by its colour.
    fn sign(&self) -> Drawn {
        let (cr, scene) = (self.cr, &self.view.scene);
        let (x, y) = (26.0, HEIGHT / 2.0);
        let color = self.view.colors.state(scene);
        paint_with(cr, color, 1.0);
        cr.set_line_cap(cairo::LineCap::Round);
        cr.set_line_join(cairo::LineJoin::Round);
        match scene.kind {
            _ if scene.held() => {
                // No glow: a pulse is what says that a recording is live.
                for left in [-4.4, 1.4] {
                    rounded(cr, x + left, y - 6.5, 3.0, 13.0, 1.2);
                }
                cr.fill()
            }
            Kind::Busy => self.spinner(x, y),
            _ if scene.kind.live() && scene.opening => self.spinner(x, y),
            Kind::Recording | Kind::Meeting | Kind::Asking => {
                let pulse = 0.62 + 0.38 * (0.5 + 0.5 * (scene.phase * 1.6).sin());
                paint_with(cr, color, 0.22 * pulse);
                circle(cr, x, y, 13.0 * pulse);
                cr.fill()?;
                paint_with(cr, color, 1.0);
                if scene.kind == Kind::Asking {
                    star(cr, x, y);
                } else {
                    circle(cr, x, y, 5.5);
                }
                cr.fill()
            }
            Kind::Done => {
                cr.set_line_width(2.4);
                cr.move_to(x - 7.0, y);
                cr.line_to(x - 2.0, y + 5.5);
                cr.line_to(x + 7.5, y - 6.0);
                cr.stroke()
            }
            Kind::Warning | Kind::Error => self.badge(x, y, color),
        }
    }

    fn spinner(&self, x: f64, y: f64) -> Drawn {
        let start = (self.view.scene.phase * 20.0).to_radians() % TAU;
        self.cr.set_line_width(2.4);
        self.cr.new_sub_path();
        self.cr.arc(x, y, 8.0, start, start + 100_f64.to_radians());
        self.cr.stroke()
    }

    /// A triangle or a crossed circle on a tinted ground.
    fn badge(&self, x: f64, y: f64, color: Color) -> Drawn {
        let cr = self.cr;
        paint_with(cr, mix(self.view.colors.base, color, 0.22), 1.0);
        circle(cr, x, y, 14.0);
        cr.fill()?;
        paint_with(cr, color, 1.0);
        cr.save()?;
        // The signs are drawn on a grid of 24.
        let scale = 15.0 / 24.0;
        cr.translate(x - 7.5, y - 7.5);
        cr.scale(scale, scale);
        cr.set_line_width(1.8);
        if self.view.scene.kind == Kind::Warning {
            cr.move_to(12.0, 3.5);
            cr.line_to(21.0, 19.5);
            cr.line_to(3.0, 19.5);
            cr.close_path();
            cr.move_to(12.0, 9.5);
            cr.line_to(12.0, 14.0);
            cr.stroke()?;
            circle(cr, 12.0, 16.8, 1.1);
            cr.fill()?;
        } else {
            circle(cr, 12.0, 12.0, 8.5);
            cr.move_to(8.6, 8.6);
            cr.line_to(15.4, 15.4);
            cr.move_to(15.4, 8.6);
            cr.line_to(8.6, 15.4);
            cr.stroke()?;
        }
        cr.restore()
    }

    fn bar(&self, level: f64, color: Color, place: (f64, f64, f64)) -> Drawn {
        let (left, top, height) = place;
        let color = if level > 0.04 {
            color
        } else {
            self.view.colors.muted
        };
        paint_with(self.cr, color, 0.35 + 0.65 * (level * 2.2).min(1.0));
        rounded(self.cr, left, top, BAR_WIDTH, height, 1.3);
        self.cr.fill()
    }

    fn waveform(&self) -> Drawn {
        let (scene, colors) = (&self.view.scene, &self.view.colors);
        let (left, step, count) = self.view.shape.bars(scene.kind);
        let middle = HEIGHT / 2.0;
        let shaped = |level: f64| level.clamp(0.0, 1.0).powf(0.55);
        for (n, index) in (BARS - count..BARS).enumerate() {
            let x = left + n as f64 * step;
            let mine = shaped(scene.levels[index]);
            if scene.kind != Kind::Meeting {
                let height = 3.0 + mine * 26.0;
                let color = colors.state(scene);
                self.bar(mine, color, (x, middle - height / 2.0, height))?;
                continue;
            }
            // One's own voice above the line, the other side below it: a half
            // that does not move is one that is not being recorded.
            let theirs = shaped(scene.others[index]);
            let height = 2.0 + mine * 12.0;
            let top = middle - 1.5 - height;
            self.bar(mine, colors.recording, (x, top, height))?;
            let height = 2.0 + theirs * 12.0;
            self.bar(theirs, colors.others, (x, middle + 1.5, height))?;
        }
        Ok(())
    }

    fn clock(&self) {
        let (scene, colors) = (&self.view.scene, &self.view.colors);
        let (clock, last) = scene.clock();
        let choosing = scene.choosing();
        // Beside the choices the clock outranks them, unless it stands still.
        let color = if last {
            colors.warning
        } else if choosing && !scene.paused {
            colors.text
        } else {
            colors.muted
        };
        let width = if clock.len() > 5 { 62.0 } else { 44.0 };
        let end = self.view.shape.ribbon - if choosing { 5.0 } else { 12.0 };
        let place = Place {
            left: end - width,
            top: 0.0,
            width,
            height: HEIGHT,
            align: pango::Alignment::Right,
        };
        self.text.write(self.cr, &clock, Font::Clock, color, place);
    }

    fn choices(&self, shape: &Shape, marked: &Marked) -> Drawn {
        for group in [&shape.lengths, &shape.formality] {
            self.group(group, shape.squeezed, marked)?;
        }
        Ok(())
    }

    /// Words on one track, the marked one filled and a little heavier, so that
    /// it reads as marked by more than its colour.
    fn group(&self, group: &[Segment], squeezed: bool, marked: &Marked) -> Drawn {
        let (Some(first), Some(last)) = (group.first(), group.last()) else {
            return Ok(());
        };
        let (cr, view, colors) = (self.cr, self.view, &self.view.colors);
        let top = (HEIGHT - CHOICE_HEIGHT) / 2.0;
        let width = last.right() - first.left;
        rounded(
            cr,
            first.left + 0.5,
            top + 0.5,
            width - 1.0,
            CHOICE_HEIGHT - 1.0,
            8.0,
        );
        paint_with(cr, colors.track, 1.0);
        cr.fill_preserve()?;
        paint_with(cr, colors.edge, 1.0);
        cr.set_line_width(1.0);
        cr.stroke()?;

        let inset = if squeezed { 1.0 } else { 2.0 };
        // A pause turns the mark down until the pointer is back.
        let held = view.scene.held() && view.scene.hovered.is_none();
        for segment in group {
            let is_marked = marked.has(segment.pick);
            let is_hovered =
                view.scene.hovered == Some(segment.pick) && view.cleared != Some(segment.pick);
            let (fill, color) = match (is_marked, is_hovered) {
                (true, _) if held => (Some(colors.mark_held), colors.text_held),
                (true, _) => (Some(colors.mark), colors.text),
                (false, true) => (Some(colors.lit), colors.text),
                (false, false) => (None, colors.muted),
            };
            if let Some(fill) = fill {
                let width = segment.width - 2.0 * inset;
                let height = CHOICE_HEIGHT - 6.0;
                rounded(cr, segment.left + inset, top + 3.0, width, height, 5.5);
                paint_with(cr, fill, 1.0);
                cr.fill()?;
            }
            let font = if is_marked {
                Font::Marked
            } else {
                Font::Choice
            };
            let place = Place {
                left: segment.left,
                top,
                width: segment.width.ceil(),
                height: CHOICE_HEIGHT,
                align: pango::Alignment::Center,
            };
            self.text.write(cr, segment.word, font, color, place);
        }
        Ok(())
    }
}

/// Four points, for the assistant.
fn star(cr: &cairo::Context, x: f64, y: f64) {
    let mut at = (x, y - 8.0);
    cr.move_to(at.0, at.1);
    for (near, to) in [
        ((1.1, -1.1), (8.0, 0.0)),
        ((1.1, 1.1), (0.0, 8.0)),
        ((-1.1, 1.1), (-8.0, 0.0)),
        ((-1.1, -1.1), (0.0, -8.0)),
    ] {
        // A curve with one handle, written as one with two.
        let (near, to) = ((x + near.0, y + near.1), (x + to.0, y + to.1));
        let handle = |end: (f64, f64)| {
            let part = |end: f64, near: f64| end + (near - end) * 2.0 / 3.0;
            (part(end.0, near.0), part(end.1, near.1))
        };
        let (one, two) = (handle(at), handle(to));
        cr.curve_to(one.0, one.1, two.0, two.1, to.0, to.1);
        at = to;
    }
    cr.close_path();
}
