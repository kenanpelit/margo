//! Privacy panel — the `privacy` bar pill's left-click surface.
//!
//! Top: a header (shield + "Privacy" + a clear-log button). Below it a
//! live "In use now" block (one row per active sensor naming the apps),
//! then the persisted access log (newest first: icon + app + time +
//! started/stopped). Both dynamic parts refresh on a 1 s tick, gated to
//! while the panel is actually mapped (per the lazy-poll convention).

use crate::menus::kit;
use mshell_cache::privacy_history::{PrivacyEvent, clear_history, privacy_history_store};
use mshell_config::schema::menu_widgets::MenuWidget;
use reactive_graph::prelude::ReadUntracked;
use relm4::gtk::prelude::*;
use relm4::{ComponentParts, ComponentSender, SimpleComponent, gtk};
use std::time::Duration;

use crate::bars::bar_widgets::privacy::monitor::{PrivacyLive, live_snapshot};

pub(crate) struct PrivacyMenuWidgetModel {
    live_box: gtk::Box,
    list: gtk::Box,
    empty: gtk::Label,
    log_box: gtk::Box,
    status: gtk::Label,
    // Cheap change-detection so we don't rebuild the lists every tick.
    last_sig: String,
}

#[derive(Debug)]
pub(crate) enum PrivacyMenuWidgetInput {
    /// Periodic refresh probe. The bool is whether the panel is currently
    /// mapped: the tick is sent every second (so the timer can detect the
    /// component being dropped and stop) but only does work while visible.
    Tick(bool),
    Clear,
}

pub(crate) struct PrivacyMenuWidgetInit {}

#[relm4::component(pub)]
impl SimpleComponent for PrivacyMenuWidgetModel {
    type Input = PrivacyMenuWidgetInput;
    type Output = ();
    type Init = PrivacyMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: kit::GAP,

            #[name = "header"]
            #[template]
            kit::Header {
                #[template_child]
                icon { set_icon_name: Some("security-high-symbolic") },
                #[template_child]
                title { set_label: MenuWidget::Privacy.display_name() },
                #[template_child]
                tools {
                    gtk::Button {
                        add_css_class: "panel-action-btn",
                        set_icon_name: "edit-clear-all-symbolic",
                        set_tooltip_text: Some("Clear the access log"),
                        update_property: &[gtk::accessible::Property::Label("Clear the access log")],
                        connect_clicked => PrivacyMenuWidgetInput::Clear,
                    },
                },
            },

            #[name = "live_box"]
            gtk::Box {
                set_css_classes: &kit::LIST,
                set_orientation: gtk::Orientation::Vertical,
            },

            #[name = "empty"]
            #[template]
            kit::Note { set_label: "No microphone, camera or screen access yet." },

            // What happened, newest first.
            #[name = "log_box"]
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: kit::GAP,

                #[template]
                kit::Section { set_label: "Recent" },
                #[name = "scroller"]
                gtk::ScrolledWindow {
                    set_hscrollbar_policy: gtk::PolicyType::Never,
                    set_propagate_natural_height: true,

                    #[name = "list"]
                    gtk::Box {
                        set_css_classes: &kit::LIST,
                        set_orientation: gtk::Orientation::Vertical,
                        set_valign: gtk::Align::Start,
                    },
                },
            },
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let widgets = view_output!();
        crate::menus::list_fit::mark_menu_list(&widgets.scroller, 420);

        let model = PrivacyMenuWidgetModel {
            live_box: widgets.live_box.clone(),
            list: widgets.list.clone(),
            empty: widgets.empty.as_ref().clone(),
            log_box: widgets.log_box.clone(),
            status: widgets.header.status.clone(),
            last_sig: String::new(),
        };

        // Refresh while mapped. The detection driver recomputes every 2 s;
        // a 1 s read + signature diff here keeps the panel current without
        // rebuilding the lists when nothing changed.
        let tick_sender = sender.clone();
        let root_ref = root.clone();
        gtk::glib::timeout_add_local(Duration::from_secs(1), move || {
            // Probe the channel EVERY tick so the timer self-stops once the
            // component is dropped. The old `is_mapped() && send().is_err()`
            // only reached Break while mapped — a dropped (unmapped) widget
            // left the timer ticking forever, pinning the whole widget tree
            // alive via root_ref. is_mapped() now just tells the handler
            // whether to actually do the refresh work.
            if tick_sender
                .input_sender()
                .send(PrivacyMenuWidgetInput::Tick(root_ref.is_mapped()))
                .is_err()
            {
                return gtk::glib::ControlFlow::Break;
            }
            gtk::glib::ControlFlow::Continue
        });

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {
            PrivacyMenuWidgetInput::Clear => {
                clear_history();
                self.last_sig.clear();
                self.rebuild();
            }
            PrivacyMenuWidgetInput::Tick(mapped) => {
                if mapped {
                    self.rebuild_if_changed();
                }
            }
        }
    }
}

impl PrivacyMenuWidgetModel {
    fn rebuild_if_changed(&mut self) {
        let live = live_snapshot();
        let events = privacy_history_store().read_untracked().events.clone();
        let sig = signature(&live, &events);
        if sig == self.last_sig {
            return;
        }
        self.last_sig = sig;
        self.render(&live, &events);
    }

    fn rebuild(&mut self) {
        let live = live_snapshot();
        let events = privacy_history_store().read_untracked().events.clone();
        self.last_sig = signature(&live, &events);
        self.render(&live, &events);
    }

    fn render(&self, live: &PrivacyLive, events: &[PrivacyEvent]) {
        kit::clear(&self.live_box);
        for (kind, apps) in [
            ("Microphone", &live.mic_apps),
            ("Camera", &live.cam_apps),
            ("Screen", &live.scr_apps),
        ] {
            if !apps.is_empty() {
                self.live_box.append(&live_row(kind, apps));
            }
        }
        self.live_box.set_visible(live.is_active());
        self.status.set_label(if live.is_active() {
            "In use now"
        } else {
            "No sensor in use"
        });

        kit::clear(&self.list);
        for ev in events {
            self.list.append(&log_row(ev));
        }
        self.log_box.set_visible(!events.is_empty());
        self.empty
            .set_visible(events.is_empty() && !live.is_active());
    }
}

// ── Row builders ─────────────────────────────────────────────────────────

fn live_row(kind: &str, apps: &[String]) -> gtk::Box {
    let row = kit::row(kind_icon(kind), kind, &apps.join(", "));
    row.icon.add_css_class("privacy-live-icon");
    row.as_ref().clone()
}

fn log_row(ev: &PrivacyEvent) -> gtk::Box {
    let row = kit::row(ev.icon_name(), &ev.app, &ev.time);
    row.value.set_label(&ev.action);
    row.as_ref().clone()
}

fn kind_icon(kind: &str) -> &'static str {
    match kind {
        "Camera" => "camera-video-symbolic",
        "Screen" => "video-display-symbolic",
        _ => "microphone-sensitivity-high-symbolic",
    }
}

/// A cheap fingerprint of the rendered state so the tick only rebuilds on
/// an actual change.
fn signature(live: &PrivacyLive, events: &[PrivacyEvent]) -> String {
    format!(
        "{}|{}|{}|{}",
        live.mic_apps.join(","),
        live.cam_apps.join(","),
        live.scr_apps.join(","),
        events.len(),
    )
}
