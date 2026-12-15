//! The habits completion ring (Notes Hub Habits tab + mdash Habits card):
//! a round gauge filled to today's done / total in the widget's CSS colour
//! (`.habits-ring`, `.complete` when every habit is done), with the ratio
//! in the middle.

use relm4::gtk;
use relm4::gtk::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

pub(crate) struct HabitsRing {
    pub(crate) root: gtk::Overlay,
    area: gtk::DrawingArea,
    label: gtk::Label,
    fraction: Rc<Cell<f64>>,
}

impl HabitsRing {
    pub(crate) fn new(size: i32) -> Self {
        let fraction = Rc::new(Cell::new(0.0_f64));
        let area = gtk::DrawingArea::new();
        area.set_content_width(size);
        area.set_content_height(size);
        area.add_css_class("habits-ring");
        let f = fraction.clone();
        area.set_draw_func(move |a, cr, w, h| {
            let c = a.color();
            let (r, g, b) = (
                f64::from(c.red()),
                f64::from(c.green()),
                f64::from(c.blue()),
            );
            let line = (f64::from(w.min(h)) * 0.1).max(3.0);
            let (cx, cy) = (f64::from(w) / 2.0, f64::from(h) / 2.0);
            let radius = f64::from(w.min(h)) / 2.0 - line / 2.0 - 0.5;
            let top = -std::f64::consts::FRAC_PI_2;
            cr.set_line_width(line);
            cr.set_line_cap(gtk::cairo::LineCap::Round);
            cr.set_source_rgba(r, g, b, 0.18);
            cr.arc(cx, cy, radius, 0.0, std::f64::consts::TAU);
            let _ = cr.stroke();
            let fr = f.get().clamp(0.0, 1.0);
            if fr > 0.0 {
                cr.set_source_rgba(r, g, b, 1.0);
                cr.arc(cx, cy, radius, top, top + fr * std::f64::consts::TAU);
                let _ = cr.stroke();
            }
        });
        let label = gtk::Label::new(Some("0/0"));
        label.add_css_class("habits-ring-label");
        label.set_halign(gtk::Align::Center);
        label.set_valign(gtk::Align::Center);
        let root = gtk::Overlay::new();
        root.set_child(Some(&area));
        root.add_overlay(&label);
        root.set_halign(gtk::Align::Center);
        root.set_valign(gtk::Align::Center);
        Self {
            root,
            area,
            label,
            fraction,
        }
    }

    /// Show `done` of `total`.
    pub(crate) fn set(&self, done: usize, total: usize) {
        let fr = super::habits_model::fraction((done, total));
        if (self.fraction.get() - fr).abs() > f64::EPSILON {
            self.fraction.set(fr);
            self.area.queue_draw();
        }
        let text = format!("{done}/{total}");
        if self.label.label() != text {
            self.label.set_label(&text);
        }
        let complete = total > 0 && done == total;
        if self.area.has_css_class("complete") != complete {
            if complete {
                self.area.add_css_class("complete");
            } else {
                self.area.remove_css_class("complete");
            }
        }
        self.root
            .update_property(&[gtk::accessible::Property::Label(&format!(
                "{done} of {total} habits done today"
            ))]);
    }
}
