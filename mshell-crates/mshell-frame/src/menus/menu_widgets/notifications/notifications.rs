//! Notification history menu — a **virtualized** `gtk::ListView`.
//!
//! History is persisted and grows without bound over time, so the old
//! design (one heavy `NotificationModel` relm4 component per entry, the
//! whole list torn down + rebuilt on *every* change) made the panel
//! slower the more notifications accumulated. This mirrors the clipboard
//! menu: the list model holds a cheap [`NotifRow`] per entry and a
//! `SignalListItemFactory` materializes only the visible screenful,
//! recycling row widgets on scroll. A single incoming toast re-splices
//! lightweight model data — it never builds N widget trees.
//!
//! The lines (a day's name, a group, a notification) are one flat model, in the
//! order [`super::history`] gives them; [`super::row`] draws a line.

use super::history::{Entry, Line, lines};
use super::row::{NotifRow, RowWidgets};
use crate::menus::day::{local_day_start, row_time};
use crate::menus::kit;
use mshell_common::scoped_effects::EffectScope;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{
    ConfigStoreFields, GeneralStoreFields, MenuStoreFields, MenusStoreFields,
    NotificationsStoreFields,
};
use mshell_config::schema::menu_widgets::MenuWidget;
use mshell_services::notification_service;
use mshell_text::{contains, fold};
use mshell_utils::notifications::{spawn_dnd_watcher, spawn_notifications_watcher};
use reactive_graph::traits::{Get, GetUntracked};
use relm4::gtk::prelude::*;
use relm4::gtk::{gio, glib};
use relm4::{Component, ComponentParts, ComponentSender, RelmWidgetExt, gtk};
use std::collections::HashSet;
use std::sync::Arc;
use wayle_notification::core::notification::Notification;

const ROW_DATA_KEY: &str = "notif-row-widgets";

pub(crate) struct NotificationsModel {
    /// The virtualized history list. Only the visible rows are ever
    /// materialized; the rest live as cheap [`NotifRow`] data in `store`.
    list_view: gtk::ListView,
    /// Flattened rows (headers + notifications), newest first.
    store: gio::ListStore,
    empty_label_visible: bool,
    /// What is searched for, folded ([`fold`]); empty = no filter.
    query: String,
    dnd: bool,
    /// App names whose group is expanded. Persists across store rebuilds.
    expanded: HashSet<String>,
    /// Configured inner-list max height (px); 0 → no cap. Lives on the
    /// inner scroller (not the menu) so the header stays fixed and the
    /// bounded viewport lets the ListView virtualize.
    list_max_height: i32,
    /// Whether this menu is currently revealed. Every monitor hosts a
    /// notifications menu, so an un-gated rebuild-on-notification was N
    /// store rebuilds per incoming toast. We rebuild once, on the next
    /// reveal, if dirty.
    revealed: bool,
    /// A notification (or grouping/format) change landed while hidden —
    /// rebuild on next reveal.
    dirty: bool,
    /// Whether the store has been built at least once. Lets a reveal skip
    /// the (O(history)) rebuild when nothing changed since the last open.
    built: bool,
    /// Midnight of the day the list was built on: after it, "Today" is wrong.
    built_day: i64,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum NotificationsInput {
    ClearAllClicked,
    DndClicked,
    /// `group_notifications` or the clock format flipped — rebuild rows.
    RebuildRequested,
    /// A group header was clicked — toggle its expansion + re-splice.
    ToggleGroup(String),
    /// Inner-list max-height config changed.
    SetMaxHeight(i32),
    /// The history-search box text changed.
    SearchChanged(String),
    /// The frame's notifications menu was revealed (`true`) or hidden
    /// (`false`). Rebuilds happen only while revealed; a notification
    /// arriving while hidden just flips `dirty`.
    ParentRevealChanged(bool),
}

#[derive(Debug)]
pub(crate) enum NotificationsOutput {
    CloseMenu,
}

pub(crate) struct NotificationsInit {}

#[derive(Debug)]
pub(crate) enum NotificationsCommandOutput {
    NotificationsChanged,
    DndChanged,
}

#[relm4::component(pub)]
impl Component for NotificationsModel {
    type CommandOutput = NotificationsCommandOutput;
    type Input = NotificationsInput;
    type Output = NotificationsOutput;
    type Init = NotificationsInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "notifications-menu-widget",
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: kit::GAP,

            #[template]
            kit::Header {
                #[template_child]
                icon { set_icon_name: Some("notification-symbolic") },
                #[template_child]
                title { set_label: MenuWidget::Notifications.display_name() },
                #[template_child]
                status {
                    #[watch]
                    set_label: if model.dnd { "Do Not Disturb is on" } else { "" },
                },
                #[template_child]
                tools {
                    gtk::Button {
                        add_css_class: "panel-action-btn",
                        #[watch]
                        set_class_active: ("selected", model.dnd),
                        #[watch]
                        set_icon_name: if model.dnd {
                            "notification-disabled-symbolic"
                        } else {
                            "notification-symbolic"
                        },
                        set_tooltip_text: Some("Do Not Disturb"),
                        update_property: &[gtk::accessible::Property::Label("Do Not Disturb")],
                        connect_clicked => NotificationsInput::DndClicked,
                    },
                    gtk::Button {
                        add_css_class: "panel-action-btn",
                        set_icon_name: "edit-clear-all-symbolic",
                        set_tooltip_text: Some("Clear all"),
                        update_property: &[gtk::accessible::Property::Label("Clear all")],
                        connect_clicked => NotificationsInput::ClearAllClicked,
                    },
                },
            },

            // History search (DESIGN.md §12 pill query surface): filters
            // app name + summary + body as you type.
            gtk::SearchEntry {
                add_css_class: "menu-search",
                add_css_class: mshell_common::autofocus::CLASS,
                set_placeholder_text: Some("Search notifications…"),
                connect_search_changed[sender] => move |e| {
                    sender.input(NotificationsInput::SearchChanged(e.text().to_string()));
                },
            },

            #[template]
            kit::Note {
                #[watch]
                set_visible: model.empty_label_visible,
                #[watch]
                set_label: if model.query.is_empty() {
                    "Nothing here. What a program sends stands here until it is dismissed."
                } else {
                    "No notification contains that."
                },
            },

            gtk::ScrolledWindow {
                set_vscrollbar_policy: gtk::PolicyType::Automatic,
                // `Never`, so that GTK measures the rows at the width they get:
                // with a scrollbar allowed (`External` too) it asks for their
                // height with no text wrapped, and the last row was cut. The
                // rows ellipsize or wrap, so their minimum width is small.
                set_hscrollbar_policy: gtk::PolicyType::Never,
                set_min_content_width: 0,
                set_propagate_natural_width: false,
                set_propagate_natural_height: true,
                #[watch]
                set_visible: !model.empty_label_visible,
                #[watch]
                set_max_content_height: if model.list_max_height > 0 {
                    model.list_max_height
                } else {
                    -1
                },

                #[local_ref]
                list_view -> gtk::ListView {
                    add_css_class: "notifications-list",
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_notifications_watcher(&sender, || NotificationsCommandOutput::NotificationsChanged);
        spawn_dnd_watcher(&sender, || NotificationsCommandOutput::DndChanged);

        // Rebuild the history live when the grouping toggle or the clock
        // format flips (the row time strings are baked at build time).
        let mut effects = EffectScope::new();
        {
            let eff_sender = sender.clone();
            effects.push(move |_| {
                // Each store accessor consumes the handle, so re-read the
                // root per field (matches the pattern elsewhere).
                let _ = config_manager()
                    .config()
                    .notifications()
                    .group_notifications()
                    .get();
                let _ = config_manager()
                    .config()
                    .general()
                    .clock_format_24_h()
                    .get();
                eff_sender.input(NotificationsInput::RebuildRequested);
            });
        }
        // Track the inner-list max height (Settings → Notifications).
        {
            let eff_sender = sender.clone();
            effects.push(move |_| {
                let h = config_manager()
                    .config()
                    .menus()
                    .notification_menu()
                    .maximum_height()
                    .get();
                eff_sender.input(NotificationsInput::SetMaxHeight(h));
            });
        }

        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let selection = gtk::NoSelection::new(Some(store.clone()));

        let factory = gtk::SignalListItemFactory::new();
        Self::wire_factory(&factory, &sender);

        let list_view =
            gtk::ListView::new(None::<gtk::NoSelection>, None::<gtk::SignalListItemFactory>);
        list_view.set_model(Some(&selection));
        list_view.set_factory(Some(&factory));
        list_view.set_single_click_activate(false);

        let model = NotificationsModel {
            list_view: list_view.clone(),
            store,
            empty_label_visible: true,
            query: String::new(),
            dnd: false,
            expanded: HashSet::new(),
            list_max_height: 0,
            revealed: false,
            dirty: false,
            built: false,
            built_day: 0,
            _effects: effects,
        };

        let list_view = &model.list_view;
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            NotificationsInput::ClearAllClicked => {
                tokio::spawn(async move {
                    if let Some(svc) = notification_service() {
                        let _ = svc.dismiss_all().await;
                    }
                });
                let _ = sender.output(NotificationsOutput::CloseMenu);
            }
            NotificationsInput::DndClicked => {
                if let Some(service) = notification_service() {
                    let dnd = service.dnd.get();
                    service.set_dnd(!dnd);
                }
            }
            NotificationsInput::RebuildRequested => {
                if self.revealed {
                    self.refresh();
                } else {
                    self.dirty = true;
                }
            }
            NotificationsInput::ToggleGroup(app) => {
                if !self.expanded.remove(&app) {
                    self.expanded.insert(app);
                }
                if self.revealed {
                    self.refresh();
                }
            }
            NotificationsInput::SetMaxHeight(h) => {
                self.list_max_height = h;
            }
            NotificationsInput::SearchChanged(q) => {
                self.query = fold(q.trim());
                // The menu is open while typing — refresh immediately.
                self.refresh();
            }
            NotificationsInput::ParentRevealChanged(revealed) => {
                self.revealed = revealed;
                // The centre is on screen: everything in it is read
                // (the bell dot and mdash's chip follow).
                if revealed {
                    crate::notification_unread::mark_all_read();
                }
                // Only rebuild on open if something changed since last time
                // (or the very first open) — reopening an unchanged history
                // shouldn't re-splice the whole list model.
                let stale = self.dirty || !self.built || self.built_day != local_day_start();
                if revealed && stale {
                    self.dirty = false;
                    self.refresh();
                }
            }
        }

        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            NotificationsCommandOutput::NotificationsChanged => {
                // The hot path: a notification arrived/cleared. Re-splice
                // the visible menu's lightweight model; hidden ones defer.
                if self.revealed {
                    self.refresh();
                } else {
                    self.dirty = true;
                }
            }
            NotificationsCommandOutput::DndChanged => {
                self.dnd = notification_service().map(|s| s.dnd.get()).unwrap_or(false);
            }
        }

        self.update_view(widgets, sender);
    }
}

impl NotificationsModel {
    /// Take the current history, narrowed by the search, and put it into the
    /// list in one step.
    fn refresh(&mut self) {
        let mut found = notification_service()
            .map(|s| s.notifications.get())
            .unwrap_or_default();
        if !self.query.is_empty() {
            found.retain(|n| {
                [n.app_name.get(), Some(n.summary.get()), n.body.get()]
                    .into_iter()
                    .flatten()
                    .any(|text| contains(&text, &self.query))
            });
        }
        let cfg = || config_manager().config().notifications();
        // Only the newest of a long history (0 = all): a model of hundreds of
        // rows would be made again on every open.
        let limit = cfg().history_limit().get_untracked() as usize;
        if limit > 0 {
            found.truncate(limit);
        }
        self.empty_label_visible = found.is_empty();
        self.built = true;
        self.built_day = local_day_start();
        self.fill(&found, cfg().group_notifications().get_untracked());
    }

    /// No widgets are built here; the factory does that for the visible rows.
    fn fill(&mut self, notifications: &[Arc<Notification>], group: bool) {
        let fmt24 = config_manager()
            .config()
            .general()
            .clock_format_24_h()
            .get_untracked();
        let entries: Vec<Entry> = notifications
            .iter()
            .map(|n| Entry {
                app: n.app_name.get().unwrap_or_default(),
                at: n.timestamp.get().timestamp(),
            })
            .collect();
        // Programs that are gone need no memory of being unfolded.
        self.expanded
            .retain(|app| entries.iter().any(|e| e.app == *app));

        let rows: Vec<glib::BoxedAnyObject> =
            lines(&entries, group, &self.expanded, self.built_day)
                .into_iter()
                .map(|line| match line {
                    Line::Day { title, count } => NotifRow::Day(format!("{title} · {count}")),
                    Line::Group {
                        app,
                        count,
                        expanded,
                        edge,
                    } => NotifRow::Group {
                        app,
                        count,
                        expanded,
                        edge,
                    },
                    Line::Item { index, child, edge } => NotifRow::Item {
                        notification: notifications[index].clone(),
                        time: row_time(entries[index].at, self.built_day, fmt24, !group),
                        child,
                        edge,
                    },
                })
                .map(glib::BoxedAnyObject::new)
                .collect();
        self.store.splice(0, self.store.n_items(), &rows);
    }

    /// Build a row once, fill it for each line that scrolls into it.
    fn wire_factory(factory: &gtk::SignalListItemFactory, sender: &ComponentSender<Self>) {
        let on_setup = sender.clone();
        factory.connect_setup(move |_, item| {
            let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
                return;
            };
            let row = RowWidgets::new(&on_setup);
            // The list itself is no stop of the keys; the buttons in a row are.
            item.set_activatable(false);
            item.set_child(Some(&row.root));
            unsafe { item.set_data(ROW_DATA_KEY, row) };
        });
        let on_bind = sender.clone();
        factory.connect_bind(move |_, item| {
            with_row(item, |item, row| {
                if let Some(data) = item.item().and_downcast::<glib::BoxedAnyObject>() {
                    row.bind(&data.borrow::<NotifRow>(), &on_bind);
                }
            });
        });
        factory.connect_unbind(|_, item| with_row(item, |_, row| row.release()));
    }
}

fn with_row(item: &glib::Object, f: impl FnOnce(&gtk::ListItem, &RowWidgets)) {
    if let Some(item) = item.downcast_ref::<gtk::ListItem>()
        && let Some(row) = unsafe { item.data::<RowWidgets>(ROW_DATA_KEY) }
    {
        f(item, unsafe { row.as_ref() });
    }
}
