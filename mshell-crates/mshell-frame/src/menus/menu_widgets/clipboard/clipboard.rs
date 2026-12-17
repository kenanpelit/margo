use mshell_clipboard::{
    ClipCategory, ClipboardHistory, EntryPreview, EntryView, clipboard_service,
};
use mshell_config::config_manager::config_manager;
use mshell_config::schema::clipboard::{ClipboardDensity, ClipboardStoreFields};
use mshell_config::schema::config::{ConfigStoreFields, MenuStoreFields, MenusStoreFields};
use reactive_graph::traits::GetUntracked;
use relm4::gtk::prelude::*;
use relm4::gtk::{gdk, gio, glib};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

use crate::menus::menu_widgets::app_launcher::launcher_row::{
    match_accent_value, resolve_primary_var, set_match_accent,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use time::OffsetDateTime;
use tokio::sync::broadcast;
use tracing::{error, warn};

thread_local! {
    /// True while the `/` filter field is open on the focused
    /// clipboard menu. Lives at module scope (not in the model) so
    /// the frame's Esc handler — which owns the Escape keybind on the
    /// layer surface — can check it and route Esc to "exit search"
    /// instead of "close menu". Only the keyboard-focused surface
    /// receives Esc, and only an open clipboard sets this, so the
    /// flag unambiguously refers to the menu the user is in.
    static SEARCH_ACTIVE: Cell<bool> = const { Cell::new(false) };
}

/// Whether the clipboard `/` filter is currently open. Read by the
/// frame's Esc handler (see `frame.rs`).
pub(crate) fn search_is_active() -> bool {
    SEARCH_ACTIVE.with(|c| c.get())
}

fn set_search_active(active: bool) {
    SEARCH_ACTIVE.with(|c| c.set(active));
}

/// Clipboard menu type tabs. `All` shows the full history; the two
/// type tabs filter by content category; `Favorites` shows pinned
/// entries of any type. Number keys 1–4 jump; Tab cycles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ClipTab {
    All,
    Text,
    Images,
    Favorites,
}

impl ClipTab {
    const ALL: [ClipTab; 4] = [
        ClipTab::All,
        ClipTab::Text,
        ClipTab::Images,
        ClipTab::Favorites,
    ];

    /// Index into [`Self::ALL`] — also the 1-based number-key slot.
    fn index(self) -> usize {
        Self::ALL.iter().position(|t| *t == self).unwrap_or(0)
    }

    /// Next tab, wrapping — drives the Tab key.
    fn next(self) -> ClipTab {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    /// Short label without the count (the count is appended live).
    fn base_label(self) -> &'static str {
        match self {
            ClipTab::All => "All",
            ClipTab::Text => "Text",
            ClipTab::Images => "Images",
            ClipTab::Favorites => "★",
        }
    }

    /// Does a row with this category / pin state belong in this tab?
    fn matches_cat(self, cat: ClipCategory, pinned: bool) -> bool {
        match self {
            ClipTab::All => true,
            // Text tab = the whole text family (plain text + the
            // refined URL / colour / code / email categories).
            ClipTab::Text => matches!(
                cat,
                ClipCategory::Text
                    | ClipCategory::Url
                    | ClipCategory::Color
                    | ClipCategory::Code
                    | ClipCategory::Email
            ),
            ClipTab::Images => cat == ClipCategory::Image,
            ClipTab::Favorites => pinned,
        }
    }

    /// Symbolic icon name for a content category — drives the per-row
    /// type glyph.
    pub(crate) fn category_icon(cat: ClipCategory) -> &'static str {
        match cat {
            ClipCategory::Url => "insert-link-symbolic",
            ClipCategory::Color => "color-select-symbolic",
            ClipCategory::Code => "utilities-terminal-symbolic",
            ClipCategory::Email => "mail-send-symbolic",
            ClipCategory::Image => "image-x-generic-symbolic",
            ClipCategory::File => "text-x-generic-symbolic",
            ClipCategory::Text => "edit-paste-symbolic",
        }
    }
}

/// Tab button label: base name + live count, e.g. `Text 12`. The ★
/// favorites tab keeps just its glyph + count.
fn tab_label(tab: ClipTab, counts: &[usize; 4]) -> String {
    format!("{} {}", tab.base_label(), counts[tab.index()])
}

/// Toggle the `compact` row-density class on the menu root from the
/// configured `clipboard.density`. Read on init + each reveal so a
/// Settings change applies on the next open without a restart.
fn apply_density(root: &gtk::Box) {
    let compact = config_manager()
        .config()
        .clipboard()
        .density()
        .get_untracked()
        == ClipboardDensity::Compact;
    if compact {
        root.add_css_class("compact");
    } else {
        root.remove_css_class("compact");
    }
}

/// Configured clipboard-menu max height (px), from
/// Settings → Clipboard ("Max height", `menus.clipboard_menu.maximum_height`).
/// 0 = no cap. We apply it to the *inner list* scroller (not the whole
/// menu) so the header + tabs stay fixed and only the history scrolls —
/// and so the bounded viewport lets the ListView virtualize when capped.
fn configured_list_max_height() -> i32 {
    config_manager()
        .config()
        .menus()
        .clipboard_menu()
        .maximum_height()
        .get_untracked()
}

/// Per-row model data placed in the [`gio::ListStore`] (wrapped in a
/// [`glib::BoxedAnyObject`]) is [`EntryView`] — a lightweight
/// projection that carries previews + metadata + search haystack but
/// **never** the entry's raw `data` payload, so the list model holds
/// no clipboard bytes. Built under the history lock via
/// [`ClipboardHistory::views`].
///
/// The keys, on one quiet line under the list.
const HINT_LINE: &str =
    "↵ copy  ·  Ctrl+P pin  ·  Del remove  ·  Tab / 1-4 tabs  ·  type or / to search  ·  Esc close";

/// How long the list is held at its top after it opens or repopulates:
/// past the menu's reveal animation.
const PIN_TOP_FOR: std::time::Duration = std::time::Duration::from_millis(600);

/// Height of an image row's thumbnail frame.
const IMAGE_ROW_HEIGHT: i32 = 140;

/// Sub-widgets of a recycled list row, built once in `connect_setup`,
/// stashed on the `ListItem` and only *updated* in `connect_bind`: a scroll
/// re-binds rows without creating or destroying widgets.
///
/// Layout: the entry's content (text, or an image) over one dim metadata
/// line (type glyph, badge/swatch, time and size), with the pin and delete
/// buttons on the right; those show on hover / selection, and the star
/// stays on a pinned entry.
struct RowWidgets {
    row: gtk::Box,
    text: gtk::Label,
    image_frame: gtk::Box,
    picture: gtk::Picture,
    type_icon: gtk::Image,
    /// Refined-category badge (URL / CODE / MAIL / COLOR). Hidden for the
    /// plain Text / Image / File categories.
    badge_box: gtk::Box,
    badge_label: gtk::Label,
    /// Real colour swatch for `Color` entries — painted per-row by
    /// `swatch_provider`. Hidden for every other type.
    swatch: gtk::Box,
    swatch_provider: gtk::CssProvider,
    meta: gtk::Label,
    pin_button: gtk::Button,
    pin_image: gtk::Image,
    trash_button: gtk::Button,
}

impl RowWidgets {
    fn new() -> Self {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        row.add_css_class("clipboard-item");

        let content = gtk::Box::new(gtk::Orientation::Vertical, 4);
        content.set_hexpand(true);
        content.set_valign(gtk::Align::Center);

        let text = gtk::Label::builder()
            .halign(gtk::Align::Fill)
            .hexpand(true)
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .lines(2)
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .build();
        text.add_css_class("clipboard-item-text");

        let picture = gtk::Picture::new();
        picture.set_content_fit(gtk::ContentFit::Cover);
        picture.set_hexpand(true);
        let image_frame = gtk::Box::new(gtk::Orientation::Vertical, 0);
        image_frame.set_overflow(gtk::Overflow::Hidden);
        image_frame.set_height_request(IMAGE_ROW_HEIGHT);
        image_frame.set_hexpand(true);
        image_frame.add_css_class("clipboard-item-image");
        image_frame.append(&picture);

        let type_icon = gtk::Image::new();
        type_icon.add_css_class("clipboard-item-type");
        type_icon.set_valign(gtk::Align::Center);

        let swatch = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        swatch.add_css_class("clipboard-type-swatch");
        swatch.set_valign(gtk::Align::Center);
        let swatch_provider = gtk::CssProvider::new();
        // Widget-scoped provider (USER priority so it beats the baked SCSS
        // default) — the technique the launcher's preview swatch uses.
        // `style_context()` is deprecated in GTK4 but is the per-widget
        // attach point (see launcher_row.rs).
        #[allow(deprecated)]
        {
            swatch
                .style_context()
                .add_provider(&swatch_provider, gtk::STYLE_PROVIDER_PRIORITY_USER);
        }
        let badge_label = gtk::Label::new(None);
        badge_label.add_css_class("clipboard-type-badge-label");
        badge_label.set_valign(gtk::Align::Center);
        let badge_box = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        badge_box.add_css_class("clipboard-type-badge");
        badge_box.set_valign(gtk::Align::Center);
        badge_box.append(&swatch);
        badge_box.append(&badge_label);

        let meta = gtk::Label::new(None);
        meta.add_css_class("clipboard-item-meta");
        meta.set_xalign(0.0);
        meta.set_hexpand(true);
        meta.set_ellipsize(gtk::pango::EllipsizeMode::End);

        let meta_line = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        meta_line.append(&type_icon);
        meta_line.append(&badge_box);
        meta_line.append(&meta);

        content.append(&text);
        content.append(&image_frame);
        content.append(&meta_line);

        let pin_image = gtk::Image::new();
        let pin_button = gtk::Button::new();
        pin_button.add_css_class("clipboard-pin-button");
        pin_button.set_child(Some(&pin_image));
        pin_button.set_valign(gtk::Align::Center);
        mshell_common::a11y::name(&pin_button, "Pin");

        let trash_button = gtk::Button::new();
        trash_button.add_css_class("clipboard-trash-button");
        trash_button.set_child(Some(&gtk::Image::from_icon_name("trash-symbolic")));
        trash_button.set_valign(gtk::Align::Center);
        trash_button.set_tooltip_text(Some("Delete"));
        mshell_common::a11y::name(&trash_button, "Delete entry");

        let actions = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        actions.add_css_class("clipboard-row-actions");
        actions.set_valign(gtk::Align::Center);
        actions.append(&pin_button);
        actions.append(&trash_button);

        row.append(&content);
        row.append(&actions);

        Self {
            row,
            text,
            image_frame,
            picture,
            type_icon,
            badge_box,
            badge_label,
            swatch,
            swatch_provider,
            meta,
            pin_button,
            pin_image,
            trash_button,
        }
    }

    /// Show `row`. `query_lower` highlights matches in the text, `day_start`
    /// is local midnight today (for the time), `color` the swatch colour of
    /// a colour copy.
    fn bind(&self, row: &EntryView, query_lower: &str, day_start: i64, color: Option<&str>) {
        self.type_icon
            .set_icon_name(Some(ClipTab::category_icon(row.category)));
        match category_badge(row.category) {
            Some(code) => {
                self.badge_label.set_label(code);
                self.badge_box.set_visible(true);
            }
            None => self.badge_box.set_visible(false),
        }
        if let Some(hex) = color {
            self.swatch_provider.load_from_string(&format!(
                ".clipboard-type-swatch {{ background-color: {hex}; }}"
            ));
        }
        self.swatch.set_visible(color.is_some());

        let time = row_time(row.timestamp, day_start);
        let meta = match &row.preview {
            EntryPreview::Text(_) => format!("{time}  ·  {}", text_size(row.chars, row.lines)),
            EntryPreview::Image { .. } | EntryPreview::ImagePending { .. } => {
                format!("{time}  ·  Image")
            }
            EntryPreview::Binary { mime_type, size } => format!(
                "{time}  ·  {mime_type}  ·  {}",
                mshell_utils::units::bytes(*size as u64)
            ),
        };
        self.meta.set_label(&meta);

        // Prose reads in the UI font; code, links, addresses, colours and
        // files keep the monospace face, where exact characters matter.
        if row.category == ClipCategory::Text {
            self.text.remove_css_class("mono");
        } else {
            self.text.add_css_class("mono");
        }

        match &row.preview {
            EntryPreview::Text(text) => {
                self.show_text(text, query_lower);
                self.picture.set_paintable(None::<&gdk::Paintable>);
                self.image_frame.set_visible(false);
            }
            EntryPreview::Image {
                rgba,
                width,
                height,
            } => {
                self.text.set_visible(false);
                self.picture
                    .set_paintable(Some(&texture_of(rgba, *width, *height)));
                self.image_frame.set_visible(true);
            }
            // The frame keeps its height while the thumbnail decodes.
            EntryPreview::ImagePending { .. } => {
                self.text.set_visible(false);
                self.picture.set_paintable(None::<&gdk::Paintable>);
                self.image_frame.set_visible(true);
            }
            EntryPreview::Binary { mime_type, .. } => {
                self.show_text(mime_type, "");
                self.picture.set_paintable(None::<&gdk::Paintable>);
                self.image_frame.set_visible(false);
            }
        }

        let pin_label = if row.pinned {
            self.pin_button.add_css_class("pinned");
            self.pin_image.set_icon_name(Some("starred-symbolic"));
            "Unpin"
        } else {
            self.pin_button.remove_css_class("pinned");
            self.pin_image.set_icon_name(Some("non-starred-symbolic"));
            "Pin"
        };
        self.pin_button.set_tooltip_text(Some(pin_label));
        mshell_common::a11y::name(&self.pin_button, pin_label);
    }

    fn show_text(&self, text: &str, query_lower: &str) {
        // Pango's line limit doesn't cut at the text's own line breaks, so
        // cut there first: two lines of prose, three of code.
        let max_lines = if self.text.has_css_class("mono") {
            3
        } else {
            2
        };
        let text = first_lines(text, max_lines);
        let text = text.as_ref();
        // fzf-style: accent-colour the matched query substring(s). Falls
        // back to the plain text when there's no query, no accent, or the
        // match is in the truncated-off tail.
        match match_accent_value()
            .and_then(|accent| highlight_substring_markup(text, query_lower, &accent))
        {
            Some(markup) => self.text.set_markup(&markup),
            None => self.text.set_label(text),
        }
        self.text.set_visible(true);
    }

    /// Drop what a recycled slot holds (the thumbnail texture above all).
    fn clear(&self) {
        self.picture.set_paintable(None::<&gdk::Paintable>);
        self.text.set_label("");
    }
}

const ROW_DATA_KEY: &str = "clip-row-widgets";

pub(crate) struct ClipboardModel {
    /// The virtualized list. Only the visible screenful of rows is ever
    /// materialized; the rest live as cheap [`ClipRow`] model data in
    /// `store`. Recycled via the factory's setup/bind/unbind (the
    /// copyq QListView pattern).
    list_view: gtk::ListView,
    /// Every history row (all categories), rebuilt in one `splice` on
    /// open / tab switch / live update. `filter_model` narrows it to the
    /// active tab + `/` search.
    store: gio::ListStore,
    /// Tab + search predicate feeding `filter_model`; it re-runs
    /// automatically whenever `store` changes, so a tab/search switch
    /// just repopulates rather than poking the filter directly.
    filter_model: gtk::FilterListModel,
    selection: gtk::SingleSelection,
    /// Shared with the `filter` closure: the active tab + lower-cased
    /// query it reads on each evaluation.
    tab_state: Rc<Cell<ClipTab>>,
    query_state: Rc<RefCell<String>>,
    history: ClipboardHistory,
    delete_button_visible: bool,
    /// Active type tab (source of truth; mirrored into `tab_state`).
    active_tab: ClipTab,
    /// Per-tab entry counts (index-aligned with `ClipTab::ALL`),
    /// recomputed from the full history on every populate.
    tab_counts: [usize; 4],
    /// Current `/` filter query (raw text). The lower-cased copy the
    /// filter reads lives in `query_state`; the open/closed state lives
    /// in the [`SEARCH_ACTIVE`] thread-local for the frame's Esc handler.
    search_query: String,
    /// Whether this menu is currently revealed. Clipboard events that
    /// arrive while hidden only flip `dirty` instead of repopulating —
    /// every monitor hosts a clipboard menu, so an un-gated
    /// repopulate-on-copy was N populates per copy.
    revealed: bool,
    /// A clipboard event landed while hidden — repopulate on next reveal.
    dirty: bool,
    /// Monotonic generation for the `/` filter debounce. Each keystroke
    /// bumps it and schedules an `ApplySearch(gen)`; only the firing
    /// whose gen still matches re-filters, so fast typing coalesces.
    search_gen: u64,
    /// Configured max height (px) for the history scroller, re-read from
    /// Settings → Clipboard on each reveal. 0 = grow to fit (no cap).
    list_max_height: i32,
    /// Local midnight today (unix), shared with the section sorter and the
    /// row/header factories; refreshed on every populate.
    day_start: Rc<Cell<i64>>,
    /// While set, the list is held at its very top (see `scroll_to_top`).
    pin_top: Rc<Cell<bool>>,
}

#[derive(Debug)]
pub(crate) enum ClipboardInput {
    Refresh,
    DeleteAllClicked,
    /// The header gear — open Settings on the Widgets page (where the
    /// clipboard's own settings live) and close this panel.
    OpenSettings,
    /// Jump to a specific type tab (number keys 1–4 / clicks).
    SetTab(ClipTab),
    /// Tab key — cycle to the next type tab.
    CycleTab,
    SelectNext,
    SelectPrev,
    /// Jump selection to the first / last filtered row (vim `gg` / `G`).
    SelectFirst,
    SelectLast,
    /// Copy the selected row (Enter).
    CopySelected,
    /// Copy a specific row by id (row activation / single click).
    CopyId(u64),
    DeleteSelected,
    /// Pin / unpin the selected entry (Ctrl+P).
    PinSelected,
    /// The frame's clipboard menu was revealed (`true`) or hidden
    /// (`false`). On reveal we repopulate (if dirty) and pull keyboard
    /// focus into the list so Tab / Ctrl+n/k / Enter work immediately.
    ParentRevealChanged(bool),
    /// `/` pressed — focus the search field.
    EnterSearch,
    /// A printable key typed on the list: start a search with it.
    EnterSearchWith(String),
    /// Esc while searching — clear the filter and return to the list.
    ExitSearch,
    /// The filter text changed — re-filter the list live (debounced).
    SearchChanged(String),
    /// Debounce fire for the `/` filter — re-filters only if `gen` is
    /// still the latest keystroke's generation.
    ApplySearch(u64),
}

#[derive(Debug)]
pub(crate) enum ClipboardOutput {
    CloseMenu,
}

pub(crate) struct ClipboardInit {}

#[derive(Debug)]
pub(crate) enum ClipboardCommandOutput {}

#[relm4::component(pub)]
impl Component for ClipboardModel {
    type CommandOutput = ClipboardCommandOutput;
    type Input = ClipboardInput;
    type Output = ClipboardOutput;
    type Init = ClipboardInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "clipboard-menu-widget",
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 12,

            // Panel header (DESIGN.md §12): leading clipboard glyph +
            // a display-size SemiBold title, with circular icon action
            // buttons (clear-all / settings) trailing.
            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 12,

                gtk::Image {
                    add_css_class: "clipboard-header-icon",
                    set_valign: gtk::Align::Center,
                    set_icon_name: Some("edit-paste-symbolic"),
                },

                gtk::Label {
                    add_css_class: "clipboard-title",
                    set_halign: gtk::Align::Start,
                    set_valign: gtk::Align::Center,
                    set_label: "Clipboard History",
                    set_hexpand: true,
                },

                gtk::Button {
                    add_css_class: "clipboard-action-btn",
                    set_valign: gtk::Align::Center,
                    set_icon_name: "trash-symbolic",
                    set_tooltip_text: Some("Clear all"),
                    connect_clicked[sender] => move |_| {
                        sender.input(ClipboardInput::DeleteAllClicked);
                    },
                },

                gtk::Button {
                    add_css_class: "clipboard-action-btn",
                    set_valign: gtk::Align::Center,
                    set_icon_name: "settings-symbolic",
                    set_tooltip_text: Some("Clipboard settings"),
                    connect_clicked[sender] => move |_| {
                        sender.input(ClipboardInput::OpenSettings);
                    },
                },
            },

            // Type tabs — All · Text · Images · ★ (favorites),
            // each with a live count. Number keys 1–4 jump; Tab cycles.
            gtk::Box {
                add_css_class: crate::common_widgets::segmented::TRACK_CLASS,
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 4,
                // Centre the tab pill in the panel regardless of width
                // (was Start = left-aligned).
                set_halign: gtk::Align::Center,

                gtk::Button {
                    #[watch]
                    set_css_classes: crate::common_widgets::segmented::segment_classes(crate::common_widgets::segmented::SegmentedStyle::Capsule, model.active_tab == ClipTab::All),
                    #[watch]
                    set_label: &tab_label(ClipTab::All, &model.tab_counts),
                    connect_clicked[sender] => move |_| {
                        sender.input(ClipboardInput::SetTab(ClipTab::All));
                    },
                },
                gtk::Button {
                    #[watch]
                    set_css_classes: crate::common_widgets::segmented::segment_classes(crate::common_widgets::segmented::SegmentedStyle::Capsule, model.active_tab == ClipTab::Text),
                    #[watch]
                    set_label: &tab_label(ClipTab::Text, &model.tab_counts),
                    connect_clicked[sender] => move |_| {
                        sender.input(ClipboardInput::SetTab(ClipTab::Text));
                    },
                },
                gtk::Button {
                    #[watch]
                    set_css_classes: crate::common_widgets::segmented::segment_classes(crate::common_widgets::segmented::SegmentedStyle::Capsule, model.active_tab == ClipTab::Images),
                    #[watch]
                    set_label: &tab_label(ClipTab::Images, &model.tab_counts),
                    connect_clicked[sender] => move |_| {
                        sender.input(ClipboardInput::SetTab(ClipTab::Images));
                    },
                },
                gtk::Button {
                    #[watch]
                    set_css_classes: crate::common_widgets::segmented::segment_classes(crate::common_widgets::segmented::SegmentedStyle::Capsule, model.active_tab == ClipTab::Favorites),
                    #[watch]
                    set_label: &tab_label(ClipTab::Favorites, &model.tab_counts),
                    connect_clicked[sender] => move |_| {
                        sender.input(ClipboardInput::SetTab(ClipTab::Favorites));
                    },
                },
            },

            // Search field, always shown. Typing while the list has focus
            // starts a search with that character (`/` jumps here too);
            // Esc clears it, a second Esc closes the menu.
            #[name = "search_entry"]
            gtk::Entry {
                add_css_class: "ok-entry",
                add_css_class: "clipboard-search",
                set_primary_icon_name: Some("system-search-symbolic"),
                set_placeholder_text: Some("Search clipboard"),
                set_hexpand: true,
                connect_changed[sender] => move |entry| {
                    sender.input(ClipboardInput::SearchChanged(entry.text().to_string()));
                },
                connect_activate[sender] => move |_| {
                    sender.input(ClipboardInput::CopySelected);
                },
            },

            // Empty state (DESIGN.md §17): a calm centred group — dim
            // glyph + title + one-line hint — not a bare label. Gated on
            // the same "nothing to show" flag; wording flips for the ★ tab.
            gtk::Box {
                add_css_class: "clipboard-empty",
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 8,
                set_halign: gtk::Align::Center,
                set_valign: gtk::Align::Center,
                #[watch]
                set_visible: !model.delete_button_visible,

                gtk::Image {
                    add_css_class: "clipboard-empty-icon",
                    set_halign: gtk::Align::Center,
                    set_icon_name: Some("edit-paste-symbolic"),
                },

                gtk::Label {
                    add_css_class: "clipboard-empty-title",
                    set_halign: gtk::Align::Center,
                    #[watch]
                    set_label: if !model.search_query.is_empty() {
                        "No matches"
                    } else if model.active_tab == ClipTab::Favorites {
                        "No favorites yet"
                    } else {
                        "Clipboard is empty"
                    },
                },

                gtk::Label {
                    add_css_class: "clipboard-empty-hint",
                    set_halign: gtk::Align::Center,
                    #[watch]
                    set_label: if !model.search_query.is_empty() {
                        "Nothing in the history contains that"
                    } else if model.active_tab == ClipTab::Favorites {
                        "Star an entry to pin it here"
                    } else {
                        "Copy something and it lands here"
                    },
                },
            },

            gtk::ScrolledWindow {
                set_vscrollbar_policy: gtk::PolicyType::Automatic,
                // `External`, not `Never`, on the horizontal axis: a
                // `Never` hscrollbar makes the scroller demand its
                // child's *minimum* width, and a GtkListView reports the
                // widest row's width there — which propagated up to the
                // menu's outer scroller and stopped the configured
                // `minimum_width` from shrinking the panel (height worked
                // because it's capped on this inner scroller; width is
                // pinned on the outer one). `External` shows no scrollbar
                // yet lets this scroller shrink horizontally, and since
                // the ListView is itself scrollable its rows are still
                // laid out at the viewport width (they ellipsize, never
                // clip). `min_content_width: 0` lets it shrink freely so
                // the outer `width_request = minimum_width` governs.
                set_hscrollbar_policy: gtk::PolicyType::External,
                set_min_content_width: 0,
                set_propagate_natural_width: false,
                // Grow to fit the history, capped at the configured
                // "Max height" (Settings → Clipboard). The cap lives on
                // THIS inner scroller — not the whole menu — so the
                // header + tabs stay fixed and only the list scrolls;
                // and a bounded viewport is exactly what lets the
                // ListView virtualize (only the visible rows are built).
                // 0 = no cap (grow to fit). `propagate_natural_height`
                // gives the menu its height from the (extrapolated) list
                // size without realizing every row.
                set_propagate_natural_height: true,
                #[watch]
                set_max_content_height: if model.list_max_height > 0 {
                    model.list_max_height
                } else {
                    -1
                },

                #[local_ref]
                list_view -> gtk::ListView {
                    add_css_class: "clipboard-list",
                },
            },

            // One quiet line of keys, under the list.
            gtk::Label {
                add_css_class: "clipboard-hint-line",
                set_halign: gtk::Align::Start,
                set_xalign: 0.0,
                set_ellipsize: gtk::pango::EllipsizeMode::End,
                set_label: HINT_LINE,
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let service = clipboard_service();
        let history = service.history().clone();

        // Live refresh on any clipboard event.
        let event_sender = sender.clone();
        sender.command(move |_out, shutdown| async move {
            let service = clipboard_service();
            let mut rx = service.subscribe();
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);

            loop {
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    result = rx.recv() => {
                        match result {
                            Ok(_) => event_sender.input(ClipboardInput::Refresh),
                            Err(broadcast::error::RecvError::Lagged(n)) => {
                                warn!("Clipboard panel missed {n} events, refreshing");
                                event_sender.input(ClipboardInput::Refresh);
                            }
                            Err(broadcast::error::RecvError::Closed) => {
                                error!("Clipboard broadcast channel closed");
                                break;
                            }
                        }
                    }
                }
            }
        });

        // --- Virtualized list plumbing (mirrors the wallpaper grid). ---
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();

        let tab_state = Rc::new(Cell::new(ClipTab::All));
        let query_state = Rc::new(RefCell::new(String::new()));
        // Unix time of local midnight today: the day sections and the row
        // times are worked out against it. Refreshed on every populate.
        let day_start = Rc::new(Cell::new(local_day_start()));
        let pin_top = Rc::new(Cell::new(false));

        let filter_tab = tab_state.clone();
        let filter_query = query_state.clone();
        let filter = gtk::CustomFilter::new(move |obj| {
            let Some(bo) = obj.downcast_ref::<glib::BoxedAnyObject>() else {
                return false;
            };
            let row = bo.borrow::<EntryView>();
            if !filter_tab.get().matches_cat(row.category, row.pinned) {
                return false;
            }
            let query = filter_query.borrow();
            query.is_empty() || row.haystack.contains(query.as_str())
        });
        let filter_model = gtk::FilterListModel::new(Some(store.clone()), Some(filter.clone()));

        // Day sections (Today · Yesterday · This week · Earlier). The history
        // is newest first, so the day of each row only grows down the list:
        // a section sorter on it keeps the order and gives the ListView its
        // section boundaries for the headers.
        let section_day = day_start.clone();
        let section_sorter = gtk::CustomSorter::new(move |a, b| {
            let day = |obj: &glib::Object| {
                obj.downcast_ref::<glib::BoxedAnyObject>()
                    .map(|bo| day_section(bo.borrow::<EntryView>().timestamp, section_day.get()))
                    .unwrap_or(DaySection::Earlier)
            };
            day(a).cmp(&day(b)).into()
        });
        let sectioned = gtk::SortListModel::new(Some(filter_model.clone()), None::<gtk::Sorter>);
        sectioned.set_section_sorter(Some(&section_sorter));

        let selection = gtk::SingleSelection::new(Some(sectioned));
        selection.set_autoselect(false);
        selection.set_can_unselect(true);

        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup(move |_, list_item| {
            let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
            let rw = RowWidgets::new();

            // Pin / delete act on the *currently bound* row, read live from
            // `list_item.item()` (rows are recycled).
            let li_pin = list_item.downgrade();
            rw.pin_button.connect_clicked(move |_| {
                if let Some(li) = li_pin.upgrade()
                    && let Some(id) = row_id_of(&li)
                {
                    clipboard_service().toggle_pin(id);
                }
            });
            let li_trash = list_item.downgrade();
            rw.trash_button.connect_clicked(move |_| {
                if let Some(li) = li_trash.upgrade()
                    && let Some(id) = row_id_of(&li)
                {
                    clipboard_service().delete_entry(id);
                }
            });

            list_item.set_child(Some(&rw.row));
            unsafe { list_item.set_data(ROW_DATA_KEY, rw) };
        });

        let bind_query = query_state.clone();
        let bind_day = day_start.clone();
        // Colour swatches read the entry's `color_hex()` off the history —
        // a lightweight `EntryView` doesn't carry the raw bytes. Colour
        // copies are tiny (a hex string) so this per-bind lookup is cheap.
        let bind_history = history.clone();
        // Restored images arrive with a pending thumbnail; it is decoded
        // off the main thread the first time its row is bound. Ids being
        // decoded, so a scroll that re-binds the row doesn't start a
        // second decode.
        let decoding: Rc<RefCell<std::collections::HashSet<u64>>> = Rc::default();
        factory.connect_bind(move |_, list_item| {
            let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
            let Some(rw) = (unsafe { list_item.data::<RowWidgets>(ROW_DATA_KEY) }) else {
                return;
            };
            let rw = unsafe { rw.as_ref() };
            let Some(obj) = list_item.item() else { return };
            let Ok(bo) = obj.downcast::<glib::BoxedAnyObject>() else {
                return;
            };
            let row = bo.borrow::<EntryView>();
            let color = (row.category == ClipCategory::Color)
                .then(|| bind_history.get(row.id).and_then(|e| e.color_hex()))
                .flatten();
            rw.bind(&row, &bind_query.borrow(), bind_day.get(), color.as_deref());

            if matches!(row.preview, EntryPreview::ImagePending { .. })
                && decoding.borrow_mut().insert(row.id)
            {
                let id = row.id;
                drop(row);
                decode_pending_thumbnail(
                    id,
                    bind_history.clone(),
                    bo,
                    list_item.downgrade(),
                    decoding.clone(),
                );
            }
        });

        factory.connect_unbind(move |_, list_item| {
            let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
            if let Some(rw) = unsafe { list_item.data::<RowWidgets>(ROW_DATA_KEY) } {
                // Drop the texture so a recycled slot doesn't pin off-screen
                // image memory.
                unsafe { rw.as_ref() }.clear();
            }
        });

        // Section headers: the day, and how many entries it holds.
        let header_factory = gtk::SignalListItemFactory::new();
        header_factory.connect_setup(|_, header| {
            let Some(header) = header.downcast_ref::<gtk::ListHeader>() else {
                return;
            };
            let label = gtk::Label::new(None);
            label.add_css_class("clipboard-section-header");
            label.set_xalign(0.0);
            header.set_child(Some(&label));
        });
        let header_day = day_start.clone();
        header_factory.connect_bind(move |_, header| {
            let Some(header) = header.downcast_ref::<gtk::ListHeader>() else {
                return;
            };
            let (Some(label), Some(item)) = (
                header.child().and_downcast::<gtk::Label>(),
                header.item().and_downcast::<glib::BoxedAnyObject>(),
            ) else {
                return;
            };
            let section = day_section(item.borrow::<EntryView>().timestamp, header_day.get());
            label.set_label(&format!("{}  ·  {}", section.title(), header.n_items()));
        });

        let list_view = gtk::ListView::new(
            None::<gtk::SingleSelection>,
            None::<gtk::SignalListItemFactory>,
        );
        list_view.set_model(Some(&selection));
        list_view.set_factory(Some(&factory));
        list_view.set_header_factory(Some(&header_factory));

        // Single click on a row copies it (matches the old copy-button).
        list_view.set_single_click_activate(true);
        let activate_selection = selection.clone();
        let activate_sender = sender.clone();
        list_view.connect_activate(move |_, position| {
            if let Some(obj) = activate_selection.item(position)
                && let Ok(bo) = obj.downcast::<glib::BoxedAnyObject>()
            {
                let id = bo.borrow::<EntryView>().id;
                activate_sender.input(ClipboardInput::CopyId(id));
            }
        });

        // Keyboard control on the menu root (clipse-style): Tab to
        // switch tabs, Ctrl+n / Ctrl+k to move, Enter to copy, Delete
        // to remove, `/` to open the filter (vim). Arrow keys are
        // handled natively by the ListView in normal mode.
        //
        // The controller runs in the *Capture* phase so it sees keys
        // before the focused search entry. That lets nav shortcuts keep
        // working while typing a filter; plain characters fall through.
        let key_sender = sender.clone();
        // vim `gg`: a bare `g` is a prefix that arms this flag; the next key
        // either completes the jump (a second `g`) or cancels it. Owned by the
        // key closure (a plain `Cell` — `Fn` only needs `&self` to mutate it).
        let pending_g = std::cell::Cell::new(false);
        let key = gtk::EventControllerKey::new();
        key.set_propagation_phase(gtk::PropagationPhase::Capture);
        key.connect_key_pressed(move |_, keyval, _, modifier| {
            let ctrl = modifier.contains(gtk::gdk::ModifierType::CONTROL_MASK);
            let alt = modifier.contains(gtk::gdk::ModifierType::ALT_MASK);
            let searching = search_is_active();
            // Any keypress clears a half-typed `gg`; only a fresh bare `g`
            // (arm below) re-arms it. Captured here so every arm cancels.
            let was_pending_g = pending_g.replace(false);
            match keyval {
                gtk::gdk::Key::slash if !searching && !ctrl => {
                    key_sender.input(ClipboardInput::EnterSearch);
                    gtk::glib::Propagation::Stop
                }
                gtk::gdk::Key::Escape => {
                    if searching {
                        key_sender.input(ClipboardInput::ExitSearch);
                        gtk::glib::Propagation::Stop
                    } else {
                        gtk::glib::Propagation::Proceed
                    }
                }
                gtk::gdk::Key::Tab | gtk::gdk::Key::ISO_Left_Tab => {
                    key_sender.input(ClipboardInput::CycleTab);
                    gtk::glib::Propagation::Stop
                }
                gtk::gdk::Key::_1 | gtk::gdk::Key::_2 | gtk::gdk::Key::_3 | gtk::gdk::Key::_4
                    if !searching && !ctrl =>
                {
                    let idx = (keyval
                        .to_unicode()
                        .and_then(|c| c.to_digit(10))
                        .unwrap_or(1) as usize)
                        .saturating_sub(1);
                    if let Some(tab) = ClipTab::ALL.get(idx) {
                        key_sender.input(ClipboardInput::SetTab(*tab));
                    }
                    gtk::glib::Propagation::Stop
                }
                gtk::gdk::Key::n if ctrl => {
                    key_sender.input(ClipboardInput::SelectNext);
                    gtk::glib::Propagation::Stop
                }
                gtk::gdk::Key::k if ctrl => {
                    key_sender.input(ClipboardInput::SelectPrev);
                    gtk::glib::Propagation::Stop
                }
                gtk::gdk::Key::Down if searching => {
                    key_sender.input(ClipboardInput::SelectNext);
                    gtk::glib::Propagation::Stop
                }
                gtk::gdk::Key::Up if searching => {
                    key_sender.input(ClipboardInput::SelectPrev);
                    gtk::glib::Propagation::Stop
                }
                gtk::gdk::Key::p if ctrl => {
                    key_sender.input(ClipboardInput::PinSelected);
                    gtk::glib::Propagation::Stop
                }
                gtk::gdk::Key::Delete | gtk::gdk::Key::BackSpace => {
                    if searching {
                        gtk::glib::Propagation::Proceed
                    } else {
                        key_sender.input(ClipboardInput::DeleteSelected);
                        gtk::glib::Propagation::Stop
                    }
                }
                gtk::gdk::Key::Return | gtk::gdk::Key::KP_Enter => {
                    key_sender.input(ClipboardInput::CopySelected);
                    gtk::glib::Propagation::Stop
                }
                // vim `gg` — first `g` arms, second `g` jumps to the top (most
                // recent). Gated on `!searching` so `g` still types into the
                // `/` filter. The keyval is case-specific, so `G` (shift) below
                // is a distinct arm, not this one.
                gtk::gdk::Key::g if !searching && !ctrl => {
                    if was_pending_g {
                        key_sender.input(ClipboardInput::SelectFirst);
                    } else {
                        pending_g.set(true);
                    }
                    gtk::glib::Propagation::Stop
                }
                // vim `G` — jump to the last (oldest) filtered row.
                gtk::gdk::Key::G if !searching && !ctrl => {
                    key_sender.input(ClipboardInput::SelectLast);
                    gtk::glib::Propagation::Stop
                }
                // Any other printable key on the list starts a search with
                // it, so typing just filters.
                _ if !searching && !ctrl && !alt => match typed_char(keyval) {
                    Some(c) => {
                        key_sender.input(ClipboardInput::EnterSearchWith(c.to_string()));
                        gtk::glib::Propagation::Stop
                    }
                    None => gtk::glib::Propagation::Proceed,
                },
                _ => gtk::glib::Propagation::Proceed,
            }
        });
        root.add_controller(key);

        let model = ClipboardModel {
            list_view: list_view.clone(),
            store,
            filter_model,
            selection,
            tab_state,
            query_state,
            history,
            delete_button_visible: false,
            active_tab: ClipTab::All,
            tab_counts: [0; 4],
            search_query: String::new(),
            revealed: false,
            dirty: false,
            search_gen: 0,
            list_max_height: configured_list_max_height(),
            day_start,
            pin_top: pin_top.clone(),
        };

        let widgets = view_output!();

        // Hold the list at its top while `pin_top` is set: the ListView
        // re-scrolls to the selected row on each layout of the reveal
        // animation, which hid the first day header. A user scroll lets go.
        if let Some(adj) = list_view.vadjustment() {
            let pin = pin_top.clone();
            adj.connect_changed(move |adj| {
                if pin.get() {
                    adj.set_value(adj.lower());
                }
            });
            let pin = pin_top.clone();
            adj.connect_value_changed(move |adj| {
                if pin.get() && adj.value() > adj.lower() {
                    adj.set_value(adj.lower());
                }
            });
        }
        let scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
        let pin = pin_top.clone();
        scroll.connect_scroll(move |_, _, _| {
            pin.set(false);
            gtk::glib::Propagation::Proceed
        });
        list_view.add_controller(scroll);

        // The frame's Esc handler asks `search_is_active()`: true while the
        // field has focus or text, so Esc clears the search first.
        let focus = gtk::EventControllerFocus::new();
        focus.connect_enter(|_| set_search_active(true));
        let focus_entry = widgets.search_entry.clone();
        focus.connect_leave(move |_| set_search_active(!focus_entry.text().is_empty()));
        widgets.search_entry.add_controller(focus);

        // Apply the configured row density to the root.
        apply_density(&root);

        // Populate immediately so the list + counts reflect current
        // history on first open (the reveal re-syncs anyway, but this
        // keeps a warm model).
        sender.input(ClipboardInput::Refresh);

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
            ClipboardInput::Refresh => {
                // Live clipboard event. Repopulate only if we're the
                // visible menu; otherwise defer to the next reveal so a
                // copy doesn't repopulate every monitor's hidden panel.
                if self.revealed {
                    self.populate();
                } else {
                    self.dirty = true;
                }
            }
            ClipboardInput::SetTab(tab) => {
                self.active_tab = tab;
                self.tab_state.set(tab);
                self.populate();
            }
            ClipboardInput::CycleTab => {
                let tab = self.active_tab.next();
                self.active_tab = tab;
                self.tab_state.set(tab);
                self.populate();
            }
            ClipboardInput::SelectNext => self.move_selection(1),
            ClipboardInput::SelectPrev => self.move_selection(-1),
            ClipboardInput::SelectFirst => self.jump_to_edge(false),
            ClipboardInput::SelectLast => self.jump_to_edge(true),
            ClipboardInput::CopySelected => {
                if let Some(id) = self.selected_id() {
                    sender.input(ClipboardInput::CopyId(id));
                }
            }
            ClipboardInput::CopyId(id) => {
                let body = match self.history.get(id).map(|e| e.category()) {
                    Some(ClipCategory::Image) => "Image copied to clipboard",
                    Some(ClipCategory::File) => "File copied to clipboard",
                    _ => "Text copied to clipboard",
                };
                clipboard_service().copy_entry(id);
                mshell_launcher::notify::toast("Copied", body);
                let _ = sender.output(ClipboardOutput::CloseMenu);
            }
            ClipboardInput::DeleteSelected => {
                if let Some(id) = self.selected_id() {
                    clipboard_service().delete_entry(id);
                    // broadcast → Refresh repopulates the list.
                }
            }
            ClipboardInput::PinSelected => {
                if let Some(id) = self.selected_id() {
                    let was_pinned = self.history.get(id).map(|e| e.pinned).unwrap_or(false);
                    clipboard_service().toggle_pin(id);
                    if was_pinned {
                        mshell_launcher::notify::toast("Unpinned", "Removed from favorites");
                    } else {
                        mshell_launcher::notify::toast("Pinned", "Added to favorites");
                    }
                    // broadcast → Refresh; the entry hops between tabs.
                }
            }
            ClipboardInput::DeleteAllClicked => {
                clipboard_service().clear_history();
                mshell_launcher::notify::toast("Clipboard cleared", "All entries removed");
                let _ = sender.output(ClipboardOutput::CloseMenu);
            }
            ClipboardInput::OpenSettings => {
                mshell_settings::open_settings_at_section("widgets/clipboard");
            }
            ClipboardInput::EnterSearch => {
                set_search_active(true);
                let entry = widgets.search_entry.clone();
                gtk::glib::idle_add_local_once(move || {
                    entry.grab_focus();
                    entry.set_position(-1);
                });
            }
            ClipboardInput::EnterSearchWith(text) => {
                set_search_active(true);
                let entry = widgets.search_entry.clone();
                let typed = format!("{}{text}", entry.text());
                entry.set_text(&typed);
                gtk::glib::idle_add_local_once(move || {
                    entry.grab_focus();
                    entry.set_position(-1);
                });
            }
            ClipboardInput::ExitSearch => {
                set_search_active(false);
                let had_query = !self.search_query.is_empty();
                self.search_query.clear();
                *self.query_state.borrow_mut() = String::new();
                widgets.search_entry.set_text("");
                if had_query {
                    self.populate();
                }
                self.focus_list();
            }
            ClipboardInput::SearchChanged(text) => {
                // Store the query now (cheap) but defer the re-filter
                // ~70 ms so a fast typist doesn't re-filter on every
                // keystroke. The gen check drops all but the last.
                self.search_query = text;
                self.search_gen = self.search_gen.wrapping_add(1);
                let generation = self.search_gen;
                let debounce_sender = sender.clone();
                gtk::glib::timeout_add_local_once(
                    std::time::Duration::from_millis(70),
                    move || {
                        // Fallible: menu teardown can outrun the debounce;
                        // `input()` on a dead runtime aborts the shell.
                        let _ = debounce_sender
                            .input_sender()
                            .send(ClipboardInput::ApplySearch(generation));
                    },
                );
            }
            ClipboardInput::ApplySearch(generation) => {
                if generation == self.search_gen {
                    *self.query_state.borrow_mut() = self.search_query.to_lowercase();
                    // Rebuild the model so every visible row re-binds and picks
                    // up the new highlight: a FilterListModel leaves surviving
                    // rows untouched, which would freeze a stale highlight from
                    // the previous keystroke.
                    self.populate();
                }
            }
            ClipboardInput::ParentRevealChanged(revealed) => {
                self.revealed = revealed;
                if revealed {
                    // Pick up Settings changes without a restart.
                    apply_density(root);
                    self.list_max_height = configured_list_max_height();
                    // Open fresh: any stale filter from a previous
                    // session is cleared so the full history shows.
                    set_search_active(false);
                    self.search_query.clear();
                    *self.query_state.borrow_mut() = String::new();
                    self.active_tab = ClipTab::All;
                    self.tab_state.set(ClipTab::All);
                    widgets.search_entry.set_text("");
                    // Always re-sync to current history on open (cheap:
                    // it's model data, not widgets) and clear `dirty`.
                    self.dirty = false;
                    // Resolve the matugen accent from a realized widget so the
                    // search highlight matches the theme (refreshed each open →
                    // picks up theme changes between opens).
                    set_match_accent(resolve_primary_var(&widgets.search_entry));
                    self.populate();
                    self.focus_list();
                }
            }
        }

        self.update_view(widgets, sender);
    }
}

impl ClipboardModel {
    /// Rebuild the *model* (not widgets) from the full history: refill
    /// the store with lightweight [`ClipRow`]s and recompute per-tab
    /// counts. The virtualized view materializes only visible rows from
    /// this on its own. Search-independent (the `/` filter narrows the
    /// view, the counts always reflect the whole history).
    fn populate(&mut self) {
        self.day_start.set(local_day_start());
        // Lightweight views (no raw `data` clone, category computed
        // once) — see [`ClipboardHistory::views`].
        let views = self.history.views();
        let mut counts = [0usize; ClipTab::ALL.len()];
        let mut objects: Vec<glib::Object> = Vec::with_capacity(views.len());
        for view in views {
            for (i, tab) in ClipTab::ALL.iter().enumerate() {
                if tab.matches_cat(view.category, view.pinned) {
                    counts[i] += 1;
                }
            }
            objects.push(glib::BoxedAnyObject::new(view).upcast());
        }
        self.tab_counts = counts;

        // Replace the whole store in ONE splice, not remove_all + N appends:
        // one items-changed → one re-filter instead of N. The FilterListModel
        // re-runs the current tab/search predicate over the new items, so a
        // tab/search switch just repopulates — no explicit `filter.changed()`.
        self.store.splice(0, self.store.n_items(), &objects);

        let n = self.filter_model.n_items();
        self.delete_button_visible = n > 0;
        if n > 0 {
            self.selection.set_selected(0);
        }
        self.scroll_to_top();
    }

    /// Defer to an idle tick so the layer surface has finished
    /// mapping/allocating, then select the top row and pull keyboard
    /// focus into the list (grabbing focus on a not-yet-mapped view
    /// silently no-ops — the "keys dead until I click" symptom).
    fn focus_list(&self) {
        let list_view = self.list_view.clone();
        let selection = self.selection.clone();
        gtk::glib::idle_add_local_once(move || {
            if selection.n_items() > 0 {
                selection.set_selected(0);
            }
            list_view.grab_focus();
        });
        self.scroll_to_top();
    }

    /// Show the top of the list, the first day header included: selecting
    /// row 0 scrolls only as far as the row itself.
    ///
    /// The ListView keeps the selected row in view on every layout, and the
    /// menu's reveal animation lays it out many times; so the list is held
    /// at the top for a moment (see `pin_top` in `init`) and let go early by
    /// any scroll or selection move.
    fn scroll_to_top(&self) {
        self.pin_top.set(true);
        if let Some(adj) = self.list_view.vadjustment() {
            adj.set_value(adj.lower());
        }
        let pin = self.pin_top.clone();
        gtk::glib::timeout_add_local_once(PIN_TOP_FOR, move || pin.set(false));
    }

    /// Clipboard id of the currently-selected (filtered) row, if any.
    fn selected_id(&self) -> Option<u64> {
        let pos = self.selection.selected();
        if pos == gtk::INVALID_LIST_POSITION {
            return None;
        }
        let obj = self.selection.item(pos)?;
        let bo = obj.downcast::<glib::BoxedAnyObject>().ok()?;
        let id = bo.borrow::<EntryView>().id;
        Some(id)
    }

    /// Move selection by `delta` rows within the filtered view, clamped,
    /// and scroll + focus it into view.
    fn move_selection(&self, delta: i32) {
        let n = self.selection.n_items() as i32;
        if n == 0 {
            return;
        }
        let cur = self.selection.selected();
        let cur = if cur == gtk::INVALID_LIST_POSITION {
            0
        } else {
            cur as i32
        };
        let next = (cur + delta).clamp(0, n - 1) as u32;
        self.pin_top.set(false);
        self.selection.set_selected(next);
        self.list_view
            .scroll_to(next, gtk::ListScrollFlags::FOCUS, None);
        if next == 0 {
            self.scroll_to_top();
        }
    }

    /// Jump selection to the first (`gg`) or last (`G`) filtered row and
    /// scroll + focus it into view. No-op on an empty list.
    fn jump_to_edge(&self, to_end: bool) {
        let n = self.selection.n_items();
        if n == 0 {
            return;
        }
        let pos = if to_end { n - 1 } else { 0 };
        self.pin_top.set(false);
        self.selection.set_selected(pos);
        self.list_view
            .scroll_to(pos, gtk::ListScrollFlags::FOCUS, None);
        if !to_end {
            self.scroll_to_top();
        }
    }
}

/// Decode a restored image's thumbnail on the blocking pool, store it in
/// the row's model data (so later binds paint it directly) and repaint the
/// row if it still shows entry `id`.
fn decode_pending_thumbnail(
    id: u64,
    history: ClipboardHistory,
    model_item: glib::BoxedAnyObject,
    list_item: glib::WeakRef<gtk::ListItem>,
    decoding: Rc<RefCell<std::collections::HashSet<u64>>>,
) {
    glib::spawn_future_local(async move {
        let resolved = gio::spawn_blocking(move || history.resolve_preview(id)).await;
        decoding.borrow_mut().remove(&id);
        let Ok(Some(preview)) = resolved else {
            return;
        };
        model_item.borrow_mut::<EntryView>().preview = preview.clone();
        let Some(list_item) = list_item.upgrade() else {
            return;
        };
        if row_id_of(&list_item) != Some(id) {
            return;
        }
        if let Some(rw) = unsafe { list_item.data::<RowWidgets>(ROW_DATA_KEY) }
            && let EntryPreview::Image {
                rgba,
                width,
                height,
            } = &preview
        {
            unsafe { rw.as_ref() }
                .picture
                .set_paintable(Some(&texture_of(rgba, *width, *height)));
        }
    });
}

/// Clipboard id of the row currently bound to a `ListItem`, read live
/// so a recycled row's overlay buttons always act on what they show.
fn row_id_of(list_item: &gtk::ListItem) -> Option<u64> {
    let obj = list_item.item()?;
    let bo = obj.downcast::<glib::BoxedAnyObject>().ok()?;
    let id = bo.borrow::<EntryView>().id;
    Some(id)
}

/// Build Pango markup for `text` with every case-insensitive occurrence of
/// `needle_lower` accent-coloured (`needle_lower` is already lower-cased).
/// `None` when the needle is empty or doesn't occur in `text` (the caller then
/// keeps the plain label — e.g. the match was in the truncated-off tail).
/// Char-aligned and Pango-escaped.
fn highlight_substring_markup(text: &str, needle_lower: &str, accent: &str) -> Option<String> {
    if needle_lower.is_empty() {
        return None;
    }
    let needle: Vec<char> = needle_lower.chars().collect();
    let chars: Vec<char> = text.chars().collect();
    // 1:1 lower-cased view so matched-char indices line up with `chars`.
    let lower: Vec<char> = chars
        .iter()
        .map(|c| c.to_lowercase().next().unwrap_or(*c))
        .collect();

    let mut matched = vec![false; chars.len()];
    let mut any = false;
    let mut i = 0;
    while i + needle.len() <= lower.len() {
        if lower[i..i + needle.len()] == needle[..] {
            for m in matched.iter_mut().skip(i).take(needle.len()) {
                *m = true;
            }
            any = true;
            i += needle.len();
        } else {
            i += 1;
        }
    }
    if !any {
        return None;
    }

    let mut markup = String::new();
    for (idx, ch) in chars.iter().enumerate() {
        let esc = gtk::glib::markup_escape_text(&ch.to_string());
        if matched[idx] {
            markup.push_str("<span foreground=\"");
            markup.push_str(accent);
            markup.push_str("\">");
            markup.push_str(esc.as_str());
            markup.push_str("</span>");
        } else {
            markup.push_str(esc.as_str());
        }
    }
    Some(markup)
}

/// The first `max` lines of `text`, with "…" when it goes on.
fn first_lines(text: &str, max: usize) -> std::borrow::Cow<'_, str> {
    match text.match_indices('\n').nth(max.saturating_sub(1)) {
        Some((cut, _)) => format!("{}…", text[..cut].trim_end()).into(),
        None => text.into(),
    }
}

/// A GPU texture for an RGBA thumbnail.
fn texture_of(rgba: &[u8], width: u32, height: u32) -> gdk::MemoryTexture {
    let bytes = glib::Bytes::from(rgba);
    gdk::MemoryTexture::new(
        width as i32,
        height as i32,
        gdk::MemoryFormat::R8g8b8a8,
        &bytes,
        (width * 4) as usize,
    )
}

/// Short type-badge code for the refined text categories (URL / colour /
/// code / email). `None` for plain Text / Image / File — those keep just
/// the per-row type glyph, so most rows carry no badge.
fn category_badge(cat: ClipCategory) -> Option<&'static str> {
    match cat {
        ClipCategory::Url => Some("URL"),
        ClipCategory::Code => Some("CODE"),
        ClipCategory::Email => Some("MAIL"),
        ClipCategory::Color => Some("COLOR"),
        ClipCategory::Text | ClipCategory::Image | ClipCategory::File => None,
    }
}

/// Build one keycap chip for the footer hint bar (shared `.kbd-chip`
/// contract): a row of `.kbd-key` caps followed by a `.kbd-caption`.
pub(crate) fn kbd_chip(caps: &[&str], caption: &str) -> gtk::Box {
    let chip = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    chip.add_css_class("kbd-chip");
    chip.set_valign(gtk::Align::Center);
    for cap in caps {
        let key = gtk::Label::new(Some(cap));
        key.add_css_class("kbd-key");
        chip.append(&key);
    }
    let caption_label = gtk::Label::new(Some(caption));
    caption_label.add_css_class("kbd-caption");
    chip.append(&caption_label);
    chip
}

/// The day section a row falls in, newest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum DaySection {
    Today,
    Yesterday,
    ThisWeek,
    Earlier,
}

impl DaySection {
    fn title(self) -> &'static str {
        match self {
            DaySection::Today => "Today",
            DaySection::Yesterday => "Yesterday",
            DaySection::ThisWeek => "This week",
            DaySection::Earlier => "Earlier",
        }
    }
}

const DAY: i64 = 86_400;

/// Section of an entry copied at `timestamp`, against local midnight today
/// (`day_start`, unix). "This week" is the five days before yesterday.
fn day_section(timestamp: OffsetDateTime, day_start: i64) -> DaySection {
    let t = timestamp.unix_timestamp();
    if t >= day_start {
        DaySection::Today
    } else if t >= day_start - DAY {
        DaySection::Yesterday
    } else if t >= day_start - 6 * DAY {
        DaySection::ThisWeek
    } else {
        DaySection::Earlier
    }
}

/// Local midnight today, as unix time.
fn local_day_start() -> i64 {
    let now = glib::DateTime::now_local().ok();
    now.and_then(|n| {
        glib::DateTime::new(
            &n.timezone(),
            n.year(),
            n.month(),
            n.day_of_month(),
            0,
            0,
            0.0,
        )
        .ok()
    })
    .map(|d| d.to_unix())
    .unwrap_or_else(|| {
        let now = OffsetDateTime::now_utc().unix_timestamp();
        now - now.rem_euclid(DAY)
    })
}

/// When a row was copied, for its metadata line. The section header names
/// the day, so a row shows the time of day: "just now" / "5m ago" within
/// the hour, "14:32" today and yesterday, "Mon 14:32" this week and
/// "3 Dec" (with the year when it isn't this one) before that.
fn row_time(timestamp: OffsetDateTime, day_start: i64) -> String {
    let then = timestamp.unix_timestamp();
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let ago = (now - then).max(0);
    if ago < 45 {
        return "just now".to_string();
    }
    if ago < 3600 {
        return format!("{}m ago", (ago / 60).max(1));
    }
    let Ok(local) = glib::DateTime::from_unix_local(then) else {
        return String::new();
    };
    let this_year = glib::DateTime::now_local().map(|n| n.year()).unwrap_or(0);
    let format = match day_section(timestamp, day_start) {
        DaySection::Today | DaySection::Yesterday => "%H:%M",
        DaySection::ThisWeek => "%a %H:%M",
        DaySection::Earlier if local.year() == this_year => "%e %b",
        DaySection::Earlier => "%e %b %Y",
    };
    local
        .format(format)
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// "248 chars", "1.2k chars · 14 lines".
fn text_size(chars: usize, lines: usize) -> String {
    let chars = if chars >= 1000 {
        format!("{:.1}k chars", chars as f64 / 1000.0)
    } else if chars == 1 {
        "1 char".to_string()
    } else {
        format!("{chars} chars")
    };
    if lines > 1 {
        format!("{chars}  ·  {lines} lines")
    } else {
        chars
    }
}

/// The character a key types, for type-to-search: printable and not one
/// of the list's own keys (`/`, `g`, `G`, `1`-`4`, space).
fn typed_char(keyval: gdk::Key) -> Option<char> {
    let c = keyval.to_unicode()?;
    let reserved = matches!(c, '/' | 'g' | 'G' | '1'..='4' | ' ');
    (!c.is_control() && !reserved).then_some(c)
}

#[cfg(test)]
mod tests {
    use super::{DAY, DaySection, day_section, first_lines, text_size};
    use time::OffsetDateTime;

    fn at(unix: i64) -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(unix).unwrap()
    }

    #[test]
    fn rows_fall_into_day_sections() {
        let midnight = 1_000 * DAY;
        assert_eq!(day_section(at(midnight + 5), midnight), DaySection::Today);
        assert_eq!(
            day_section(at(midnight - 1), midnight),
            DaySection::Yesterday
        );
        assert_eq!(
            day_section(at(midnight - DAY), midnight),
            DaySection::Yesterday
        );
        assert_eq!(
            day_section(at(midnight - DAY - 1), midnight),
            DaySection::ThisWeek
        );
        assert_eq!(
            day_section(at(midnight - 6 * DAY), midnight),
            DaySection::ThisWeek
        );
        assert_eq!(
            day_section(at(midnight - 6 * DAY - 1), midnight),
            DaySection::Earlier
        );
        // Newest first is section order: the sorter keeps the list's order.
        assert!(DaySection::Today < DaySection::Yesterday);
        assert!(DaySection::ThisWeek < DaySection::Earlier);
    }

    #[test]
    fn previews_stop_at_their_line_limit() {
        assert_eq!(first_lines("one line", 2), "one line");
        assert_eq!(first_lines("a\nb", 2), "a\nb");
        assert_eq!(first_lines("a\nb  \nc\nd", 2), "a\nb…");
        assert_eq!(
            first_lines("fn x() {\n  y\n  z\n}", 3),
            "fn x() {\n  y\n  z…"
        );
    }

    #[test]
    fn text_size_reads_naturally() {
        assert_eq!(text_size(1, 1), "1 char");
        assert_eq!(text_size(248, 1), "248 chars");
        assert_eq!(text_size(1234, 14), "1.2k chars  ·  14 lines");
    }
}
