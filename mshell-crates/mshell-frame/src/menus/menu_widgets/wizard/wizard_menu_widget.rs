//! The setup wizard: a menu that walks through the few choices worth making on
//! a new machine, and works as well on one that is long set up.
//!
//! Every control opens on what is in force ([`Choices`]). The look, the
//! keyboard, the touchpad and the night light follow a pick at once, so a Wi-Fi
//! password is typed on the right keyboard; Cancel takes all of it back. What
//! rebuilds the bar (another profile, its edge) and the power profile wait for
//! Finish. Only what differs is ever written.
//!
//! Opened from Settings → Setup, by `mshellctl wizard`, and once by itself on a
//! machine without a shell profile.

use super::choices::{Choices, Edit, Power};
use super::conf::{self, Compositor};
use super::hw_info::HwInfo;
use super::pages::{Page, pages};
use super::view::{Shown, View};
use super::wifi::{self, Network};
use super::xkb::{self, Layout};
use crate::menus::kit;
use crate::menus::menu_widgets::power::power_menu_widget::mpower_paused_path;
use mshell_config::config_manager::config_manager;
use mshell_config::config_utils;
use mshell_config::schema::config::Config;
use reactive_graph::prelude::{GetUntracked, ReadUntracked};
use relm4::gtk::{self, gio, glib, prelude::*};
use relm4::{Component, ComponentParts, ComponentSender};
use std::path::PathBuf;

pub(crate) struct WizardMenuWidgetModel {
    hw: HwInfo,
    pages: Vec<Page>,
    at: usize,
    finished: bool,
    layouts: Vec<Layout>,
    before: Choices,
    /// What the picked profile brings: `before`, unless it is another one.
    base: Choices,
    now: Choices,
    /// What `config.conf` says by now.
    written: Compositor,
    networks: Vec<Network>,
    picked: Option<String>,
    message: Option<(String, bool)>,
    arranged: &'static str,
    view: View,
}

#[derive(Debug)]
pub(crate) enum WizardMenuWidgetInput {
    ParentRevealChanged(bool),
    Next,
    Back,
    Cancel,
    Go(Page),
    Edit(Edit),
    ChooseWallpapers,
    ArrangeMonitors,
    Rescan,
    PickNetwork(String),
    /// With this password; empty for the saved one.
    Connect(String),
}

#[derive(Debug)]
pub(crate) enum WizardMenuWidgetOutput {
    CloseMenu,
}

#[derive(Debug)]
pub(crate) enum WizardMenuWidgetCommand {
    Networks(Vec<Network>),
    Joined(String, Result<(), String>),
    Arranged(bool),
}

pub(crate) struct WizardMenuWidgetInit {}

impl Component for WizardMenuWidgetModel {
    type CommandOutput = WizardMenuWidgetCommand;
    type Input = WizardMenuWidgetInput;
    type Output = WizardMenuWidgetOutput;
    type Init = WizardMenuWidgetInit;
    type Root = gtk::Box;
    type Widgets = ();

    fn init_root() -> Self::Root {
        let root = gtk::Box::new(gtk::Orientation::Vertical, kit::GAP);
        root.add_css_class("wizard-menu-widget");
        root.set_hexpand(true);
        root
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let hw = HwInfo::probe();
        let layouts = xkb::installed();
        let before = read();
        let (base, now) = proposed(&before, &layouts);
        let view = View::new(&root, sender.input_sender(), &hw, &layouts, &before, &now);

        // What no control has taken: Enter goes on, Escape gives up.
        let keys = gtk::EventControllerKey::new();
        let to = sender.clone();
        keys.connect_key_pressed(move |_, key, _, _| match key {
            gtk::gdk::Key::Return | gtk::gdk::Key::KP_Enter => {
                to.input(WizardMenuWidgetInput::Next);
                glib::Propagation::Stop
            }
            gtk::gdk::Key::Escape => {
                to.input(WizardMenuWidgetInput::Cancel);
                glib::Propagation::Stop
            }
            _ => glib::Propagation::Proceed,
        });
        root.add_controller(keys);

        if hw.has_wifi {
            look_for_networks(&sender, false);
        }
        let model = Self {
            pages: pages(&hw),
            hw,
            at: 0,
            finished: false,
            layouts,
            written: before.compositor.clone(),
            before,
            base,
            now,
            networks: Vec::new(),
            picked: None,
            message: None,
            arranged: "",
            view,
        };
        model.show();
        ComponentParts { model, widgets: () }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        use WizardMenuWidgetInput as In;
        match message {
            // Settings may have changed the same things while it was closed.
            In::ParentRevealChanged(true) if self.at == 0 && self.now == self.before => {
                self.start_over();
            }
            // Another profile rebuilds the bar and this menu with it, so it
            // waits until the last page was seen.
            In::ParentRevealChanged(false) if self.finished => {
                if self.before.profile != self.now.profile {
                    self.apply_to_shell();
                }
                self.start_over();
            }
            In::ParentRevealChanged(_) => return,
            In::Next if self.finished => {
                let _ = sender.output(WizardMenuWidgetOutput::CloseMenu);
                return;
            }
            In::Next if self.page() == Page::Summary => self.finish(),
            In::Next => {
                self.show_look();
                self.write_compositor();
                self.at += 1;
            }
            In::Back => self.at = self.at.saturating_sub(1),
            In::Cancel => {
                if !self.finished {
                    self.take_back();
                    self.start_over();
                }
                let _ = sender.output(WizardMenuWidgetOutput::CloseMenu);
            }
            In::Go(page) => {
                if let Some(at) = self.pages.iter().position(|p| *p == page) {
                    self.at = at;
                }
            }
            In::Edit(edit) => {
                let old = self.now.clone();
                if let Edit::Profile(name) = &edit {
                    self.base = base_of(&self.before, name);
                    self.now = with_look_of(&self.base, &self.now);
                }
                self.now.edit(edit);
                if self.now == old {
                    return;
                }
                self.show_look();
                self.write_compositor();
            }
            In::ChooseWallpapers => {
                let to = sender.clone();
                gtk::FileDialog::builder()
                    .title("Choose the folder of your wallpapers")
                    .modal(true)
                    .build()
                    .select_folder(gtk::Window::NONE, gio::Cancellable::NONE, move |picked| {
                        if let Some(path) = picked.ok().and_then(|f| f.path()) {
                            let path = path.to_string_lossy().into_owned();
                            to.input(In::Edit(Edit::Wallpapers(path)));
                        }
                    });
                return;
            }
            In::ArrangeMonitors => {
                self.arranged = "Arranging…";
                sender.oneshot_command(async {
                    let done = tokio::process::Command::new("mlayout")
                        .arg("suggest")
                        .status()
                        .await;
                    WizardMenuWidgetCommand::Arranged(done.is_ok_and(|s| s.success()))
                });
            }
            In::Rescan => {
                self.message = Some(("Looking for networks…".to_string(), false));
                look_for_networks(&sender, true);
            }
            In::PickNetwork(ssid) => {
                let Some(network) = self.networks.iter().find(|n| n.ssid == ssid) else {
                    return;
                };
                if network.active {
                    return;
                }
                let secured = network.secured;
                self.message = None;
                self.picked = Some(ssid);
                if secured {
                    self.show();
                    self.view.ask_password();
                    return;
                }
                self.join(String::new(), &sender);
            }
            In::Connect(password) => self.join(password, &sender),
        }
        self.show();
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            WizardMenuWidgetCommand::Networks(networks) => {
                self.networks = networks;
                if self.message.as_ref().is_some_and(|(_, failed)| !failed) {
                    self.message = None;
                }
            }
            WizardMenuWidgetCommand::Joined(ssid, Ok(())) => {
                self.message = None;
                if self.picked.as_deref() == Some(ssid.as_str()) {
                    self.picked = None;
                }
                look_for_networks(&sender, false);
            }
            WizardMenuWidgetCommand::Joined(ssid, Err(why)) => {
                self.message = Some((format!("{ssid}: {why}"), true));
            }
            WizardMenuWidgetCommand::Arranged(done) => {
                self.arranged = if done {
                    "Placed"
                } else {
                    "That did not work. Settings → Display does it by hand"
                };
            }
        }
        self.show();
    }
}

impl WizardMenuWidgetModel {
    fn page(&self) -> Page {
        self.pages.get(self.at).copied().unwrap_or(Page::Summary)
    }

    fn show(&self) {
        let changes = self.before.changes(&self.now, &self.layouts);
        self.view.show(&Shown {
            hw: &self.hw,
            page: self.page(),
            step: (self.at + 1, self.pages.len()),
            finished: self.finished,
            now: &self.now,
            layouts: &self.layouts,
            changes: &changes,
            networks: &self.networks,
            picked: self.picked.as_deref(),
            message: self
                .message
                .as_ref()
                .map(|(text, bad)| (text.as_str(), *bad)),
            arranged: self.arranged,
        });
    }

    /// Back to the first page, with what is in force now.
    fn start_over(&mut self) {
        self.before = read();
        (self.base, self.now) = proposed(&self.before, &self.layouts);
        self.written = self.before.compositor.clone();
        self.at = 0;
        self.finished = false;
        self.picked = None;
        self.message = None;
        self.arranged = "";
    }

    fn write_compositor(&mut self) {
        let lines = self.written.changes(&self.now.compositor);
        if lines.is_empty() {
            return;
        }
        match conf::write(&lines) {
            Ok(()) => {
                self.written = self.now.compositor.clone();
                mshell_margo_client::ctl::reload_config_detached();
            }
            Err(e) => tracing::warn!(error = %e, "wizard: config.conf was not written"),
        }
    }

    /// Let the desktop look as picked. Nothing is saved before the end.
    fn show_look(&self) {
        config_manager().preview(|c| write_look(c, &self.now));
    }

    fn take_back(&mut self) {
        config_manager().end_preview();
        self.now = self.before.clone();
        self.write_compositor();
    }

    fn join(&mut self, password: String, sender: &ComponentSender<Self>) {
        let Some(ssid) = self.picked.clone() else {
            return;
        };
        self.message = Some((format!("Joining {ssid}…"), false));
        sender.oneshot_command(async move {
            let done = wifi::connect(&ssid, &password).await;
            WizardMenuWidgetCommand::Joined(ssid, done)
        });
    }

    fn finish(&mut self) {
        self.write_compositor();
        if self.before.profile == self.now.profile {
            self.apply_to_shell();
        }
        if self.before.power != self.now.power
            && let Some(power) = self.now.power
        {
            relm4::spawn(async move {
                let done = tokio::process::Command::new("mpower")
                    .args(power.command())
                    .status()
                    .await;
                if !done.is_ok_and(|s| s.success()) {
                    tracing::warn!(?power, "wizard: mpower did not take the profile");
                }
            });
        }
        config_utils::mark_wizard_completed();
        self.finished = true;
    }

    /// Save the look, and do what waited for the end: the profile, and on it
    /// the wallpapers and the edge of the bar.
    fn apply_to_shell(&self) {
        let (base, now) = (&self.base, &self.now);
        if self.before.profile != now.profile && config_utils::seed_bundled_profile(&now.profile) {
            // Loads the profile, which ends the preview.
            config_manager().set_active_profile(Some(now.profile.clone()));
        }
        config_manager().update_config(|c| {
            if !same_look(base, now) {
                write_look(c, now);
            }
            if base.wallpaper_dir != now.wallpaper_dir {
                c.wallpaper.wallpaper_dir.clone_from(&now.wallpaper_dir);
            }
            if base.bar_at_bottom != now.bar_at_bottom {
                move_bar(c, now.bar_at_bottom);
            }
        });
        // What was previewed is in the live config already, so the update above
        // may have seen nothing new to save.
        if !same_look(base, now) {
            config_manager().keep_preview();
        }
    }
}

fn look_for_networks(sender: &ComponentSender<WizardMenuWidgetModel>, rescan: bool) {
    sender.oneshot_command(
        async move { WizardMenuWidgetCommand::Networks(wifi::list(rescan).await) },
    );
}

/// The part of the look that is shown at once.
fn write_look(c: &mut Config, to: &Choices) {
    c.theme.matugen.mode = to.mode;
    c.theme.theme = to.theme;
    c.theme.attributes.sizing.font_scale = to.font_scale;
    c.general.clock_format_24_h = to.clock_24h;
}

fn same_look(a: &Choices, b: &Choices) -> bool {
    (a.mode, a.theme, a.clock_24h) == (b.mode, b.theme, b.clock_24h) && a.font_scale == b.font_scale
}

/// Whether the bar with the widgets is the lower one.
fn bar_at_bottom(c: &Config) -> bool {
    let top = &c.bars.top_bar;
    top.left_widgets.is_empty() && top.center_widgets.is_empty() && top.right_widgets.is_empty()
}

/// Move the bar with everything on it to the other edge.
fn move_bar(c: &mut Config, bottom: bool) {
    if bar_at_bottom(c) != bottom {
        std::mem::swap(&mut c.bars.top_bar, &mut c.bars.bottom_bar);
    }
    c.bars.top_bar.reveal_by_default = !bottom;
    c.bars.bottom_bar.reveal_by_default = bottom;
}

/// What is in force.
fn read() -> Choices {
    let config = config_manager().config();
    let c = config.read_untracked();
    choices_of(
        config_manager()
            .active_profile()
            .get_untracked()
            .unwrap_or_default(),
        &c,
        (!mpower_paused_path().exists()).then_some(Power::Automatic),
        Compositor::read(),
    )
}

fn choices_of(
    profile: String,
    c: &Config,
    power: Option<Power>,
    compositor: Compositor,
) -> Choices {
    Choices {
        profile,
        mode: c.theme.matugen.mode,
        theme: c.theme.theme,
        font_scale: c.theme.attributes.sizing.font_scale,
        clock_24h: c.general.clock_format_24_h,
        wallpaper_dir: c.wallpaper.wallpaper_dir.clone(),
        bar_at_bottom: bar_at_bottom(c),
        power,
        compositor,
    }
}

/// What profile `name` would bring to this machine.
fn base_of(before: &Choices, name: &str) -> Choices {
    if name == before.profile {
        return before.clone();
    }
    match config_utils::profile_config(name) {
        Some(c) => choices_of(
            name.to_string(),
            &c,
            before.power,
            before.compositor.clone(),
        ),
        None => before.clone(),
    }
}

/// `now` with everything a profile holds taken from `base`. A profile without a
/// folder of wallpapers keeps the present one, or gets one that is there.
fn with_look_of(base: &Choices, now: &Choices) -> Choices {
    let mut picked = Choices {
        power: now.power,
        compositor: now.compositor.clone(),
        ..base.clone()
    };
    if picked.wallpaper_dir.trim().is_empty() {
        picked.wallpaper_dir = if now.wallpaper_dir.trim().is_empty() {
            wallpaper_folder()
        } else {
            now.wallpaper_dir.clone()
        };
    }
    picked
}

/// What the wizard opens with, as (base, now): what is in force, and a proposal
/// where a new machine has nothing yet.
fn proposed(before: &Choices, layouts: &[Layout]) -> (Choices, Choices) {
    if !before.profile.is_empty() {
        return (before.clone(), before.clone());
    }
    let base = base_of(before, "margo");
    let mut now = with_look_of(&base, before);
    now.profile = "margo".to_string();
    let locale = std::env::var("LC_ALL")
        .or_else(|_| std::env::var("LANG"))
        .unwrap_or_default();
    if now.compositor.layout == "us"
        && now.compositor.variant.is_empty()
        && let Some(layout) = xkb::of_locale(layouts, &locale)
    {
        now.compositor.layout = layout;
    }
    (base, now)
}

/// The first of the usual places that is there.
fn wallpaper_folder() -> String {
    let pictures = std::env::home_dir().unwrap_or_default().join("Pictures");
    [
        pictures.join("Wallpapers"),
        pictures.join("wallpapers"),
        pictures.clone(),
        PathBuf::from("/usr/share/backgrounds"),
    ]
    .into_iter()
    .find(|p| p.is_dir())
    .unwrap_or(pictures)
    .to_string_lossy()
    .into_owned()
}
