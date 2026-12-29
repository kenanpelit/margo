//! Keybind cheatsheet menu — the panel content for
//! `MenuType::Keybinds`. Renders the shortcuts parsed from
//! `config.conf` (see [`crate::keybinds`]) as searchable, grouped
//! rows: a colour-coded key-combo cluster on the left, the
//! description on the right. Re-parsed each time the panel opens.

use crate::keybinds::{self, Keybind, Section};
use crate::menus::kit;
use mshell_config::schema::menu_widgets::MenuWidget;
use relm4::gtk::prelude::{BoxExt, EditableExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

pub(crate) struct KeybindsMenuWidgetModel {
    sections: Vec<Section>,
    content: gtk::Box,
}

#[derive(Debug)]
pub(crate) enum KeybindsMenuWidgetInput {
    /// Filter text changed.
    Search(String),
}

#[derive(Debug)]
pub(crate) enum KeybindsMenuWidgetOutput {}

pub(crate) struct KeybindsMenuWidgetInit {}

#[relm4::component(pub(crate))]
impl Component for KeybindsMenuWidgetModel {
    type CommandOutput = ();
    type Input = KeybindsMenuWidgetInput;
    type Output = KeybindsMenuWidgetOutput;
    type Init = KeybindsMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: kit::GAP,

            #[template]
            kit::Header {
                #[template_child]
                icon { set_icon_name: Some("input-keyboard-symbolic") },
                #[template_child]
                title { set_label: MenuWidget::Keybinds.display_name() },
            },

            #[name = "search_entry"]
            gtk::SearchEntry {
                set_css_classes: &["menu-search", mshell_common::autofocus::CLASS],
                set_placeholder_text: Some("Filter shortcuts…"),
                connect_changed[sender] => move |e| {
                    sender.input(KeybindsMenuWidgetInput::Search(e.text().to_string()));
                },
            },

            // The list is appended directly to the menu's own
            // ScrolledWindow (see `MenuModel`), which clamps the
            // viewport at `keybinds_menu.maximum_height` and scrolls.
            // An inner ScrolledWindow here would pin a constant
            // natural height (so the outer `propagate_natural_height`
            // never saw the real list size — the height setting did
            // nothing) and would also swallow scroll-wheel events.
            #[local_ref]
            content -> gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: kit::GAP,
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let content = gtk::Box::new(gtk::Orientation::Vertical, kit::GAP);
        let sections = keybinds::load_sections();

        let model = KeybindsMenuWidgetModel {
            sections,
            content: content.clone(),
        };
        let widgets = view_output!();

        rebuild(&model.content, &model.sections, "");

        // The filter is focused on open by the frame
        // (`mshell_common::autofocus`) — not on `map`, which also fires when
        // the frame remaps for another menu and would steal its focus.

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            KeybindsMenuWidgetInput::Search(term) => {
                rebuild(&self.content, &self.sections, &term);
            }
        }
    }
}

/// (Re)build the grouped list, keeping only binds matching `filter`.
fn rebuild(container: &gtk::Box, sections: &[Section], filter: &str) {
    kit::clear(container);
    let needle = filter.trim().to_ascii_lowercase();
    let mut any = false;

    for section in sections {
        let matches: Vec<&Keybind> = section
            .binds
            .iter()
            .filter(|b| matches_filter(b, &needle))
            .collect();
        if matches.is_empty() {
            continue;
        }
        any = true;

        container.append(&kit::section(section.title));
        let list = kit::list();
        for kb in matches {
            list.append(&make_row(kb));
        }
        container.append(&list);
    }

    if !any {
        container.append(&kit::note(if needle.is_empty() {
            "No shortcuts found in config.conf."
        } else {
            "No matching shortcuts."
        }));
    }
}

fn matches_filter(b: &Keybind, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    b.desc.to_ascii_lowercase().contains(needle)
        || b.search.contains(needle)
        || b.key.to_ascii_lowercase().contains(needle)
        || b.mods
            .iter()
            .any(|m| m.to_ascii_lowercase().contains(needle))
}

/// One shortcut row: what it does, then its keys.
fn make_row(kb: &Keybind) -> gtk::Box {
    let row = kit::row("", &kb.desc, "");
    row.title.set_tooltip_text(Some(&kb.desc));

    let combo = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    combo.set_valign(gtk::Align::Center);
    for m in &kb.mods {
        combo.append(&mod_chip(m));
    }
    if !kb.key.is_empty() {
        combo.append(&key_chip(&kb.key));
    }
    row.append(&combo);
    row.as_ref().clone()
}

/// A modifier chip, coloured per modifier via a CSS class.
fn mod_chip(name: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(name));
    let cls = match name {
        "Super" => "mod-super",
        "Ctrl" => "mod-ctrl",
        "Shift" => "mod-shift",
        "Alt" => "mod-alt",
        _ => "mod-other",
    };
    l.set_css_classes(&["keybind-chip", "keybind-mod", cls]);
    l
}

/// The trigger-key chip.
fn key_chip(key: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(key));
    l.set_css_classes(&["keybind-chip", "keybind-key"]);
    l
}
