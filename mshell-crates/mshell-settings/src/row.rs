//! The rows of a settings card. Every row of every page comes from here: its
//! padding, the gap to the control, the text column and the leading icon are
//! decided once (design-lint L19 keeps the class out of the pages).
//!
//! In a `view!` block:
//!
//! ```ignore
//! #[template]
//! Row {
//!     #[template_child] title { set_label: "Repeat rate" },
//!     #[template_child] desc  { set_label: "Key repeats per second." },
//!     gtk::SpinButton { set_valign: gtk::Align::Center, /* … */ },
//! }
//! ```
//!
//! In code: [`with`] for one control, [`row`] to add several, [`bare`] and
//! [`stacked`] for a row that lays itself out. How wide a list or a text field
//! is comes from the stylesheet (`--control-*` in `01-tokens/_components.scss`).

use relm4::gtk::prelude::*;
use relm4::{WidgetTemplate, gtk};

/// The class of every row; the search looks rows up by it.
pub(crate) const CLASS: &str = "action-row";
/// Between the icon, the text and the control.
const GAP: i32 = 16;
/// Between the controls of a row that lays itself out.
const CONTROL_GAP: i32 = 8;

/// `[icon] title / description … control`. The icon and the description take
/// no room until they are set.
#[relm4::widget_template(pub)]
impl WidgetTemplate for Row {
    view! {
        gtk::Box {
            add_css_class: CLASS,
            set_orientation: gtk::Orientation::Horizontal,
            set_spacing: GAP,
            #[name = "icon"]
            gtk::Image {
                set_visible: false,
                connect_icon_name_notify => |i| i.set_visible(i.icon_name().is_some()),
                set_valign: gtk::Align::Center,
            },
            // Named so a page can add a third line (chips) under the text.
            #[name = "text"]
            gtk::Box {
                set_valign: gtk::Align::Center,
                set_orientation: gtk::Orientation::Vertical,
                set_hexpand: true,
                #[name = "title"]
                gtk::Label {
                    add_css_class: "label-medium-bold",
                    set_halign: gtk::Align::Start,
                    set_hexpand: true,
                },
                #[name = "desc"]
                gtk::Label {
                    add_css_class: "label-small",
                    // Without a text it must not hold a line: the title would
                    // sit above the control instead of beside it.
                    set_visible: false,
                    connect_label_notify => |l| l.set_visible(!l.label().is_empty()),
                    set_halign: gtk::Align::Start,
                    set_xalign: 0.0,
                    set_wrap: true,
                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                },
            },
        }
    }
}

/// A fact, not a setting: a name on the left, a value that can be selected and
/// copied on the right.
#[relm4::widget_template(pub)]
impl WidgetTemplate for InfoRow {
    view! {
        gtk::Box {
            add_css_class: CLASS,
            set_orientation: gtk::Orientation::Horizontal,
            set_spacing: GAP,
            #[name = "name"]
            gtk::Label {
                set_valign: gtk::Align::Center,
                add_css_class: "label-medium-bold",
                set_halign: gtk::Align::Start,
                set_hexpand: true,
                set_xalign: 0.0,
            },
            #[name = "value"]
            gtk::Label {
                set_valign: gtk::Align::Center,
                add_css_class: "label-medium",
                set_halign: gtk::Align::End,
                set_xalign: 1.0,
                set_wrap: true,
                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                set_selectable: true,
            },
        }
    }
}

/// A line of text in a card: a status, a warning, "nothing here yet".
#[relm4::widget_template(pub)]
impl WidgetTemplate for Note {
    view! {
        gtk::Label {
            add_css_class: CLASS,
            add_css_class: "label-small",
            // As wide as the card, or the line above it stops with the text.
            set_xalign: 0.0,
            set_wrap: true,
            set_natural_wrap_mode: gtk::NaturalWrapMode::None,
        }
    }
}

/// The empty card that rows built in code are appended to.
pub(crate) fn card() -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 0);
    card.add_css_class("boxed-list");
    card.set_hexpand(true);
    card
}

/// A [`Row`] built in code; the caller appends the controls.
pub(crate) fn row(title: &str, desc: &str) -> Row {
    let row = Row::init(());
    row.title.set_label(title);
    row.desc.set_label(desc);
    row
}

/// A [`row`] with its one control.
pub(crate) fn with(title: &str, desc: &str, control: &impl IsA<gtk::Widget>) -> gtk::Box {
    let row = row(title, desc);
    control.set_valign(gtk::Align::Center);
    row.append(control);
    row.as_ref().clone()
}

/// A [`row`] that shows one setting: `tag` marks it as changed and lets the
/// search jump to it (`setting:…`).
pub(crate) fn tagged(tag: &str, title: &str, desc: &str) -> gtk::Box {
    let row = row(title, desc);
    row.set_widget_name(tag);
    row.as_ref().clone()
}

/// A device, a network, a folder: icon, name and a status line. The name is
/// somebody else's text, so it is cut instead of widening the page.
pub(crate) fn item(icon: &str, name: &str, status: &str) -> Row {
    let row = row(name, status);
    if !icon.is_empty() {
        row.icon.set_icon_name(Some(icon));
    }
    row.title.set_xalign(0.0);
    row.title.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    row
}

/// A row of controls without a text column.
pub(crate) fn bare() -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, CONTROL_GAP);
    row.add_css_class(CLASS);
    row
}

/// A row that holds more than one line of controls.
pub(crate) fn stacked() -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Vertical, CONTROL_GAP);
    row.add_css_class(CLASS);
    row
}

/// A slider with its value on the right. Not `hexpand`: it would share the free
/// room with the text, and every row would end up with another length.
pub(crate) fn slider(lo: f64, hi: f64, step: f64) -> gtk::Scale {
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, lo, hi, step);
    scale.add_css_class("settings-slider");
    scale.set_halign(gtk::Align::End);
    scale.set_valign(gtk::Align::Center);
    scale.set_draw_value(true);
    scale.set_value_pos(gtk::PositionType::Right);
    scale
}

/// What a list card says while it has no rows.
pub(crate) fn empty(text: &str) -> gtk::Label {
    let note = Note::init(());
    note.set_label(text);
    note.as_ref().clone()
}
