//! SleepTimer — bar pill for the sleep timer. Hidden while no timer runs;
//! otherwise a moon glyph + the minutes left. Left click opens the Keep
//! Awake menu (where the timer is set), right click cancels the timer.

use crate::sleep_timer::{self, plan};
use relm4::gtk::Orientation;
use relm4::gtk::prelude::{BoxExt, ButtonExt, GestureSingleExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::time::Duration;

pub(crate) struct SleepTimerModel {
    left: Option<i64>,
    _orientation: Orientation,
}

#[derive(Debug)]
pub(crate) enum SleepTimerInput {
    Clicked,
    Cancel,
}

#[derive(Debug)]
pub(crate) enum SleepTimerOutput {
    Clicked,
}

pub(crate) struct SleepTimerInit {
    pub(crate) orientation: Orientation,
}

#[relm4::component(pub)]
impl Component for SleepTimerModel {
    type CommandOutput = Option<i64>;
    type Input = SleepTimerInput;
    type Output = SleepTimerOutput;
    type Init = SleepTimerInit;

    view! {
        #[root]
        #[name = "root"]
        gtk::Box {
            add_css_class: "sleep-timer-bar-widget",
            #[watch]
            set_visible: model.left.is_some(),
            set_hexpand: model._orientation == Orientation::Vertical,
            set_vexpand: model._orientation == Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,
            set_has_tooltip: true,
            #[watch]
            set_tooltip_text: Some(&tooltip(model.left)),

            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-bar-widget"],
                set_hexpand: false,
                set_vexpand: false,
                connect_clicked[sender] => move |_| {
                    sender.input(SleepTimerInput::Clicked);
                },

                gtk::Box {
                    set_orientation: Orientation::Horizontal,
                    set_spacing: 4,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                    gtk::Image {
                        set_icon_name: Some("weather-clear-night-symbolic"),
                    },
                    gtk::Label {
                        add_css_class: "sleep-timer-bar-label",
                        #[watch]
                        set_label: &model.left.map(plan::pill_label).unwrap_or_default(),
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
        // Timer changes wake the loop; while one runs, a tick refreshes the
        // label (every second in the last minute, else every 15 s).
        sender.command(|out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            let mut rx = sleep_timer::watch();
            loop {
                let left = sleep_timer::remaining_secs();
                let _ = out.send(left);
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    Ok(()) = rx.changed() => {}
                    () = sleep_or_forever(tick(left)) => {}
                }
            }
        });

        let model = SleepTimerModel {
            left: sleep_timer::remaining_secs(),
            _orientation: params.orientation,
        };
        let widgets = view_output!();

        let gesture = gtk::GestureClick::new();
        gesture.set_button(gtk::gdk::BUTTON_SECONDARY);
        let s = sender.clone();
        gesture.connect_pressed(move |_, _, _, _| s.input(SleepTimerInput::Cancel));
        widgets.root.add_controller(gesture);

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            SleepTimerInput::Clicked => {
                let _ = sender.output(SleepTimerOutput::Clicked);
            }
            SleepTimerInput::Cancel => sleep_timer::cancel(),
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        self.left = message;
    }
}

/// Refresh period for the label: none while idle, 1 s in the last minute
/// (the label shows seconds), else 15 s (it shows whole minutes).
fn tick(left: Option<i64>) -> Option<Duration> {
    left.map(|s| Duration::from_secs(if s <= 60 { 1 } else { 15 }))
}

async fn sleep_or_forever(delay: Option<Duration>) {
    match delay {
        Some(d) => tokio::time::sleep(d).await,
        None => std::future::pending().await,
    }
}

fn tooltip(left: Option<i64>) -> String {
    match left {
        Some(s) => format!(
            "Sleep timer: {} left\n\nClick: sleep timer  ·  Right-click: cancel",
            plan::format_clock(s)
        ),
        None => "Sleep timer: off".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_only_while_running() {
        assert_eq!(tick(None), None);
        assert_eq!(tick(Some(30)), Some(Duration::from_secs(1)));
        assert_eq!(tick(Some(600)), Some(Duration::from_secs(15)));
    }
}
