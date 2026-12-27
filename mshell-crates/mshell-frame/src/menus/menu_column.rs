//! The single child of a menu's scroller. It measures the content at the width
//! the menu has.
//!
//! `GtkScrolledWindow` asks its child for a height without naming a width, and
//! a wrapping label then answers for the width it would like: a paragraph that
//! needs five lines in the menu reports two, and the rest of it is cut off
//! below the edge. The menu's width is pinned anyway, so this answers for it.

use relm4::gtk;
use relm4::gtk::glib;
use relm4::gtk::prelude::*;
use relm4::gtk::subclass::prelude::*;

mod imp {
    use super::*;
    use std::cell::Cell;

    #[derive(Default)]
    pub struct MenuColumn {
        pub(super) width: Cell<i32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for MenuColumn {
        const NAME: &'static str = "MshellMenuColumn";
        type Type = super::MenuColumn;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for MenuColumn {
        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for MenuColumn {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let Some(child) = self.obj().first_child() else {
                return (0, 0, -1, -1);
            };
            let for_size = if orientation == gtk::Orientation::Vertical {
                let width = if for_size < 0 {
                    self.width.get()
                } else {
                    for_size
                };
                let (least, _, _, _) = child.measure(gtk::Orientation::Horizontal, -1);
                if width > 0 { width.max(least) } else { -1 }
            } else {
                -1
            };
            let (min, natural, _, _) = child.measure(orientation, for_size);
            (min, natural, -1, -1)
        }

        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            if let Some(child) = self.obj().first_child() {
                child.allocate(width, height, baseline, None);
            }
        }
    }
}

glib::wrapper! {
    pub struct MenuColumn(ObjectSubclass<imp::MenuColumn>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for MenuColumn {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl MenuColumn {
    pub(crate) fn set_child(&self, child: &impl IsA<gtk::Widget>) {
        if let Some(old) = self.first_child() {
            old.unparent();
        }
        child.set_parent(self);
    }

    /// The width of the menu; 0 while it has none of its own.
    pub(crate) fn set_width(&self, width: i32) {
        if self.imp().width.replace(width) != width {
            self.queue_resize();
        }
    }
}
