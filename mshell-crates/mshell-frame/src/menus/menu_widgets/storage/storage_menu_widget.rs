//! Storage menu — the panel for `MenuType::Storage` (see [`crate::storage`]):
//!
//! 1. *Filesystems*: every mounted real filesystem with a used / free bar;
//! 2. *Free up space*: measured cleanup items, each with its size, a short
//!    explanation and *Clean*, which first shows exactly what will happen
//!    (the directories it empties or the root command it runs, and for
//!    unused dependencies the package list) and asks again;
//! 3. *Largest in ~/.cache*: the ten biggest entries, each deletable after
//!    its own confirmation.
//!
//! Sizes are measured on the storage worker (nice 19, with a timeout) and
//! cached for a few minutes; the header's Rescan measures again.

use crate::menus::kit;
use crate::menus::menu_widgets::panel_header::PanelHeader;
use crate::menus::reveal_poll::{RevealGate, watch_stream};
use crate::storage::items::{ItemId, tilde};
use crate::storage::plan::{self, Level};
use crate::storage::scan::ItemRow;
use crate::storage::{self, FsRow, StorageState};
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::ConfigStoreFields;
use mshell_config::schema::menu_widgets::MenuWidget;
use reactive_graph::traits::GetUntracked;
use relm4::gtk::prelude::{BoxExt, ButtonExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

/// What the open confirmation is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Pending {
    Item(ItemId),
    CacheEntry(String),
}

pub(crate) struct StorageMenuWidgetModel {
    state: StorageState,
    pending: Option<Pending>,
    subtitle: gtk::Label,
    fs_list: gtk::Box,
    items_list: gtk::Box,
    cache_list: gtk::Box,
    note: gtk::Label,
    cache_title: gtk::Label,
}

#[derive(Debug)]
pub(crate) enum StorageMenuWidgetInput {
    Rescan,
    Ask(Pending),
    Confirm,
    Dismiss,
}

#[derive(Debug)]
pub(crate) enum StorageMenuWidgetOutput {}

pub(crate) struct StorageMenuWidgetInit {}

#[derive(Debug)]
pub(crate) enum StorageMenuWidgetCommandOutput {
    State(StorageState),
}

#[relm4::component(pub(crate))]
impl Component for StorageMenuWidgetModel {
    type CommandOutput = StorageMenuWidgetCommandOutput;
    type Input = StorageMenuWidgetInput;
    type Output = StorageMenuWidgetOutput;
    type Init = StorageMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "storage-menu-widget",
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: kit::GAP,

            #[local_ref]
            header_root -> gtk::Box {},

            #[name = "fill_list"]
            gtk::ScrolledWindow {
                set_hscrollbar_policy: gtk::PolicyType::Never,
                set_min_content_height: 0,
                set_propagate_natural_height: true,

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: kit::GAP,

                    gtk::Label {
                        add_css_class: "ok-section",
                        set_label: "Filesystems",
                        set_xalign: 0.0,
                    },
                    #[local_ref]
                    fs_list -> gtk::Box {
                        set_css_classes: &kit::LIST,
                        set_orientation: gtk::Orientation::Vertical,
                    },

                    gtk::Label {
                        add_css_class: "ok-section",
                        set_label: "Free up space",
                        set_xalign: 0.0,
                    },
                    #[local_ref]
                    note -> gtk::Label {
                        set_css_classes: &["ok-hint"],
                        set_xalign: 0.0,
                        set_wrap: true,
                    },
                    #[local_ref]
                    items_list -> gtk::Box {
                        set_css_classes: &kit::LIST,
                        set_orientation: gtk::Orientation::Vertical,
                    },

                    #[local_ref]
                    cache_title -> gtk::Label {
                        add_css_class: "ok-section",
                        set_xalign: 0.0,
                        set_ellipsize: gtk::pango::EllipsizeMode::Middle,
                    },
                    #[local_ref]
                    cache_list -> gtk::Box {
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
        let s_rescan = sender.clone();
        let header = PanelHeader::new(
            "drive-harddisk-symbolic",
            MenuWidget::Storage.display_name(),
        )
        .refresh("Measure again", move || {
            s_rescan.input(StorageMenuWidgetInput::Rescan);
        });
        let header_root = header.root().clone();
        let subtitle = header.subtitle().clone();
        let fs_list = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let items_list = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let cache_list = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let note = gtk::Label::new(None);
        let cache_title = gtk::Label::new(None);

        // Subscribing (on open) refreshes the overview and re-measures
        // when the cached sizes are stale.
        let open = RevealGate::follow_mapped(&root);
        sender.command(|out, shutdown| async move {
            let watch = open.stream_while_revealed(
                || watch_stream(storage::subscribe()),
                |state| {
                    let _ = out.send(StorageMenuWidgetCommandOutput::State(state));
                },
            );
            tokio::select! {
                () = shutdown.wait() => {}
                () = watch => {}
            }
        });

        let model = StorageMenuWidgetModel {
            state: StorageState::default(),
            pending: None,
            subtitle,
            fs_list: fs_list.clone(),
            items_list: items_list.clone(),
            cache_list: cache_list.clone(),
            note: note.clone(),
            cache_title: cache_title.clone(),
        };
        let widgets = view_output!();
        crate::menus::list_fit::mark_menu_list(&widgets.fill_list, 560);
        model.render(&sender);
        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match msg {
            StorageMenuWidgetInput::Rescan => storage::rescan(true),
            StorageMenuWidgetInput::Ask(p) => self.pending = Some(p),
            StorageMenuWidgetInput::Dismiss => self.pending = None,
            StorageMenuWidgetInput::Confirm => match self.pending.take() {
                Some(Pending::Item(id)) => storage::clean(id),
                Some(Pending::CacheEntry(name)) => storage::delete_cache_entry(name),
                None => {}
            },
        }
        self.render(&sender);
    }

    fn update_cmd(
        &mut self,
        msg: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match msg {
            StorageMenuWidgetCommandOutput::State(s) => {
                self.state = s;
                self.render(&sender);
            }
        }
    }
}

fn clear(b: &gtk::Box) {
    while let Some(c) = b.first_child() {
        b.remove(&c);
    }
}

fn small(text: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(text));
    l.set_css_classes(&["ok-row-detail"]);
    l.set_xalign(0.0);
    l.set_wrap(true);
    // A path is one long word.
    l.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    l
}

impl StorageMenuWidgetModel {
    fn render(&self, sender: &ComponentSender<Self>) {
        let s = &self.state;
        let cfg = config_manager().config().storage().get_untracked();

        clear(&self.fs_list);
        for f in &s.filesystems {
            self.fs_list
                .append(&fs_row(f, cfg.bar_warn_percent, cfg.low_space_percent));
        }
        self.fs_list.set_visible(!s.filesystems.is_empty());

        let total: u64 = s
            .items
            .iter()
            .filter(|i| i.plan.is_some())
            .map(|i| i.size)
            .sum();
        self.subtitle.set_label(&if s.scanning && !s.measured {
            "Measuring…".to_string()
        } else if total > 0 {
            format!("{} can be freed", plan::format_bytes(total))
        } else {
            "Nothing big to clean".to_string()
        });

        let note = if let Some(what) = &s.cleaning {
            format!("Cleaning {what}…")
        } else if s.scanning {
            "Measuring sizes (low priority)…".to_string()
        } else if let Some(m) = &s.message {
            m.clone()
        } else if s.measured && s.items.is_empty() {
            "Nothing worth cleaning was found.".to_string()
        } else {
            "Every Clean asks first and shows what it will do.".to_string()
        };
        self.note.set_label(&note);

        clear(&self.items_list);
        let busy = s.cleaning.is_some();
        for it in &s.items {
            let confirming = self.pending == Some(Pending::Item(it.id));
            self.items_list
                .append(&item_row(it, confirming, busy, &s.home, sender));
        }
        self.items_list.set_visible(!s.items.is_empty());

        clear(&self.cache_list);
        self.cache_title
            .set_label(&format!("Largest in {}", tilde(&s.cache_root, &s.home)));
        for (name, size) in &s.cache_top {
            let confirming = self.pending == Some(Pending::CacheEntry(name.clone()));
            self.cache_list
                .append(&cache_row(name, *size, confirming, busy, sender));
        }
        let show_cache = !s.cache_top.is_empty();
        self.cache_list.set_visible(show_cache);
        self.cache_title.set_visible(show_cache);
    }
}

fn fs_row(f: &FsRow, warn: u32, danger: u32) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Vertical, 4);
    row.add_css_class("storage-row");
    let head = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let name = gtk::Label::new(Some(&f.mount));
    name.add_css_class("label-medium");
    name.set_xalign(0.0);
    name.set_hexpand(true);
    name.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    head.append(&name);
    let free = gtk::Label::new(Some(&format!(
        "{} free of {}",
        plan::format_bytes(f.avail),
        plan::format_bytes(f.total)
    )));
    free.add_css_class("label-small");
    head.append(&free);
    row.append(&head);

    let level = plan::level(f.avail, f.total, warn, danger);
    let bar = gtk::ProgressBar::builder()
        .css_classes([
            "storage-bar",
            match level {
                Level::Ok => "calm",
                Level::Warn => "warn",
                Level::Danger => "danger",
            },
        ])
        .build();
    bar.set_fraction(1.0 - plan::free_percent(f.avail, f.total) / 100.0);
    row.append(&bar);

    let mut sub = format!("{} · {}", f.fstype, f.device);
    if !f.also.is_empty() {
        sub.push_str(&format!(" · also {}", f.also.join(", ")));
    }
    row.append(&small(&sub));
    row
}

fn item_row(
    it: &ItemRow,
    confirming: bool,
    busy: bool,
    home: &std::path::Path,
    sender: &ComponentSender<StorageMenuWidgetModel>,
) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Vertical, 4);
    row.add_css_class("storage-row");
    let head = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let title = gtk::Label::new(Some(it.id.title()));
    title.add_css_class("ok-row-title");
    title.set_xalign(0.0);
    title.set_hexpand(true);
    title.set_ellipsize(gtk::pango::EllipsizeMode::End);
    head.append(&title);
    let size = gtk::Label::new(Some(&format!(
        "{}{}",
        if it.partial { "≥ " } else { "" },
        plan::format_bytes(it.size)
    )));
    size.add_css_class("storage-size");
    head.append(&size);
    if it.plan.is_some() && !confirming {
        let b = gtk::Button::with_label("Clean");
        b.add_css_class("ok-button-surface");
        b.set_valign(gtk::Align::Center);
        b.set_sensitive(!busy);
        let (s, id) = (sender.clone(), it.id);
        b.connect_clicked(move |_| s.input(StorageMenuWidgetInput::Ask(Pending::Item(id))));
        head.append(&b);
    }
    row.append(&head);

    let mut explain = it.id.explain().to_string();
    if let Some(d) = &it.detail {
        explain = format!("{d} · {explain}");
    }
    row.append(&small(&explain));
    if let Some(n) = &it.note {
        let l = small(n);
        l.add_css_class("storage-note");
        row.append(&l);
    }
    if confirming && let Some(p) = &it.plan {
        let mut text = p.describe(home);
        if !it.packages.is_empty() {
            text.push_str(&format!("\nPackages: {}", it.packages.join(" ")));
        }
        row.append(&confirm_strip(&text, "Clean", sender));
    }
    row
}

fn cache_row(
    name: &str,
    size: u64,
    confirming: bool,
    busy: bool,
    sender: &ComponentSender<StorageMenuWidgetModel>,
) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Vertical, 4);
    row.add_css_class("storage-row");
    let head = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let l = gtk::Label::new(Some(name));
    l.add_css_class("label-medium");
    l.set_xalign(0.0);
    l.set_hexpand(true);
    l.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    head.append(&l);
    let sz = gtk::Label::new(Some(&plan::format_bytes(size)));
    sz.add_css_class("storage-size");
    head.append(&sz);
    if !confirming {
        let b = gtk::Button::from_icon_name("user-trash-symbolic");
        mshell_common::a11y::name(&b, "Delete this cache entry");
        b.set_tooltip_text(Some("Delete (asks first)"));
        b.add_css_class("ok-button-flat");
        b.set_sensitive(!busy);
        let (s, n) = (sender.clone(), name.to_string());
        b.connect_clicked(move |_| {
            s.input(StorageMenuWidgetInput::Ask(Pending::CacheEntry(n.clone())));
        });
        head.append(&b);
    }
    row.append(&head);
    if confirming {
        row.append(&confirm_strip(
            &format!("Deletes {name} and everything in it. Apps rebuild their cache, but it cannot be undone."),
            "Delete",
            sender,
        ));
    }
    row
}

fn confirm_strip(
    text: &str,
    yes: &str,
    sender: &ComponentSender<StorageMenuWidgetModel>,
) -> gtk::Box {
    let strip = gtk::Box::new(gtk::Orientation::Vertical, 6);
    strip.add_css_class("ok-card");
    strip.append(&small(text));
    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    buttons.set_halign(gtk::Align::End);
    let no = gtk::Button::with_label("Cancel");
    no.add_css_class("ok-button-surface");
    let s = sender.clone();
    no.connect_clicked(move |_| s.input(StorageMenuWidgetInput::Dismiss));
    let go = gtk::Button::with_label(yes);
    go.add_css_class("ok-button-error");
    let s = sender.clone();
    go.connect_clicked(move |_| s.input(StorageMenuWidgetInput::Confirm));
    buttons.append(&no);
    buttons.append(&go);
    strip.append(&buttons);
    strip
}
