//! Keymode — bar pill for margo's active keymode (`setkeymode`).
//!
//! Shows the keymode name (e.g. "resize") and what its keys do while a
//! non-default keymode is active and hides itself in the default mode, so it
//! is only on screen while it carries information. The key list follows
//! `osd.keymode_hints`; with `Auto`, `keymode_strip` lists the keys on screen
//! instead while this pill can't be seen or has no room for all of them. Render-only and reactive: the mode comes
//! from `margo_service().keymode`, mirrored from the `keymode` field margo
//! pushes on every change. Click returns to the default keymode
//! (`setkeymode default`) — the escape hatch when a mode's exit bind is
//! forgotten. The change toast lives in the shell's single toast producer
//! (`toasts.keymode`), not here, so multi-monitor bars don't toast N times.

use crate::keymode_hints;
use futures::StreamExt;
use mshell_common::scoped_effects::EffectScope;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{ConfigStoreFields, KeymodeHints, OsdStoreFields};
use mshell_margo_client::indicators::{DEFAULT_KEYMODE, visible_keymode};
use mshell_services::margo_service;
use reactive_graph::prelude::Get;
use relm4::gtk::Orientation;
use relm4::gtk::glib;
use relm4::gtk::prelude::{
    BoxExt, ButtonExt, DisplayExt, IsA, MonitorExt, NativeExt, OrientableExt, WidgetExt,
    WidgetExtManual,
};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub(crate) struct KeymodeModel {
    /// The mode as margo reports it; `None` before the first snapshot or on
    /// a margo that predates the field.
    mode: Option<String>,
    hints: Vec<keymode_hints::Hint>,
    /// `osd.keymode_hints`.
    place: KeymodeHints,
    presence: Rc<Presence>,
    hints_label: gtk::Label,
    _orientation: Orientation,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum KeymodeInput {
    /// Left click — back to the default keymode.
    Reset,
    Place(KeymodeHints),
    /// The key list has been laid out: whether it had to be cut short.
    LaidOut {
        cut: bool,
    },
}

#[derive(Debug)]
pub(crate) enum KeymodeOutput {}

pub(crate) struct KeymodeInit {
    pub(crate) orientation: Orientation,
}

#[derive(Debug)]
pub(crate) enum KeymodeCommandOutput {
    Mode(Option<String>),
}

#[relm4::component(pub)]
impl Component for KeymodeModel {
    type CommandOutput = KeymodeCommandOutput;
    type Input = KeymodeInput;
    type Output = KeymodeOutput;
    type Init = KeymodeInit;

    view! {
        #[root]
        #[name = "root"]
        gtk::Box {
            set_css_classes: &["keymode-bar-widget", "ok-button-surface", "ok-bar-widget"],
            set_hexpand: model._orientation == Orientation::Vertical,
            set_vexpand: model._orientation == Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,
            #[watch]
            set_visible: visible_keymode(model.mode.as_deref()).is_some(),
            set_has_tooltip: true,
            #[watch]
            set_tooltip_text: Some(&tooltip(model.mode.as_deref(), &model.hints)),

            gtk::Button {
                set_css_classes: &["ok-button-flat"],
                set_hexpand: false,
                set_vexpand: false,
                connect_clicked[sender] => move |_| {
                    sender.input(KeymodeInput::Reset);
                },

                gtk::Box {
                    set_orientation: Orientation::Horizontal,
                    set_spacing: 4,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,

                    gtk::Image {
                        set_icon_name: Some("input-keyboard-symbolic"),
                    },
                    gtk::Label {
                        add_css_class: "keymode-bar-label",
                        #[watch]
                        set_label: visible_keymode(model.mode.as_deref()).unwrap_or_default(),
                    },
                    #[local_ref]
                    hints_label -> gtk::Label {
                        add_css_class: "keymode-bar-hints",
                        set_ellipsize: gtk::pango::EllipsizeMode::End,
                        set_max_width_chars: MAX_HINT_CHARS,
                        #[watch]
                        set_visible: model.lists_keys(),
                        #[watch]
                        set_markup: &keymode_hints::markup(&model.hints),
                    },
                },
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        // `watch()` yields the current value first, then every change.
        sender.command(|out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            let mut stream = margo_service().keymode.watch();
            loop {
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    next = stream.next() => match next {
                        Some(mode) => {
                            let _ = out.send(KeymodeCommandOutput::Mode(mode));
                        }
                        None => break,
                    },
                }
            }
        });

        let mut effects = EffectScope::new();
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let place = config_manager().config().osd().keymode_hints().get();
            sender_clone.input(KeymodeInput::Place(place));
        });

        let mut model = KeymodeModel {
            mode: None,
            hints: Vec::new(),
            place: KeymodeHints::default(),
            presence: Rc::default(),
            hints_label: gtk::Label::new(None),
            _orientation: params.orientation,
            _effects: effects,
        };
        model.set_mode(margo_service().keymode.get(), &sender);
        let hints_label = model.hints_label.clone();

        let widgets = view_output!();
        Presence::follow(&model.presence, &widgets.root);
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            KeymodeInput::Reset => {
                // A single non-numeric dispatch arg fills `v` (the mode).
                mshell_margo_client::ctl::dispatch_detached("setkeymode", &[DEFAULT_KEYMODE]);
            }
            KeymodeInput::Place(place) => {
                self.place = place;
                self.remeasure(&sender);
            }
            KeymodeInput::LaidOut { cut } => {
                if self.place == KeymodeHints::Auto {
                    self.presence.set_fits(!cut);
                }
            }
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            KeymodeCommandOutput::Mode(mode) => self.set_mode(mode, &sender),
        }
    }
}

impl KeymodeModel {
    fn set_mode(&mut self, mode: Option<String>, sender: &ComponentSender<Self>) {
        self.hints = visible_keymode(mode.as_deref())
            .map(keymode_hints::hints)
            .unwrap_or_default();
        self.mode = mode;
        self.remeasure(sender);
    }

    /// The pill draws the key list, not only the mode's name.
    fn lists_keys(&self) -> bool {
        self.place.in_bar() && self.presence.fits.get() && !self.hints.is_empty()
    }

    /// Give the list the benefit of the doubt, then look whether the bar had
    /// room for it: known only once it has been laid out.
    fn remeasure(&self, sender: &ComponentSender<Self>) {
        self.presence.set_fits(true);
        if !self.lists_keys() {
            return;
        }
        let sender = sender.clone();
        let frames = Cell::new(0);
        self.hints_label.add_tick_callback(move |label, _| {
            frames.set(frames.get() + 1);
            if frames.get() < LAYOUT_FRAMES {
                return glib::ControlFlow::Continue;
            }
            let cut = label.layout().is_ellipsized();
            // The pill may be gone (monitor unplugged) by now.
            let _ = sender.input_sender().send(KeymodeInput::LaidOut { cut });
            glib::ControlFlow::Break
        });
    }
}

/// Longest key list the pill draws before it ends in "…"; the tooltip has
/// all of it.
const MAX_HINT_CHARS: i32 = 160;

/// Frames until a changed label has its final width.
const LAYOUT_FRAMES: u8 = 2;

/// Tells the on-screen strip while this pill does its job: it is mapped
/// (the bar or drawer holding it is open) and has room for the key list.
#[derive(Default)]
struct Presence {
    /// The output the pill is mapped on.
    output: RefCell<Option<String>>,
    fits: Cell<bool>,
    /// What [`keymode_hints::pill_shown`] was last told.
    reported: RefCell<Option<String>>,
}

impl Presence {
    fn follow(this: &Rc<Self>, root: &gtk::Box) {
        let presence = this.clone();
        root.connect_map(move |w| {
            presence.output.replace(widget_output(w));
            presence.report();
        });
        let presence = this.clone();
        root.connect_unmap(move |_| {
            presence.output.take();
            presence.report();
        });
    }

    fn set_fits(&self, fits: bool) {
        self.fits.set(fits);
        self.report();
    }

    fn report(&self) {
        let now = self.output.borrow().clone().filter(|_| self.fits.get());
        let before = self.reported.replace(now.clone());
        if now == before {
            return;
        }
        if let Some(name) = before {
            keymode_hints::pill_hidden(&name);
        }
        if let Some(name) = now {
            keymode_hints::pill_shown(&name);
        }
    }
}

/// Connector name of the output `widget`'s window is on.
fn widget_output(widget: &impl IsA<gtk::Widget>) -> Option<String> {
    let surface = widget.native()?.surface()?;
    let monitor = widget.display().monitor_at_surface(&surface)?;
    monitor.connector().map(|c| c.to_string())
}

fn tooltip(mode: Option<&str>, hints: &[keymode_hints::Hint]) -> String {
    match visible_keymode(mode) {
        Some(m) => format!(
            "Keymode: {m}\n\n{}\n\nClick: back to the default keymode",
            keymode_hints::plain_lines(hints)
        ),
        None => "Keymode".to_string(),
    }
}
