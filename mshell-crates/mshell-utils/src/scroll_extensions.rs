use relm4::gtk;
use relm4::gtk::glib;
use relm4::gtk::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

pub fn wire_vertical_to_horizontal(scroll_window: &gtk::ScrolledWindow, step: f64) {
    let controller = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);

    let hadj = scroll_window.hadjustment();
    let target = Rc::new(Cell::new(hadj.value()));
    let animating = Rc::new(Cell::new(false));

    let target_clone = target.clone();
    let animating_clone = animating.clone();
    let hadj_clone = hadj.clone();
    let widget = scroll_window.clone();

    controller.connect_scroll(move |_, dx, dy| {
        let delta = if dx.abs() > dy.abs() { dx } else { dy };
        // Somebody else may have moved it since: go on from where it is.
        if !animating_clone.get() {
            target_clone.set(hadj_clone.value());
        }
        let new_target = (target_clone.get() + delta * step).clamp(
            hadj_clone.lower(),
            hadj_clone.upper() - hadj_clone.page_size(),
        );
        target_clone.set(new_target);

        if !animating_clone.get() {
            animating_clone.set(true);

            let hadj = hadj_clone.clone();
            let target = target_clone.clone();
            let animating = animating_clone.clone();

            widget.add_tick_callback(move |_, _| {
                let current = hadj.value();
                let goal = target.get();
                let diff = goal - current;

                if diff.abs() < 0.5 {
                    hadj.set_value(goal);
                    animating.set(false);
                    return glib::ControlFlow::Break;
                }

                // Lerp toward target — 0.15 = snappy, 0.08 = buttery
                hadj.set_value(current + diff * 0.15);
                glib::ControlFlow::Continue
            });
        }

        glib::Propagation::Stop
    });

    scroll_window.add_controller(controller);
}

/// How many frames content may take to get its size before it is left alone.
const LAYOUT_FRAMES: u32 = 30;

/// Call `place` once per frame until it says that it is done. A scroll position
/// can only be set when the content has its final size, and that is a few frames
/// after it was filled or shown. `place` gets the number of the frame; in the
/// first one nothing has been laid out yet.
pub fn place_when_laid_out(
    scroller: &gtk::ScrolledWindow,
    place: impl Fn(&gtk::ScrolledWindow, u32) -> bool + 'static,
) {
    let frame = Cell::new(0);
    scroller.add_tick_callback(move |scroller, _| {
        frame.set(frame.get() + 1);
        if place(scroller, frame.get()) || frame.get() >= LAYOUT_FRAMES {
            glib::ControlFlow::Break
        } else {
            glib::ControlFlow::Continue
        }
    });
}

/// Whether there is more than fits: only then a position can be set.
pub fn can_scroll(adjustment: &gtk::Adjustment) -> bool {
    adjustment.upper() - adjustment.page_size() > 1.0
}
