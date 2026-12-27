//! Settings -> Guide -> Components: every shared part of the shell in every
//! state, painted by the live theme.
//!
//! A part that only shows its hover, focus or disabled look in passing is a
//! part nobody checks. Here they stand still, side by side, and each text
//! role carries its measured contrast, so a palette or a stylesheet change
//! can be judged in one look (DESIGN.md §16, §18, §21). The samples are
//! inert: nothing here does anything.
//!
//! A new class in `03-primitives` must be added here; a test sees to it.

use mshell_common::css_vars::CssVars;
use mshell_matugen::contrast::{MIN_TEXT, contrast};
use relm4::gtk;
use relm4::gtk::prelude::*;

/// One button kind: its name, its classes and when to reach for it.
struct Kind {
    name: &'static str,
    classes: &'static [&'static str],
    icon: Option<&'static str>,
    selected: Selected,
    usage: &'static str,
}

/// How a kind shows that it is the chosen one.
#[derive(Clone, Copy, PartialEq)]
enum Selected {
    Never,
    Class,
    Checked,
}

const KINDS: &[Kind] = &[
    Kind {
        name: "Primary",
        classes: &["ok-button-primary"],
        icon: None,
        selected: Selected::Never,
        usage: "The one thing this surface is for. At most one.",
    },
    Kind {
        name: "Secondary",
        classes: &["ok-button-surface"],
        icon: None,
        selected: Selected::Class,
        usage: "Every other action. Selected: a tint and a line, never the accent.",
    },
    Kind {
        name: "Tile",
        classes: &["ok-button-surface", "ok-tile"],
        icon: None,
        selected: Selected::Class,
        usage: "One of a few equal choices side by side: a profile, a mode.",
    },
    Kind {
        name: "Danger",
        classes: &["ok-button-error"],
        icon: None,
        selected: Selected::Never,
        usage: "Deletes, forgets or resets.",
    },
    Kind {
        name: "Ghost",
        classes: &["ok-button-flat"],
        icon: None,
        selected: Selected::Checked,
        usage: "Tools in a header or a row. No fill until hovered.",
    },
    Kind {
        name: "Small",
        classes: &["ok-button-surface", "ok-button-small"],
        icon: None,
        selected: Selected::Never,
        usage: "An action inside a list row.",
    },
    Kind {
        name: "Icon",
        classes: &["ok-icon-button"],
        icon: Some("document-edit-symbolic"),
        selected: Selected::Never,
        usage: "A tool with no words. Needs an accessible name.",
    },
];

const STATES: &[(&str, gtk::StateFlags)] = &[
    ("Rest", gtk::StateFlags::NORMAL),
    ("Hover", gtk::StateFlags::PRELIGHT),
    (
        "Pressed",
        gtk::StateFlags::PRELIGHT.union(gtk::StateFlags::ACTIVE),
    ),
    ("Focus", FOCUS),
];

const FOCUS: gtk::StateFlags = gtk::StateFlags::FOCUSED.union(gtk::StateFlags::FOCUS_VISIBLE);

/// A text role: the class that paints it here, the token it reads, and the
/// token that takes its place on a raised card (`@include raised`).
const ROLES: &[(&str, &str, &str, &str)] = &[
    ("Text", "gallery-on-surface", "--on-surface", "--on-surface"),
    ("Muted", "dim-label", "--text-muted", "--text-muted-raised"),
    ("Accent", "gallery-primary", "--primary", "--primary"),
    (
        "Error",
        "gallery-error",
        "--error-text",
        "--error-text-raised",
    ),
    ("Warning", "gallery-warning", "--warning", "--warning"),
    ("Success", "gallery-success", "--success", "--success"),
];

const RAISED: &str = "--surface-container-high";

const TIERS: &[(&str, &str, &str)] = &[
    ("Page", "gallery-page", "--surface"),
    ("Card", "gallery-card", "--surface-container"),
    ("Raised", "gallery-raised", RAISED),
];

/// The steps of `01-tokens/_tones.scss`; `wash()` puts text on the second list.
const TONES: &[&str] = &[
    "tint", "hover", "press", "selected", "line", "strong", "veil",
];
const WASHES: &[&str] = &["hover", "press", "selected"];

const RADII: &[&str] = &["xs", "sm", "md", "lg", "xl", "pill"];

pub fn build() -> gtk::Widget {
    let page = gtk::Box::new(gtk::Orientation::Vertical, 12);
    page.set_margin_top(8);
    page.set_margin_start(4);
    page.set_margin_end(4);

    section(&page, "Buttons", &buttons());
    section(&page, "Split button", &split());
    section(&page, "Tones", &tones());
    section(&page, "Fields", &fields());
    section(&page, "Views", &segmented());
    section(&page, "Rows", &rows());
    section(&page, "Menu", &menu());
    section(&page, "Text", &text());
    section(&page, "Corners", &corners());

    // Scrolls sideways too: the state table is wide, and a stack is as wide
    // as its widest tab, so it would push the other tabs out of the window.
    gtk::ScrolledWindow::builder()
        .vexpand(true)
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .child(&page)
        .build()
        .upcast()
}

fn section(page: &gtk::Box, title: &str, body: &impl IsA<gtk::Widget>) {
    page.append(&label(title, "label-large-bold"));
    page.append(body);
}

fn label(text: &str, class: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(text));
    l.add_css_class(class);
    l.set_xalign(0.0);
    l
}

fn card_grid() -> gtk::Grid {
    let grid = gtk::Grid::builder()
        .column_spacing(12)
        .row_spacing(10)
        .build();
    grid.add_css_class("gallery-card");
    grid
}

/// Out of reach of the pointer and of Tab, and held in `state`. GTK clears
/// hover and press when a widget leaves the screen, hence on every map.
fn hold(w: &impl IsA<gtk::Widget>, state: gtk::StateFlags) {
    w.set_can_target(false);
    w.set_can_focus(false);
    w.set_halign(gtk::Align::Start);
    w.set_valign(gtk::Align::Center);
    w.connect_map(move |w| w.set_state_flags(state, false));
}

fn sample(kind: &Kind) -> gtk::Button {
    let b = match kind.icon {
        Some(icon) => gtk::Button::from_icon_name(icon),
        None => gtk::Button::with_label(kind.name),
    };
    b.set_css_classes(kind.classes);
    mshell_common::a11y::name(&b, kind.name);
    b
}

fn buttons() -> gtk::Grid {
    let grid = card_grid();
    let disabled = STATES.len() as i32 + 2;
    for (col, (state, _)) in STATES.iter().enumerate() {
        grid.attach(&label(state, "dim-label"), col as i32 + 1, 0, 1, 1);
    }
    grid.attach(&label("Selected", "dim-label"), disabled - 1, 0, 1, 1);
    grid.attach(&label("Disabled", "dim-label"), disabled, 0, 1, 1);

    for (i, kind) in KINDS.iter().enumerate() {
        let row = i as i32 + 1;
        let about = gtk::Box::new(gtk::Orientation::Vertical, 0);
        about.set_hexpand(true);
        about.append(&label(kind.name, "label-medium-bold"));
        let usage = label(kind.usage, "label-small");
        usage.add_css_class("dim-label");
        usage.set_wrap(true);
        usage.set_width_chars(24);
        about.append(&usage);
        grid.attach(&about, 0, row, 1, 1);

        for (col, (_, state)) in STATES.iter().enumerate() {
            let b = sample(kind);
            hold(&b, *state);
            grid.attach(&b, col as i32 + 1, row, 1, 1);
        }
        if kind.selected != Selected::Never {
            let b = sample(kind);
            if kind.selected == Selected::Class {
                b.add_css_class("selected");
                hold(&b, gtk::StateFlags::NORMAL);
            } else {
                hold(&b, gtk::StateFlags::CHECKED);
            }
            grid.attach(&b, disabled - 1, row, 1, 1);
        }
        let b = sample(kind);
        hold(&b, gtk::StateFlags::NORMAL);
        b.set_sensitive(false);
        grid.attach(&b, disabled, row, 1, 1);
    }
    grid
}

/// The same four fields at rest, focused and disabled.
fn fields() -> gtk::Grid {
    let grid = card_grid();
    for (col, name) in ["Entry", "Number", "List", "Switch", "On"]
        .iter()
        .enumerate()
    {
        grid.attach(&label(name, "dim-label"), col as i32 + 1, 0, 1, 1);
    }
    for (i, state) in ["Rest", "Focus", "Disabled"].iter().enumerate() {
        let row = i as i32 + 1;
        let name = label(state, "dim-label");
        name.set_hexpand(true);
        grid.attach(&name, 0, row, 1, 1);

        let entry = gtk::Entry::builder().text("Text").width_chars(12).build();
        let spin = gtk::SpinButton::with_range(0.0, 100.0, 1.0);
        spin.set_value(42.0);
        let list = gtk::DropDown::from_strings(&["One", "Two"]);
        let off = gtk::Switch::new();
        let on = gtk::Switch::builder().active(true).build();
        let fields: [gtk::Widget; 5] = [
            entry.upcast(),
            spin.upcast(),
            list.upcast(),
            off.upcast(),
            on.upcast(),
        ];
        for (col, w) in fields.iter().enumerate() {
            hold(w, gtk::StateFlags::NORMAL);
            match *state {
                "Focus" => {
                    // A field's ring follows the node that has the focus: the
                    // text inside, the button of a list, the switch itself.
                    let inner = if w.is::<gtk::Switch>() {
                        w.clone()
                    } else {
                        w.first_child().unwrap_or_else(|| w.clone())
                    };
                    w.connect_map(|w| w.set_state_flags(gtk::StateFlags::FOCUS_WITHIN, false));
                    inner.connect_map(|w| w.set_state_flags(FOCUS, false));
                }
                "Disabled" => w.set_sensitive(false),
                _ => {}
            }
            grid.attach(w, col as i32 + 1, row, 1, 1);
        }
    }
    grid
}

fn segmented() -> gtk::Box {
    let track = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    track.add_css_class("ok-segmented");
    track.set_halign(gtk::Align::Start);
    for (name, active, state) in [
        ("Active", true, gtk::StateFlags::NORMAL),
        ("Rest", false, gtk::StateFlags::NORMAL),
        ("Hover", false, gtk::StateFlags::PRELIGHT),
        ("Focus", false, FOCUS),
    ] {
        let b = gtk::Button::with_label(name);
        b.set_css_classes(if active {
            &["ok-segment", "active"]
        } else {
            &["ok-segment"]
        });
        hold(&b, state);
        track.append(&b);
    }
    let card = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    card.add_css_class("gallery-card");
    card.append(&track);
    card
}

/// The rows of a settings page (`crate::row`), then the denser card of a menu.
fn rows() -> gtk::Box {
    let switch = |on| {
        let switch = gtk::Switch::builder().active(on).build();
        hold(&switch, gtk::StateFlags::NORMAL);
        switch
    };
    let settings = crate::row::card();
    settings.append(&crate::row::with("A title alone", "", &switch(false)));
    settings.append(&crate::row::with(
        "A title with a line below",
        "What the setting changes.",
        &switch(true),
    ));
    let item = crate::row::item("folder-symbolic", "A thing", "Its status");
    let remove = gtk::Button::from_icon_name("user-trash-symbolic");
    remove.add_css_class("ok-icon-button");
    mshell_common::a11y::name(&remove, "Remove");
    hold(&remove, gtk::StateFlags::NORMAL);
    item.append(&remove);
    settings.append(&*item);
    settings.append(&crate::row::empty("A line that is only text."));

    let menu = gtk::Box::new(gtk::Orientation::Vertical, 0);
    menu.set_css_classes(&["ok-boxed-list", "compact"]);
    let progress = gtk::ProgressBar::builder().fraction(0.6).build();
    progress.add_css_class("ok-progress-bar");
    progress.set_valign(gtk::Align::Center);
    progress.set_hexpand(true);
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 20);
    row.append(&label("A row in a menu", "label-medium-bold"));
    row.append(&progress);
    menu.append(&row);

    let both = gtk::Box::new(gtk::Orientation::Vertical, 12);
    both.append(&settings);
    both.append(&menu);
    both
}

/// The parts of a menu (mshell-frame `menus/kit.rs`), in the order they have in
/// every one of them.
fn menu() -> gtk::Box {
    let line = |spacing| gtk::Box::new(gtk::Orientation::Horizontal, spacing);
    let words = |title: (&str, &str), below: (&str, &str)| {
        let b = gtk::Box::new(gtk::Orientation::Vertical, 0);
        b.set_hexpand(true);
        b.set_valign(gtk::Align::Center);
        b.append(&label(title.0, title.1));
        b.append(&label(below.0, below.1));
        b
    };
    let image = |name: &str, class: &str| {
        let i = gtk::Image::from_icon_name(name);
        i.add_css_class(class);
        i.set_valign(gtk::Align::Center);
        i
    };
    let tool = |icon: &str, name: &str, class: &str| {
        let b = gtk::Button::from_icon_name(icon);
        b.add_css_class(class);
        mshell_common::a11y::name(&b, name);
        hold(&b, gtk::StateFlags::NORMAL);
        b
    };

    let panel = gtk::Box::new(gtk::Orientation::Vertical, 12);
    panel.add_css_class("gallery-page");

    let header = line(12);
    header.add_css_class("panel-header");
    header.append(&image("network-wireless-symbolic", "panel-header-icon"));
    header.append(&words(
        ("The menu's name", "panel-title"),
        ("What it is about right now", "panel-status"),
    ));
    for (text, tone) in [
        ("Off", ""),
        ("Online", "on"),
        ("Old", "warn"),
        ("Failed", "danger"),
    ] {
        let badge = label(text, "ok-badge");
        if !tone.is_empty() {
            badge.add_css_class(tone);
        }
        badge.set_valign(gtk::Align::Center);
        header.append(&badge);
    }
    header.append(&tool(
        "view-refresh-symbolic",
        "Refresh",
        "panel-action-btn",
    ));
    panel.append(&header);

    panel.append(&label("A section", "ok-section"));
    let list = gtk::Box::new(gtk::Orientation::Vertical, 0);
    list.set_css_classes(&["ok-boxed-list", "compact"]);
    for (name, active) in [("The one in use", true), ("Another", false)] {
        let row = line(12);
        row.append(&image("folder-symbolic", "ok-row-icon"));
        row.append(&words(
            (name, "ok-row-title"),
            ("What it is", "ok-row-detail"),
        ));
        row.append(&label("Value", "ok-row-value"));
        if active {
            row.append(&image("object-select-symbolic", "ok-row-check"));
        }
        let button = gtk::Button::builder().child(&row).build();
        button.set_can_target(false);
        button.set_can_focus(false);
        if active {
            button.add_css_class("active");
        }
        list.append(&button);
    }
    let split = line(0);
    split.add_css_class("ok-row-split");
    let main = gtk::Button::builder()
        .child(&label(
            "One action, and small ones beside it",
            "ok-row-title",
        ))
        .build();
    main.set_css_classes(&["ok-row-main"]);
    main.set_hexpand(true);
    main.set_can_target(false);
    main.set_can_focus(false);
    split.append(&main);
    split.append(&tool(
        "view-more-horizontal-symbolic",
        "More",
        "ok-icon-button",
    ));
    list.append(&split);
    panel.append(&list);

    let tiles = line(8);
    tiles.set_homogeneous(true);
    for (name, value, on) in [
        ("Morning", "2400 K", false),
        ("Day", "6500 K", true),
        ("Evening", "2300 K", false),
    ] {
        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
        content.set_valign(gtk::Align::Center);
        for (text, class) in [(name, "label-small"), (value, "ok-tile-value")] {
            let l = label(text, class);
            l.set_xalign(0.5);
            content.append(&l);
        }
        let tile = gtk::Button::builder().child(&content).build();
        tile.set_css_classes(&["ok-button-surface", "ok-tile"]);
        if on {
            tile.add_css_class("selected");
        }
        tile.set_can_target(false);
        tile.set_can_focus(false);
        tiles.append(&tile);
    }
    // Where the keys stand in a menu that is walked with them.
    let here = label("Keys", "label-small");
    here.set_xalign(0.5);
    let keys = gtk::Button::builder().child(&here).build();
    keys.set_css_classes(&["ok-button-surface", "ok-tile", "ok-key-cursor"]);
    hold(&keys, gtk::StateFlags::FOCUSED);
    keys.set_halign(gtk::Align::Fill);
    keys.set_valign(gtk::Align::Fill);
    tiles.append(&keys);
    panel.append(&tiles);

    let card = gtk::Box::new(gtk::Orientation::Vertical, 8);
    card.add_css_class("ok-card");
    card.append(&label(
        "A card that is not a list: a graph, a form",
        "ok-row-detail",
    ));
    let level = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 1.0);
    level.set_value(60.0);
    level.set_can_target(false);
    level.set_can_focus(false);
    card.append(&level);
    panel.append(&card);
    panel.append(&label("Nothing here yet, or a line of advice.", "ok-note"));
    panel.append(&label("Enter copy · Esc close", "ok-hint"));
    panel
}

/// One action, and the other ways to do it behind the arrow.
fn split() -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    card.add_css_class("gallery-card");
    for enabled in [true, false] {
        let split = gtk::Box::new(gtk::Orientation::Horizontal, 1);
        split.add_css_class("ok-split");
        let main = gtk::Button::with_label("Usual way");
        main.add_css_class("ok-button-primary");
        let arrow = gtk::MenuButton::new();
        arrow.set_icon_name("pan-down-symbolic");
        mshell_common::a11y::name(&arrow, "Other ways");
        let list = gtk::Box::new(gtk::Orientation::Vertical, 2);
        list.add_css_class("ok-action-list");
        arrow.set_popover(Some(&gtk::Popover::builder().child(&list).build()));
        split.append(&main);
        split.append(&arrow);
        hold(&split, gtk::StateFlags::NORMAL);
        split.set_sensitive(enabled);
        card.append(&split);
    }
    card
}

/// The ladder of `tone()`. The three that hold text show their text.
fn tones() -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    card.add_css_class("gallery-card");
    card.set_homogeneous(true);
    for step in TONES {
        let cell = gtk::Box::new(gtk::Orientation::Vertical, 4);
        let swatch = gtk::Label::new(Some(if WASHES.contains(step) { "Text" } else { "" }));
        swatch.set_css_classes(&["gallery-tone", &format!("gallery-tone-{step}")]);
        cell.append(&swatch);
        let name = label(step, "dim-label");
        name.set_xalign(0.5);
        cell.append(&name);
        card.append(&cell);
    }
    card
}

/// Every text role on every tier it may sit on, with the contrast it has.
fn text() -> gtk::Box {
    let out = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    out.set_homogeneous(true);
    let mut values = Vec::new();
    for (tier, class, under) in TIERS {
        let card = gtk::Box::new(gtk::Orientation::Vertical, 4);
        card.add_css_class(class);
        card.append(&label(tier, "label-medium-bold"));
        for (role, class, token, raised) in ROLES {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            let name = label(role, class);
            name.set_hexpand(true);
            let value = label("", "gallery-value");
            row.append(&name);
            row.append(&value);
            card.append(&row);
            let token = if *under == RAISED { raised } else { token };
            values.push((value, *token, *under));
        }
        out.append(&card);
    }
    // The theme's variables reach a widget once it is on screen. Read them out
    // here: inside a raised card GTK lists only the ones the card overrides.
    out.connect_map(move |out| {
        let vars = CssVars::of_widget(out);
        for (value, text, under) in &values {
            let ratio = measured(&vars, text, under);
            value.set_label(&ratio.map(verdict).unwrap_or_default());
        }
    });
    out
}

fn measured(vars: &CssVars, text: &str, under: &str) -> Option<f64> {
    let colour = |name| vars.raw(name).and_then(|v| vars.resolve(v));
    Some(contrast(colour(text)?, colour(under)?))
}

/// "5.2", or "3.1 low" when it is under the limit (a word, not just a colour).
fn verdict(ratio: f64) -> String {
    if ratio < MIN_TEXT {
        format!("{ratio:.1} low")
    } else {
        format!("{ratio:.1}")
    }
}

fn corners() -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    card.add_css_class("gallery-card");
    for name in RADII {
        let cell = gtk::Box::new(gtk::Orientation::Vertical, 4);
        let shape = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        shape.set_css_classes(&["gallery-shape", &format!("gallery-radius-{name}")]);
        cell.append(&shape);
        let name = label(name, "dim-label");
        name.set_halign(gtk::Align::Center);
        cell.append(&name);
        card.append(&cell);
    }
    card
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Shared classes with nothing of their own to show: a size of a button
    /// that is here already, or the layout of one menu.
    const NOT_SHOWN: &[&str] = &[
        "ok-button-cell",
        "ok-button-large",
        "ok-button-medium",
        "ok-button-medium-thin",
        "ok-button-no-disabled",
        "ok-entry",
    ];

    fn shared_classes() -> BTreeSet<String> {
        let dir = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../mshell-style/scss/03-primitives"
        );
        let mut found = BTreeSet::new();
        for file in std::fs::read_dir(dir).unwrap() {
            let scss = std::fs::read_to_string(file.unwrap().path()).unwrap();
            for line in scss.lines().filter(|l| !l.trim_start().starts_with("//")) {
                for part in line.split(".ok-").skip(1) {
                    let end = part
                        .find(|c: char| !c.is_ascii_lowercase() && c != '-')
                        .unwrap_or(part.len());
                    found.insert(format!("ok-{}", &part[..end]));
                }
            }
        }
        found
    }

    #[test]
    fn every_shared_part_is_in_the_gallery() {
        let here = include_str!("components_tab.rs");
        let gallery = here.split("#[cfg(test)]").next().unwrap();
        let shared = shared_classes();
        assert!(shared.contains("ok-button-primary"), "{shared:?}");
        let missing: Vec<_> = shared
            .iter()
            .filter(|c| !NOT_SHOWN.contains(&c.as_str()))
            .filter(|c| !gallery.contains(&format!("\"{c}\"")))
            .collect();
        assert!(missing.is_empty(), "not in the gallery: {missing:?}");
    }

    #[test]
    fn every_tone_is_in_the_gallery() {
        let scss = include_str!("../../../mshell-style/scss/01-tokens/_tones.scss");
        let steps: Vec<_> = scss
            .lines()
            .filter_map(|l| l.trim().strip_prefix("--tone-")?.split(':').next())
            .collect();
        assert_eq!(steps, TONES);
    }

    #[test]
    fn a_low_contrast_is_said_in_words() {
        assert_eq!(verdict(5.24), "5.2");
        assert_eq!(verdict(2.7), "2.7 low");
    }

    #[test]
    fn contrast_follows_the_theme_variables() {
        let vars = CssVars::parse("--a: #000000;\n--b: var(--c);\n--c: #ffffff;");
        assert_eq!(measured(&vars, "--a", "--b"), Some(21.0));
        assert_eq!(measured(&vars, "--a", "--missing"), None);
    }
}
