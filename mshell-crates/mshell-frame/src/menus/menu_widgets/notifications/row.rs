//! One line of the notification history: a day's name, a program that has several,
//! or a notification. The list recycles its rows, so a row is built once and
//! filled again for whatever stands there now.

use super::history::{Edge, meta};
use super::notifications::{NotificationsInput, NotificationsModel, NotificationsOutput};
use crate::menus::kit;
use mshell_common::notification::{
    Art, INLINE_REPLY_KEY, apply_body_text, apply_progress, build_image, code_button,
};
use mshell_common::otp::detect_code;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{ConfigStoreFields, NotificationsStoreFields};
use reactive_graph::traits::GetUntracked;
use relm4::gtk::pango::{EllipsizeMode, WrapMode};
use relm4::gtk::prelude::*;
use relm4::{ComponentSender, RelmWidgetExt, gtk};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use wayle_notification::core::notification::Notification;
use wayle_notification::types::Urgency;

/// Swipe distance (px) past which a drag dismisses the notification.
const SWIPE_DISMISS: f64 = 64.0;
/// Movement (px) under which a drag counts as a tap.
const TAP_SLOP: f64 = 8.0;
/// Drag distance that maps to the maximum fade during a swipe.
const FADE_SPAN: f64 = 320.0;
/// The column the icons stand in; a picture (an avatar, a cover) fills it.
const LEAD: i32 = 32;
const ICON: i32 = 20;
/// Lines of a message before it is cut; a click shows the rest.
const BODY_LINES: i32 = 3;
/// More buttons than this stand below each other.
const ACTIONS_IN_A_ROW: usize = 3;

/// What stands in a line. `time` is written out when the list is made.
#[derive(Clone)]
pub(super) enum NotifRow {
    Day(String),
    Group {
        app: String,
        count: usize,
        expanded: bool,
        edge: Edge,
    },
    Item {
        notification: Arc<Notification>,
        time: String,
        child: bool,
        edge: Edge,
    },
}

/// What the row's handlers act on right now, set on every bind.
#[derive(Default)]
struct RowCtx {
    notification: Option<Arc<Notification>>,
    /// Key of the default action: what a tap does.
    default_key: Option<String>,
    /// The program of a group line: a tap folds it.
    group: Option<String>,
}

pub(super) struct RowWidgets {
    pub root: gtk::Box,
    day: gtk::Label,
    line: gtk::Box,
    chevron: gtk::Image,
    lead: gtk::Box,
    critical: gtk::Image,
    title: gtk::Label,
    count: gtk::Label,
    body: gtk::Label,
    meta: gtk::Label,
    progress: gtk::ProgressBar,
    code: gtk::Box,
    actions: gtk::Box,
    dismiss: gtk::Button,
    ctx: Rc<RefCell<RowCtx>>,
}

fn label(class: &str) -> gtk::Label {
    let label = gtk::Label::new(None);
    label.add_css_class(class);
    label.set_xalign(0.0);
    label
}

/// Cut the message after [`BODY_LINES`], or show all of it.
fn cut_body(body: &gtk::Label, cut: bool) {
    body.set_lines(if cut { BODY_LINES } else { -1 });
    body.set_ellipsize(if cut {
        EllipsizeMode::End
    } else {
        EllipsizeMode::None
    });
}

impl RowWidgets {
    pub(super) fn new(sender: &ComponentSender<NotificationsModel>) -> Self {
        let ctx: Rc<RefCell<RowCtx>> = Rc::default();
        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);

        let day = kit::section("");
        root.append(&day);

        let line = gtk::Box::new(gtk::Orientation::Horizontal, kit::GAP);
        line.add_css_class("notification-line");
        root.append(&line);

        let chevron = gtk::Image::new();
        chevron.add_css_class("ok-row-icon");
        let lead = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        lead.set_size_request(LEAD, -1);
        // Its picture asks for all the room it can get; the column stays a column.
        lead.set_hexpand(false);
        lead.set_valign(gtk::Align::Start);

        let text = gtk::Box::new(gtk::Orientation::Vertical, 2);
        text.set_hexpand(true);
        text.set_valign(gtk::Align::Center);

        let head = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        // Critical is told by the sign, not by colour alone, as on the toast.
        let critical = gtk::Image::from_icon_name("dialog-warning-symbolic");
        critical.add_css_class("notification-critical-icon");
        critical.set_tooltip_text(Some("Critical"));
        let title = label("notification-line-title");
        title.set_hexpand(true);
        title.set_ellipsize(EllipsizeMode::End);
        let count = gtk::Label::new(None);
        head.append(&critical);
        head.append(&title);
        head.append(&count);

        let body = label("notification-line-body");
        body.set_wrap(true);
        body.set_wrap_mode(WrapMode::WordChar);
        let meta = label("notification-line-meta");
        meta.set_ellipsize(EllipsizeMode::End);

        text.append(&head);
        text.append(&body);
        text.append(&meta);

        let progress = gtk::ProgressBar::new();
        progress.add_css_class("notification-progress");
        progress.set_show_text(true);
        let code = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        let actions = gtk::Box::new(gtk::Orientation::Horizontal, kit::TILE_GAP);
        actions.set_homogeneous(true);

        // The buttons are no part of the text a tap or a swipe acts on.
        let content = gtk::Box::new(gtk::Orientation::Vertical, 6);
        content.set_hexpand(true);
        content.set_valign(gtk::Align::Center);
        content.append(&text);
        content.append(&progress);
        content.append(&code);
        content.append(&actions);

        let dismiss = gtk::Button::from_icon_name("close-symbolic");
        dismiss.set_css_classes(&["ok-icon-button", "notification-dismiss"]);
        dismiss.set_valign(gtk::Align::Start);
        dismiss.set_tooltip_text(Some("Dismiss"));
        mshell_common::a11y::name(&dismiss, "Dismiss notification");
        let on_dismiss = ctx.clone();
        dismiss.connect_clicked(move |_| {
            // Not under the borrow: dismissing rebuilds the list.
            let notification = on_dismiss.borrow().notification.clone();
            if let Some(n) = notification {
                n.dismiss();
            }
        });

        line.append(&chevron);
        line.append(&lead);
        line.append(&content);
        line.append(&dismiss);

        let row = Self {
            root,
            day,
            line,
            chevron,
            lead,
            critical,
            title,
            count,
            body,
            meta,
            progress,
            code,
            actions,
            dismiss,
            ctx,
        };
        row.wire_gestures(&text, sender);
        row
    }

    /// A tap runs the default action, or shows all of a message that has none; a
    /// tap on a group folds it; a sideways swipe dismisses.
    fn wire_gestures(&self, text: &gtk::Box, sender: &ComponentSender<NotificationsModel>) {
        let click = gtk::GestureClick::new();
        let ctx = self.ctx.clone();
        let input = sender.input_sender().clone();
        click.connect_released(move |_, _, _, _| {
            if let Some(app) = ctx.borrow().group.clone() {
                let _ = input.send(NotificationsInput::ToggleGroup(app));
            }
        });
        self.line.add_controller(click);

        let drag = gtk::GestureDrag::new();
        let line = self.line.downgrade();
        drag.connect_drag_update(move |_, x, _| {
            if let Some(line) = line.upgrade() {
                line.set_opacity(1.0 - (x.abs() / FADE_SPAN).min(0.6));
            }
        });
        let line = self.line.downgrade();
        let body = self.body.downgrade();
        let ctx = self.ctx.clone();
        let output = sender.output_sender().clone();
        drag.connect_drag_end(move |_, x, y| {
            if let Some(line) = line.upgrade() {
                line.set_opacity(1.0);
            }
            let (notification, key) = {
                let c = ctx.borrow();
                (c.notification.clone(), c.default_key.clone())
            };
            let Some(n) = notification else { return };
            if x.abs() > SWIPE_DISMISS && x.abs() > y.abs() {
                n.dismiss();
            } else if x.abs() < TAP_SLOP && y.abs() < TAP_SLOP {
                match (key, body.upgrade()) {
                    (Some(key), _) => {
                        let output = output.clone();
                        tokio::spawn(async move {
                            let _ = n.invoke(&key).await;
                            let _ = output.send(NotificationsOutput::CloseMenu);
                        });
                    }
                    (None, Some(body)) => cut_body(&body, body.ellipsize() == EllipsizeMode::None),
                    _ => {}
                }
            }
        });
        text.add_controller(drag);
    }

    pub(super) fn bind(&self, row: &NotifRow, sender: &ComponentSender<NotificationsModel>) {
        self.release();
        let is_day = matches!(row, NotifRow::Day(_));
        self.day.set_visible(is_day);
        self.line.set_visible(!is_day);
        match row {
            NotifRow::Day(name) => self.day.set_label(name),
            NotifRow::Group {
                app,
                count,
                expanded,
                edge,
            } => {
                self.set_edge(*edge);
                self.chevron.set_icon_name(Some(if *expanded {
                    "go-down-symbolic"
                } else {
                    "go-next-symbolic"
                }));
                self.title
                    .set_label(if app.is_empty() { "Unknown" } else { app });
                kit::set_badge(&self.count, &count.to_string(), kit::Tone::Quiet);
                self.ctx.borrow_mut().group = Some(app.clone());
                self.show_parts(true);
            }
            NotifRow::Item {
                notification,
                time,
                child,
                edge,
            } => {
                self.set_edge(*edge);
                self.line.set_class_active("child", *child);
                self.bind_notification(notification, time, sender);
                self.show_parts(false);
            }
        }
    }

    fn set_edge(&self, edge: Edge) {
        self.line.set_class_active("first", edge.first);
        self.line.set_class_active("last", edge.last);
        self.line.set_class_active("child", false);
    }

    /// A group line has a chevron and a count, a notification the rest.
    fn show_parts(&self, group: bool) {
        self.line.set_class_active("group", group);
        self.chevron.set_visible(group);
        self.count.set_visible(group);
        self.lead.set_visible(!group);
        self.body
            .set_visible(!group && !self.body.label().is_empty());
        self.meta.set_visible(!group);
        // An empty box would still cost its gap.
        self.code.set_visible(self.code.first_child().is_some());
        self.actions
            .set_visible(self.actions.first_child().is_some());
        if group {
            self.critical.set_visible(false);
            self.progress.set_visible(false);
            self.dismiss.set_visible(false);
        }
    }

    fn bind_notification(
        &self,
        notification: &Arc<Notification>,
        time: &str,
        sender: &ComponentSender<NotificationsModel>,
    ) {
        let cfg = || config_manager().config().notifications();
        let app = notification.app_name.get().unwrap_or_default();
        let title = notification.summary.get();
        let body = notification.body.get().unwrap_or_default();

        self.title.set_label(&title);
        self.title.set_tooltip_text(Some(&title));
        cut_body(&self.body, true);
        apply_body_text(&self.body, body.trim());
        self.meta.set_label(&meta(&app, &title, time));
        self.critical
            .set_visible(notification.urgency.get() == Urgency::Critical);
        self.dismiss
            .set_visible(cfg().show_close_button().get_untracked());
        self.lead.append(&lead_image(notification));

        if cfg().show_progress().get_untracked() {
            apply_progress(&self.progress, notification);
        } else {
            self.progress.set_visible(false);
        }
        if let Some(code) = detect_code(&format!("{title} {body}")) {
            self.code.append(&code_button(&code));
        }
        if cfg().show_action_buttons().get_untracked() {
            self.add_actions(notification, sender);
        }

        let default_key = notification.default_action.get().map(|a| a.id.clone());
        self.line
            .set_class_active("clickable", default_key.is_some());
        let mut ctx = self.ctx.borrow_mut();
        ctx.notification = Some(notification.clone());
        ctx.default_key = default_key;
    }

    /// The program's own buttons. "inline-reply" is no button: its entry is on the
    /// toast, and without a text it would do nothing.
    fn add_actions(
        &self,
        notification: &Arc<Notification>,
        sender: &ComponentSender<NotificationsModel>,
    ) {
        let icons = notification.action_icons.get();
        let actions: Vec<_> = notification
            .actions
            .get()
            .into_iter()
            .filter(|a| a.id != INLINE_REPLY_KEY)
            .collect();
        self.actions
            .set_orientation(if actions.len() > ACTIONS_IN_A_ROW {
                gtk::Orientation::Vertical
            } else {
                gtk::Orientation::Horizontal
            });
        for action in actions {
            let button = gtk::Button::new();
            button.add_css_class("ok-button-surface");
            if icons {
                button.set_child(Some(&gtk::Image::from_icon_name(&action.id)));
                mshell_common::a11y::name(&button, &action.label);
            } else {
                let text = gtk::Label::new(Some(&action.label));
                text.set_ellipsize(EllipsizeMode::End);
                button.set_child(Some(&text));
            }
            button.set_tooltip_text(Some(&action.label));
            let notification = notification.clone();
            let output = sender.output_sender().clone();
            button.connect_clicked(move |_| {
                let (notification, key) = (notification.clone(), action.id.clone());
                let output = output.clone();
                tokio::spawn(async move {
                    let _ = notification.invoke(&key).await;
                    let _ = output.send(NotificationsOutput::CloseMenu);
                });
            });
            self.actions.append(&button);
        }
    }

    /// Let go of what the last notification brought: pictures, buttons, handlers.
    pub(super) fn release(&self) {
        for part in [&self.lead, &self.code, &self.actions] {
            kit::clear(part);
        }
        self.line.set_opacity(1.0);
        self.line.set_class_active("clickable", false);
        self.title.set_tooltip_text(None);
        *self.ctx.borrow_mut() = RowCtx::default();
    }
}

/// The picture the notification brought, else the program's icon, else a bell, so
/// that the titles stand in one line.
fn lead_image(notification: &Notification) -> gtk::Image {
    let art = Art::of(notification.image_path.get(), notification.app_icon.get());
    let image = if let Some(picture) = art.picture {
        let image = build_image(&picture, LEAD);
        image.set_overflow(gtk::Overflow::Hidden);
        image.add_css_class("notification-line-picture");
        image
    } else {
        let icon = art.icon.as_deref().unwrap_or("notification-symbolic");
        let image = build_image(icon, ICON);
        image.add_css_class("notification-line-icon");
        image
    };
    image.set_hexpand(true);
    image.set_halign(gtk::Align::Center);
    image
}
