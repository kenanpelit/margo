//! Sleep timer section of the Keep Awake menu: presets (15 / 30 / 45 / 60 /
//! 90 min), a live countdown with −5 / +5 min and Cancel while running, and
//! the end-action choice. The timer itself is [`crate::sleep_timer`].

use crate::menus::kit;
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
        let root = gtk::Box::new(gtk::Orientation::Vertical, kit::GAP);

        root.append(&kit::section("Sleep timer"));

        let presets = gtk::FlowBox::new();
        presets.set_selection_mode(gtk::SelectionMode::None);
        presets.set_homogeneous(true);
        presets.set_min_children_per_line(5);
        presets.set_max_children_per_line(5);
        presets.set_column_spacing(kit::TILE_GAP as u32);
        for m in plan::PRESETS {
            let btn = kit::tile("", &format!("{m}m"));
            btn.add_css_class("text");
            btn.set_tooltip_text(Some(&format!("Pause media in {m} minutes")));
            let e = emit.clone();
            btn.connect_clicked(move |_| e(SleepEvent::Start(m)));
            let child = gtk::FlowBoxChild::new();
            child.set_child(Some(&btn));
            child.set_focusable(false);
            presets.insert(&child, -1);
        }
        root.append(&presets);

        let running = gtk::Box::new(gtk::Orientation::Horizontal, kit::TILE_GAP);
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

        let action_row = kit::row("weather-clear-night-symbolic", "When it ends", "");
        let status = action_row.detail.clone();
        status.set_ellipsize(gtk::pango::EllipsizeMode::None);
        status.set_wrap(true);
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
        action_row.append(&action);
        let list = kit::list();
        list.append(action_row.as_ref());
        root.append(&list);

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
        None => "Pause media after a while".into(),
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
