use relm4::gtk;
use relm4::gtk::glib;
use relm4::gtk::graphene;
use relm4::gtk::prelude::*;
use relm4::gtk::subclass::prelude::*;

mod imp {
    use super::*;
    use std::cell::Cell;

    #[derive(Default)]
    pub struct DiagonalRevealer {
        pub child: glib::WeakRef<gtk::Widget>,
        pub revealed: Cell<bool>,
        pub current_pos: Cell<f64>, // 0.0 = hidden, 1.0 = revealed
        pub tick_id: Cell<Option<gtk::TickCallbackId>>,
        pub anim_start: Cell<Option<i64>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for DiagonalRevealer {
        const NAME: &'static str = "MShellDiagonalRevealer";
        type Type = super::DiagonalRevealer;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for DiagonalRevealer {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().set_layout_manager(None::<gtk::LayoutManager>);
            self.obj().set_overflow(gtk::Overflow::Hidden);
        }

        fn dispose(&self) {
            if let Some(child) = self.child.upgrade() {
                child.unparent();
            }
            if let Some(tick_id) = self.tick_id.take() {
                tick_id.remove();
            }
        }
    }

    impl WidgetImpl for DiagonalRevealer {
        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let Some(child) = self.child.upgrade() else {
                return (0, 0, -1, -1);
            };
            let pos = self.current_pos.get();

            let child_for_size = if for_size >= 0 && pos > 0.0 {
                (for_size as f64 / pos) as i32
            } else {
                for_size
            };

            let (min, nat, min_baseline, nat_baseline) = child.measure(orientation, child_for_size);

            let scaled_min = (min as f64 * pos) as i32;
            let scaled_nat = (nat as f64 * pos) as i32;

            (scaled_min, scaled_nat, min_baseline, nat_baseline)
        }

        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            let Some(child) = self.child.upgrade() else {
                return;
            };
            child.allocate(width, height, baseline, None);
        }

        fn unmap(&self) {
            self.parent_unmap();
            // No frames any more: a slide that was still under way ends here,
            // or its child would come back mapped with the next menu.
            if let Some(tick_id) = self.tick_id.take() {
                tick_id.remove();
            }
            self.current_pos
                .set(if self.revealed.get() { 1.0 } else { 0.0 });
            self.obj().sync_child_visible();
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let Some(child) = self.child.upgrade() else {
                return;
            };
            let w = self.obj().width() as f32;
            let h = self.obj().height() as f32;
            snapshot.push_clip(&graphene::Rect::new(0.0, 0.0, w, h));
            self.obj().snapshot_child(&child, snapshot);
            snapshot.pop();
        }
    }
}

glib::wrapper! {
    pub struct DiagonalRevealer(ObjectSubclass<imp::DiagonalRevealer>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for DiagonalRevealer {
    fn default() -> Self {
        Self::new()
    }
}

impl DiagonalRevealer {
    pub fn new() -> Self {
        glib::Object::new()
    }

    pub fn set_child(&self, child: Option<&impl IsA<gtk::Widget>>) {
        if let Some(old) = self.imp().child.upgrade() {
            old.unparent();
        }
        if let Some(child) = child {
            let widget = child.upcast_ref::<gtk::Widget>();
            widget.set_parent(self);
            self.imp().child.set(Some(widget));
            self.sync_child_visible();
        }
    }

    /// The child is mapped only while something of it shows, as in a
    /// `gtk::Revealer`. A menu takes `map` for "I was opened": one that was
    /// only shrunk away took the focus from the menu that really opened,
    /// marked the notifications as read, and polled.
    fn sync_child_visible(&self) {
        if let Some(child) = self.imp().child.upgrade() {
            let shows = self.imp().revealed.get() || self.imp().current_pos.get() > 0.0;
            if child.is_child_visible() != shows {
                child.set_child_visible(shows);
                self.queue_resize();
            }
        }
    }

    /// Whether the revealer is open (or opening) — its target state, not
    /// the animation's progress.
    pub fn is_revealed(&self) -> bool {
        self.imp().revealed.get()
    }

    pub fn set_revealed(&self, revealed: bool) {
        if self.imp().revealed.get() == revealed {
            return;
        }
        self.imp().revealed.set(revealed);
        self.sync_child_visible();
        self.start_animation();
    }

    fn start_animation(&self) {
        let target: f64 = if self.imp().revealed.get() { 1.0 } else { 0.0 };
        let start_pos = self.imp().current_pos.get();
        // Shared with the edge revealers (see crate::motion) so corner and
        // edge menus reveal/unreveal with identical timing.
        let duration_ms = crate::motion::MENU_REVEAL_MS as f64;
        let widget = self.clone();
        let start_time = std::cell::Cell::new(None::<i64>);

        if let Some(old) = self.imp().tick_id.take() {
            old.remove();
        }

        let id = self.add_tick_callback(move |w, clock| {
            let now = clock.frame_time();
            let started = start_time.get().unwrap_or_else(|| {
                start_time.set(Some(now));
                now
            });
            let elapsed = (now - started) as f64 / 1000.0; // microseconds → ms
            let t = (elapsed / duration_ms).clamp(0.0, 1.0);
            // Ease-in-out
            let eased = if t < 0.5 {
                2.0 * t * t
            } else {
                1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
            };
            let pos = start_pos + (target - start_pos) * eased;
            widget.imp().current_pos.set(pos);
            w.queue_resize(); // crucial: re-measure

            if t >= 1.0 {
                widget.imp().tick_id.take();
                widget.sync_child_visible();
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
        self.imp().tick_id.set(Some(id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    /// Run the main loop for `ms`.
    fn run_for(ms: u64) {
        let done = Rc::new(std::cell::Cell::new(false));
        let d = done.clone();
        glib::timeout_add_local_once(std::time::Duration::from_millis(ms), move || d.set(true));
        while !done.get() {
            glib::MainContext::default().iteration(true);
        }
    }

    /// Two menus in one window, as in the frame: `xvfb-run -a cargo test
    /// -p mshell-common --lib diagonal_revealer -- --ignored`.
    #[test]
    #[ignore = "needs a display"]
    fn only_an_open_child_is_mapped() {
        gtk::init().unwrap();
        let (a, b) = (gtk::Label::new(Some("a")), gtk::Label::new(Some("b")));
        let (ra, rb) = (DiagonalRevealer::new(), DiagonalRevealer::new());
        ra.set_child(Some(&a));
        rb.set_child(Some(&b));
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        row.append(&ra);
        row.append(&rb);
        let window = gtk::Window::new();
        window.set_child(Some(&row));
        let settle = u64::from(crate::motion::MENU_REVEAL_MS) + 300;

        window.set_visible(true);
        run_for(200);
        assert!(!a.is_mapped() && !b.is_mapped(), "nothing was opened");

        ra.set_revealed(true);
        assert!(a.is_mapped(), "at once: the menu builds on it");
        run_for(settle);
        assert!(a.width() > 0 && !b.is_mapped());

        // The other one takes over in the same window.
        ra.set_revealed(false);
        rb.set_revealed(true);
        assert!(a.is_mapped(), "it is still sliding out");
        run_for(settle);
        assert!(!a.is_mapped() && b.is_mapped());

        // The window goes before the slide has ended, and comes back.
        rb.set_revealed(false);
        window.set_visible(false);
        window.set_visible(true);
        assert!(!a.is_mapped() && !b.is_mapped(), "closed ones stay closed");
        rb.set_revealed(true);
        run_for(settle);
        assert!(!a.is_mapped() && b.is_mapped() && b.width() > 0);
    }
}
