//! The menu header for menus that build it in code (DESIGN.md §5 "The menu
//! skeleton"). The parts and their order are [`kit::Header`]'s:
//!
//! ```text
//! [▤]  Dashboard            Fri · May 22   (⚙)
//! [⚠]  Crashes                             (⟳)
//! ```
//!
//! [`PanelHeaderModel`] is the `MenuWidget::PanelHeader` config widget
//! built on it: the dashboard's header (in place of the old `Clock`
//! hero) with a live date as metadata and the Settings gear. The date
//! ticks once a minute (it only flips at midnight; no need for 1 Hz).

use crate::menus::kit;
use mshell_settings::open_settings;
use relm4::{
    ComponentParts, ComponentSender, SimpleComponent, WidgetTemplate,
    gtk::{
        self,
        glib::{self, SourceId},
        prelude::*,
    },
    once_cell,
};
use time::OffsetDateTime;
use time::format_description::parse;

static DATE_FORMAT: once_cell::sync::Lazy<Vec<time::format_description::FormatItem<'static>>> =
    once_cell::sync::Lazy::new(|| {
        // Short weekday + short month + day → "Fri · May 22". Quiet
        // date stamp, not a headline (the title is the headline).
        parse("[weekday repr:short] · [month repr:short] [day padding:none]").unwrap()
    });

fn current_date() -> String {
    let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    now.format(&DATE_FORMAT).unwrap_or_default()
}

/// Time-aware greeting headline, e.g. "Good evening, Kenan". The name is
/// the capitalised `$USER` (best-effort; dropped when unavailable so the
/// greeting still reads cleanly). Recomputed on the minute tick so it
/// flips as the day rolls from morning → afternoon → evening.
pub(crate) fn greeting_text() -> String {
    let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    greeting_for(now.hour(), std::env::var("USER").ok().as_deref())
}

/// The greeting for `hour` (0–23) and login `user`.
pub(crate) fn greeting_for(hour: u8, user: Option<&str>) -> String {
    let part = match hour {
        5..=11 => "Good morning",
        12..=17 => "Good afternoon",
        18..=22 => "Good evening",
        _ => "Good night",
    };
    match user.filter(|u| !u.is_empty()) {
        Some(user) => {
            let mut chars = user.chars();
            let name = match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => user.to_string(),
            };
            format!("{part}, {name}")
        }
        None => part.to_string(),
    }
}

/// [`kit::Header`] built in code: keep the handles you update and put
/// [`Self::root`] at the top of the panel (`#[local_ref] header -> gtk::Box {}`
/// in a `view!`). Where the header stands in the `view!` itself, use the
/// template instead.
pub(crate) struct PanelHeader {
    header: kit::Header,
}

impl PanelHeader {
    /// `icon` + `title`, nothing else yet. Pass the menu's
    /// `MenuWidget::display_name()` as the title so the header and
    /// Settings → Menus never name the panel differently.
    pub(crate) fn new(icon: &str, title: &str) -> Self {
        let header = kit::Header::init(());
        header.icon.set_icon_name(Some(icon));
        header.title.set_label(title);
        Self { header }
    }

    /// An action only this menu has. `name` is its accessible name and tooltip
    /// (§13.8 — an icon-only button needs one).
    pub(crate) fn action(self, icon: &str, name: &str, on_click: impl Fn() + 'static) -> Self {
        let button = kit::header_button(icon, name);
        button.connect_clicked(move |_| on_click());
        self.header.tools.append(&button);
        self
    }

    /// The same for a button the menu keeps (to hide it, to swap its icon):
    /// one from [`kit::header_button`].
    pub(crate) fn tool(self, button: &impl IsA<gtk::Widget>) -> Self {
        self.header.tools.append(button);
        self
    }

    /// Read again what the menu shows. `name` says what that is.
    pub(crate) fn refresh(self, name: &str, on_click: impl Fn() + 'static) -> Self {
        Self::slot(&self.header.refresh, name, on_click);
        self
    }

    /// Open the settings that belong to this menu.
    pub(crate) fn settings(self, name: &str, on_click: impl Fn() + 'static) -> Self {
        Self::slot(&self.header.gear, name, on_click);
        self
    }

    fn slot(button: &gtk::Button, name: &str, on_click: impl Fn() + 'static) {
        button.set_tooltip_text(Some(name));
        mshell_common::a11y::name(button, name);
        button.set_visible(true);
        button.connect_clicked(move |_| on_click());
    }

    pub(crate) fn root(&self) -> &gtk::Box {
        self.header.as_ref()
    }

    pub(crate) fn icon(&self) -> &gtk::Image {
        &self.header.icon
    }

    pub(crate) fn title(&self) -> &gtk::Label {
        &self.header.title
    }

    /// The trailing label: a count, a date, a state word.
    pub(crate) fn meta(&self) -> &gtk::Label {
        &self.header.badge
    }

    /// The line under the title.
    pub(crate) fn subtitle(&self) -> &gtk::Label {
        &self.header.status
    }

    /// The switch at the end; hidden until the menu shows it.
    pub(crate) fn toggle(&self) -> &gtk::Switch {
        &self.header.toggle
    }
}

pub(crate) struct PanelHeaderModel {
    /// When true the title carries a live greeting instead of a static
    /// label; the minute tick refreshes it alongside the date.
    greeting: bool,
    title: String,
    date_label: String,
    timer_id: Option<SourceId>,
}

#[derive(Debug)]
pub(crate) enum PanelHeaderInput {
    UpdateDate,
}

#[derive(Debug)]
pub(crate) enum PanelHeaderOutput {}

pub(crate) struct PanelHeaderInit {
    pub title: String,
    pub greeting: bool,
}

impl SimpleComponent for PanelHeaderModel {
    type Input = PanelHeaderInput;
    type Output = PanelHeaderOutput;
    type Init = PanelHeaderInit;
    type Root = gtk::Box;
    type Widgets = PanelHeader;

    fn init_root() -> Self::Root {
        gtk::Box::default()
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let sender_clone = sender.clone();
        let id = glib::timeout_add_local(std::time::Duration::from_secs(60), move || {
            sender_clone.input(PanelHeaderInput::UpdateDate);
            glib::ControlFlow::Continue
        });

        let title = if params.greeting {
            greeting_text()
        } else {
            params.title
        };
        let model = PanelHeaderModel {
            greeting: params.greeting,
            title,
            date_label: current_date(),
            timer_id: Some(id),
        };

        // Opening Settings runs the frame's toggle_menu, which already
        // hides this panel — so no CloseMenu emit is needed (same trap the
        // clipboard gear hit: a CloseMenu after would slam Settings shut).
        let widgets = PanelHeader::new("view-grid-symbolic", &model.title)
            .settings("Settings", open_settings);
        widgets.meta().set_label(&model.date_label);
        root.append(widgets.root());

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {
            PanelHeaderInput::UpdateDate => {
                self.date_label = current_date();
                if self.greeting {
                    self.title = greeting_text();
                }
            }
        }
    }

    fn update_view(&self, widgets: &mut Self::Widgets, _sender: ComponentSender<Self>) {
        widgets.title().set_label(&self.title);
        widgets.meta().set_label(&self.date_label);
    }
}

impl Drop for PanelHeaderModel {
    fn drop(&mut self) {
        if let Some(id) = self.timer_id.take() {
            id.remove();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::greeting_for;

    #[test]
    fn greeting_follows_the_hour_and_capitalises_the_user() {
        assert_eq!(greeting_for(8, Some("kenan")), "Good morning, Kenan");
        assert_eq!(greeting_for(13, Some("kenan")), "Good afternoon, Kenan");
        assert_eq!(greeting_for(20, Some("kenan")), "Good evening, Kenan");
        assert_eq!(greeting_for(2, None), "Good night");
        assert_eq!(greeting_for(20, Some("")), "Good evening");
    }
}
