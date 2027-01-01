//! The answer to a question about selected text, in a small window: to read, to
//! copy, or to put in the place of the selection. Nothing is put anywhere by
//! itself.

use std::time::Duration;

use gtk4_layer_shell::{KeyboardMode, Layer, LayerShell};
use relm4::gtk;
use relm4::gtk::prelude::*;
use relm4::gtk::{gdk, glib};

use crate::link::{self, Answer};

/// For the window in front before to have the keyboard again.
const FOCUS_BACK: Duration = Duration::from_millis(250);
const WIDTH: i32 = 560;
const MARGIN: i32 = 16;

pub(crate) fn show(answer: &Answer) {
    let window = gtk::Window::new();
    window.set_title(Some("Answer"));
    window.add_css_class("dictation-answer");
    window.set_default_size(WIDTH, -1);
    // Over the windows and in the middle: one among them would be tiled.
    window.init_layer_shell();
    window.set_namespace(Some("mshell-dictation-answer"));
    window.set_layer(Layer::Top);
    window.set_keyboard_mode(KeyboardMode::Exclusive);

    let page = gtk::Box::new(gtk::Orientation::Vertical, 12);
    page.set_margin_top(MARGIN);
    page.set_margin_bottom(MARGIN);
    page.set_margin_start(MARGIN);
    page.set_margin_end(MARGIN);

    // No label: one that can be marked marks itself when it gets the focus,
    // and the selection in the window in front would be gone.
    let text = gtk::TextView::new();
    text.buffer().set_text(&answer.text);
    text.set_editable(false);
    text.set_cursor_visible(false);
    text.set_wrap_mode(gtk::WrapMode::WordChar);
    text.set_size_request(WIDTH - 2 * MARGIN, -1);
    let scroller = gtk::ScrolledWindow::new();
    scroller.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    scroller.set_propagate_natural_height(true);
    scroller.set_max_content_height(480);
    scroller.set_vexpand(true);
    scroller.set_child(Some(&text));
    page.append(&scroller);

    if !answer.warning.is_empty() {
        let warning = gtk::Label::new(Some(&answer.warning));
        warning.add_css_class("label-small");
        warning.set_wrap(true);
        warning.set_xalign(0.0);
        page.append(&warning);
    }

    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    buttons.set_halign(gtk::Align::End);
    let copy = gtk::Button::with_label("Copy");
    copy.add_css_class("ok-button-surface");
    let (copied, shown) = (answer.text.clone(), window.downgrade());
    copy.connect_clicked(move |button| {
        button.clipboard().set_text(&copied);
        if let Some(window) = shown.upgrade() {
            window.close();
        }
    });
    buttons.append(&copy);
    if answer.replaces {
        let replace = gtk::Button::with_label("Replace the selection");
        replace.add_css_class("ok-button-primary");
        let shown = window.downgrade();
        replace.connect_clicked(move |_| {
            if let Some(window) = shown.upgrade() {
                window.close();
            }
            glib::timeout_add_local_once(FOCUS_BACK, || link::request("put last"));
        });
        buttons.append(&replace);
        window.set_default_widget(Some(&replace));
    }
    page.append(&buttons);
    window.set_child(Some(&page));

    let keys = gtk::EventControllerKey::new();
    let shown = window.downgrade();
    keys.connect_key_pressed(move |_, key, _, _| {
        if key != gdk::Key::Escape {
            return glib::Propagation::Proceed;
        }
        if let Some(window) = shown.upgrade() {
            window.close();
        }
        glib::Propagation::Stop
    });
    window.add_controller(keys);
    window.present();
    // Enter does what is most likely wanted.
    let first = buttons.last_child().unwrap_or_else(|| copy.upcast());
    first.grab_focus();
}
