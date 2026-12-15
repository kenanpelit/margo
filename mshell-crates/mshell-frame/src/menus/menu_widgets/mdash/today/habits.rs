//! Today: the Habits card — today's completion ring and a quick toggle per
//! habit, over the same `habits.json` store as the Notes Hub Habits tab
//! (edit, reorder and history live there). Hidden while there are no
//! habits, so it only takes room once you track something.

use super::super::card::Card;
use crate::menus::menu_widgets::notes::habits_model::{
    self as hm, HabitsDoc, habits_store, is_done, streak, today, today_ratio,
};
use crate::menus::menu_widgets::notes::habits_ring::HabitsRing;
use relm4::gtk;
use relm4::gtk::glib;
use relm4::gtk::prelude::{BoxExt, CheckButtonExt, ObjectExt, WidgetExt};
use std::rc::Rc;

/// Habits listed on the card (the rest: "+N more").
pub(crate) const SHOWN_HABITS: usize = 5;

pub(crate) struct HabitsCard {
    pub(crate) card: Card,
}

struct Parts {
    card_root: gtk::Box,
    meta: gtk::Label,
    ring: HabitsRing,
    list: gtk::Box,
}

/// "+2 more" under the quick toggles (empty when all fit).
pub(crate) fn more_line(total: usize) -> String {
    if total > SHOWN_HABITS {
        format!("+{} more in Notes Hub → Habits", total - SHOWN_HABITS)
    } else {
        String::new()
    }
}

fn render(p: &Parts, doc: &HabitsDoc) {
    let day = today();
    let (done, total) = today_ratio(doc, day);
    p.card_root.set_visible(total > 0);
    p.ring.set(done, total);
    p.meta.set_label(&if total > 0 && done == total {
        "All done".to_string()
    } else {
        format!("{done}/{total} today")
    });
    p.meta.set_visible(total > 0);
    while let Some(c) = p.list.first_child() {
        p.list.remove(&c);
    }
    for h in doc.habits.iter().take(SHOWN_HABITS) {
        let s = streak(h, day);
        let label = if s > 1 {
            format!("{} · {s}d", h.name)
        } else {
            h.name.clone()
        };
        let check = gtk::CheckButton::with_label(&label);
        check.add_css_class("mdash-habit");
        check.set_active(is_done(h, day));
        let id = h.id.clone();
        check.connect_toggled(move |_| {
            let _ = habits_store().update(|d| hm::toggle_day(d, &id, today()));
        });
        p.list.append(&check);
    }
    let more = more_line(total);
    if !more.is_empty() {
        let l = gtk::Label::new(Some(&more));
        l.add_css_class("mdash-dim");
        l.set_xalign(0.0);
        p.list.append(&l);
    }
}

impl HabitsCard {
    pub(crate) fn new() -> Self {
        let card = Card::new("object-select-symbolic", "Habits");
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let ring = HabitsRing::new(56);
        row.append(&ring.root);
        let list = gtk::Box::new(gtk::Orientation::Vertical, 2);
        list.set_hexpand(true);
        list.set_valign(gtk::Align::Center);
        row.append(&list);
        card.body.append(&row);
        // Nothing tracked yet (or not read yet): no card.
        card.root.set_visible(false);

        let parts = Rc::new(Parts {
            card_root: card.root.clone(),
            meta: card.meta.clone(),
            ring,
            list,
        });

        // Read the file off the main thread once; the watch below shows it.
        std::thread::spawn(|| habits_store().ensure_loaded());

        // Follow the shared store for as long as the card exists.
        let weak = card.root.downgrade();
        let p = parts.clone();
        glib::spawn_future_local(async move {
            let mut rx = habits_store().subscribe();
            loop {
                if weak.upgrade().is_none() {
                    break;
                }
                let doc = rx.borrow_and_update().value.clone();
                render(&p, &doc);
                if rx.changed().await.is_err() {
                    break;
                }
            }
        });
        // A new day un-ticks everything: re-check whenever the card shows.
        let p = parts;
        card.root.connect_map(move |_| {
            render(&p, &habits_store().snapshot().value);
        });
        Self { card }
    }
}

#[cfg(test)]
mod tests {
    use super::{SHOWN_HABITS, more_line};

    #[test]
    fn more_line_only_when_habits_overflow() {
        assert_eq!(more_line(SHOWN_HABITS), "");
        assert_eq!(more_line(SHOWN_HABITS + 2), "+2 more in Notes Hub → Habits");
    }
}
