//! The on-screen key list of margo's active keymode: a strip on the overlay
//! layer of the output in use, for as long as the mode lasts.
//!
//! One window for the whole shell. `osd.keymode_hints` decides whether it
//! shows at all; `Auto` shows it only where the Keymode bar pill can't be
//! seen. It takes no input (clicks go through to what is under it) and lives
//! in its own layer namespace, `mshell-keymode`: exclusive fullscreen hides
//! every layer surface that no `layerrule = over_fullscreen:1` names.

use crate::keymode_hints::{Hint, hints, pill_on, watch_pills};
use futures::StreamExt;
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use mshell_common::scoped_effects::EffectScope;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{ConfigStoreFields, OsdStoreFields};
use mshell_config::schema::position::OsdPosition;
use mshell_margo_client::indicators::visible_keymode;
use mshell_services::margo_service;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::prelude::{
    BoxExt, Cast, DisplayExt, GridExt, GtkWindowExt, ListModelExt, MonitorExt, NativeExt,
    SurfaceExt, WidgetExt,
};
use relm4::gtk::{gdk, glib};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::time::Duration;

/// How long a new mode waits for the bar pill to appear before `Auto`
/// decides that there is none to be seen.
const PILL_SETTLE: Duration = Duration::from_millis(80);

/// Up to this many entries stay on one row; a longer list wraps into rows
/// of [`WRAPPED_COLUMNS`].
const SINGLE_ROW: usize = 8;
const WRAPPED_COLUMNS: usize = 6;

pub struct KeymodeStripModel {
    /// The mode as margo reports it.
    mode: Option<String>,
    _effects: EffectScope,
}

#[derive(Debug)]
pub enum KeymodeStripInput {
    /// Show, move or hide the strip for the current mode, bar and config.
    Refresh,
}

#[derive(Debug)]
pub enum KeymodeStripCommandOutput {
    Mode(Option<String>),
    /// The pill came or went, or a fullscreen window did.
    SurroundingsChanged,
}

pub struct KeymodeStripWidgets {
    mode_label: gtk::Label,
    keys: gtk::Grid,
}

impl Component for KeymodeStripModel {
    type CommandOutput = KeymodeStripCommandOutput;
    type Input = KeymodeStripInput;
    type Output = ();
    type Init = ();
    type Root = gtk::Window;
    type Widgets = KeymodeStripWidgets;

    fn init_root() -> Self::Root {
        let window = gtk::Window::new();
        window.add_css_class("keymode-strip-window");
        window.set_decorated(false);
        window.set_visible(false);
        window
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        root.init_layer_shell();
        root.set_namespace(Some("mshell-keymode"));
        root.set_layer(Layer::Overlay);
        root.set_exclusive_zone(0);
        root.set_keyboard_mode(KeyboardMode::None);
        root.connect_realize(|w| {
            if let Some(surface) = w.surface() {
                surface.set_input_region(Some(&gtk::cairo::Region::create()));
            }
        });

        let card = gtk::Box::new(gtk::Orientation::Horizontal, 16);
        card.add_css_class("keymode-strip");
        let mode_label = gtk::Label::new(None);
        mode_label.add_css_class("keymode-strip-mode");
        mode_label.set_valign(gtk::Align::Center);
        card.append(&mode_label);
        let keys = gtk::Grid::new();
        keys.set_column_spacing(20);
        keys.set_row_spacing(8);
        keys.set_valign(gtk::Align::Center);
        card.append(&keys);
        root.set_child(Some(&card));

        sender.command(|out, shutdown| {
            shutdown
                .register(async move {
                    let service = margo_service();
                    let mut mode = service.keymode.watch();
                    let mut fullscreen = service.fullscreen_outputs.watch();
                    let mut pills = watch_pills();
                    loop {
                        let event = tokio::select! {
                            next = mode.next() => match next {
                                Some(mode) => KeymodeStripCommandOutput::Mode(mode),
                                None => break,
                            },
                            next = fullscreen.next() => match next {
                                Some(_) => KeymodeStripCommandOutput::SurroundingsChanged,
                                None => break,
                            },
                            Ok(()) = pills.changed() => {
                                KeymodeStripCommandOutput::SurroundingsChanged
                            }
                        };
                        if out.send(event).is_err() {
                            break;
                        }
                    }
                })
                .drop_on_shutdown()
        });

        let mut effects = EffectScope::new();
        let refresh = sender.clone();
        effects.push(move |_| {
            let _ = config_manager().config().osd().keymode_hints().get();
            let _ = config_manager().config().osd().keymode_position().get();
            let _ = config_manager().config().osd().keymode_distance().get();
            refresh.input(KeymodeStripInput::Refresh);
        });

        ComponentParts {
            model: KeymodeStripModel {
                mode: None,
                _effects: effects,
            },
            widgets: KeymodeStripWidgets { mode_label, keys },
        }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        _sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            KeymodeStripInput::Refresh => self.refresh(widgets, root),
        }
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            KeymodeStripCommandOutput::Mode(mode) => {
                self.mode = mode;
                // Entering a mode from `default`: the pill maps a moment
                // later, and deciding before that would flash the strip.
                if visible_keymode(self.mode.as_deref()).is_some() && !root.is_visible() {
                    glib::timeout_add_local_once(PILL_SETTLE, move || {
                        sender.input(KeymodeStripInput::Refresh);
                    });
                } else {
                    self.refresh(widgets, root);
                }
            }
            KeymodeStripCommandOutput::SurroundingsChanged => self.refresh(widgets, root),
        }
    }
}

impl KeymodeStripModel {
    fn refresh(&self, widgets: &KeymodeStripWidgets, root: &gtk::Window) {
        let Some(mode) = visible_keymode(self.mode.as_deref()) else {
            root.set_visible(false);
            return;
        };
        let osd = config_manager().config().osd().get_untracked();
        let output = active_output();
        let pill_visible = output
            .as_deref()
            .is_some_and(|name| pill_on(name) && !covered(name));
        let keys = hints(mode);
        if !osd.keymode_hints.on_screen(pill_visible) || keys.is_empty() {
            root.set_visible(false);
            return;
        }

        widgets.mode_label.set_label(mode);
        fill(&widgets.keys, &keys);
        // Shrink back after a longer list.
        root.set_default_size(1, 1);
        root.set_monitor(output.as_deref().and_then(find_monitor).as_ref());
        place(root, &osd.keymode_position, osd.keymode_distance);
        root.set_visible(true);
    }
}

/// The output the user is on.
fn active_output() -> Option<String> {
    margo_service()
        .monitors
        .get()
        .iter()
        .find(|m| m.focused.get())
        .map(|m| m.name.get())
}

/// An exclusive-fullscreen window hides the bar on `output`.
fn covered(output: &str) -> bool {
    margo_service()
        .fullscreen_outputs
        .get()
        .iter()
        .any(|name| name == output)
}

fn find_monitor(connector: &str) -> Option<gdk::Monitor> {
    let monitors = gdk::Display::default()?.monitors();
    (0..monitors.n_items())
        .filter_map(|i| monitors.item(i)?.downcast::<gdk::Monitor>().ok())
        .find(|m| m.connector().is_some_and(|c| c == connector))
}

fn place(root: &gtk::Window, position: &OsdPosition, distance: i32) {
    for (edge, wanted) in [
        (Edge::Top, OsdPosition::Top),
        (Edge::Bottom, OsdPosition::Bottom),
        (Edge::Left, OsdPosition::Left),
        (Edge::Right, OsdPosition::Right),
    ] {
        let docked = *position == wanted;
        root.set_anchor(edge, docked);
        root.set_margin(edge, if docked { distance } else { 0 });
    }
}

fn fill(grid: &gtk::Grid, hints: &[Hint]) {
    while let Some(child) = grid.first_child() {
        grid.remove(&child);
    }
    let columns = columns(hints.len());
    for (i, hint) in hints.iter().enumerate() {
        let caps: Vec<&str> = hint.caps.iter().map(String::as_str).collect();
        let chip = kbd_chip(&caps, &hint.label);
        grid.attach(&chip, (i % columns) as i32, (i / columns) as i32, 1, 1);
    }
}

/// One key of the strip: a row of `.kbd-key` caps and a `.kbd-caption`. Caps
/// look like buttons, so a menu writes its keys as an `.ok-hint` line (lint L26).
fn kbd_chip(caps: &[&str], caption: &str) -> gtk::Box {
    let chip = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    chip.add_css_class("kbd-chip");
    chip.set_valign(gtk::Align::Center);
    for cap in caps {
        let key = gtk::Label::new(Some(cap));
        key.add_css_class("kbd-key");
        chip.append(&key);
    }
    let caption_label = gtk::Label::new(Some(caption));
    caption_label.add_css_class("kbd-caption");
    chip.append(&caption_label);
    chip
}

fn columns(entries: usize) -> usize {
    if entries <= SINGLE_ROW {
        entries.max(1)
    } else {
        WRAPPED_COLUMNS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_list_wraps_and_a_short_one_does_not() {
        assert_eq!(columns(0), 1);
        assert_eq!(columns(7), 7);
        assert_eq!(columns(SINGLE_ROW), SINGLE_ROW);
        assert_eq!(columns(20), WRAPPED_COLUMNS);
    }
}
