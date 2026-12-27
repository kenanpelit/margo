//! A main action with its variants: the button does the usual thing, the arrow
//! beside it lists the other ways to do it (DESIGN.md §21 "Split").
//!
//! Only for variants of the *same* action. A list of different actions is a
//! plain menu button.

use relm4::gtk;
use relm4::gtk::prelude::*;

/// One entry behind the arrow.
pub(crate) struct Variant {
    label: &'static str,
    available: fn() -> bool,
    dangerous: bool,
    run: Box<dyn Fn()>,
}

impl Variant {
    pub(crate) fn new(label: &'static str, run: impl Fn() + 'static) -> Self {
        Self {
            label,
            available: || true,
            dangerous: false,
            run: Box::new(run),
        }
    }

    /// It deletes or forgets something: shown in red.
    pub(crate) fn dangerous(mut self) -> Self {
        self.dangerous = true;
        self
    }

    /// Asked each time the list opens; an entry that can't work isn't shown.
    pub(crate) fn when(mut self, available: fn() -> bool) -> Self {
        self.available = available;
        self
    }
}

/// The arrow half. The caller puts it after the main button in a box with the
/// `ok-split` class and `set_spacing: 1`.
pub(crate) fn arrow(name: &str, variants: Vec<Variant>) -> gtk::MenuButton {
    let button = gtk::MenuButton::new();
    button.set_icon_name("pan-down-symbolic");
    let list = action_list(variants);
    // The arrow is at the right end of a panel that is itself at the edge of
    // the screen: a centred list would run off it.
    list.set_halign(gtk::Align::End);
    button.set_popover(Some(&list));
    button.set_tooltip_text(Some(name));
    mshell_common::a11y::name(&button, name);
    button
}

/// A popover of plain actions, one per line, that closes on a click.
pub(crate) fn action_list(variants: Vec<Variant>) -> gtk::Popover {
    let popover = gtk::Popover::new();
    let list = gtk::Box::new(gtk::Orientation::Vertical, 2);
    list.add_css_class("ok-action-list");
    for variant in variants {
        let button = gtk::Button::with_label(variant.label);
        button.add_css_class("ok-button-flat");
        if variant.dangerous {
            button.add_css_class("danger");
        }
        if let Some(label) = button.child().and_downcast::<gtk::Label>() {
            label.set_xalign(0.0);
        }
        let shown = button.downgrade();
        popover.connect_show(move |_| {
            if let Some(button) = shown.upgrade() {
                button.set_visible((variant.available)());
            }
        });
        let popover = popover.downgrade();
        button.connect_clicked(move |_| {
            if let Some(popover) = popover.upgrade() {
                popover.popdown();
            }
            (variant.run)();
        });
        list.append(&button);
    }
    popover.set_child(Some(&list));
    popover
}
