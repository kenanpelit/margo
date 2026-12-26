//! Sleep timer section of the Keep Awake menu: presets (15 / 30 / 45 / 60 /
//! 90 min), a live countdown with −5 / +5 min and Cancel while running, and
//! the end-action choice. The timer itself is [`crate::sleep_timer`].

use crate::sleep_timer::{self, plan};
use mshell_config::schema::config::SleepEndAction;
use relm4::gtk;
use relm4::gtk::prelude::{BoxExt, ButtonExt, FlowBoxChildExt, ObjectExt, WidgetExt};

/// What a button in the section asks for.
#[derive(Debug, Clone, Copy)]
pub(crate) enum SleepEvent {
    Start(i64),
    Adjust(i64),
    Cancel,
    Action(SleepEndAction),
}

pub(crate) struct SleepSection {
    pub(crate) root: gtk::Box,
    status: gtk::Label,
    presets: gtk::FlowBox,
    running: gtk::Box,
    action: gtk::DropDown,
    action_signal: gtk::glib::SignalHandlerId,
}

impl SleepSection {
    pub(crate) fn new(emit: impl Fn(SleepEvent) + Clone + 'static) -> Self {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 8);
        root.add_css_class("sleep-timer-section");

        let head = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let icon = gtk::Image::from_icon_name("weather-clear-night-symbolic");
        icon.add_css_class("sleep-timer-icon");
        icon.set_valign(gtk::Align::Center);
        let text = gtk::Box::new(gtk::Orientation::Vertical, 0);
        text.set_hexpand(true);
        let title = gtk::Label::new(Some("Sleep timer"));
        title.add_css_class("label-medium-bold");
        title.set_halign(gtk::Align::Start);
        let status = gtk::Label::new(None);
        status.add_css_class("label-small");
        status.add_css_class("sleep-timer-status");
        status.set_halign(gtk::Align::Start);
        status.set_xalign(0.0);
        status.set_wrap(true);
        text.append(&title);
        text.append(&status);
        head.append(&icon);
        head.append(&text);
        root.append(&head);

        let presets = gtk::FlowBox::new();
        presets.add_css_class("keep-awake-grid");
        presets.set_selection_mode(gtk::SelectionMode::None);
        presets.set_homogeneous(true);
        presets.set_min_children_per_line(5);
        presets.set_max_children_per_line(5);
        presets.set_column_spacing(6);
        for m in plan::PRESETS {
            let btn = gtk::Button::with_label(&format!("{m}m"));
            btn.set_css_classes(&["ok-button-surface", "keep-awake-tile"]);
            btn.set_tooltip_text(Some(&format!("Pause media in {m} minutes")));
            let e = emit.clone();
            btn.connect_clicked(move |_| e(SleepEvent::Start(m)));
            let child = gtk::FlowBoxChild::new();
            child.set_child(Some(&btn));
            child.set_focusable(false);
            presets.insert(&child, -1);
        }
        root.append(&presets);

        let running = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        running.set_homogeneous(true);
        let step = plan::STEP_MINUTES;
        for (label, ev) in [
            (format!("−{step} min"), SleepEvent::Adjust(-step)),
            (format!("+{step} min"), SleepEvent::Adjust(step)),
            ("Cancel".to_string(), SleepEvent::Cancel),
        ] {
            let btn = gtk::Button::with_label(&label);
            btn.add_css_class("ok-button-surface");
            btn.add_css_class("ok-button-cell");
            let e = emit.clone();
            btn.connect_clicked(move |_| e(ev));
            running.append(&btn);
        }
        root.append(&running);

        let action_row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let action_label = gtk::Label::new(Some("When it ends"));
        action_label.add_css_class("label-small");
        action_label.set_hexpand(true);
        action_label.set_halign(gtk::Align::Start);
        let labels: Vec<&str> = SleepEndAction::ALL.iter().map(|a| a.label()).collect();
        let action = gtk::DropDown::from_strings(&labels);
        action.set_valign(gtk::Align::Center);
        mshell_common::a11y::name(&action, "Sleep timer end action");
        action.set_selected(sleep_timer::end_action().index());
        let action_signal = {
            let e = emit.clone();
            action.connect_notify_local(Some("selected"), move |dd, _| {
                e(SleepEvent::Action(SleepEndAction::from_index(
                    dd.selected(),
                )));
            })
        };
        action_row.append(&action_label);
        action_row.append(&action);
        root.append(&action_row);

        let section = Self {
            root,
            status,
            presets,
            running,
            action,
            action_signal,
        };
        section.sync();
        section
    }

    /// Refresh from the timer state and the config.
    pub(crate) fn sync(&self) {
        let left = sleep_timer::remaining_secs();
        let action = sleep_timer::end_action();
        self.status.set_label(&status_text(left, action));
        self.running.set_visible(left.is_some());
        self.presets.set_visible(left.is_none());
        if self.action.selected() != action.index() {
            self.action.block_signal(&self.action_signal);
            self.action.set_selected(action.index());
            self.action.unblock_signal(&self.action_signal);
        }
    }
}

/// Apply a section event to the timer.
pub(crate) fn handle(ev: SleepEvent) {
    match ev {
        SleepEvent::Start(m) => sleep_timer::start(m),
        SleepEvent::Adjust(m) => sleep_timer::adjust(m),
        SleepEvent::Cancel => sleep_timer::cancel(),
        SleepEvent::Action(a) => sleep_timer::set_end_action(a),
    }
}

fn status_text(left: Option<i64>, action: SleepEndAction) -> String {
    match left {
        None => "Pause media after a while — for falling asleep to a lesson, radio or video".into(),
        Some(s) => {
            let then = match action {
                SleepEndAction::Nothing => "media pauses",
                SleepEndAction::Suspend => "media pauses, then suspend",
                SleepEndAction::Poweroff => "media pauses, then power off",
            };
            format!("{} left · {then}", plan::format_clock(s))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_reads_the_countdown_and_the_action() {
        assert_eq!(
            status_text(Some(125), SleepEndAction::Poweroff),
            "02:05 left · media pauses, then power off"
        );
        assert!(status_text(None, SleepEndAction::Suspend).starts_with("Pause media"));
    }
}
