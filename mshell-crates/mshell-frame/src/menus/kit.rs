//! The menu kit: the parts every menu is built from (DESIGN.md §5 "The menu
//! skeleton"). A menu is a [`Header`], then sections: a [`section`] label over
//! one flat card of rows. The look of each part is decided once, in
//! `03-primitives/_menu_kit.scss`; a menu picks parts and fills in words.
//!
//! In a `view!` block:
//!
//! ```ignore
//! #[template]
//! kit::Header {
//!     #[template_child] icon { set_icon_name: Some("bluetooth-active-symbolic") },
//!     #[template_child] title { set_label: "Bluetooth" },
//!     #[template_child] status { #[watch] set_label: &model.status() },
//!     #[template_child] refresh { set_visible: true, connect_clicked => Input::Scan },
//!     #[template_child] toggle { set_visible: true, #[watch] set_active: model.on },
//! },
//! ```
//!
//! Built in code, the same header is `panel_header::PanelHeader`.

use crate::common_widgets::split_button::{Variant, action_list};
use relm4::gtk::{self, pango::EllipsizeMode, prelude::*};
use relm4::{RelmWidgetExt, WidgetTemplate};

/// Between the blocks of a menu: header, tabs, sections, cards.
pub(crate) const GAP: i32 = 12;
/// Between equal things side by side: tiles, buttons of one row.
pub(crate) const TILE_GAP: i32 = 8;
/// The class of the one card a group of rows lies in.
pub(crate) const LIST: [&str; 2] = ["ok-boxed-list", "compact"];

/// Show a label only while it says something. Its text is often somebody
/// else's (a network, a device) and gets cut, so the whole of it is the tooltip.
fn show_when_set(label: &gtk::Label) {
    let text = label.label();
    label.set_visible(!text.is_empty());
    label.set_tooltip_text(Some(&text).filter(|t| !t.is_empty()).map(|t| t.as_str()));
}

/// The top of every menu: `[icon] title / status … badge tools refresh gear
/// toggle`. The slots have a fixed order, so the same action is in the same
/// place in every menu; what a menu doesn't use takes no room.
#[relm4::widget_template(pub)]
impl WidgetTemplate for Header {
    view! {
        gtk::Box {
            add_css_class: "panel-header",
            set_orientation: gtk::Orientation::Horizontal,
            set_hexpand: true,
            set_spacing: GAP,

            #[name = "icon"]
            gtk::Image {
                add_css_class: "panel-header-icon",
                set_valign: gtk::Align::Center,
            },
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_hexpand: true,
                set_valign: gtk::Align::Center,
                #[name = "title"]
                gtk::Label {
                    add_css_class: "panel-title",
                    set_xalign: 0.0,
                    set_ellipsize: EllipsizeMode::End,
                },
                /// What the menu is about right now, in a few words.
                #[name = "status"]
                gtk::Label {
                    add_css_class: "panel-status",
                    set_visible: false,
                    connect_label_notify: show_when_set,
                    set_xalign: 0.0,
                    set_ellipsize: EllipsizeMode::End,
                },
            },
            /// A count or a state word: "3 unread", "Blocked".
            #[name = "badge"]
            gtk::Label {
                add_css_class: "panel-header-meta",
                set_visible: false,
                connect_label_notify: show_when_set,
                set_valign: gtk::Align::Center,
            },
            gtk::Box {
                set_valign: gtk::Align::Center,
                set_spacing: 4,
                /// Actions only this menu has ([`header_button`]).
                #[name = "tools"]
                gtk::Box {
                    set_spacing: 4,
                },
                #[name = "refresh"]
                gtk::Button {
                    add_css_class: "panel-action-btn",
                    set_visible: false,
                    set_icon_name: "view-refresh-symbolic",
                    set_tooltip_text: Some("Refresh"),
                    update_property: &[gtk::accessible::Property::Label("Refresh")],
                },
                #[name = "gear"]
                gtk::Button {
                    add_css_class: "panel-action-btn",
                    set_visible: false,
                    set_icon_name: "settings-symbolic",
                    set_tooltip_text: Some("Settings"),
                    update_property: &[gtk::accessible::Property::Label("Settings")],
                },
                #[name = "toggle"]
                gtk::Switch {
                    set_visible: false,
                    set_valign: gtk::Align::Center,
                    set_margin_start: 8,
                },
            },
        }
    }
}

/// A round button for [`Header`]'s `tools`. `name` says what it does.
pub(crate) fn header_button(icon: &str, name: &str) -> gtk::Button {
    let button = gtk::Button::from_icon_name(icon);
    mshell_common::a11y::name(&button, name);
    button.add_css_class("panel-action-btn");
    button.set_valign(gtk::Align::Center);
    button
}

/// The name of a group of rows or tiles, over its card.
#[relm4::widget_template(pub)]
impl WidgetTemplate for Section {
    view! {
        gtk::Label {
            add_css_class: "ok-section",
            set_xalign: 0.0,
            set_ellipsize: EllipsizeMode::End,
        }
    }
}

/// A [`Section`] built in code.
pub(crate) fn section(text: &str) -> gtk::Label {
    let label = Section::init(());
    label.set_label(text);
    label.as_ref().clone()
}

/// The tabs of a menu: one capsule as wide as the menu. Two or three have equal
/// parts. From four on the widest name would set the width of all of them and
/// widen the menu, so each is as wide as its name asks and they share the rest.
#[relm4::widget_template(pub)]
impl WidgetTemplate for Tabs {
    view! {
        gtk::StackSwitcher {
            set_hexpand: true,
            set_layout_manager: Some(gtk::BoxLayout::builder().homogeneous(true).build()),
            connect_map => |tabs| {
                let parts: Vec<_> =
                    std::iter::successors(tabs.first_child(), |tab| tab.next_sibling()).collect();
                for tab in &parts {
                    tab.set_hexpand(true);
                }
                if let Some(layout) = tabs.layout_manager().and_downcast::<gtk::BoxLayout>() {
                    layout.set_homogeneous(parts.len() < 4);
                }
            },
        }
    }
}

/// The empty card a group of rows is appended to.
pub(crate) fn list() -> gtk::Box {
    let list = gtk::Box::new(gtk::Orientation::Vertical, 0);
    list.set_css_classes(&LIST);
    list
}

/// One row of a card: `[icon] title / detail … value`, then whatever the menu
/// appends. Slots that are not set take no room.
#[relm4::widget_template(pub)]
impl WidgetTemplate for Row {
    view! {
        gtk::Box {
            add_css_class: "ok-row",
            set_orientation: gtk::Orientation::Horizontal,
            set_spacing: GAP,
            #[name = "icon"]
            gtk::Image {
                add_css_class: "ok-row-icon",
                set_visible: false,
                connect_icon_name_notify: |i| i.set_visible(i.icon_name().is_some()),
                set_valign: gtk::Align::Center,
            },
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_hexpand: true,
                set_valign: gtk::Align::Center,
                #[name = "title"]
                gtk::Label {
                    add_css_class: "ok-row-title",
                    set_xalign: 0.0,
                    set_ellipsize: EllipsizeMode::End,
                },
                #[name = "detail"]
                gtk::Label {
                    add_css_class: "ok-row-detail",
                    set_visible: false,
                    connect_label_notify: show_when_set,
                    set_xalign: 0.0,
                    set_ellipsize: EllipsizeMode::End,
                },
            },
            #[name = "value"]
            gtk::Label {
                add_css_class: "ok-row-value",
                set_visible: false,
                connect_label_notify: |l| l.set_visible(!l.label().is_empty()),
                set_valign: gtk::Align::Center,
                set_xalign: 1.0,
            },
        }
    }
}

/// A [`Row`] built in code. An empty `icon` leaves the slot out.
pub(crate) fn row(icon: &str, title: &str, detail: &str) -> Row {
    let row = Row::init(());
    if !icon.is_empty() {
        row.icon.set_icon_name(Some(icon));
    }
    row.title.set_label(title);
    row.detail.set_label(detail);
    row
}

/// A row that is one button: the pointer wash covers all of it.
pub(crate) fn row_button(row: &Row) -> gtk::Button {
    let button = gtk::Button::new();
    button.set_child(Some(row.as_ref()));
    button
}

/// `button` is a stop of the menu's own keyboard walk (Tab, Ctrl+N), and Enter
/// acts on it at once: while the keys stand on it, it is filled with the accent.
/// Elsewhere the focus ring is enough.
pub(crate) fn key_cursor(button: &impl IsA<gtk::Widget>) {
    button.as_ref().add_css_class("ok-key-cursor");
}

/// Mark `row` (a child of a card) as the one in use: a wash, and a check at the
/// end of `content`, so it is not told by colour alone.
pub(crate) fn mark_active(row: &impl IsA<gtk::Widget>, content: &Row, active: bool) {
    row.as_ref().set_class_active("active", active);
    let check = content
        .last_child()
        .filter(|w| w.has_css_class("ok-row-check"));
    match (active, check) {
        (true, None) => {
            let check = gtk::Image::from_icon_name("object-select-symbolic");
            check.add_css_class("ok-row-check");
            check.set_valign(gtk::Align::Center);
            content.append(&check);
        }
        (false, Some(check)) => content.remove(&check),
        _ => {}
    }
}

/// The "⋯" at the end of a row or a header: what is done rarely, one action per
/// line. `name` says what it belongs to ("More for WH-1000XM4").
pub(crate) fn more(name: &str, actions: Vec<Variant>) -> gtk::MenuButton {
    let button = gtk::MenuButton::new();
    button.set_icon_name("view-more-horizontal-symbolic");
    button.add_css_class("ok-icon-button");
    button.set_valign(gtk::Align::Center);
    button.set_tooltip_text(Some(name));
    mshell_common::a11y::name(&button, name);
    let list = action_list(actions);
    // It stands at the right edge of a panel at the edge of the screen.
    list.set_halign(gtk::Align::End);
    button.set_popover(Some(&list));
    button
}

/// Open or close a revealer that stands between the blocks of a menu. Closed it
/// is hidden: a zero-high child still gets the gap on both of its sides.
pub(crate) fn reveal(revealer: &gtk::Revealer, open: bool) {
    if open {
        revealer.set_visible(true);
    }
    revealer.set_reveal_child(open);
}

/// Prepare a revealer for [`reveal`].
pub(crate) fn closed_revealer(revealer: &gtk::Revealer) {
    revealer.set_visible(false);
    revealer.connect_child_revealed_notify(|r| r.set_visible(r.is_child_revealed()));
}

/// A line that is only there while it says something: empty it would still cost
/// the gap on both of its sides.
pub(crate) fn hide_when_empty(label: &gtk::Label) {
    label.set_visible(!label.label().is_empty());
    label.connect_label_notify(|l| l.set_visible(!l.label().is_empty()));
}

/// Empty a box or a list before it is filled again.
pub(crate) fn clear(list: &gtk::Box) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
}

/// A line of text in a card: "nothing here yet", what is missing, a hint. It
/// wraps and is never cut, however low the menu is.
pub(crate) fn note(text: &str) -> gtk::Label {
    let label = Note::init(());
    label.set_label(text);
    label.as_ref().clone()
}

/// [`note`] for a `view!` block.
#[relm4::widget_template(pub)]
impl WidgetTemplate for Note {
    view! {
        gtk::Label {
            add_css_class: "ok-note",
            set_xalign: 0.0,
            set_wrap: true,
            set_wrap_mode: gtk::pango::WrapMode::WordChar,
        }
    }
}

/// One of a few equal choices side by side (power profile, twilight mode): an
/// icon over a word. The chosen one is `.selected`, like everywhere.
pub(crate) fn tile(icon: &str, label: &str) -> gtk::Button {
    let content = gtk::Box::new(gtk::Orientation::Vertical, 4);
    content.set_halign(gtk::Align::Center);
    content.set_valign(gtk::Align::Center);
    if !icon.is_empty() {
        content.append(&gtk::Image::from_icon_name(icon));
    }
    let text = gtk::Label::new(Some(label));
    text.set_ellipsize(EllipsizeMode::End);
    content.append(&text);
    let button = gtk::Button::new();
    button.set_css_classes(&["ok-button-surface", "ok-tile"]);
    button.set_hexpand(true);
    button.set_child(Some(&content));
    button
}

/// A [`tile`] that says what it stands for under its name: "Evening", "3400 K".
/// `icon` may be empty.
pub(crate) fn tile_with_value(icon: &str, label: &str, value: &str) -> gtk::Button {
    let button = tile(icon, label);
    if let Some(content) = button.child().and_downcast::<gtk::Box>() {
        content.set_spacing(if icon.is_empty() { 0 } else { 4 });
        let value = gtk::Label::new(Some(value));
        value.add_css_class("ok-tile-value");
        value.set_ellipsize(EllipsizeMode::End);
        content.append(&value);
    }
    button
}

/// What a badge says about the thing it stands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tone {
    /// Off, idle, unknown.
    Quiet,
    /// On, connected.
    On,
    Warn,
    Danger,
}

/// Put `text` into a badge label in the look of `tone`.
pub(crate) fn set_badge(label: &gtk::Label, text: &str, tone: Tone) {
    let class = match tone {
        Tone::Quiet => "quiet",
        Tone::On => "on",
        Tone::Warn => "warn",
        Tone::Danger => "danger",
    };
    label.set_css_classes(&["ok-badge", class]);
    label.set_valign(gtk::Align::Center);
    label.set_label(text);
}
