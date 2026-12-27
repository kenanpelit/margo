//! Keep Awake menu widget — the panel content for
//! `MenuType::KeepAwake`. Ports the noctalia `keep-awake-plus` panel:
//! a status line, a duration grid (15m / 30m / 1h / 2h / 4h / 8h /
//! 24h / ∞), and
//! quick-extend + turn-off once a session is running. The timed
//! inhibit lives in [`crate::keep_awake::KeepAwakeSession`]. Below it, the
//! sleep timer section ([`super::sleep_section`]).

use super::sleep_section::{self, SleepEvent, SleepSection};
use crate::keep_awake::{KeepAwakeSession, format_remaining, lid_row_subtitle};
use crate::menus::kit;
use crate::menus::reveal_poll::RevealGate;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{ConfigStoreFields, IdleStoreFields};
use mshell_config::schema::menu_widgets::MenuWidget;
use mshell_idle::inhibitor::IdleInhibitor;
use mshell_idle::lid_guard::LidGuard;
use reactive_graph::prelude::GetUntracked;
use relm4::gtk::glib;
use relm4::gtk::prelude::{
    BoxExt, ButtonExt, CastNone, FlowBoxChildExt, ObjectExt, OrientableExt, WidgetExt,
};
use relm4::{Component, ComponentParts, ComponentSender, RelmWidgetExt, gtk};
use std::time::Duration;

/// Preset durations (minutes, label). `None` minutes (the ∞ tile) is
/// handled separately.
const PRESETS: &[(u64, &str)] = &[
    (15, "15m"),
    (30, "30m"),
    (60, "1h"),
    (120, "2h"),
    (240, "4h"),
    (480, "8h"),
    (1440, "24h"),
];
/// The `+Xm` quick-extend step.
const EXTEND_MINUTES: u64 = 30;

pub(crate) struct KeepAwakeMenuWidgetModel {
    status_label: gtk::Label,
    extend_button: gtk::Button,
    off_button: gtk::Button,
    /// Holds the two; gone (with its gap) while nothing runs.
    running: gtk::Box,
    /// The ∞ tile, marked while a session without an end runs.
    endless: gtk::Button,
    /// "Keep running with the lid closed" switch (`idle.inhibit_lid_switch`).
    lid_switch: gtk::Switch,
    lid_switch_signal: glib::SignalHandlerId,
    lid_subtitle: gtk::Label,
    /// The 1 s countdown heartbeat is started lazily on the first reveal
    /// (this menu is built eagerly per-monitor and embedded as a Control
    /// Center detail page) and paused while hidden.
    tick_started: bool,
    revealed: RevealGate,
    /// Sleep timer section (presets, countdown, end action).
    sleep: SleepSection,
}

#[derive(Debug)]
pub(crate) enum KeepAwakeMenuWidgetInput {
    /// Panel shown / hidden — starts the countdown heartbeat lazily on
    /// first reveal and pauses it while hidden.
    ParentRevealChanged(bool),
    /// Activate for N minutes (`None` = unlimited).
    Activate(Option<u64>),
    Extend,
    Off,
    /// The lid-switch switch was flipped.
    LidSwitch(bool),
    /// A sleep timer button / the end-action choice.
    Sleep(SleepEvent),
}

#[derive(Debug)]
pub(crate) enum KeepAwakeMenuWidgetOutput {
    CloseMenu,
}

pub(crate) struct KeepAwakeMenuWidgetInit {}

#[relm4::component(pub(crate))]
impl Component for KeepAwakeMenuWidgetModel {
    type CommandOutput = ();
    type Input = KeepAwakeMenuWidgetInput;
    type Output = KeepAwakeMenuWidgetOutput;
    type Init = KeepAwakeMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: kit::GAP,

            #[name = "header"]
            #[template]
            kit::Header {
                #[template_child]
                icon { set_icon_name: Some("eye-symbolic") },
                #[template_child]
                title { set_label: MenuWidget::KeepAwake.display_name() },
            },

            // Duration grid.
            #[name = "grid"]
            gtk::FlowBox {
                set_selection_mode: gtk::SelectionMode::None,
                set_homogeneous: true,
                set_min_children_per_line: 4,
                set_max_children_per_line: 4,
                set_row_spacing: kit::TILE_GAP as u32,
                set_column_spacing: kit::TILE_GAP as u32,
            },

            // Running-session controls.
            #[name = "running"]
            gtk::Box {
                set_spacing: kit::TILE_GAP,
                set_homogeneous: true,
                #[local_ref]
                extend_button_widget -> gtk::Button {
                    set_css_classes: &["ok-button-surface", "ok-button-cell"],
                    set_label: "+30 min",
                    set_tooltip_text: Some("Extend the running session"),
                    connect_clicked => KeepAwakeMenuWidgetInput::Extend,
                },
                #[local_ref]
                off_button_widget -> gtk::Button {
                    set_css_classes: &["ok-button-surface", "ok-button-cell"],
                    set_label: "Turn off",
                    connect_clicked => KeepAwakeMenuWidgetInput::Off,
                },
            },

            // Lid guard (logind handle-lid-switch inhibitor) opt-in.
            gtk::Box {
                set_css_classes: &kit::LIST,
                set_orientation: gtk::Orientation::Vertical,
                #[name = "lid_row"]
                #[template]
                kit::Row {
                    #[template_child]
                    icon { set_icon_name: Some("system-lock-screen-symbolic") },
                    #[template_child]
                    title { set_label: "Keep running with the lid closed" },
                    #[template_child]
                    detail {
                        set_ellipsize: gtk::pango::EllipsizeMode::None,
                        set_wrap: true,
                    },
                    #[local_ref]
                    lid_switch_widget -> gtk::Switch {
                        set_valign: gtk::Align::Center,
                    },
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let extend_button_widget = gtk::Button::new();
        let off_button_widget = gtk::Button::new();
        let lid_switch_widget = gtk::Switch::new();
        mshell_common::a11y::name(&lid_switch_widget, "Keep running with the lid closed");
        lid_switch_widget.set_active(
            config_manager()
                .config()
                .idle()
                .inhibit_lid_switch()
                .get_untracked(),
        );
        let lid_switch_signal = {
            let sender = sender.clone();
            lid_switch_widget.connect_state_set(move |_, on| {
                sender.input(KeepAwakeMenuWidgetInput::LidSwitch(on));
                glib::Propagation::Proceed
            })
        };

        let mut model = KeepAwakeMenuWidgetModel {
            status_label: gtk::Label::default(),
            extend_button: extend_button_widget.clone(),
            off_button: off_button_widget.clone(),
            running: gtk::Box::default(),
            endless: gtk::Button::default(),
            lid_switch: lid_switch_widget.clone(),
            lid_switch_signal,
            lid_subtitle: gtk::Label::default(),
            tick_started: false,
            revealed: RevealGate::new(false),
            sleep: SleepSection::new({
                let sender = sender.clone();
                move |ev| sender.input(KeepAwakeMenuWidgetInput::Sleep(ev))
            }),
        };
        let widgets = view_output!();
        model.status_label = widgets.header.status.clone();
        model.lid_subtitle = widgets.lid_row.detail.clone();
        model.running = widgets.running.clone();

        // Build the duration tiles (presets + ∞).
        for (mins, label) in PRESETS {
            widgets
                .grid
                .insert(&duration_tile(label, Some(*mins), &sender), -1);
        }
        let endless = duration_tile("∞", None, &sender);
        model.endless = endless.child().and_downcast().unwrap_or_default();
        widgets.grid.insert(&endless, -1);
        root.append(&model.sleep.root);

        sync(&model);

        // The 1 s countdown heartbeat is started lazily on the first
        // reveal (see `ensure_polling`).

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            KeepAwakeMenuWidgetInput::ParentRevealChanged(revealed) => {
                self.revealed.set(revealed);
                if revealed {
                    self.ensure_polling(&sender);
                    // Resync the countdown immediately on open.
                    sync(self);
                }
            }
            KeepAwakeMenuWidgetInput::Activate(minutes) => {
                KeepAwakeSession::global().activate(minutes);
                let _ = sender.output(KeepAwakeMenuWidgetOutput::CloseMenu);
            }
            KeepAwakeMenuWidgetInput::Extend => {
                KeepAwakeSession::global().extend(EXTEND_MINUTES);
                sync(self);
            }
            KeepAwakeMenuWidgetInput::Off => {
                KeepAwakeSession::global().deactivate();
                let _ = sender.output(KeepAwakeMenuWidgetOutput::CloseMenu);
            }
            KeepAwakeMenuWidgetInput::LidSwitch(on) => {
                config_manager().update_config(|config| {
                    config.idle.inhibit_lid_switch = on;
                });
                sync(self);
            }
            KeepAwakeMenuWidgetInput::Sleep(ev) => {
                sleep_section::handle(ev);
                self.sleep.sync();
            }
        }
    }

    fn update_cmd(
        &mut self,
        _message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        sync(self);
    }
}

impl KeepAwakeMenuWidgetModel {
    /// Start the 1 s countdown heartbeat once (on first reveal). The loop
    /// runs until the widget is dropped but ticks only while the panel is
    /// revealed: a closed (or off-screen, per-monitor) panel arms no timer.
    fn ensure_polling(&mut self, sender: &ComponentSender<Self>) {
        if self.tick_started {
            return;
        }
        self.tick_started = true;
        let revealed = self.revealed.clone();
        sender.command(move |out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            loop {
                // No timer while hidden (the reveal handler resyncs).
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    resumed = revealed.tick(Duration::from_secs(1)) => {
                        if !resumed {
                            let _ = out.send(());
                        }
                    }
                }
            }
        });
    }
}

/// Refresh the status line + running-session controls from the live
/// inhibitor + session state.
fn sync(model: &KeepAwakeMenuWidgetModel) {
    let active = IdleInhibitor::global().get();
    let remaining = KeepAwakeSession::global().remaining();

    let status = if !active {
        "Off · the screen sleeps as usual".to_string()
    } else if let Some(left) = remaining {
        format!("Active · {} left", format_remaining(left))
    } else {
        "Active · no time limit".to_string()
    };
    model.status_label.set_label(&status);

    // Extend only makes sense for a timed session; off whenever active.
    model
        .extend_button
        .set_visible(active && remaining.is_some());
    model.off_button.set_visible(active);
    model.running.set_visible(active);
    model
        .endless
        .set_class_active("selected", active && remaining.is_none());

    // Lid guard row: mirror the setting (it can change from Settings)
    // without re-firing our own handler, and explain its live state.
    let opt_in = config_manager()
        .config()
        .idle()
        .inhibit_lid_switch()
        .get_untracked();
    if model.lid_switch.is_active() != opt_in {
        model.lid_switch.block_signal(&model.lid_switch_signal);
        model.lid_switch.set_active(opt_in);
        model.lid_switch.unblock_signal(&model.lid_switch_signal);
    }
    model.lid_subtitle.set_label(&lid_row_subtitle(
        opt_in,
        active,
        &LidGuard::global().status(),
    ));
    model.sleep.sync();
}

/// One duration tile button wired to `Activate`.
fn duration_tile(
    label: &str,
    minutes: Option<u64>,
    sender: &ComponentSender<KeepAwakeMenuWidgetModel>,
) -> gtk::FlowBoxChild {
    let btn = kit::tile("", label);
    btn.add_css_class("text");
    {
        let sender = sender.clone();
        btn.connect_clicked(move |_| {
            sender.input(KeepAwakeMenuWidgetInput::Activate(minutes));
        });
    }
    let child = gtk::FlowBoxChild::new();
    child.set_child(Some(&btn));
    child.set_focusable(false);
    child
}
