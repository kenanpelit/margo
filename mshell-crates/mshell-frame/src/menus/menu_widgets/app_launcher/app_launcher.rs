//! Unified app launcher menu — search entry + result list backed
//! by a [`LauncherRuntime`].
//!
//! Replaces the legacy app-only widget: every result row (apps,
//! calculator, session actions, settings shortcuts, `>run`) flows
//! through the same provider trait + scoring + frecency pipeline.
//! The widget itself only owns UI state (filter string, selection
//! index) and delegates everything else to the runtime.
//!
//! ## Keyboard model
//!
//! Power-user bindings inspired by walker (quick-activate) and
//! noctalia (Tab cycle, Delete, …):
//!
//! | Key                  | Action                              |
//! |---|---|
//! | `↓` / `Ctrl+N` / `Ctrl+J` | select next                    |
//! | `↑` / `Ctrl+P` / `Ctrl+K` | select previous                |
//! | `PageDown`           | jump 10 rows forward                |
//! | `PageUp`             | jump 10 rows backward               |
//! | `Tab`                | next provider category              |
//! | `Shift+Tab`          | previous provider category          |
//! | `Enter`              | activate selected                   |
//! | `Ctrl+Enter`         | provider's alt action (if any)      |
//! | `Ctrl+1` .. `Ctrl+9` | activate the Nth result             |
//! | `Ctrl+Shift+P`       | toggle pin on selected (★)          |
//! | `Ctrl+Delete`        | delete frecency/history entry       |
//! | `Ctrl+E`             | toggle fuzzy / exact-substring mode |
//! | `Ctrl+R`             | resume last query                   |
//! | `Esc`                | close                               |
//!
//! Ctrl+N rather than Alt+N for quick activate because margo's
//! compositor config uses Alt+N for user-defined dispatches; the
//! launcher would otherwise have to fight the compositor's bind.
//!
//! Note: we use **Ctrl+Shift+P** for pin (instead of plain Ctrl+P)
//! because Ctrl+P is the historical "previous selection" emacs
//! binding the launcher already exposes — overloading it would
//! break a long-standing muscle-memory shortcut.

use super::footer::{KEYS, empty_title, result_count_label};
use crate::common_widgets::segmented::{Segmented, SegmentedStyle};
use crate::menus::kit;
use crate::menus::menu_widgets::app_launcher::apps_provider::AppsProvider;
use crate::menus::menu_widgets::app_launcher::clipboard_provider::ClipboardProvider;
use crate::menus::menu_widgets::app_launcher::downloads_provider::DownloadsProvider;
use crate::menus::menu_widgets::app_launcher::launcher_row::{
    LauncherRowInit, LauncherRowInput, LauncherRowModel, LauncherRowOutput,
    SECTION_HEADER_PROVIDER, resolve_primary_var, set_match_accent,
};
use crate::menus::menu_widgets::app_launcher::tags_provider::TagsProvider;
use crate::menus::menu_widgets::app_launcher::timers_provider::TimersProvider;
use crate::menus::menu_widgets::app_launcher::windows_provider::WindowsProvider;
use mshell_common::dynamic_box::dynamic_box::{
    DynamicBoxFactory, DynamicBoxInit, DynamicBoxInput, DynamicBoxModel,
};
use mshell_common::dynamic_box::generic_widget_controller::{
    GenericWidgetController, GenericWidgetControllerExtSafe,
};
use mshell_common::scoped_effects::EffectScope;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{
    ConfigStoreFields, IconsStoreFields, LauncherStoreFields, PassStoreFields, ThemeStoreFields,
};
use mshell_launcher::providers::{
    ArchLinuxPkgsProvider, BluetoothProvider, CalculatorProvider, CaseConvertProvider,
    CommandProvider, EmojiProvider, FileSearchProvider, MctlProvider, NvimProvider, PassProvider,
    PlayerctlProvider, ProviderListProvider, ScriptsProvider, SessionProvider, SettingsProvider,
    SshProvider, SymbolsProvider, SystemdProvider, TmuxProvider, WebappProvider, WebsearchProvider,
    WireplumberProvider, YoutubeProvider,
};
use mshell_launcher::{DisplayItem, FrecencyStore, LauncherItem, LauncherRuntime};
use reactive_graph::traits::*;
use relm4::gtk::glib;
use relm4::gtk::prelude::*;
use relm4::gtk::{RevealerTransitionType, ScrolledWindow, gdk, gio, pango};
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Per-output scope id for the preview-swatch CssProvider. Each launcher (one
/// per monitor) registers its provider **display-wide**, so without a unique
/// selector every launcher's `.launcher-preview-swatch` rule would target
/// every monitor's swatch — the last one loaded winning and its colour bleeding
/// across outputs. Tagging each swatch with a distinct class scopes its
/// provider to its own widget.
static SWATCH_SCOPE_SEQ: AtomicU64 = AtomicU64::new(0);

pub(crate) struct AppLauncherModel {
    dynamic_box: Controller<DynamicBoxModel<DisplayItem, String>>,
    /// The categories, one segment each, in the runtime's order.
    tabs: Segmented,
    /// Runtime owns the providers + frecency + pins. Wrapped in
    /// `RefCell` because the Apps provider needs to be mutated
    /// (toggle show_hidden) from within the widget's update path
    /// while the runtime simultaneously borrows providers
    /// immutably during `query()`. Two-borrow split via
    /// `Rc<AppsProvider>` on the side.
    pub(super) runtime: RefCell<LauncherRuntime>,
    /// Shared handle to the Apps provider so we can toggle the
    /// `show_hidden` flag without going through the runtime.
    apps_provider: Rc<AppsProvider>,
    /// Closes the launcher menu. Set in init; called after every
    /// item activation. RefCell<Option<...>> so the closure can
    /// be stamped post-construction without an extra cell on the
    /// model type.
    close_sender: RefCell<Option<Box<dyn Fn() + 'static>>>,
    filter: String,
    pub(super) results: Vec<DisplayItem>,
    /// Stable id of the currently-selected row. We store the id
    /// rather than an index so reordering between keystrokes
    /// doesn't strand the highlight on a different row.
    pub(super) selected_id: Option<String>,
    /// The same for rows that are built later than the selection is told
    /// (the list takes its items as a message): they read it here.
    selected_now: Rc<RefCell<String>>,
    /// Cached label for the active provider category — drives the
    /// tab-strip highlight without re-asking the runtime on every
    /// repaint.
    active_category: String,
    is_revealed: bool,
    /// Detail for the selected result (right preview pane). `None`
    /// hides the pane so the list fills the width.
    current_preview: Option<mshell_launcher::LauncherPreview>,
    /// Per-widget provider that paints the colour swatch's background;
    /// reloaded with the selected colour in `refresh_preview`.
    swatch_provider: gtk::CssProvider,
    /// Last CSS loaded into `swatch_provider`. Loading CSS triggers a
    /// display-wide restyle, so we skip the reload when the swatch
    /// hasn't changed — otherwise every Ctrl+N/K keystroke paid for a
    /// global restyle and the list crawled.
    swatch_css: String,
    /// Unique CSS class scoping this launcher's swatch provider to its own
    /// output (see [`SWATCH_SCOPE_SEQ`]).
    swatch_scope: String,
    /// Settings → Launcher knobs, mirrored live from the config store.
    show_preview: bool,
    compact_rows: bool,
    large_app_icons: bool,
    /// Pending debounce timer for the search box. Typing only updates
    /// `filter` immediately; the (provider-sweep + row-clone) recompute
    /// is coalesced so a fast burst of keystrokes runs it once.
    ///
    /// Shared `Rc<Cell<…>>` (not a plain `Option`) so the one-shot
    /// closure can clear *its own* handle the moment it fires —
    /// before the queued `ApplyFilter` is processed. Without that, a
    /// keystroke landing in the window between "timer fired (source
    /// auto-destroyed)" and "`ApplyFilter` ran" would call
    /// `SourceId::remove()` on an already-removed source, which panics
    /// in glib; from this main-loop context that panic can't unwind
    /// and aborts the whole process.
    search_debounce: Rc<Cell<Option<glib::SourceId>>>,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum AppLauncherInput {
    /// A keystroke in the search box. Updates `filter` immediately and
    /// schedules a debounced `ApplyFilter` (see the handler) so a fast
    /// burst doesn't re-sweep every provider per key.
    SearchTyped(String),
    /// Recompute for the current `filter` *now* — used for programmatic
    /// filter changes (open / category switch) that shouldn't wait for
    /// the debounce.
    FilterChanged(String),
    /// Debounce timer fired: recompute for whatever `filter` the latest
    /// `SearchTyped` left in place.
    ApplyFilter,
    /// Plain Enter on the search entry — activate the currently-
    /// selected row.
    Activate,
    /// Ctrl+Enter — activate the selected row's *alt* action (the
    /// provider's `alt_action`, if any; otherwise falls back to
    /// the regular activation).
    AltActivate,
    ParentRevealChanged(bool),
    DownPressed,
    UpPressed,
    /// PageDown — jump 10 rows forward.
    PageDownPressed,
    /// PageUp — jump 10 rows backward.
    PageUpPressed,
    /// User pressed Enter on a specific row (via mouse click or
    /// Tab+Enter on the focused row). Carries the row id.
    ActivateRow(String),
    /// Alt+N — activate the row with quick_key = N. Carries the
    /// digit (1..=9) so the handler can find the matching row.
    QuickActivate(u8),
    /// Tab — cycle to the next provider category (Apps → Actions →
    /// Search → Help → All → …). `delta` is +1 or -1.
    CycleCategory(i32),
    /// Direct-jump to a named category. Fired by mouse-click on a
    /// category pill in the tab strip.
    SelectCategory(String),
    /// Ctrl+Shift+P — toggle pin on the selected item.
    TogglePin,
    /// Ctrl+Delete — remove the selected item from its provider's
    /// frecency / history store (provider must opt in via
    /// `can_delete`).
    DeleteEntry,
    /// Ctrl+E — toggle fuzzy ↔ exact-substring matching.
    ToggleExactSearch,
    /// Ctrl+R — repopulate the search entry with the last query
    /// the launcher saw before closing.
    ResumeLastQuery,
    /// Programmatic search-text swap — used by the
    /// `ProviderListProvider` cheatsheet to drop the chosen
    /// prefix's example query into the search entry so the user
    /// can refine + Enter from there. Distinguished from
    /// `FilterChanged` because we *also* need to update the
    /// `gtk::Entry`'s visible text, not just the internal
    /// filter state.
    SetSearchText(String),
    ShowHiddenAppsChanged,
    ThemeChanged,
    /// Settings → Launcher toggle changed (preview / density / icons).
    LauncherConfigChanged,
    /// Right-click context menu → Pin/Unpin. Carries the
    /// item's `usage_key` so the runtime can persist the toggle
    /// regardless of which row is currently keyboard-selected.
    TogglePinFromRow(String),
    /// Right-click context menu → Hide/Unhide.
    ToggleHiddenFromRow(String),
    /// A provider's off-thread data refresh (Bluetooth / audio / media)
    /// landed — re-run the current query so the freshly-loaded rows appear
    /// without the user typing. Sent from a worker thread via the input
    /// sender.
    ResultsRefreshed,
}

#[derive(Debug)]
pub(crate) enum AppLauncherOutput {
    CloseMenu,
}

pub(crate) struct AppLauncherInit {}

#[derive(Debug)]
pub(crate) enum AppLauncherCommandOutput {}

#[relm4::component(pub)]
impl Component for AppLauncherModel {
    type CommandOutput = AppLauncherCommandOutput;
    type Input = AppLauncherInput;
    type Output = AppLauncherOutput;
    type Init = AppLauncherInit;

    view! {
        #[root]
        #[name = "root"]
        gtk::Box {
            // Base class + Settings-driven modifiers (density / icon size).
            #[watch]
            set_css_classes: &{
                let mut v = vec!["launcher"];
                if model.compact_rows {
                    v.push("launcher-compact");
                }
                if model.large_app_icons {
                    v.push("launcher-large-icons");
                }
                v
            },
            set_orientation: gtk::Orientation::Vertical,
            // Fill the parent menu surface's allocation — the
            // outer width is **owned by the config** (via
            // `config.menus.app_launcher_menu.minimum_width`,
            // which the user can tweak from Settings → Menus).
            // No hardcoded `set_width_request` here: an earlier
            // pass pinned the root at 370 px to chase a jitter
            // bug, but that floor silently overrode any value the
            // user picked smaller than the parent allocation, so
            // the Settings spinner became read-only in practice.
            set_spacing: kit::GAP,
            set_hexpand: true,
            set_halign: gtk::Align::Fill,
            set_vexpand: true,
            set_valign: gtk::Align::Fill,

            // Search capsule — one rounded field holding the magnifier, the
            // entry and two quiet toggles (fuzzy/exact, hidden apps). The
            // whole capsule lights up while the entry has the focus, which it
            // gets as soon as the launcher opens (`mshell_common::autofocus`).
            gtk::Box {
                add_css_class: "launcher-search",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 4,

                gtk::Image {
                    add_css_class: "launcher-search-icon",
                    set_icon_name: Some("system-search-symbolic"),
                    set_valign: gtk::Align::Center,
                },

                #[name = "search_entry"]
                gtk::Entry {
                    add_css_class: mshell_common::autofocus::CLASS,
                    add_css_class: "ok-entry",
                    add_css_class: "launcher-search-entry",
                    set_placeholder_text: Some("Search apps, windows, = calc, > commands…"),
                    set_hexpand: true,
                    // Fallible sends, never `input()`: `changed` also fires
                    // when the entry text is set programmatically (e.g. the
                    // open-clear at `ParentRevealChanged`) or as the widget
                    // tree is disposed on teardown. From this glib signal
                    // trampoline a panic can't unwind — `input()` on a
                    // shut-down runtime would abort the whole process.
                    connect_changed[sender] => move |entry| {
                        let _ = sender
                            .input_sender()
                            .send(AppLauncherInput::SearchTyped(entry.text().to_string()));
                    },
                    connect_activate[sender] => move |_| {
                        let _ = sender.input_sender().send(AppLauncherInput::Activate);
                    },
                },

                // Fuzzy (~) / exact (=) matching — a toggle, same as Ctrl+E.
                #[name = "exact_indicator"]
                gtk::Button {
                    #[watch]
                    set_css_classes: if model.runtime.borrow().is_exact_search() {
                        &["launcher-search-toggle", "launcher-exact-mode", "active"]
                    } else {
                        &["launcher-search-toggle", "launcher-exact-mode"]
                    },
                    #[watch]
                    set_label: if model.runtime.borrow().is_exact_search() { "=" } else { "~" },
                    #[watch]
                    set_tooltip_text: Some(if model.runtime.borrow().is_exact_search() {
                        "Exact matching (Ctrl+E for fuzzy)"
                    } else {
                        "Fuzzy matching (Ctrl+E for exact)"
                    }),
                    update_property: &[gtk::accessible::Property::Label("Toggle exact matching")],
                    set_can_focus: false,
                    set_valign: gtk::Align::Center,
                    connect_clicked[sender] => move |_| {
                        sender.input(AppLauncherInput::ToggleExactSearch);
                    },
                },

                gtk::Button {
                    #[watch]
                    set_css_classes: if model.apps_provider.show_hidden() {
                        &["launcher-search-toggle", "active"]
                    } else {
                        &["launcher-search-toggle"]
                    },
                    #[watch]
                    set_tooltip_text: Some(if model.apps_provider.show_hidden() {
                        "Hidden apps are shown"
                    } else {
                        "Show hidden apps"
                    }),
                    update_property: &[gtk::accessible::Property::Label("Show hidden apps")],
                    set_can_focus: false,
                    set_valign: gtk::Align::Center,
                    connect_clicked[sender] => move |_| {
                        sender.input(AppLauncherInput::ShowHiddenAppsChanged);
                    },

                    #[name = "image"]
                    gtk::Image {
                        #[watch]
                        set_icon_name: if model.apps_provider.show_hidden() {
                            Some("eye-symbolic")
                        } else {
                            Some("eye-off-symbolic")
                        },
                    }
                }
            },

            // The categories. Tab / Shift+Tab walk through them.
            #[name = "tabs_slot"]
            gtk::Box {},

            // Two-zone content: result list (left) + preview pane
            // (right). The preview hides when the selection yields no
            // detail, so the list reclaims the full width.
            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: kit::GAP,
                set_vexpand: true,

                // The list, with a centred empty state laid over it when
                // nothing matches.
                gtk::Overlay {
                    set_hexpand: true,
                    set_vexpand: true,

                #[wrap(Some)]
                #[name = "scrolled_window"]
                set_child = &ScrolledWindow {
                    add_css_class: "launcher-list",
                    // The fill of a row ends at the round corners of the card.
                    set_overflow: gtk::Overflow::Hidden,
                    set_vscrollbar_policy: gtk::PolicyType::Automatic,
                    set_hscrollbar_policy: gtk::PolicyType::Never,
                    // As tall as its rows, up to the room there is.
                    set_propagate_natural_height: true,
                    set_valign: gtk::Align::Start,
                    #[watch]
                    set_visible: !model.results.is_empty(),
                    // Don't let an extra-long row name push the
                    // launcher wider than the parent's allocation —
                    // labels inside each row already ellipsize, so
                    // capping the natural width here is what makes
                    // the cap actually fire.
                    set_propagate_natural_width: false,
                    set_hexpand: true,

                    #[name = "apps_box"]
                    gtk::Box {
                        set_hexpand: true,
                    },
                },

                add_overlay = &gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 4,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                    set_can_target: false,
                    #[watch]
                    set_visible: model.results.is_empty(),

                    gtk::Label {
                        add_css_class: "ok-row-title",
                        #[watch]
                        set_label: &empty_title(&model.filter),
                        set_wrap: true,
                        set_wrap_mode: pango::WrapMode::WordChar,
                        set_justify: gtk::Justification::Center,
                        set_max_width_chars: 40,
                    },
                    gtk::Label {
                        add_css_class: "ok-row-detail",
                        set_label: "The Help tab shows what can be asked",
                        set_wrap: true,
                        set_justify: gtk::Justification::Center,
                        set_max_width_chars: 40,
                    },
                },
                },

                gtk::Box {
                    set_css_classes: &["ok-card", "launcher-preview"],
                    set_valign: gtk::Align::Start,
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 6,
                    set_width_request: 220,
                    #[watch]
                    set_visible: model.show_preview && model.current_preview.is_some(),

                    gtk::Label {
                        add_css_class: "ok-row-title",
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        #[watch]
                        set_label: model
                            .current_preview
                            .as_ref()
                            .map(|p| p.title.as_str())
                            .unwrap_or(""),
                    },

                    #[name = "preview_swatch"]
                    gtk::Box {
                        add_css_class: "launcher-preview-swatch",
                        set_height_request: 44,
                        #[watch]
                        set_visible: model
                            .current_preview
                            .as_ref()
                            .map(|p| matches!(p.kind, mshell_launcher::PreviewKind::Color))
                            .unwrap_or(false),
                    },

                    gtk::Label {
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        #[watch]
                        set_css_classes: if matches!(
                            model.current_preview.as_ref().map(|p| &p.kind),
                            Some(mshell_launcher::PreviewKind::Mono)
                        ) {
                            &["launcher-preview-body", "mono"]
                        } else {
                            &["launcher-preview-body"]
                        },
                        #[watch]
                        set_label: model
                            .current_preview
                            .as_ref()
                            .map(|p| p.body.as_str())
                            .unwrap_or(""),
                    },
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,

                gtk::Label {
                    add_css_class: "ok-hint",
                    #[watch]
                    set_label: &result_count_label(model.results.len()),
                    set_hexpand: true,
                    set_xalign: 0.0,
                },
                gtk::Label {
                    add_css_class: "ok-hint",
                    set_label: KEYS,
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let apps_provider = Rc::new(AppsProvider::new());

        let settings_provider = SettingsProvider::new(Rc::new(move |section_id| {
            mshell_settings::open_settings_at_section(section_id);
        }));

        let mut runtime = LauncherRuntime::new(FrecencyStore::load());
        let sender_for_provider_list = sender.clone();
        let provider_list_provider = ProviderListProvider::new(Rc::new(move |text: &str| {
            let _ = sender_for_provider_list
                .input_sender()
                .send(AppLauncherInput::SetSearchText(text.to_string()));
        }));
        let sender_for_search = sender.clone();
        let make_search_setter = move || {
            let s = sender_for_search.clone();
            Rc::new(move |text: &str| {
                let _ = s
                    .input_sender()
                    .send(AppLauncherInput::SetSearchText(text.to_string()));
            }) as Rc<dyn Fn(&str) + 'static>
        };
        let websearch_provider = WebsearchProvider::new()
            .with_search_setter(make_search_setter())
            // `web` favourites follow Settings → Launcher; re-read on open.
            .with_sites_resolver(Box::new(|| {
                let launcher = config_manager().config().launcher();
                (
                    launcher.clone().web_sites().get_untracked(),
                    launcher.web_site_favicons().get_untracked(),
                )
            }));
        let archpkgs_provider =
            ArchLinuxPkgsProvider::new().with_search_setter(make_search_setter());

        runtime.register(Box::new(AppsProviderHandle(apps_provider.clone())));
        runtime.register(Box::new(WindowsProvider::new()));
        runtime.register(Box::new(TagsProvider::new()));
        runtime.register(Box::new(TimersProvider::new()));
        runtime.register(Box::new(DownloadsProvider::new()));
        runtime.register(Box::new(CalculatorProvider::new()));
        runtime.register(Box::new(SessionProvider::new()));
        runtime.register(Box::new(MctlProvider::new()));
        runtime.register(Box::new(settings_provider));
        runtime.register(Box::new(ClipboardProvider::new()));
        runtime.register(Box::new(ScriptsProvider::new()));
        runtime.register(Box::new(SymbolsProvider::new()));
        runtime.register(Box::new(EmojiProvider::new()));
        runtime.register(Box::new(CaseConvertProvider::new()));
        runtime.register(Box::new(websearch_provider));
        runtime.register(Box::new(provider_list_provider));
        runtime.register(Box::new(super::keys_provider::KeysProvider));
        runtime.register(Box::new(PlayerctlProvider::new()));
        runtime.register(Box::new(archpkgs_provider));
        runtime.register(Box::new(
            YoutubeProvider::new()
                .with_search_setter(make_search_setter())
                .with_downloader(Rc::new(|url: &str, audio: bool| {
                    let mode = if audio {
                        crate::downloads::engine::Mode::Audio
                    } else {
                        crate::downloads::engine::Mode::Video
                    };
                    crate::downloads::add(url, mode);
                })),
        ));
        // `fs`: scope / extra folders / USB disks follow Settings → Launcher
        // → File search (re-read per query; launcher rows write back).
        runtime.register(Box::new(
            FileSearchProvider::new()
                .with_settings(
                    Box::new(super::fs_settings::read),
                    Rc::new(super::fs_settings::save),
                )
                .with_search_setter(make_search_setter()),
        ));
        // `fc`: text inside the `fs` folders; editor from Settings.
        runtime.register(Box::new(
            mshell_launcher::providers::ContentSearchProvider::new(Box::new(
                super::fs_settings::content,
            )),
        ));
        // Same favicon switch as `web` sites (Settings → Launcher).
        runtime.register(Box::new(WebappProvider::new(|| {
            config_manager()
                .config()
                .launcher()
                .web_site_favicons()
                .get_untracked()
        })));
        runtime.register(Box::new(WireplumberProvider::new()));
        runtime.register(Box::new(BluetoothProvider::new()));
        runtime.register(Box::new(SshProvider::new()));
        runtime.register(Box::new(TmuxProvider::new()));
        // `nv`: the projects folder follows Settings → Launcher; re-read on open.
        runtime.register(Box::new(NvimProvider::new(Box::new(|| {
            config_manager()
                .config()
                .launcher()
                .nvim_projects_dir()
                .get_untracked()
        }))));
        runtime.register(Box::new(
            crate::agents::launcher::ClaudeSessionsProvider::new(),
        ));
        runtime.register(Box::new(
            mshell_launcher::providers::AiProvider::new()
                .with_settings_resolver(Box::new(crate::agents::settings::ask_settings)),
        ));
        runtime.register(Box::new(
            SystemdProvider::new().with_search_setter(make_search_setter()),
        ));
        // pass: store path follows Settings → Launcher (else
        // $PASSWORD_STORE_DIR / ~/.password-store). Resolver re-reads on
        // each open, so the setting applies without a shell restart.
        runtime.register(Box::new(
            PassProvider::with_resolver(Box::new(|| {
                let configured = config_manager()
                    .config()
                    .pass()
                    .store_path()
                    .get_untracked();
                let trimmed = configured.trim();
                if trimmed.is_empty() {
                    mshell_launcher::providers::pass::default_store_dir()
                } else if let Some(rest) = trimmed.strip_prefix("~/") {
                    std::env::var_os("HOME")
                        .map(|h| std::path::PathBuf::from(h).join(rest))
                        .unwrap_or_else(|| std::path::PathBuf::from(trimmed))
                } else {
                    std::path::PathBuf::from(trimmed)
                }
            }))
            // Clipboard timeout / typing delays / autotype keys follow
            // Settings → Launcher → Password store; re-read on each open.
            .with_options(Box::new(pass_options)),
        ));
        runtime.register(Box::new(
            CommandProvider::new().with_search_setter(make_search_setter()),
        ));

        let sender_for_rows = sender.clone();
        let selected_now = Rc::new(RefCell::new(String::new()));
        let selected_for_rows = selected_now.clone();
        let factory = DynamicBoxFactory::<DisplayItem, String> {
            id: Box::new(|d| d.item.id.clone()),
            create: Box::new(move |d| {
                let controller: Controller<LauncherRowModel> = LauncherRowModel::builder()
                    .launch(LauncherRowInit {
                        display: clone_display_item(d),
                        selected: *selected_for_rows.borrow() == d.item.id,
                    })
                    .forward(sender_for_rows.input_sender(), |out| match out {
                        LauncherRowOutput::Activated(id) => AppLauncherInput::ActivateRow(id),
                        LauncherRowOutput::TogglePin(key) => {
                            AppLauncherInput::TogglePinFromRow(key)
                        }
                        LauncherRowOutput::ToggleHidden(key) => {
                            AppLauncherInput::ToggleHiddenFromRow(key)
                        }
                    });
                Box::new(controller) as Box<dyn GenericWidgetController>
            }),
            update: Some(Box::new(|controller, d| {
                if let Some(ctrl) = controller.downcast_ref::<Controller<LauncherRowModel>>() {
                    let _ = ctrl
                        .sender()
                        .send(LauncherRowInput::DisplayChanged(clone_display_item(d)));
                }
            })),
        };

        let dynamic: Controller<DynamicBoxModel<DisplayItem, String>> = DynamicBoxModel::builder()
            .launch(DynamicBoxInit {
                factory,
                orientation: gtk::Orientation::Vertical,
                // One card: the rows touch, a hairline parts them.
                spacing: 0,
                transition_type: RevealerTransitionType::SlideDown,
                transition_duration_ms: 0,
                reverse: false,
                retain_entries: true,
                allow_drag_and_drop: false,
            })
            .detach();

        // Keyboard navigation — the full power-user binding set. See
        // module-level docs for the table. Capture phase so our
        // handler runs *before* the search entry's default Tab
        // behaviour (which moves focus to the next widget and would
        // otherwise swallow Tab before our category-cycle code
        // could see it).
        let key_controller = gtk::EventControllerKey::new();
        key_controller.set_propagation_phase(gtk::PropagationPhase::Capture);
        let sender_clone = sender.clone();
        key_controller.connect_key_pressed(move |_, key, _, modifier| {
            let ctrl = modifier.contains(gdk::ModifierType::CONTROL_MASK);
            let shift = modifier.contains(gdk::ModifierType::SHIFT_MASK);
            let alt = modifier.contains(gdk::ModifierType::ALT_MASK);

            // Ctrl+1..Ctrl+9 → quick activate. Handled first so the
            // digit keys don't fall through to the search entry as
            // typed input. Bound to Ctrl rather than Alt because
            // margo's compositor config already uses Alt+N for
            // user-defined dispatches; the launcher's keyboard
            // grab catches Ctrl+digit cleanly without colliding
            // with the compositor binds.
            if ctrl && !alt {
                let digit = match key {
                    gdk::Key::_1 => Some(1u8),
                    gdk::Key::_2 => Some(2),
                    gdk::Key::_3 => Some(3),
                    gdk::Key::_4 => Some(4),
                    gdk::Key::_5 => Some(5),
                    gdk::Key::_6 => Some(6),
                    gdk::Key::_7 => Some(7),
                    gdk::Key::_8 => Some(8),
                    gdk::Key::_9 => Some(9),
                    _ => None,
                };
                if let Some(n) = digit {
                    sender_clone.input(AppLauncherInput::QuickActivate(n));
                    return glib::Propagation::Stop;
                }
            }

            // Tab / Shift+Tab → category cycle. Replaces the old
            // "Tab = Down" binding — that's still available via
            // arrow keys / Ctrl+N. The category cycle is the
            // noctalia pattern and lets the user sweep through
            // provider buckets when the empty-browse list is too
            // long to scroll.
            if matches!(key, gdk::Key::Tab) && !ctrl && !alt {
                let delta = if shift { -1 } else { 1 };
                sender_clone.input(AppLauncherInput::CycleCategory(delta));
                return glib::Propagation::Stop;
            }
            if matches!(key, gdk::Key::ISO_Left_Tab) && !ctrl && !alt {
                sender_clone.input(AppLauncherInput::CycleCategory(-1));
                return glib::Propagation::Stop;
            }

            // Ctrl+Shift+P → toggle pin. Single Ctrl+P stays
            // bound to "previous selection" (emacs muscle memory).
            if ctrl && shift && matches!(key, gdk::Key::P | gdk::Key::p) {
                sender_clone.input(AppLauncherInput::TogglePin);
                return glib::Propagation::Stop;
            }

            // Ctrl+E → toggle exact-substring mode.
            if ctrl && !shift && !alt && matches!(key, gdk::Key::E | gdk::Key::e) {
                sender_clone.input(AppLauncherInput::ToggleExactSearch);
                return glib::Propagation::Stop;
            }

            // Ctrl+R → resume last query.
            if ctrl && !shift && !alt && matches!(key, gdk::Key::R | gdk::Key::r) {
                sender_clone.input(AppLauncherInput::ResumeLastQuery);
                return glib::Propagation::Stop;
            }

            // Ctrl+Delete → remove the selected frecency / history entry.
            // Bare Delete must keep flowing to the GtkEntry so forward-delete
            // edits the query text like Backspace already does.
            if matches!(key, gdk::Key::Delete) && ctrl && !shift && !alt {
                sender_clone.input(AppLauncherInput::DeleteEntry);
                return glib::Propagation::Stop;
            }

            // PageUp / PageDown → 10-row jump.
            if matches!(key, gdk::Key::Page_Down) {
                sender_clone.input(AppLauncherInput::PageDownPressed);
                return glib::Propagation::Stop;
            }
            if matches!(key, gdk::Key::Page_Up) {
                sender_clone.input(AppLauncherInput::PageUpPressed);
                return glib::Propagation::Stop;
            }

            // Ctrl+Enter → alt action.
            if ctrl && !shift && matches!(key, gdk::Key::Return | gdk::Key::KP_Enter) {
                sender_clone.input(AppLauncherInput::AltActivate);
                return glib::Propagation::Stop;
            }

            // Existing navigation: Down / Up / Ctrl+N|J / Ctrl+P|K.
            // (Ctrl+P pinning lives behind the *Shift* combo handled
            // above so the bare Ctrl+P emacs binding is preserved.)
            let is_down = matches!(key, gdk::Key::Down)
                || (ctrl
                    && !shift
                    && matches!(key, gdk::Key::n | gdk::Key::N | gdk::Key::j | gdk::Key::J));
            let is_up = matches!(key, gdk::Key::Up)
                || (ctrl
                    && !shift
                    && matches!(key, gdk::Key::p | gdk::Key::P | gdk::Key::k | gdk::Key::K));
            if is_down {
                sender_clone.input(AppLauncherInput::DownPressed);
                glib::Propagation::Stop
            } else if is_up {
                sender_clone.input(AppLauncherInput::UpPressed);
                glib::Propagation::Stop
            } else if matches!(key, gdk::Key::Escape) {
                let _ = sender_clone.output(AppLauncherOutput::CloseMenu);
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });

        let mut effect_scope = EffectScope::new();

        let sender_clone = sender.clone();
        effect_scope.push(move |_| {
            let _ = config_manager()
                .config()
                .theme()
                .icons()
                .app_icon_theme()
                .get();
            let _ = config_manager()
                .config()
                .theme()
                .icons()
                .apply_theme_filter()
                .get();
            let _ = config_manager().config().theme().theme().get();
            let _ = config_manager()
                .config()
                .theme()
                .icons()
                .filter_strength()
                .get();
            let _ = config_manager()
                .config()
                .theme()
                .icons()
                .monochrome_strength()
                .get();
            let _ = config_manager()
                .config()
                .theme()
                .icons()
                .contrast_strength()
                .get();
            sender_clone.input(AppLauncherInput::ThemeChanged);
        });

        // Live-track the Settings → Launcher toggles so changes apply
        // without reopening the launcher.
        let sender_clone = sender.clone();
        effect_scope.push(move |_| {
            let _ = config_manager().config().launcher().show_preview().get();
            let _ = config_manager().config().launcher().compact_rows().get();
            let _ = config_manager().config().launcher().large_app_icons().get();
            sender_clone.input(AppLauncherInput::LauncherConfigChanged);
        });

        // `AppInfoMonitor::get()` is a process-global singleton; this handler
        // outlives the launcher component (it's never disconnected). Use the
        // fallible sender, not `input()` — a bare `input()` on a dropped
        // runtime panics inside the glib trampoline, which can't unwind, and
        // aborts the whole shell (see the same guard in media_player.rs). A
        // failed send after teardown is a harmless no-op.
        let sender_clone = sender.clone();
        let monitor = gio::AppInfoMonitor::get();
        monitor.connect_changed(move |_| {
            let _ = sender_clone
                .input_sender()
                .send(AppLauncherInput::FilterChanged(String::new()));
        });

        // Let providers that refresh data off-thread (Bluetooth / audio /
        // media) ask us to re-run the current query when fresh rows land —
        // that's what keeps their `search`/`browse` off the GTK main thread
        // (no more ~1s freeze when Tab-ing onto the Actions/System tab).
        let refresh_sender = sender.input_sender().clone();
        runtime.set_refresh_notifier(std::sync::Arc::new(move || {
            let _ = refresh_sender.send(AppLauncherInput::ResultsRefreshed);
        }));

        runtime.on_opened();

        let close_sender_cell: RefCell<Option<Box<dyn Fn() + 'static>>> = RefCell::new(None);
        let sender_for_close = sender.clone();
        *close_sender_cell.borrow_mut() = Some(Box::new(move || {
            let _ = sender_for_close.output(AppLauncherOutput::CloseMenu);
        }));

        let active_category = runtime.active_category_label();
        let labels: Vec<String> = runtime.categories().into_iter().map(|c| c.label).collect();
        let tabs = category_tabs(&labels, &active_category, &sender);

        let model = AppLauncherModel {
            dynamic_box: dynamic,
            tabs,
            runtime: RefCell::new(runtime),
            apps_provider,
            close_sender: close_sender_cell,
            filter: String::new(),
            results: Vec::new(),
            selected_id: None,
            selected_now,
            active_category,
            is_revealed: false,
            current_preview: None,
            swatch_provider: gtk::CssProvider::new(),
            swatch_css: String::new(),
            swatch_scope: format!(
                "launcher-swatch-{}",
                SWATCH_SCOPE_SEQ.fetch_add(1, Ordering::Relaxed)
            ),
            show_preview: config_manager()
                .config()
                .launcher()
                .show_preview()
                .get_untracked(),
            compact_rows: config_manager()
                .config()
                .launcher()
                .compact_rows()
                .get_untracked(),
            large_app_icons: config_manager()
                .config()
                .launcher()
                .large_app_icons()
                .get_untracked(),
            search_debounce: Rc::new(Cell::new(None)),
            _effects: effect_scope,
        };

        let widgets = view_output!();
        widgets.apps_box.append(model.dynamic_box.widget());
        widgets.root.add_controller(key_controller);

        // Tag this launcher's swatch with its per-output scope class so the
        // display-wide provider below only styles this monitor's swatch, never
        // another output's (see `SWATCH_SCOPE_SEQ`).
        widgets.preview_swatch.add_css_class(&model.swatch_scope);

        // The colour-swatch background is painted by a dedicated
        // CssProvider (reloaded per selection in `refresh_preview`).
        // Registered display-wide — the per-widget `StyleContext::add_provider`
        // is deprecated in GTK4 — but scoped by the unique
        // `.launcher-preview-swatch.<scope>` selector so it can't bleed
        // across outputs.
        if let Some(display) = gtk::gdk::Display::default() {
            gtk::style_context_add_provider_for_display(
                &display,
                &model.swatch_provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }

        widgets.tabs_slot.append(model.tabs.root());

        sender.input(AppLauncherInput::FilterChanged(String::new()));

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
            AppLauncherInput::SearchTyped(filter) => {
                // Keep `filter` in lock-step with the entry, but coalesce
                // the expensive recompute: cancel any pending timer and
                // (re)arm a short one that fires `ApplyFilter`.
                self.filter = filter;
                // Cancel a still-pending debounce. `take()` yields `None`
                // once the one-shot has already fired (the closure clears
                // the slot below), so we never call `remove()` on an
                // auto-destroyed source — that panics in glib and, from a
                // main-loop callback, aborts the process.
                if let Some(id) = self.search_debounce.take() {
                    id.remove();
                }
                let s = sender.clone();
                let slot = self.search_debounce.clone();
                let id =
                    glib::timeout_add_local_once(std::time::Duration::from_millis(60), move || {
                        // Clear our own handle *before* dispatching so a
                        // keystroke that lands before `ApplyFilter` is
                        // processed sees an empty slot, not a dead SourceId.
                        slot.set(None);
                        // Fallible send: this timer can fire after the
                        // component is torn down, and `input()` would panic
                        // (→ abort) if the runtime is gone.
                        let _ = s.input_sender().send(AppLauncherInput::ApplyFilter);
                    });
                self.search_debounce.set(Some(id));
            }
            AppLauncherInput::ApplyFilter => {
                // The one-shot timer already auto-removed *and* cleared its
                // own slot when it fired; this `set(None)` is just a
                // belt-and-braces no-op. Never call `remove()` here.
                self.search_debounce.set(None);
                self.recompute_results();
                self.push_results_to_dynamic_box();
                self.broadcast_selection();
                reset_scroll_to_top(&widgets.scrolled_window);
                // Remember the query as soon as it's applied, not only on
                // close: the close-time snapshot was unreliable (the filter
                // can be cleared, or the reveal signal may not fire), which
                // left Ctrl+R with an empty `last_query` to resume. Non-empty
                // only, so clearing the search never wipes the last real query.
                if !self.filter.trim().is_empty() {
                    self.runtime.borrow_mut().remember_query(&self.filter);
                }
            }
            AppLauncherInput::FilterChanged(filter) => {
                // Programmatic / immediate path — cancel any pending
                // debounce so it can't fire later with a stale filter.
                if let Some(id) = self.search_debounce.take() {
                    id.remove();
                }
                self.filter = filter;
                self.recompute_results();
                self.push_results_to_dynamic_box();
                self.broadcast_selection();
                reset_scroll_to_top(&widgets.scrolled_window);
            }
            AppLauncherInput::Activate => {
                if let Some(id) = &self.selected_id.clone() {
                    self.activate_id(id, /*alt=*/ false);
                }
            }
            AppLauncherInput::AltActivate => {
                if let Some(id) = &self.selected_id.clone() {
                    self.activate_id(id, /*alt=*/ true);
                }
            }
            AppLauncherInput::ActivateRow(id) => {
                self.activate_id(&id, /*alt=*/ false);
            }
            AppLauncherInput::QuickActivate(n) => {
                // Activate the row whose quick_key matches N (1..9).
                let target = self
                    .results
                    .iter()
                    .find(|d| d.quick_key == n.to_string())
                    .map(|d| d.item.id.clone());
                if let Some(id) = target {
                    self.activate_id(&id, /*alt=*/ false);
                }
            }
            AppLauncherInput::CycleCategory(delta) => {
                let new_label = self.runtime.borrow_mut().cycle_category(delta);
                self.active_category = new_label;
                self.show_category();
                self.recompute_results();
                self.push_results_to_dynamic_box();
                self.broadcast_selection();
                reset_scroll_to_top(&widgets.scrolled_window);
            }
            AppLauncherInput::SelectCategory(label) => {
                let new_label = self.runtime.borrow_mut().select_category(&label);
                self.active_category = new_label;
                self.show_category();
                self.recompute_results();
                self.push_results_to_dynamic_box();
                self.broadcast_selection();
                reset_scroll_to_top(&widgets.scrolled_window);
            }
            AppLauncherInput::TogglePin => {
                // Pin operates on the selected item's usage_key —
                // if the item has none (calculator results, command
                // palette entries) the action is silently a no-op.
                let key = self
                    .selected_id
                    .as_ref()
                    .and_then(|id| self.results.iter().find(|d| &d.item.id == id))
                    .and_then(|d| d.item.usage_key.clone());
                if let Some(k) = key {
                    let _ = self.runtime.borrow_mut().toggle_pin(&k);
                    self.recompute_results();
                    self.push_results_to_dynamic_box();
                    self.broadcast_selection();
                    self.broadcast_pin_state();
                }
            }
            AppLauncherInput::DeleteEntry => {
                // Snapshot the selected item; ask the runtime
                // whether the owning provider claims it; delete +
                // re-query.
                let selected_item = self
                    .selected_id
                    .as_ref()
                    .and_then(|id| self.results.iter().find(|d| &d.item.id == id))
                    .map(|d| clone_launcher_item(&d.item));
                if let Some(item) = selected_item
                    && self.runtime.borrow().can_delete(&item)
                {
                    self.runtime.borrow_mut().delete_item(&item);
                    self.recompute_results();
                    self.push_results_to_dynamic_box();
                    self.broadcast_selection();
                }
            }
            AppLauncherInput::ToggleExactSearch => {
                let _ = self.runtime.borrow_mut().toggle_exact_search();
                // Re-run the current query under the new matcher.
                self.recompute_results();
                self.push_results_to_dynamic_box();
                self.broadcast_selection();
            }
            AppLauncherInput::ResumeLastQuery => {
                let last = self.runtime.borrow().last_query().to_string();
                if !last.is_empty() {
                    // set_text fires the entry's `changed` → SearchTyped →
                    // debounced recompute, so the resumed query re-runs.
                    widgets.search_entry.set_text(&last);
                    widgets.search_entry.grab_focus();
                    widgets.search_entry.set_position(-1);
                }
            }
            AppLauncherInput::SetSearchText(text) => {
                if should_switch_to_all_for_seeded_text(&self.active_category, &text) {
                    self.active_category = self.runtime.borrow_mut().select_category("All");
                    self.show_category();
                }
                widgets.search_entry.set_text(&text);
                widgets.search_entry.set_position(-1);
                widgets.search_entry.grab_focus();
            }
            AppLauncherInput::ShowHiddenAppsChanged => {
                let new_state = !self.apps_provider.show_hidden();
                self.apps_provider.set_show_hidden(new_state);
                self.recompute_results();
                self.push_results_to_dynamic_box();
                self.broadcast_selection();
            }
            AppLauncherInput::ResultsRefreshed => {
                // A background snapshot (Bluetooth / audio / media) finished
                // off-thread. Re-run the current query so the new rows show.
                // Only when on screen — a refresh that lands after close
                // shouldn't churn the UI.
                if self.is_revealed {
                    self.recompute_results();
                    self.push_results_to_dynamic_box();
                    self.broadcast_selection();
                }
            }
            AppLauncherInput::ParentRevealChanged(revealed) => {
                if revealed && !self.is_revealed {
                    // NB: keyboard mode is owned centrally by the frame's
                    // `sync_keyboard_mode` (Exclusive iff a menu is genuinely
                    // revealed). Do NOT flip it here: `ParentRevealChanged`
                    // is driven by the menu ScrolledWindow's `map` signal,
                    // which fires at startup even when the frame never
                    // revealed us — setting Exclusive here strands the whole
                    // invisible frame layer in keyboard focus (login trap).
                    self.runtime.borrow_mut().on_opened();
                    self.filter.clear();
                    widgets.search_entry.set_text("");
                    // Focus comes from the frame (`mshell_common::autofocus`):
                    // this handler also runs when the frame remaps for
                    // another menu, so a grab here stole that menu's focus.
                    // Resolve the matugen accent (`--primary`) from a realized
                    // widget so result rows can accent-colour matched query
                    // chars (fzf-style). Refreshed each open → picks up theme
                    // changes between opens.
                    set_match_accent(resolve_primary_var(&widgets.search_entry));
                    self.recompute_results();
                    self.push_results_to_dynamic_box();
                    self.broadcast_selection();
                } else if !revealed && self.is_revealed {
                    // Snapshot the current query for Ctrl+R the
                    // next time the launcher opens.
                    {
                        let mut rt = self.runtime.borrow_mut();
                        rt.remember_query(&self.filter);
                        rt.on_closed();
                        rt.flush();
                    }
                }
                self.is_revealed = revealed;
            }
            AppLauncherInput::DownPressed => {
                self.move_selection(1);
                self.broadcast_selection();
                self.ensure_selected_visible(&widgets.scrolled_window);
            }
            AppLauncherInput::UpPressed => {
                self.move_selection(-1);
                self.broadcast_selection();
                self.ensure_selected_visible(&widgets.scrolled_window);
            }
            AppLauncherInput::PageDownPressed => {
                self.move_selection(10);
                self.broadcast_selection();
                self.ensure_selected_visible(&widgets.scrolled_window);
            }
            AppLauncherInput::PageUpPressed => {
                self.move_selection(-10);
                self.broadcast_selection();
                self.ensure_selected_visible(&widgets.scrolled_window);
            }
            AppLauncherInput::ThemeChanged => {
                self.push_results_to_dynamic_box();
                self.broadcast_selection();
            }
            AppLauncherInput::LauncherConfigChanged => {
                let cfg = config_manager();
                self.show_preview = cfg.config().launcher().show_preview().get_untracked();
                self.compact_rows = cfg.config().launcher().compact_rows().get_untracked();
                self.large_app_icons = cfg.config().launcher().large_app_icons().get_untracked();
                // The `#[watch]` bindings on the root classes + preview
                // pane re-apply after this update returns.
            }
            AppLauncherInput::TogglePinFromRow(key) => {
                if !key.is_empty() {
                    let _ = self.runtime.borrow_mut().toggle_pin(&key);
                    self.recompute_results();
                    self.push_results_to_dynamic_box();
                    self.broadcast_selection();
                    self.broadcast_pin_state();
                }
            }
            AppLauncherInput::ToggleHiddenFromRow(key) => {
                if !key.is_empty() {
                    let _ = self.runtime.borrow_mut().toggle_hidden(&key);
                    // Hidden items vanish from browse mode on
                    // requery (empty filter); when the user has a
                    // non-empty filter the row stays visible but
                    // the context-menu label flips.
                    self.recompute_results();
                    self.push_results_to_dynamic_box();
                    self.broadcast_selection();
                }
            }
        }

        self.update_view(widgets, sender);
    }
}

impl AppLauncherModel {
    fn recompute_results(&mut self) {
        let mut results = self.runtime.borrow().query(&self.filter);
        // In the unfiltered "All" view the browse list is a recency/
        // frecency-mixed blend of every category. Regroup it into
        // category blocks (Apps → Actions → …) so the
        // in-list section headers have contiguous groups to caption.
        // `self.results` itself carries NO header rows — only real
        // items — so keyboard nav, quick-key numbering, activation and
        // pin/hide all keep operating on the pure result set. Headers
        // are synthesised for display only (see
        // `push_results_to_dynamic_box`).
        if self.headered_view() {
            let order = self.section_order();
            regroup_by_section(&mut results, &order);
        }
        self.results = results;
        self.selected_id = self.results.first().map(|d| d.item.id.clone());
        self.refresh_preview();
    }

    fn push_results_to_dynamic_box(&self) {
        let mut cloned: Vec<DisplayItem> =
            if self.headered_view() && self.distinct_section_count() > 1 {
                // Walk the (already category-grouped) results and drop a
                // non-interactive header row in front of each new group.
                // Only when the list actually spans 2+ categories — a lone
                // group needs no caption.
                let mut out: Vec<DisplayItem> = Vec::with_capacity(self.results.len() + 8);
                let mut current: Option<&str> = None;
                for d in &self.results {
                    let section = section_for_provider(&d.item.provider_name);
                    if current != Some(section) {
                        out.push(make_section_header(section));
                        current = Some(section);
                    }
                    out.push(clone_display_item(d));
                }
                out
            } else {
                self.results.iter().map(clone_display_item).collect()
            };
        // A source is worth a word only among others.
        let mut sources: Vec<&str> = self
            .results
            .iter()
            .map(|d| d.item.provider_name.as_str())
            .collect();
        sources.sort_unstable();
        sources.dedup();
        let mixed = sources.len() > 1;
        for d in &mut cloned {
            d.show_source = mixed && d.item.provider_name != SECTION_HEADER_PROVIDER;
        }
        let _ = self
            .dynamic_box
            .sender()
            .send(DynamicBoxInput::SetItems(cloned));
    }

    /// Move the tabs to the active category.
    fn show_category(&self) {
        let categories = self.runtime.borrow().categories();
        if let Some(i) = categories
            .iter()
            .position(|c| c.label == self.active_category)
        {
            self.tabs.set_active(i);
        }
    }

    /// Number of distinct display sections present in the current
    /// (regrouped) result set. Drives whether section headers are
    /// worth rendering.
    fn distinct_section_count(&self) -> usize {
        let mut seen: Vec<&str> = Vec::new();
        for d in &self.results {
            let section = section_for_provider(&d.item.provider_name);
            if !seen.contains(&section) {
                seen.push(section);
            }
        }
        seen.len()
    }

    /// True when the list should show grouped section headers — the
    /// unfiltered "All" tab (any specific category is already a single
    /// group, so it needs no headers; a typed query is fuzzy-ranked, so
    /// grouping would fight the match order).
    fn headered_view(&self) -> bool {
        self.active_category == "All" && self.filter.trim().is_empty()
    }

    /// Section labels in pill-strip order (minus the implicit "All").
    /// Drives both the regroup order and the header captions so the
    /// in-list groups match the tab strip the user already sees.
    fn section_order(&self) -> Vec<String> {
        self.runtime
            .borrow()
            .categories()
            .into_iter()
            .map(|c| c.label)
            .filter(|label| label != "All")
            .collect()
    }

    fn broadcast_selection(&self) {
        let selected = self.selected_id.clone().unwrap_or_default();
        self.selected_now.borrow_mut().clone_from(&selected);
        self.dynamic_box.model().for_each_entry(|_, entry| {
            if let Some(ctrl) = entry
                .controller
                .as_ref()
                .downcast_ref::<Controller<LauncherRowModel>>()
            {
                let _ = ctrl
                    .sender()
                    .send(LauncherRowInput::SelectionChanged(selected.clone()));
            }
        });
    }

    /// Send each row its fresh pin state. Called after a pin toggle
    /// — the DynamicBox reconciler keeps existing controllers
    /// (factory has `update: None`), so without this broadcast the
    /// ★ glyph would be stuck on the pre-toggle state until the
    /// row is rebuilt for some other reason. Maps by row id, so
    /// rows whose pin state didn't change still get the same value
    /// sent back to them (cheap and idempotent).
    fn broadcast_pin_state(&self) {
        // Build an id → pinned lookup once instead of an O(n²)
        // scan inside the per-entry callback.
        let pinned_by_id: std::collections::HashMap<String, bool> = self
            .results
            .iter()
            .map(|d| (d.item.id.clone(), d.pinned))
            .collect();
        self.dynamic_box.model().for_each_entry(|key, entry| {
            if let Some(pinned) = pinned_by_id.get(key)
                && let Some(ctrl) = entry
                    .controller
                    .as_ref()
                    .downcast_ref::<Controller<LauncherRowModel>>()
            {
                let _ = ctrl.sender().send(LauncherRowInput::PinChanged(*pinned));
            }
        });
    }

    fn move_selection(&mut self, delta: isize) {
        if self.results.is_empty() {
            self.selected_id = None;
            return;
        }
        let current = self
            .selected_id
            .as_ref()
            .and_then(|id| self.results.iter().position(|d| &d.item.id == id))
            .unwrap_or(0);
        let target = (current as isize + delta).clamp(0, self.results.len() as isize - 1) as usize;
        self.selected_id = Some(self.results[target].item.id.clone());
        self.refresh_preview();
    }

    /// The currently highlighted result, if any.
    fn selected_display_item(&self) -> Option<&DisplayItem> {
        let id = self.selected_id.as_ref()?;
        self.results.iter().find(|d| &d.item.id == id)
    }

    /// Recompute the preview pane for the current selection. Asks the
    /// owning provider via the runtime; paints the colour swatch when
    /// the preview is a `Color`.
    fn refresh_preview(&mut self) {
        self.current_preview = self
            .selected_display_item()
            .and_then(|d| self.runtime.borrow().preview_for(&d.item));
        let swatch = self.current_preview.as_ref().and_then(|p| p.swatch.clone());
        let css = match swatch {
            Some(hex) => format!(
                ".launcher-preview-swatch.{} {{ background-color: {hex}; }}",
                self.swatch_scope
            ),
            None => String::new(),
        };
        // Only reload when the swatch actually changed — `load_from_string`
        // forces a display-wide restyle, far too expensive to run on every
        // keyboard move.
        if css != self.swatch_css {
            self.swatch_provider.load_from_string(&css);
            self.swatch_css = css;
        }
    }

    fn activate_id(&mut self, id: &str, alt: bool) {
        let Some(display) = self.results.iter().find(|d| d.item.id == id) else {
            return;
        };
        // Snapshot the bits we need before borrowing the runtime
        // mutably — `record_usage` takes &mut.
        let usage_key = display.item.usage_key.clone();
        let item_clone = clone_launcher_item(&display.item);
        if let Some(key) = &usage_key {
            self.runtime.borrow_mut().record_usage(key);
        }
        if alt {
            // Provider's alt action if any; otherwise fall through
            // to the regular on_activate so Ctrl+Enter never feels
            // dead.
            let alt_fn = self.runtime.borrow().alt_action(&item_clone);
            match alt_fn {
                Some(f) => f(),
                None => (item_clone.on_activate)(),
            }
        } else {
            (item_clone.on_activate)();
        }
        // Navigation rows (a YouTube channel, a video's actions page) keep
        // the launcher open; the provider decides.
        let auto_close = should_auto_close_after_activation(id)
            && !self.runtime.borrow().keeps_open(&item_clone, alt);
        if auto_close {
            let _ = self.close_sender.borrow().as_ref().map(|s| s());
        }
    }

    fn ensure_selected_visible(&self, scrolled_window: &ScrolledWindow) {
        let vadj = scrolled_window.vadjustment();
        let Some(selected_key) = self.selected_id.clone() else {
            return;
        };
        let container = self.dynamic_box.widget().clone().upcast::<gtk::Widget>();
        for key in self.dynamic_box.model().order.iter() {
            if key != &selected_key {
                continue;
            }
            if let Some(entry) = self.dynamic_box.model().entries.get(key) {
                if !entry.revealer.is_visible() {
                    return;
                }
                let Some(bounds) = entry.revealer.compute_bounds(&container) else {
                    return;
                };
                let y = bounds.y() as f64;
                let height = bounds.height() as f64;
                let view_start = vadj.value();
                let view_end = view_start + vadj.page_size();
                if y < view_start {
                    vadj.set_value(y);
                } else if y + height > view_end {
                    vadj.set_value((y + height - vadj.page_size()).max(0.0));
                }
                return;
            }
        }
    }
}

fn reset_scroll_to_top(scrolled_window: &ScrolledWindow) {
    scrolled_window.vadjustment().set_value(0.0);
}

/// One segment per category, as wide as the menu.
fn category_tabs(
    labels: &[String],
    active: &str,
    sender: &ComponentSender<AppLauncherModel>,
) -> Segmented {
    let names: Vec<&str> = labels.iter().map(String::as_str).collect();
    let at = names.iter().position(|n| *n == active).unwrap_or(0);
    let (labels, sender) = (labels.to_vec(), sender.input_sender().clone());
    let tabs = Segmented::new(&names, at, SegmentedStyle::Capsule, move |i| {
        if let Some(label) = labels.get(i) {
            let _ = sender.send(AppLauncherInput::SelectCategory(label.clone()));
        }
    });
    tabs.root().set_hexpand(true);
    for button in tabs.buttons() {
        // The keys stay in the search field.
        button.set_can_focus(false);
        button.set_focus_on_click(false);
        // A narrow launcher shortens the names instead of growing.
        if let Some(label) = button.child().and_downcast::<gtk::Label>() {
            label.set_ellipsize(pango::EllipsizeMode::End);
        }
    }
    tabs
}

/// Clone helper for the LauncherItem field set.
fn clone_launcher_item(src: &LauncherItem) -> LauncherItem {
    LauncherItem {
        id: src.id.clone(),
        name: src.name.clone(),
        description: src.description.clone(),
        icon: src.icon.clone(),
        icon_is_path: src.icon_is_path,
        score: src.score,
        provider_name: src.provider_name.clone(),
        usage_key: src.usage_key.clone(),
        on_activate: src.on_activate.clone(),
    }
}

fn clone_display_item(src: &DisplayItem) -> DisplayItem {
    DisplayItem {
        item: clone_launcher_item(&src.item),
        pinned: src.pinned,
        quick_key: src.quick_key.clone(),
        hidden: src.hidden,
        match_indices: src.match_indices.clone(),
        show_source: src.show_source,
    }
}

/// Display section a result belongs to, keyed by its provider name.
/// Mirrors the launcher runtime's private `display_category_for`
/// collapse (Compositor / Run / System / Connect all fold into
/// "Actions"), so the in-list group captions line up 1:1 with the
/// category pill strip. Unknown providers fall into "Actions" (the
/// catch-all action bucket) so no row is ever dropped from the view.
fn section_for_provider(provider_name: &str) -> &'static str {
    match provider_name {
        "Apps" => "Apps",
        "Web search" | "Arch packages" => "Search",
        "Providers" | super::keys_provider::NAME => "Help",
        _ => "Actions",
    }
}

/// Stable-regroup the browse list into contiguous section blocks in
/// `section_order`, preserving each item's relative order within its
/// section (so score / frecency / pin ordering survives inside a
/// group). Any section not present in `section_order` (a future
/// provider) is appended after the known ones so nothing is lost.
/// Quick-keys are renumbered 1–9 top-to-bottom over the regrouped
/// order so the visible digits stay sequential down the list.
fn regroup_by_section(results: &mut Vec<DisplayItem>, section_order: &[String]) {
    if results.is_empty() {
        return;
    }
    let mut order: Vec<&str> = section_order.iter().map(String::as_str).collect();
    for d in results.iter() {
        let section = section_for_provider(&d.item.provider_name);
        if !order.contains(&section) {
            order.push(section);
        }
    }

    let mut grouped: Vec<DisplayItem> = Vec::with_capacity(results.len());
    for section in &order {
        for d in results.iter() {
            if section_for_provider(&d.item.provider_name) == *section {
                grouped.push(clone_display_item(d));
            }
        }
    }

    // Safety: only swap in the regrouped list if it accounts for every
    // row (it always should — `order` is built to cover all sections).
    if grouped.len() != results.len() {
        return;
    }
    for (idx, d) in grouped.iter_mut().enumerate() {
        d.quick_key = if idx < 9 {
            (idx + 1).to_string()
        } else {
            String::new()
        };
    }
    *results = grouped;
}

/// Build a synthetic, non-interactive section-header display item. The
/// row component recognises [`SECTION_HEADER_PROVIDER`] and renders it
/// as a dim caption; the id stays stable across reconciles.
fn make_section_header(section: &str) -> DisplayItem {
    DisplayItem {
        item: LauncherItem {
            id: format!("__section__:{section}"),
            name: section.to_string(),
            description: String::new(),
            icon: String::new(),
            icon_is_path: false,
            score: 0.0,
            provider_name: SECTION_HEADER_PROVIDER.to_string(),
            usage_key: None,
            on_activate: Rc::new(|| {}),
        },
        pinned: false,
        quick_key: String::new(),
        hidden: false,
        match_indices: Vec::new(),
        show_source: false,
    }
}

/// The pass provider's typing / clipboard options from the live config.
fn pass_options() -> mshell_launcher::providers::pass_autotype::PassOptions {
    use mshell_config::schema::config::PassAutotypeSeparator;
    use mshell_launcher::providers::pass_autotype::{PassOptions, Separator};
    let pass = config_manager().config().pass();
    PassOptions {
        clip_timeout_secs: pass.clone().clip_timeout_secs().get_untracked().max(1),
        type_delay_ms: pass.clone().type_delay_ms().get_untracked(),
        key_delay_ms: pass.clone().key_delay_ms().get_untracked(),
        separator: match pass.clone().autotype_separator().get_untracked() {
            PassAutotypeSeparator::Tab => Separator::Tab,
            PassAutotypeSeparator::Enter => Separator::Enter,
        },
        submit: pass.autotype_submit().get_untracked(),
    }
}

fn should_auto_close_after_activation(id: &str) -> bool {
    // Rows that seed the search entry are not final actions. Keep the
    // launcher open so selecting "player", "audio", "bt", "tag", "ssh",
    // "Google search", etc. immediately reveals the real result set.
    if id.starts_with("providers:")
        // The rows that name a key do nothing.
        || id.starts_with("keys:")
        || id.starts_with("websearch:engine:")
        || id == "archpkgs:engine"
        // `ai`: asking (and the answer streaming in) happens in place.
        || matches!(id, "ai:ask" | "ai:state" | "ai:hint")
    {
        return false;
    }

    // Settings owns its own visibility transition via the section-nav chain.
    !id.starts_with("settings:")
}

fn should_switch_to_all_for_seeded_text(active_category: &str, text: &str) -> bool {
    active_category == "Help" && !seeded_text_uses_explicit_provider(text)
}

fn seeded_text_uses_explicit_provider(text: &str) -> bool {
    let trimmed = text.trim_start();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.starts_with('>')
        || trimmed.starts_with('.')
        || trimmed.starts_with(':')
        || trimmed.starts_with(';')
    {
        return true;
    }
    matches!(
        trimmed.split_whitespace().next(),
        Some(
            "g" | "y"
                | "ddg"
                | "gh"
                | "aur"
                | "arch"
                | "wiki"
                | "p"
                | "pacman"
                | "audio"
                | "sink"
                | "bt"
                | "bluetooth"
                | "ssh"
                | "pass"
                | "tag"
                | "tags"
                | "win"
                | "windows"
                | "player"
                | "play"
        )
    )
}

/// Thin newtype wrapper that lets us hand a shared `Rc<AppsProvider>`
/// to the runtime (which wants `Box<dyn Provider>`) while keeping
/// our own clone for `show_hidden` toggling.
struct AppsProviderHandle(Rc<AppsProvider>);

impl mshell_launcher::Provider for AppsProviderHandle {
    fn name(&self) -> &str {
        self.0.name()
    }

    fn handles_search(&self) -> bool {
        self.0.handles_search()
    }

    fn handles_command(&self, q: &str) -> bool {
        self.0.handles_command(q)
    }

    fn commands(&self) -> Vec<LauncherItem> {
        self.0.commands()
    }

    fn search(&self, q: &str) -> Vec<LauncherItem> {
        self.0.search(q)
    }

    fn on_opened(&mut self) {
        // AppsProvider uses interior mutability (RefCell) so we
        // can call its mutable-looking ops through &self.
        self.0.refresh();
    }

    fn category(&self) -> &str {
        "Apps"
    }
}

#[cfg(test)]
mod tests {
    use super::should_switch_to_all_for_seeded_text;
    use super::{seeded_text_uses_explicit_provider, should_auto_close_after_activation};

    #[test]
    fn prefix_seed_rows_keep_launcher_open() {
        assert!(!should_auto_close_after_activation("providers:14"));
        assert!(!should_auto_close_after_activation("keys:2"));
        assert!(!should_auto_close_after_activation("websearch:engine:g"));
        assert!(!should_auto_close_after_activation("archpkgs:engine"));
    }

    #[test]
    fn final_action_rows_still_close_launcher() {
        assert!(should_auto_close_after_activation("player:transport:next"));
        assert!(should_auto_close_after_activation("audio:sink:62"));
        assert!(should_auto_close_after_activation("bt:AA:BB:CC:DD:EE:FF"));
        assert!(should_auto_close_after_activation("tags:3"));
        assert!(should_auto_close_after_activation("ssh:vhay"));
    }

    #[test]
    fn settings_rows_keep_existing_no_close_behavior() {
        assert!(!should_auto_close_after_activation("settings:launcher"));
    }

    #[test]
    fn help_no_prefix_seed_switches_to_all() {
        assert!(should_switch_to_all_for_seeded_text("Help", "firefox"));
        assert!(should_switch_to_all_for_seeded_text("Help", "kitty"));
        assert!(should_switch_to_all_for_seeded_text("Help", "2+2"));
        assert!(should_switch_to_all_for_seeded_text("Help", "lock"));
        assert!(should_switch_to_all_for_seeded_text("Help", "display"));
    }

    #[test]
    fn help_explicit_prefix_seed_stays_in_current_category() {
        assert!(!should_switch_to_all_for_seeded_text("Help", "g rust"));
        assert!(!should_switch_to_all_for_seeded_text("Help", "audio"));
        assert!(!should_switch_to_all_for_seeded_text("Help", "bt"));
        assert!(!should_switch_to_all_for_seeded_text("Help", "ssh vhay"));
        assert!(!should_switch_to_all_for_seeded_text("Help", "tag 3"));
        assert!(!should_switch_to_all_for_seeded_text("Help", "player"));
        assert!(!seeded_text_uses_explicit_provider("firefox"));
    }
}
