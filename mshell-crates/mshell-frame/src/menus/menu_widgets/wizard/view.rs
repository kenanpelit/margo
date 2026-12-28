//! The widgets of the setup wizard: a header, one page at a time, and the way
//! on. Built once; [`View::show`] brings them in line with the model.

use super::choices::{Change, Choices, Edit, KEY_OPTIONS, Power};
use super::hw_info::HwInfo;
use super::pages::Page;
use super::wifi::Network;
use super::wizard_menu_widget::WizardMenuWidgetInput as Input;
use super::xkb::Layout;
use crate::bars::bar_widgets::network::wifi_signal_icon;
use crate::menus::kit;
use mshell_config::schema::themes::{MatugenMode, Themes};
use mshell_settings::theme_swatch::{install_theme_swatches, theme_swatch_colors};
use relm4::gtk::{self, pango::EllipsizeMode, prelude::*};
use relm4::{RelmWidgetExt, Sender, WidgetTemplate};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const TEXT_SIZES: [f64; 4] = [0.9, 1.0, 1.1, 1.25];
const THEMES_PER_LINE: i32 = 5;
/// What the page holds without scrolling.
const NETWORKS: usize = 8;
/// The page after the last one: done, and what to try first.
const DONE: &str = "done";

/// What opens the most. The last page shows the keys they are bound to.
const SHORTCUTS: [(&str, &str); 5] = [
    ("Start a program", "mshellctl menu app-launcher"),
    (
        "Dashboard: calendar, media, weather",
        "mshellctl menu mdash",
    ),
    ("Control center", "mshellctl menu control-center"),
    ("AI agents", "mshellctl menu agents"),
    ("All shortcuts", "mshellctl menu keybinds"),
];

/// What [`View::show`] needs to know.
pub(crate) struct Shown<'a> {
    pub hw: &'a HwInfo,
    pub page: Page,
    /// From 1, and of how many.
    pub step: (usize, usize),
    pub finished: bool,
    pub now: &'a Choices,
    pub layouts: &'a [Layout],
    pub changes: &'a [Change],
    pub networks: &'a [Network],
    /// The network whose password is asked for.
    pub picked: Option<&'a str>,
    /// What came of joining, and whether it failed.
    pub message: Option<(&'a str, bool)>,
    pub arranged: &'a str,
}

/// A drop-down with the codes behind its names.
struct Choice {
    drop: gtk::DropDown,
    codes: Rc<RefCell<Vec<String>>>,
}

impl Choice {
    fn select(&self, code: &str) {
        if let Some(i) = self.codes.borrow().iter().position(|c| c == code) {
            self.drop.set_selected(i as u32);
        }
    }

    fn fill(&self, items: Vec<(String, String)>) {
        let (codes, names): (Vec<String>, Vec<String>) = items.into_iter().unzip();
        *self.codes.borrow_mut() = codes;
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        self.drop.set_model(Some(&gtk::StringList::new(&names)));
    }
}

pub(crate) struct View {
    sender: Sender<Input>,
    /// Set while [`Self::show`] moves the controls: they report nothing then.
    quiet: Rc<Cell<bool>>,
    header: kit::Header,
    stack: gtk::Stack,
    cancel: gtk::Button,
    back: gtk::Button,
    next: gtk::Button,

    profiles: Vec<(String, gtk::Button, kit::Row)>,
    themes: Vec<(Themes, gtk::Button, gtk::Image)>,
    dark: gtk::Switch,
    text_size: gtk::DropDown,
    bar: gtk::DropDown,
    clock: gtk::Switch,
    wallpapers: kit::Row,

    layout: Choice,
    variant: Choice,
    /// The layout the variants on offer belong to.
    variants_of: RefCell<Option<String>>,
    options: Choice,
    tap: gtk::Switch,
    natural: gtk::Switch,
    typing: gtk::Switch,

    arrange: kit::Row,
    night: gtk::Switch,
    power: Vec<(Power, gtk::Button)>,

    networks: gtk::Box,
    password: gtk::Box,
    password_row: kit::Row,
    password_entry: gtk::PasswordEntry,
    message: gtk::Label,

    summary: gtk::Box,
    done: gtk::Box,
}

/// Builds controls that send an [`Edit`] when somebody uses them.
struct Maker {
    sender: Sender<Input>,
    quiet: Rc<Cell<bool>>,
}

impl Maker {
    fn button(&self, button: &gtk::Button, message: impl Fn() -> Input + 'static) {
        let sender = self.sender.clone();
        button.connect_clicked(move |_| sender.emit(message()));
    }

    fn switch(&self, edit: fn(bool) -> Edit) -> gtk::Switch {
        let switch = gtk::Switch::new();
        let (sender, quiet) = (self.sender.clone(), self.quiet.clone());
        switch.connect_active_notify(move |s| {
            if !quiet.get() {
                sender.emit(Input::Edit(edit(s.is_active())));
            }
        });
        switch
    }

    fn drop_down(
        &self,
        names: &[&str],
        edit: impl Fn(usize) -> Option<Edit> + 'static,
    ) -> gtk::DropDown {
        let drop = gtk::DropDown::from_strings(names);
        let (sender, quiet) = (self.sender.clone(), self.quiet.clone());
        drop.connect_selected_notify(move |d| {
            if !quiet.get()
                && let Some(edit) = edit(d.selected() as usize)
            {
                sender.emit(Input::Edit(edit));
            }
        });
        drop
    }

    /// A long list: typing in it narrows it down.
    fn choice(&self, items: Vec<(String, String)>, edit: fn(String) -> Edit) -> Choice {
        let codes = Rc::new(RefCell::new(Vec::new()));
        let behind = codes.clone();
        let drop = self.drop_down(&[], move |i| behind.borrow().get(i).cloned().map(edit));
        drop.set_enable_search(true);
        drop.set_search_match_mode(gtk::StringFilterMatchMode::Substring);
        let choice = Choice { drop, codes };
        choice.fill(items);
        choice
    }
}

fn control_row(title: &str, detail: &str, control: &impl IsA<gtk::Widget>) -> kit::Row {
    let row = kit::row("", title, detail);
    control.as_ref().set_valign(gtk::Align::Center);
    row.append(control);
    row
}

fn card(rows: &[&kit::Row]) -> gtk::Box {
    let list = kit::list();
    for row in rows {
        list.append((*row).as_ref());
    }
    list
}

/// A page scrolls by itself, so the way on stays where it is.
fn page(blocks: &[&gtk::Widget]) -> gtk::ScrolledWindow {
    let column = gtk::Box::new(gtk::Orientation::Vertical, kit::GAP);
    for block in blocks {
        column.append(*block);
    }
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&column)
        .build()
}

fn small_button(label: &str) -> gtk::Button {
    let button = gtk::Button::with_label(label);
    button.add_css_class("ok-button-surface");
    button
}

/// A theme in its own colours: its name, its palette, and a check when in use.
fn theme_card(theme: Themes) -> (gtk::Button, gtk::Image) {
    let ground = gtk::DrawingArea::new();
    ground.set_hexpand(true);
    ground.set_height_request(56);
    ground.set_can_target(false);

    let name = gtk::Label::new(Some(theme.label()));
    name.add_css_class("label-small");
    name.set_wrap(true);
    name.set_lines(2);
    name.set_ellipsize(EllipsizeMode::End);
    name.set_justify(gtk::Justification::Center);

    let content = gtk::Box::new(gtk::Orientation::Vertical, 4);
    content.set_valign(gtk::Align::Center);
    content.set_margin_horizontal(8);
    match theme_swatch_colors(&theme) {
        Some(colors) => {
            name.set_markup(&format!(
                "<span foreground=\"{}\">{}</span>",
                colors[1],
                theme.label()
            ));
            let line = gtk::Box::new(gtk::Orientation::Horizontal, 4);
            line.add_css_class("theme-swatches");
            line.set_halign(gtk::Align::Center);
            let dots: [gtk::DrawingArea; 6] = std::array::from_fn(|_| {
                let dot = gtk::DrawingArea::new();
                dot.set_size_request(10, 10);
                line.append(&dot);
                dot
            });
            install_theme_swatches(&colors, &ground, dots.each_ref());
            content.append(&name);
            content.append(&line);
        }
        None => {
            let icon = gtk::Image::from_icon_name(match theme {
                Themes::Wallpaper => "wallpaper-symbolic",
                _ => "palette-symbolic",
            });
            icon.add_css_class("ok-row-icon");
            content.append(&icon);
            content.append(&name);
        }
    }

    let check = gtk::Image::from_icon_name("check-circle-symbolic");
    check.add_css_class("ok-row-check");
    check.set_halign(gtk::Align::End);
    check.set_valign(gtk::Align::Start);
    check.set_margin_all(4);
    check.set_visible(false);

    let overlay = gtk::Overlay::new();
    overlay.set_child(Some(&ground));
    overlay.add_overlay(&content);
    overlay.set_measure_overlay(&content, true);
    overlay.add_overlay(&check);

    let button = gtk::Button::new();
    button.set_css_classes(&["theme-bundle-card"]);
    button.set_child(Some(&overlay));
    mshell_common::a11y::name(&button, theme.label());
    (button, check)
}

/// The layouts on offer. One the list doesn't know (`us,tr`) stands first, so
/// that it can be kept.
fn layout_items(layouts: &[Layout], now: &Choices) -> Vec<(String, String)> {
    let c = &now.compositor;
    let own = (!layouts.iter().any(|l| l.code == c.layout)).then(|| {
        (
            c.layout.clone(),
            super::xkb::describe(layouts, &c.layout, &c.variant),
        )
    });
    own.into_iter()
        .chain(layouts.iter().map(|l| (l.code.clone(), l.name.clone())))
        .collect()
}

/// The variants of the layout in `now`, the plain one first.
fn variant_items(layouts: &[Layout], now: &Choices) -> Vec<(String, String)> {
    let c = &now.compositor;
    let known = layouts
        .iter()
        .find(|l| l.code == c.layout)
        .map(|l| l.variants.as_slice())
        .unwrap_or_default();
    let mut items = vec![(String::new(), "Standard".to_string())];
    items.extend(known.iter().cloned());
    if !items.iter().any(|(code, _)| *code == c.variant) {
        items.push((c.variant.clone(), c.variant.clone()));
    }
    items
}

fn option_items(now: &Choices) -> Vec<(String, String)> {
    let mut items: Vec<(String, String)> = KEY_OPTIONS
        .iter()
        .map(|(code, name)| (code.to_string(), name.to_string()))
        .collect();
    let options = &now.compositor.options;
    if !items.iter().any(|(code, _)| code == options) {
        items.push((options.clone(), options.clone()));
    }
    items
}

/// The profiles to start from: the one in use, then the two that come along.
fn profile_items(current: &str) -> Vec<(String, String, &'static str)> {
    let mut items = Vec::new();
    if !current.is_empty() {
        items.push((
            current.to_string(),
            format!("Keep “{current}”"),
            "Your setup as it is now",
        ));
    }
    for (code, title, detail) in [
        (
            "margo",
            "margo",
            "Full bar, every menu, colors from the wallpaper",
        ),
        ("default", "Minimal", "One bar with the essentials"),
    ] {
        if code != current {
            items.push((code.to_string(), title.to_string(), detail));
        }
    }
    items
}

impl View {
    pub(crate) fn new(
        root: &gtk::Box,
        sender: &Sender<Input>,
        hw: &HwInfo,
        layouts: &[Layout],
        before: &Choices,
        now: &Choices,
    ) -> Self {
        let make = Maker {
            sender: sender.clone(),
            // Quiet until the first `show`: a drop-down that gets its list reports
            // the first line as picked.
            quiet: Rc::new(Cell::new(true)),
        };
        let stack = gtk::Stack::new();
        stack.set_vexpand(true);
        stack.set_transition_type(gtk::StackTransitionType::SlideLeftRight);
        stack.set_transition_duration(mshell_common::motion::MEDIUM_MS);

        // ── Start ──
        let list = kit::list();
        let profiles: Vec<_> = profile_items(&before.profile)
            .into_iter()
            .map(|(code, title, detail)| {
                let row = kit::row("", &title, detail);
                let button = kit::row_button(&row);
                let picked = code.clone();
                make.button(&button, move || Input::Edit(Edit::Profile(picked.clone())));
                list.append(&button);
                (code, button, row)
            })
            .collect();
        let section = kit::section("Start from");
        stack.add_named(
            &page(&[section.upcast_ref(), list.upcast_ref()]),
            Some(Page::Start.token()),
        );

        // ── Look ──
        let grid = gtk::Grid::new();
        grid.set_column_homogeneous(true);
        grid.set_row_spacing(kit::TILE_GAP as u32);
        grid.set_column_spacing(kit::TILE_GAP as u32);
        let themes: Vec<_> = Themes::all()
            .iter()
            .zip(0..)
            .map(|(theme, i)| {
                let theme = *theme;
                let (button, check) = theme_card(theme);
                make.button(&button, move || Input::Edit(Edit::Theme(theme)));
                grid.attach(&button, i % THEMES_PER_LINE, i / THEMES_PER_LINE, 1, 1);
                (theme, button, check)
            })
            .collect();
        let dark = make.switch(|on| {
            Edit::Mode(if on {
                MatugenMode::Dark
            } else {
                MatugenMode::Light
            })
        });
        let sizes: Vec<String> = TEXT_SIZES
            .iter()
            .map(|s| format!("{:.0}%", s * 100.0))
            .collect();
        let sizes: Vec<&str> = sizes.iter().map(String::as_str).collect();
        let text_size = make.drop_down(&sizes, |i| TEXT_SIZES.get(i).copied().map(Edit::TextSize));
        let bar = make.drop_down(&["Top", "Bottom"], |i| Some(Edit::BarAtBottom(i == 1)));
        let clock = make.switch(Edit::Clock24h);
        let browse = small_button("Choose…");
        make.button(&browse, || Input::ChooseWallpapers);
        let wallpapers = control_row("Wallpapers", "", &browse);
        wallpapers.detail.set_ellipsize(EllipsizeMode::Middle);
        let desk = card(&[
            &control_row("Dark colors", "", &dark),
            &control_row("Text size", "", &text_size),
            &control_row("Bar", "Moves when you finish", &bar),
            &control_row("24-hour clock", "", &clock),
            &wallpapers,
        ]);
        stack.add_named(
            &page(&[
                kit::section("Theme").upcast_ref(),
                grid.upcast_ref(),
                kit::section("Desktop").upcast_ref(),
                desk.upcast_ref(),
            ]),
            Some(Page::Look.token()),
        );

        // ── Keyboard and touchpad ──
        let layout = make.choice(layout_items(layouts, now), Edit::Layout);
        let variant = make.choice(variant_items(layouts, now), Edit::Variant);
        let options = make.choice(option_items(now), Edit::KeyOptions);
        options.drop.set_enable_search(false);
        let trial = gtk::Entry::new();
        trial.set_placeholder_text(Some("Type here"));
        let keys = card(&[
            &control_row("Layout", "", &layout.drop),
            &control_row("Variant", "", &variant.drop),
            &control_row("Special keys", "", &options.drop),
            &control_row("Try it", "", &trial),
        ]);
        let tap = make.switch(Edit::TapToClick);
        let natural = make.switch(Edit::NaturalScroll);
        let typing = make.switch(Edit::OffWhileTyping);
        let pad_section = kit::section("Touchpad");
        let pad = card(&[
            &control_row("Tap to click", "", &tap),
            &control_row(
                "Natural scrolling",
                "The page follows the fingers",
                &natural,
            ),
            &control_row("Off while typing", "", &typing),
        ]);
        pad_section.set_visible(hw.has_touchpad);
        pad.set_visible(hw.has_touchpad);
        stack.add_named(
            &page(&[
                kit::section("Keyboard").upcast_ref(),
                keys.upcast_ref(),
                pad_section.upcast_ref(),
                pad.upcast_ref(),
            ]),
            Some(Page::Keyboard.token()),
        );

        // ── Screen and power ──
        let night = make.switch(Edit::NightLight);
        let arrange_button = small_button("Arrange");
        make.button(&arrange_button, || Input::ArrangeMonitors);
        let arrange = control_row("Place the monitors", "", &arrange_button);
        arrange.set_visible(hw.monitor_count > 1);
        let screen = card(&[
            &control_row("Night light", "Warmer colors after sunset", &night),
            &arrange,
        ]);
        let tiles = gtk::Box::new(gtk::Orientation::Horizontal, kit::TILE_GAP);
        tiles.set_homogeneous(true);
        let power: Vec<_> = Power::ALL
            .into_iter()
            .map(|power| {
                let icon = match power {
                    Power::Automatic => "view-refresh-symbolic",
                    Power::Balanced => "power-profile-balanced-symbolic",
                    Power::Saver => "power-profile-power-saver-symbolic",
                };
                let tile = kit::tile(icon, power.label());
                make.button(&tile, move || Input::Edit(Edit::Power(power)));
                tiles.append(&tile);
                (power, tile)
            })
            .collect();
        let power_section = kit::section("Power");
        power_section.set_visible(hw.has_battery);
        tiles.set_visible(hw.has_battery);
        stack.add_named(
            &page(&[
                kit::section("Screen").upcast_ref(),
                screen.upcast_ref(),
                power_section.upcast_ref(),
                tiles.upcast_ref(),
            ]),
            Some(Page::Screen.token()),
        );

        // ── Wi-Fi ──
        let networks = kit::list();
        let password_entry = gtk::PasswordEntry::new();
        password_entry.set_show_peek_icon(true);
        password_entry.set_width_request(220);
        let connect = small_button("Connect");
        let entry = password_entry.clone();
        make.button(&connect, move || Input::Connect(entry.text().to_string()));
        let to = sender.clone();
        password_entry.connect_activate(move |e| to.emit(Input::Connect(e.text().to_string())));
        let password_row = control_row("", "Empty uses the saved password", &password_entry);
        connect.set_valign(gtk::Align::Center);
        password_row.append(&connect);
        let password = card(&[&password_row]);
        let message = kit::note("");
        kit::hide_when_empty(&message);
        stack.add_named(
            &page(&[
                message.upcast_ref(),
                password.upcast_ref(),
                kit::section("Networks").upcast_ref(),
                networks.upcast_ref(),
            ]),
            Some(Page::Wifi.token()),
        );

        // ── Summary, and done ──
        let summary = gtk::Box::new(gtk::Orientation::Vertical, kit::GAP);
        stack.add_named(&page(&[summary.upcast_ref()]), Some(Page::Summary.token()));
        let done = gtk::Box::new(gtk::Orientation::Vertical, kit::GAP);
        stack.add_named(&page(&[done.upcast_ref()]), Some(DONE));

        // ── Header and footer ──
        let header = kit::Header::init(());
        make.button(&header.refresh, || Input::Rescan);
        let nav = |label: &str, class: &str| {
            let button = gtk::Button::with_label(label);
            button.set_css_classes(&[class, "wizard-button"]);
            button
        };
        let cancel = nav("Cancel", "ok-button-surface");
        let back = nav("Back", "ok-button-surface");
        let next = nav("Next", "ok-button-primary");
        make.button(&cancel, || Input::Cancel);
        make.button(&back, || Input::Back);
        make.button(&next, || Input::Next);
        mshell_common::autofocus::mark(&next);
        let between = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        between.set_hexpand(true);
        let footer = gtk::Box::new(gtk::Orientation::Horizontal, kit::TILE_GAP);
        footer.append(&cancel);
        footer.append(&between);
        footer.append(&back);
        footer.append(&next);

        root.append(header.as_ref());
        root.append(&stack);
        root.append(&footer);

        Self {
            sender: make.sender,
            quiet: make.quiet,
            header,
            stack,
            cancel,
            back,
            next,
            profiles,
            themes,
            dark,
            text_size,
            bar,
            clock,
            wallpapers,
            layout,
            variant,
            variants_of: RefCell::new(None),
            options,
            tap,
            natural,
            typing,
            arrange,
            night,
            power,
            networks,
            password,
            password_row,
            password_entry,
            message,
            summary,
            done,
        }
    }

    pub(crate) fn show(&self, s: &Shown) {
        self.quiet.set(true);
        self.show_frame(s);
        self.show_choices(s);
        self.show_wifi(s);
        if s.finished {
            self.show_done();
        } else {
            self.show_summary(s);
        }
        self.quiet.set(false);
    }

    fn show_frame(&self, s: &Shown) {
        let (title, icon) = if s.finished {
            ("All set", Page::Summary.icon())
        } else {
            (s.page.title(s.hw), s.page.icon())
        };
        let connected = s.networks.iter().find(|n| n.active);
        let status = match s.page {
            _ if s.finished => "Settings has all of this and more".to_string(),
            Page::Start => "A few choices, all of them open to change later".to_string(),
            Page::Look | Page::Keyboard | Page::Screen => {
                "Works at once, Cancel takes it back".to_string()
            }
            Page::Wifi => connected.map_or("Not connected".to_string(), |n| {
                format!("Connected to {}", n.ssid)
            }),
            Page::Summary => match s.changes.len() {
                0 => "No changes".to_string(),
                1 => "1 change".to_string(),
                n => format!("{n} changes"),
            },
        };
        let (step, of) = s.step;
        self.header.icon.set_icon_name(Some(icon));
        self.header.title.set_label(title);
        self.header.status.set_label(&status);
        self.header.badge.set_label(&if s.finished {
            String::new()
        } else {
            format!("{step} of {of}")
        });
        self.header
            .refresh
            .set_visible(s.page == Page::Wifi && !s.finished);
        self.stack
            .set_visible_child_name(if s.finished { DONE } else { s.page.token() });

        self.cancel.set_visible(!s.finished);
        self.back.set_visible(!s.finished && step > 1);
        self.next.set_label(match s.page {
            _ if s.finished => "Close",
            Page::Summary => "Finish",
            _ => "Next",
        });
    }

    fn show_choices(&self, s: &Shown) {
        let now = s.now;
        for (code, button, row) in &self.profiles {
            kit::mark_active(button, row, *code == now.profile);
        }
        for (theme, button, check) in &self.themes {
            let active = *theme == now.theme;
            button.set_class_active("active", active);
            check.set_visible(active);
        }
        self.dark.set_active(now.mode == MatugenMode::Dark);
        // A size of its own, set in Settings, has no line here.
        let size = TEXT_SIZES
            .iter()
            .position(|v| (v - now.font_scale).abs() < 0.001);
        self.text_size
            .set_selected(size.map_or(gtk::INVALID_LIST_POSITION, |i| i as u32));
        self.bar.set_selected(u32::from(now.bar_at_bottom));
        self.clock.set_active(now.clock_24h);
        self.wallpapers.detail.set_label(&now.wallpaper_dir);

        let c = &now.compositor;
        if self.variants_of.borrow().as_deref() != Some(c.layout.as_str()) {
            let items = variant_items(s.layouts, now);
            self.variant.drop.set_sensitive(items.len() > 1);
            self.variant.fill(items);
            *self.variants_of.borrow_mut() = Some(c.layout.clone());
        }
        self.layout.select(&c.layout);
        self.variant.select(&c.variant);
        self.options.select(&c.options);
        self.tap.set_active(c.tap_to_click);
        self.natural.set_active(c.natural_scroll);
        self.typing.set_active(c.disable_while_typing);
        self.night.set_active(c.twilight);
        self.arrange.detail.set_label(s.arranged);
        for (power, tile) in &self.power {
            tile.set_class_active("selected", now.power == Some(*power));
        }
    }

    fn show_wifi(&self, s: &Shown) {
        let (text, failed) = s.message.unwrap_or_default();
        self.message.set_label(text);
        self.message.set_class_active("danger", failed);

        let asked = s.picked.unwrap_or_default();
        if self.password_row.title.label() != asked {
            self.password_row.title.set_label(asked);
            self.password_entry.set_text("");
        }
        self.password.set_visible(!asked.is_empty());

        kit::clear(&self.networks);
        if s.networks.is_empty() {
            self.networks
                .append(&kit::note("No networks found. Refresh looks again."));
        }
        for network in s.networks.iter().take(NETWORKS) {
            let detail = if network.secured {
                format!("{}%", network.signal)
            } else {
                format!("{}%, open", network.signal)
            };
            let row = kit::row(wifi_signal_icon(network.signal), &network.ssid, &detail);
            let button = kit::row_button(&row);
            kit::mark_active(&button, &row, network.active);
            let (sender, ssid) = (self.sender.clone(), network.ssid.clone());
            button.connect_clicked(move |_| sender.emit(Input::PickNetwork(ssid.clone())));
            self.networks.append(&button);
        }
    }

    fn show_summary(&self, s: &Shown) {
        kit::clear(&self.summary);
        if s.changes.is_empty() {
            self.summary.append(&kit::note(
                "Nothing is changed. Finish leaves everything as it is.",
            ));
            return;
        }
        let list = kit::list();
        for change in s.changes {
            let detail = if change.from.is_empty() {
                change.to.clone()
            } else {
                format!("{} → {}", change.from, change.to)
            };
            let row = kit::row(change.page.icon(), change.name, &detail);
            row.detail.set_ellipsize(EllipsizeMode::Middle);
            let button = kit::row_button(&row);
            let (sender, page) = (self.sender.clone(), change.page);
            button.connect_clicked(move |_| sender.emit(Input::Go(page)));
            list.append(&button);
        }
        self.summary.append(&list);
    }

    fn show_done(&self) {
        kit::clear(&self.done);
        let list = kit::list();
        for (what, command) in SHORTCUTS {
            let Some(keys) = crate::keybinds::keys_of(command) else {
                continue;
            };
            let chip = gtk::Label::new(Some(&keys));
            chip.set_css_classes(&["keybind-chip", "keybind-mod", "mod-super"]);
            list.append(control_row(what, "", &chip).as_ref());
        }
        if list.first_child().is_some() {
            self.done.append(&kit::section("Keys to start with"));
            self.done.append(&list);
        }
    }

    /// Put the keys into the password field that was just opened.
    pub(crate) fn ask_password(&self) {
        self.password_entry.grab_focus();
    }
}
