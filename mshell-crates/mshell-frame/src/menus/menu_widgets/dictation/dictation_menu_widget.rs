//! Dictation menu — a recording to start, stop and pause; who listens, who edits
//! and what it is translated into, one click each; the options that are changed
//! now and then; and the last texts to copy again. Only engines that can be used
//! are offered; the others are in Settings, with what they need.

use chrono::{DateTime, Local};
use mdikte::config::Config;
use mdikte::engines::{ENGINES, Engine};
use mdikte::profiles::language_name;
use mdikte::ready;
use mdikte::service::{State, Status};
use mdikte::store::{Row, default_dir};
use mshell_config::schema::menu_widgets::MenuWidget;
use mshell_dictation::link::{self, Heard};
use mshell_dictation::settings::{change, load, store};
use relm4::gtk::prelude::{BoxExt, ButtonExt, DisplayExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, RelmWidgetExt, gtk};

use super::options;
use crate::bars::bar_widgets::dictation::next_event;
use crate::common_widgets::segmented::{Segmented, SegmentedStyle};
use crate::menus::kit;
use crate::menus::menu_widgets::panel_header::PanelHeader;

/// The last texts that are listed.
const TEXTS: usize = 20;
/// Offered as a translation, besides the one that is set.
const LANGUAGES: [&str; 3] = ["en", "tr", "de"];

/// What the menu shows, read from the files and the keyring.
#[derive(Debug, Default)]
pub(crate) struct Shown {
    config: Config,
    listen: Vec<Engine>,
    edit: Vec<Engine>,
    rows: Vec<Row>,
}

impl Shown {
    fn read() -> Shown {
        let config = load();
        let data = default_dir();
        let usable = |hearing: bool, in_use: Engine| {
            ENGINES
                .iter()
                .filter(|facts| if hearing { facts.hears } else { facts.edits })
                .map(|facts| facts.engine)
                .filter(|engine| {
                    *engine == in_use || ready::missing(*engine, hearing, &config, &data).is_none()
                })
                .collect()
        };
        let mut rows = store().history();
        rows.reverse();
        rows.truncate(TEXTS);
        Shown {
            listen: usable(true, config.hearing.engine),
            edit: usable(false, config.editing.engine),
            rows,
            config,
        }
    }
}

pub(crate) struct DictationMenuWidgetModel {
    shown: Shown,
    status: Option<Box<Status>>,
    subtitle: gtk::Label,
}

#[derive(Debug, Clone)]
pub(crate) enum DictationMenuWidgetInput {
    /// The menu has opened.
    Opened,
    /// Something the service does.
    Ask(&'static str),
    /// Choose a file to write down.
    File,
    Listen(Engine),
    /// None for nobody.
    Edit(Option<Engine>),
    /// Empty for none.
    Translate(String),
    Copy(String),
    Retry(u64),
    Delete(u64),
}

#[derive(Debug)]
pub(crate) enum DictationMenuWidgetOutput {}

pub(crate) struct DictationMenuWidgetInit {}

#[derive(Debug)]
pub(crate) enum DictationMenuWidgetCommandOutput {
    Shown(Box<Shown>),
    Status(Option<Box<Status>>),
    /// A dictation has ended: there is a new text.
    Ended,
}

#[relm4::component(pub(crate))]
impl Component for DictationMenuWidgetModel {
    type CommandOutput = DictationMenuWidgetCommandOutput;
    type Input = DictationMenuWidgetInput;
    type Output = DictationMenuWidgetOutput;
    type Init = DictationMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "dictation-menu-widget",
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: kit::GAP,
            connect_map => DictationMenuWidgetInput::Opened,

            #[local_ref]
            header_root -> gtk::Box {},

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: kit::TILE_GAP,
                set_homogeneous: true,
                #[name = "record"]
                gtk::Button {
                    connect_clicked => DictationMenuWidgetInput::Ask("toggle"),
                },
                #[name = "pause"]
                gtk::Button {
                    add_css_class: "ok-button-surface",
                    connect_clicked => DictationMenuWidgetInput::Ask("pause"),
                },
                #[name = "cancel"]
                gtk::Button {
                    add_css_class: "ok-button-surface",
                    set_label: "Cancel",
                    set_tooltip_text: Some("Throw it away, nothing is written"),
                    connect_clicked => DictationMenuWidgetInput::Ask("cancel"),
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: kit::TILE_GAP,
                set_homogeneous: true,
                append = &kit::tile("dialog-question-symbolic", "Command") {
                    set_tooltip_text: Some("Say what the assistant should do. Click Stop when you have said it"),
                    connect_clicked => DictationMenuWidgetInput::Ask("command"),
                },
                #[name = "meeting"]
                append = &kit::tile("system-users-symbolic", "Meeting") -> gtk::Button {
                    set_tooltip_text: Some("Record the microphone and the speakers, and have minutes written. Tell the others"),
                    connect_clicked => DictationMenuWidgetInput::Ask("meeting toggle"),
                },
                append = &kit::tile("document-open-symbolic", "File…") {
                    set_tooltip_text: Some("Write down an audio or video file, next to it"),
                    connect_clicked => DictationMenuWidgetInput::File,
                },
            },

            #[template]
            kit::Tabs { set_stack: Some(&stack) },

            #[local_ref]
            stack -> gtk::Stack {
                set_vhomogeneous: false,

                add_titled[Some("engines"), "Engines"] = &gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: kit::GAP,

                    #[template]
                    kit::Section { set_label: "Who listens" },
                    #[name = "listen"]
                    gtk::Box {
                        set_css_classes: &kit::LIST,
                        set_orientation: gtk::Orientation::Vertical,
                    },
                    #[template]
                    kit::Section { set_label: "Who edits" },
                    #[name = "edit"]
                    gtk::Box {
                        set_css_classes: &kit::LIST,
                        set_orientation: gtk::Orientation::Vertical,
                    },
                    #[template]
                    kit::Section { set_label: "Translate into" },
                    #[name = "translate"]
                    gtk::Box {},
                },

                #[name = "options"]
                add_titled[Some("options"), "Options"] = &gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: kit::GAP,
                },

                #[name = "scroller"]
                add_titled[Some("texts"), "Texts"] = &gtk::ScrolledWindow {
                    set_hscrollbar_policy: gtk::PolicyType::Never,
                    set_min_content_height: 0,
                    set_propagate_natural_height: true,
                    #[name = "texts"]
                    gtk::Box {
                        set_css_classes: &kit::LIST,
                        set_orientation: gtk::Orientation::Vertical,
                    },
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let header = PanelHeader::new(
            "microphone-sensitivity-high-symbolic",
            MenuWidget::Dictation.display_name(),
        )
        .action("settings-symbolic", "Dictation settings", || {
            mshell_settings::open_settings_at_section("dictation");
        });
        let header_root = header.root().clone();
        let subtitle = header.subtitle().clone();

        sender.command(|out, shutdown| {
            shutdown
                .register(async move {
                    let mut heard = link::subscribe();
                    while let Some(event) = next_event(&mut heard).await {
                        let news = match event {
                            Heard::Status(status) => {
                                DictationMenuWidgetCommandOutput::Status(status)
                            }
                            Heard::Notice { .. } => DictationMenuWidgetCommandOutput::Ended,
                            _ => continue,
                        };
                        if out.send(news).is_err() {
                            break;
                        }
                    }
                })
                .drop_on_shutdown()
        });

        let model = DictationMenuWidgetModel {
            shown: Shown::default(),
            status: link::status(),
            subtitle,
        };
        let stack = gtk::Stack::new();
        let widgets = view_output!();
        crate::menus::list_fit::mark_menu_list(&widgets.scroller, 420);
        model.render(&widgets, &sender);
        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            DictationMenuWidgetInput::Opened => return read(&sender),
            DictationMenuWidgetInput::Ask(what) => return link::request(what),
            DictationMenuWidgetInput::File => return choose_file(),
            DictationMenuWidgetInput::Listen(engine) => change(|config| {
                config.hearing.engine = engine;
                config.hearing.backup = config.hearing.backup.filter(|b| *b != engine);
            }),
            DictationMenuWidgetInput::Edit(engine) => change(|config| {
                config.editing.enabled = engine.is_some();
                config.editing.engine = engine.unwrap_or(config.editing.engine);
            }),
            DictationMenuWidgetInput::Translate(language) => change(|config| {
                config.profiles.translation |= !language.is_empty();
                config.profiles.default.translate_to = language;
            }),
            DictationMenuWidgetInput::Copy(text) => {
                root.display().clipboard().set_text(&text);
                self.subtitle.set_label("Copied");
                return;
            }
            DictationMenuWidgetInput::Retry(at) => return link::request(format!("retry {at}")),
            DictationMenuWidgetInput::Delete(at) => {
                if let Err(why) = store().remove(&[at]) {
                    tracing::warn!("the dictation was not deleted: {why}");
                }
                self.shown.rows.retain(|row| row.at != at);
            }
        }
        self.shown.config = load();
        self.render(widgets, &sender);
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            DictationMenuWidgetCommandOutput::Shown(shown) => {
                self.shown = *shown;
                self.render(widgets, &sender);
            }
            DictationMenuWidgetCommandOutput::Status(status) => {
                self.status = status;
                self.show_state(widgets);
            }
            DictationMenuWidgetCommandOutput::Ended => {
                if root.is_mapped() {
                    read(&sender);
                }
            }
        }
    }
}

/// Have a file written down, as the settings for files say.
fn choose_file() {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some("Audio and video"));
    filter.add_mime_type("audio/*");
    filter.add_mime_type("video/*");
    let dialog = gtk::FileDialog::builder()
        .title("Write down a file")
        .default_filter(&filter)
        .build();
    dialog.open(
        None::<&gtk::Window>,
        None::<&gtk::gio::Cancellable>,
        |chosen| {
            use relm4::gtk::prelude::FileExt;
            let Some(path) = chosen.ok().and_then(|file| file.path()) else {
                return;
            };
            let files = load().files;
            let times = if files.times { "times" } else { "plain" };
            let edit = if files.edit { "edit" } else { "raw" };
            let who = if files.speakers { "speakers" } else { "text" };
            link::request(format!("file {times} {edit} {who} {}", path.display()));
        },
    );
}

/// Beside the menu: the keyring can take its time.
fn read(sender: &ComponentSender<DictationMenuWidgetModel>) {
    sender
        .spawn_oneshot_command(|| DictationMenuWidgetCommandOutput::Shown(Box::new(Shown::read())));
}

fn when(row: &Row) -> String {
    let Some(at) = i64::try_from(row.at)
        .ok()
        .and_then(DateTime::from_timestamp_millis)
        .map(|at| at.with_timezone(&Local))
    else {
        return String::new();
    };
    let format = if at.date_naive() == Local::now().date_naive() {
        "%H:%M"
    } else {
        "%-d %b %H:%M"
    };
    at.format(format).to_string()
}

fn detail(row: &Row) -> String {
    let mut detail = format!("{} · {:.0} s spoken", when(row), row.seconds);
    if row.elapsed > 0.0 {
        detail += &format!(", {:.1} s waited", row.elapsed);
    }
    detail
}

impl DictationMenuWidgetModel {
    fn state(&self) -> String {
        let Some(status) = &self.status else {
            return "The service is not running".into();
        };
        match status.state {
            State::Recording => "Recording".into(),
            _ if status.meeting => "Meeting: click again to end".into(),
            State::Busy => status.stage.clone(),
            State::Idle if status.keys => "Ready".into(),
            State::Idle => "Ready, without a key to hold".into(),
        }
    }

    fn show_state(&self, widgets: &DictationMenuWidgetModelWidgets) {
        self.subtitle.set_label(&self.state());
        let recording = self
            .status
            .as_ref()
            .is_some_and(|status| status.state == State::Recording);
        let paused = self.status.as_ref().is_some_and(|status| status.paused);
        let busy = self
            .status
            .as_ref()
            .is_some_and(|status| status.state == State::Busy);
        widgets.record.set_sensitive(self.status.is_some());
        widgets
            .record
            .set_label(if recording { "Stop" } else { "Record" });
        widgets.record.set_css_classes(&["ok-button-primary"]);
        widgets.pause.set_visible(recording);
        widgets
            .pause
            .set_label(if paused { "Go on" } else { "Pause" });
        widgets.cancel.set_visible(recording || busy);
        let meeting = self.status.as_ref().is_some_and(|status| status.meeting);
        widgets.meeting.set_class_active("selected", meeting);
    }

    fn render(&self, widgets: &DictationMenuWidgetModelWidgets, sender: &ComponentSender<Self>) {
        self.show_state(widgets);
        let config = &self.shown.config;
        // Never while one of them is being used: they write by themselves, and
        // nothing here is drawn anew for that.
        let loaded = self.status.as_ref().is_some_and(|status| status.loaded);
        options::fill(&widgets.options, config, loaded);
        let choice = |title: &str, detail: &str, active: bool, pick: DictationMenuWidgetInput| {
            let row = kit::row("", title, detail);
            let button = kit::row_button(&row);
            kit::mark_active(&button, &row, active);
            let input = sender.input_sender().clone();
            button.connect_clicked(move |_| input.emit(pick.clone()));
            button
        };
        let goes_to = |engine: Engine| match engine.facts().goes_to {
            None => "Stays on this computer".to_string(),
            Some(who) => format!("Goes to {who}"),
        };

        kit::clear(&widgets.listen);
        for engine in &self.shown.listen {
            widgets.listen.append(&choice(
                engine.facts().name,
                &goes_to(*engine),
                config.hearing.engine == *engine,
                DictationMenuWidgetInput::Listen(*engine),
            ));
        }

        kit::clear(&widgets.edit);
        let editing = &config.editing;
        widgets.edit.append(&choice(
            "Nobody",
            "The text as it was heard",
            !editing.enabled,
            DictationMenuWidgetInput::Edit(None),
        ));
        for engine in &self.shown.edit {
            widgets.edit.append(&choice(
                engine.facts().name,
                &goes_to(*engine),
                editing.enabled && editing.engine == *engine,
                DictationMenuWidgetInput::Edit(Some(*engine)),
            ));
        }

        kit::clear(&widgets.translate);
        let into = if config.profiles.translation {
            config.profiles.default.translate_to.as_str()
        } else {
            ""
        };
        let mut languages = vec![""];
        languages.extend(LANGUAGES.iter().filter(|code| **code != config.language));
        if !languages.contains(&into) {
            languages.push(into);
        }
        let names: Vec<&str> = languages
            .iter()
            .map(|code| match *code {
                "" => "Nothing",
                code => language_name(code, false),
            })
            .collect();
        let at = languages.iter().position(|code| *code == into);
        let input = sender.input_sender().clone();
        let codes: Vec<String> = languages.iter().map(|code| code.to_string()).collect();
        let tiles = Segmented::new(
            &names,
            at.unwrap_or(0),
            SegmentedStyle::ButtonRow,
            move |picked| {
                input.emit(DictationMenuWidgetInput::Translate(codes[picked].clone()));
            },
        );
        tiles.root().set_hexpand(true);
        widgets.translate.append(tiles.root());

        kit::clear(&widgets.texts);
        if self.shown.rows.is_empty() {
            widgets.texts.append(&kit::note(
                "Nothing yet. Hold the key and talk, or click the microphone in the bar with the middle button.",
            ));
        }
        for row in &self.shown.rows {
            widgets.texts.append(&text_row(row, sender));
        }
    }
}

/// A text: a click copies it. One that failed can be tried again.
fn text_row(row: &Row, sender: &ComponentSender<DictationMenuWidgetModel>) -> gtk::Box {
    let line = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    line.add_css_class("ok-row-split");
    let failed = !row.error.is_empty();
    let title = if failed {
        format!("Failed: {}", row.error)
    } else {
        row.text.replace('\n', " ")
    };
    let content = kit::row("", &title, &detail(row));
    let button = kit::row_button(&content);
    button.add_css_class("ok-row-main");
    button.set_hexpand(true);
    button.set_tooltip_text(Some(if failed { &row.error } else { &row.text }));
    let first = if failed {
        DictationMenuWidgetInput::Retry(row.at)
    } else {
        DictationMenuWidgetInput::Copy(row.text.clone())
    };
    let input = sender.input_sender().clone();
    button.connect_clicked(move |_| input.emit(first.clone()));
    line.append(&button);

    let tool = |icon: &str, name: &str, does: DictationMenuWidgetInput| {
        let button = gtk::Button::from_icon_name(icon);
        button.add_css_class("ok-icon-button");
        button.set_valign(gtk::Align::Center);
        button.set_tooltip_text(Some(name));
        mshell_common::a11y::name(&button, name);
        let input = sender.input_sender().clone();
        button.connect_clicked(move |_| input.emit(does.clone()));
        button
    };
    if !row.audio.is_empty() {
        line.append(&tool(
            "view-refresh-symbolic",
            "Write it down again and copy it",
            DictationMenuWidgetInput::Retry(row.at),
        ));
    }
    line.append(&tool(
        "user-trash-symbolic",
        "Delete this text",
        DictationMenuWidgetInput::Delete(row.at),
    ));
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_says_how_long_it_took() {
        let row = Row {
            at: 1_000,
            seconds: 7.8,
            elapsed: 1.94,
            ..Row::default()
        };
        assert!(detail(&row).ends_with(" · 8 s spoken, 1.9 s waited"));
        let failed = Row {
            elapsed: 0.0,
            ..row
        };
        assert!(detail(&failed).ends_with("8 s spoken"));
    }
}
