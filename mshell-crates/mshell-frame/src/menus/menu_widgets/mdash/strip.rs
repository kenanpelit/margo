//! What wants something from you, as chips in mdash's header: a battery
//! running low, no network, an agent session that waits, an AI limit that
//! does not last, a disk running full, unread notifications, updates. What
//! is simply fine has no chip (the bar shows it already), so on a good day
//! the header is just the greeting. A chip opens the menu that deals with it.

use super::system::bytes_short;
use crate::frame::MenuId;
use relm4::gtk;
use relm4::gtk::prelude::{BoxExt, ButtonExt, WidgetExt};
use std::rc::Rc;

/// Chips shown at once, the most pressing first. A fourth would make the
/// header, and with it the menu, wider than its setting.
const SHOWN: usize = 3;
/// On battery power, at or below this many percent.
const BATTERY_LOW: u8 = 20;
const BATTERY_CRITICAL: u8 = 10;

/// An AI limit that runs out before it resets, or is used up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AiAlert {
    pub(crate) used_up: bool,
    /// "Claude weekly".
    pub(crate) subject: String,
    /// The whole sentence, for the tooltip.
    pub(crate) sentence: String,
}

/// What the chips are made from.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct StripState {
    /// Percent left while on battery power; `None` = plugged in or none.
    pub(crate) on_battery: Option<u8>,
    pub(crate) offline: bool,
    /// Agent sessions waiting for an answer.
    pub(crate) waiting: usize,
    pub(crate) ai: Option<AiAlert>,
    /// A watched disk that is low: its mount and the bytes free.
    pub(crate) disk: Option<(String, u64)>,
    pub(crate) unread: usize,
    pub(crate) updates: usize,
}

/// One chip on screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Chip {
    pub(crate) kind: ChipKind,
    pub(crate) icon: &'static str,
    pub(crate) label: String,
    /// The accessible name / tooltip: what it is and what a click opens.
    pub(crate) name: String,
    /// `warn`, `danger`, or nothing for plain news.
    pub(crate) tone: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChipKind {
    Battery,
    Network,
    Sessions,
    Ai,
    Disk,
    Notifications,
    Updates,
}

impl ChipKind {
    /// The most pressing first.
    pub(crate) const ALL: [ChipKind; 7] = [
        ChipKind::Battery,
        ChipKind::Network,
        ChipKind::Sessions,
        ChipKind::Ai,
        ChipKind::Disk,
        ChipKind::Notifications,
        ChipKind::Updates,
    ];

    pub(crate) fn menu(self) -> MenuId {
        match self {
            ChipKind::Battery => MenuId::Power,
            ChipKind::Network => MenuId::Network,
            ChipKind::Sessions | ChipKind::Ai => MenuId::Agents,
            ChipKind::Disk => MenuId::Storage,
            ChipKind::Notifications => MenuId::Notification,
            ChipKind::Updates => MenuId::SystemUpdate,
        }
    }
}

fn plural(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

/// The chips for `s`, the most pressing first, at most [`SHOWN`].
pub(crate) fn chips(s: &StripState) -> Vec<Chip> {
    let mut out = Vec::new();
    if let Some(pct) = s.on_battery.filter(|p| *p <= BATTERY_LOW) {
        out.push(Chip {
            kind: ChipKind::Battery,
            icon: mshell_utils::battery::get_battery_icon(f64::from(pct)),
            label: format!("{pct}% left"),
            name: format!("Battery at {pct}%, open Power"),
            tone: Some(if pct <= BATTERY_CRITICAL {
                "danger"
            } else {
                "warn"
            }),
        });
    }
    if s.offline {
        out.push(Chip {
            kind: ChipKind::Network,
            icon: "network-wireless-offline-symbolic",
            label: "Offline".into(),
            name: "No network, open Network".into(),
            tone: Some("warn"),
        });
    }
    if s.waiting > 0 {
        out.push(Chip {
            kind: ChipKind::Sessions,
            icon: "ai-agents-symbolic",
            label: format!("{} waiting", plural(s.waiting, "session")),
            name: format!(
                "{} waiting for your answer, open AI Agents",
                plural(s.waiting, "agent session")
            ),
            tone: Some("warn"),
        });
    }
    if let Some(ai) = &s.ai {
        out.push(Chip {
            kind: ChipKind::Ai,
            icon: "ai-agents-symbolic",
            label: format!(
                "{} {}",
                ai.subject,
                if ai.used_up { "used up" } else { "runs out" }
            ),
            name: format!("{}, open AI Agents", ai.sentence),
            tone: Some(if ai.used_up { "danger" } else { "warn" }),
        });
    }
    if let Some((mount, free)) = &s.disk {
        out.push(Chip {
            kind: ChipKind::Disk,
            icon: "drive-harddisk-symbolic",
            label: format!("{} free", bytes_short(*free)),
            name: format!("{mount} is running full, open Storage"),
            tone: Some("warn"),
        });
    }
    if s.unread > 0 {
        out.push(Chip {
            kind: ChipKind::Notifications,
            icon: "notification-alert-symbolic",
            label: format!("{} new", s.unread),
            name: format!(
                "{}, open Notifications",
                plural(s.unread, "new notification")
            ),
            tone: None,
        });
    }
    if s.updates > 0 {
        out.push(Chip {
            kind: ChipKind::Updates,
            icon: "software-update-available-symbolic",
            label: plural(s.updates, "update"),
            name: format!("{} pending, open Updates", plural(s.updates, "update")),
            tone: None,
        });
    }
    out.truncate(SHOWN);
    out
}

/// The chips' widget: one button per kind, shown / hidden / relabelled in
/// place (no rebuild per update).
pub(crate) struct Strip {
    pub(crate) root: gtk::Box,
    buttons: Vec<(ChipKind, gtk::Button, gtk::Image, gtk::Label)>,
}

impl Strip {
    pub(crate) fn new(on_open: impl Fn(MenuId) + 'static) -> Self {
        let on_open: Rc<dyn Fn(MenuId)> = Rc::new(on_open);
        let root = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        root.add_css_class("mdash-strip");
        root.set_valign(gtk::Align::Center);
        let buttons = ChipKind::ALL
            .into_iter()
            .map(|kind| {
                let button = gtk::Button::new();
                button.add_css_class("mdash-chip");
                let content = gtk::Box::new(gtk::Orientation::Horizontal, 6);
                let image = gtk::Image::new();
                let label = gtk::Label::new(None);
                label.set_ellipsize(gtk::pango::EllipsizeMode::End);
                label.set_max_width_chars(24);
                content.append(&image);
                content.append(&label);
                button.set_child(Some(&content));
                button.set_visible(false);
                let on_open = on_open.clone();
                button.connect_clicked(move |_| on_open(kind.menu()));
                root.append(&button);
                (kind, button, image, label)
            })
            .collect();
        Self { root, buttons }
    }

    pub(crate) fn apply(&self, state: &StripState) {
        let chips = chips(state);
        for (kind, button, image, label) in &self.buttons {
            let Some(chip) = chips.iter().find(|c| c.kind == *kind) else {
                button.set_visible(false);
                continue;
            };
            image.set_icon_name(Some(chip.icon));
            label.set_label(&chip.label);
            mshell_common::a11y::name(button, &chip.name);
            button.set_tooltip_text(Some(&chip.name));
            for tone in ["warn", "danger"] {
                if chip.tone == Some(tone) {
                    button.add_css_class(tone);
                } else {
                    button.remove_css_class(tone);
                }
            }
            button.set_visible(true);
        }
        self.root.set_visible(!chips.is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(s: &StripState) -> Vec<ChipKind> {
        chips(s).into_iter().map(|c| c.kind).collect()
    }

    #[test]
    fn a_healthy_machine_has_no_chips() {
        assert!(chips(&StripState::default()).is_empty());
        let fine = StripState {
            on_battery: Some(76),
            ..StripState::default()
        };
        assert!(chips(&fine).is_empty(), "a good battery is no news");
    }

    #[test]
    fn a_low_battery_warns_then_alarms() {
        let at = |pct| {
            let s = StripState {
                on_battery: Some(pct),
                ..StripState::default()
            };
            chips(&s).first().and_then(|c| c.tone)
        };
        assert_eq!(at(21), None);
        assert_eq!(at(20), Some("warn"));
        assert_eq!(at(10), Some("danger"));
    }

    #[test]
    fn the_most_pressing_come_first_and_the_rest_waits() {
        let mut s = StripState {
            on_battery: Some(9),
            offline: true,
            waiting: 1,
            ai: Some(AiAlert {
                used_up: false,
                subject: "Claude weekly".into(),
                sentence: "Claude weekly runs out Tue 14:57".into(),
            }),
            disk: Some(("/".into(), 12_000_000_000)),
            unread: 1,
            updates: 3,
        };
        assert_eq!(kinds(&s), ChipKind::ALL[..SHOWN]);
        let c = chips(&s);
        assert_eq!(c[2].label, "1 session waiting");
        s.on_battery = None;
        s.offline = false;
        s.waiting = 0;
        let labels: Vec<String> = chips(&s).into_iter().map(|c| c.label).collect();
        assert_eq!(labels, ["Claude weekly runs out", "12.0 GB free", "1 new"]);
        assert!(chips(&s)[0].name.contains("Tue 14:57"));
        s.ai = None;
        s.disk = None;
        assert_eq!(kinds(&s), [ChipKind::Notifications, ChipKind::Updates]);
    }

    #[test]
    fn each_chip_opens_its_menu() {
        assert_eq!(ChipKind::Notifications.menu(), MenuId::Notification);
        assert_eq!(ChipKind::Updates.menu(), MenuId::SystemUpdate);
        assert_eq!(ChipKind::Disk.menu(), MenuId::Storage);
        assert_eq!(ChipKind::Sessions.menu(), MenuId::Agents);
    }
}
