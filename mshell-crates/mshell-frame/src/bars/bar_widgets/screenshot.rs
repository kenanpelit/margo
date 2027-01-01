//! Screenshot: bar pill that opens the Screenshot menu. While a delayed
//! shot waits it shows the seconds left, and a click calls the shot off.

use crate::bars::bar_widgets::hidden_bar::COUNTING;
use mshell_screenshot::countdown;
use relm4::gtk::Orientation;
use relm4::gtk::prelude::{BoxExt, ButtonExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, RelmWidgetExt, gtk};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub(crate) struct ScreenshotModel {
    orientation: Orientation,
    /// Seconds until the next delayed shot.
    left: Option<u64>,
}

#[derive(Debug)]
pub(crate) enum ScreenshotInput {
    Clicked,
}

#[derive(Debug)]
pub(crate) enum ScreenshotOutput {
    Clicked,
}

pub(crate) struct ScreenshotInit {
    pub(crate) orientation: Orientation,
}

#[relm4::component(pub)]
impl Component for ScreenshotModel {
    type CommandOutput = Option<u64>;
    type Input = ScreenshotInput;
    type Output = ScreenshotOutput;
    type Init = ScreenshotInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "screenshot-bar-widget",
            #[watch]
            set_class_active: (COUNTING, model.left.is_some()),
            set_hexpand: model.orientation == Orientation::Vertical,
            set_vexpand: model.orientation == Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,
            #[watch]
            set_tooltip_text: Some(&tooltip(model.left)),

            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-bar-widget"],
                set_hexpand: false,
                set_vexpand: false,
                connect_clicked[sender] => move |_| {
                    let _ = sender.input_sender().send(ScreenshotInput::Clicked);
                },

                gtk::Box {
                    set_orientation: model.orientation,
                    set_spacing: 4,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,

                    gtk::Image {
                        set_hexpand: true,
                        set_vexpand: true,
                        set_halign: gtk::Align::Center,
                        set_valign: gtk::Align::Center,
                        #[watch]
                        set_icon_name: Some(icon(model.left)),
                    },
                    gtk::Label {
                        add_css_class: "screenshot-bar-label",
                        #[watch]
                        set_visible: model.left.is_some(),
                        #[watch]
                        set_label: &model.left.map(|s| s.to_string()).unwrap_or_default(),
                    },
                }
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        // A new or called-off shot wakes the loop; no timer runs without one.
        sender.command(|out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            let mut next = countdown::watch();
            loop {
                let at = *next.borrow_and_update();
                let now = Instant::now();
                let _ = out.send(at.map(|at| countdown::seconds_left(at, now)));
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    r = next.changed() => if r.is_err() { break },
                    () = sleep_or_forever(at.map(|at| until_next_second(at, now))) => {}
                }
            }
        });

        let model = ScreenshotModel {
            orientation: params.orientation,
            left: None,
        };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            ScreenshotInput::Clicked => {
                if self.left.is_none() || !countdown::cancel() {
                    let _ = sender.output(ScreenshotOutput::Clicked);
                }
            }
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

/// How long the number on show stays right.
fn until_next_second(at: Instant, now: Instant) -> Duration {
    let shown = countdown::seconds_left(at, now);
    at.saturating_duration_since(now)
        .saturating_sub(Duration::from_secs(shown.saturating_sub(1)))
        .max(Duration::from_millis(20))
}

async fn sleep_or_forever(delay: Option<Duration>) {
    match delay {
        Some(d) => tokio::time::sleep(d).await,
        None => std::future::pending().await,
    }
}

fn icon(left: Option<u64>) -> &'static str {
    match left {
        Some(_) => "timer-symbolic",
        None => "video-display-symbolic",
    }
}

fn tooltip(left: Option<u64>) -> String {
    match left {
        Some(s) => format!("Screenshot in {s} s\n\nClick: cancel"),
        None => "Screenshot".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_number_changes_on_the_second() {
        let now = Instant::now();
        let wait = |ms| until_next_second(now + Duration::from_millis(ms), now);
        assert_eq!(wait(3000), Duration::from_millis(1000));
        assert_eq!(wait(2400), Duration::from_millis(400));
        assert_eq!(wait(700), Duration::from_millis(700));
        // Never a busy loop, not even past the moment.
        assert_eq!(wait(0), Duration::from_millis(20));
    }
}
