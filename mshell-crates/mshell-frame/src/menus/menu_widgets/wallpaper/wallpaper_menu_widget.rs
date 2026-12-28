use crate::menus::kit;
use crate::menus::menu_widgets::clipboard::clipboard::kbd_chip;
use crate::menus::menu_widgets::wallpaper::parallelogram::ParallelogramPaintable;
use gtk4_layer_shell::{KeyboardMode, LayerShell};
use mshell_cache::wallpaper::{
    CycleDirection, DailyCaption, WallpaperStateStoreFields, current_wallpaper_path,
    cycle_wallpaper, daily_caption, default_wallpaper_path, set_wallpaper, wallpaper_store,
};
use mshell_common::scoped_effects::EffectScope;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{
    ConfigStoreFields, MatugenStoreFields, ThemeStoreFields, WallpaperStoreFields,
};
use mshell_config::schema::content_fit::ContentFit;
use mshell_config::schema::menu_widgets::MenuWidget;
use mshell_config::schema::themes::{
    MatugenContrast, MatugenMode, MatugenPreference, MatugenType, Themes,
};
use mshell_config::schema::wallpaper::ThemeFilterStrength;
use mshell_utils::scroll_extensions::wire_vertical_to_horizontal;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::prelude::*;
use relm4::gtk::{gdk, gdk_pixbuf, gio, glib};
use relm4::{Component, ComponentParts, ComponentSender, RelmWidgetExt, gtk};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, mpsc};
use tracing::info;

/// Bounded worker pool for wallpaper thumbnail decodes.
///
/// The `GridView` factory's `connect_bind` can fire for the whole
/// model at once — on first show, or whenever GTK realizes every
/// item to measure it — so a directory with a few hundred
/// wallpapers, times one bar per monitor, would otherwise spawn
/// hundreds of OS threads each loading an image, spiking RSS into
/// the gigabytes before they drain. Routing every decode through a
/// fixed handful of workers caps that: extra binds just queue.
fn decode_pool() -> &'static mpsc::Sender<Box<dyn FnOnce() + Send>> {
    static POOL: OnceLock<mpsc::Sender<Box<dyn FnOnce() + Send>>> = OnceLock::new();
    POOL.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<Box<dyn FnOnce() + Send>>();
        let rx = Arc::new(Mutex::new(rx));
        for _ in 0..6 {
            let rx = rx.clone();
            std::thread::spawn(move || {
                loop {
                    let job = rx.lock().unwrap().recv();
                    match job {
                        Ok(job) => job(),
                        Err(_) => break,
                    }
                }
            });
        }
        tx
    })
}

/// Hard cap on the decoded-thumbnail texture cache. See the comment at its
/// one insertion site for why a full clear on overflow, not a proper LRU.
const MAX_CACHED_THUMBNAILS: usize = 300;

fn is_image_file(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| {
            matches!(
                ext.to_lowercase().as_str(),
                "png" | "jpg" | "jpeg" | "webp" | "bmp" | "svg" | "tiff" | "tif"
            )
        })
}

/// What a key does in the wallpaper carousel. Arrows inside the grid and
/// Enter on a thumbnail are the `GridView`'s own (move, activate → apply).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CarouselKey {
    /// Down in the search field: move into the thumbnails.
    EnterGrid,
    /// Space on a thumbnail: apply a random wallpaper.
    Random,
}

fn carousel_key(key: gdk::Key, in_search: bool) -> Option<CarouselKey> {
    match key {
        gdk::Key::Down | gdk::Key::KP_Down if in_search => Some(CarouselKey::EnterGrid),
        gdk::Key::space | gdk::Key::KP_Space if !in_search => Some(CarouselKey::Random),
        _ => None,
    }
}

/// Which thumbnail takes the keyboard cursor when the grid gets focus: the
/// current wallpaper when it is shown, else the first one.
fn grid_focus_index(paths: &[String], current: Option<&str>) -> u32 {
    current
        .and_then(|cur| paths.iter().position(|p| p == cur))
        .unwrap_or(0) as u32
}

#[derive(Debug, Clone)]
pub(crate) struct WallpaperMenuWidgetModel {
    is_revealed: bool,
    dir_monitor: Option<gio::FileMonitor>,
    files: Vec<PathBuf>,
    list_store: gio::ListStore,
    _thumbnail_width: i32,
    thumbnail_height: i32,
    row_count: u32,
    filter: gtk::CustomFilter,
    /// The thumbnails as shown (search applied), for keyboard moves.
    filter_model: gtk::FilterListModel,

    wallpaper_directory: String,
    content_fit: ContentFit,

    settings_visible_child: String,

    /// Caption + link of the current wallpaper when it is a daily one.
    caption: Option<DailyCaption>,

    apply_theme_filter: bool,
    filter_strength: f64,

    matugen_preferences: gtk::StringList,
    active_matugen_preference: MatugenPreference,
    matugen_types: gtk::StringList,
    active_matugen_type: MatugenType,
    matugen_modes: gtk::StringList,
    active_matugen_mode: MatugenMode,
    matugen_contrast: f64,

    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum WallpaperMenuWidgetInput {
    ParentRevealChanged(bool),
    FileAdded(PathBuf),
    FileRemoved(PathBuf),
    FilesUpdated,
    FileClicked(PathBuf),
    SearchFilterChanged(String),
    SearchFilterActivate,
    ClearSearch,
    /// Move keyboard focus into the thumbnail grid.
    FocusGrid,
    /// Apply a random wallpaper (Space in the grid).
    RandomWallpaper,
    /// "Learn more" on the daily-wallpaper caption.
    OpenCaptionLink,
    /// The wallpaper changed: re-read its caption.
    CaptionEffect(Option<DailyCaption>),

    ChangeWallpaperDirectoryClicked,
    ContentFitChanged(ContentFit),
    ThemeFilterChanged(bool),
    FilterStrengthChanged(f64),

    MatugenPreferenceSelected(MatugenPreference),
    MatugenTypeSelected(MatugenType),
    MatugenModeSelected(MatugenMode),
    MatugenContrastSelected(f64),

    DirectoryEffect(String),
    ContentFitEffect(ContentFit),
    ThemeFilterEffect(bool),
    FilterStrengthEffect(f64),
    ThemeEffect(Themes),

    MatugenTypeEffect(MatugenType),
    MatugenPreferenceEffect(MatugenPreference),
    MatugenModeEffect(MatugenMode),
    MatugenContrastEffect(f64),
}

#[derive(Debug)]
pub(crate) enum WallpaperMenuWidgetOutput {}

pub(crate) struct WallpaperMenuWidgetInit {
    pub thumbnail_width: i32,
    pub thumbnail_height: i32,
    pub row_count: u32,
}

#[derive(Debug)]
pub(crate) enum WallpaperMenuWidgetCommandOutput {}

#[relm4::component(pub)]
impl Component for WallpaperMenuWidgetModel {
    type CommandOutput = WallpaperMenuWidgetCommandOutput;
    type Input = WallpaperMenuWidgetInput;
    type Output = WallpaperMenuWidgetOutput;
    type Init = WallpaperMenuWidgetInit;

    view! {
        #[root]
        #[name = "root"]
        gtk::Box {
            add_css_class: "wallpaper-menu-widget",
            set_orientation: gtk::Orientation::Vertical,

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                // Snap to the 4/8/12/16/24/32 spacing scale (DESIGN.md §1).
                set_margin_all: 24,
                set_spacing: 16,

                #[template]
                kit::Header {
                    #[template_child]
                    icon { set_icon_name: Some("wallpaper-symbolic") },
                    #[template_child]
                    title { set_label: MenuWidget::Wallpaper.display_name() },
                    #[template_child]
                    status {
                        #[watch]
                        set_label: model.wallpaper_directory.as_str(),
                    },
                    #[template_child]
                    tools {
                        gtk::Button {
                            add_css_class: "panel-action-btn",
                            set_icon_name: "folder-symbolic",
                            set_tooltip_text: Some("Change wallpaper folder"),
                            update_property: &[gtk::accessible::Property::Label("Change wallpaper folder")],
                            connect_clicked => WallpaperMenuWidgetInput::ChangeWallpaperDirectoryClicked,
                        },
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_hexpand: true,
                    set_spacing: 16,

                    #[name = "search_entry"]
                    gtk::Entry {
                        add_css_class: mshell_common::autofocus::CLASS,
                        set_placeholder_text: Some("Search"),
                        set_hexpand: true,
                        connect_changed[sender] => move |entry| {
                            sender.input(WallpaperMenuWidgetInput::SearchFilterChanged(entry.text().to_string()));
                        },
                        connect_activate[sender] => move |_| {
                            sender.input(WallpaperMenuWidgetInput::SearchFilterActivate);
                        },
                        set_icon_from_icon_name: (
                            gtk::EntryIconPosition::Secondary,
                            Some("close-symbolic")
                        ),
                        set_icon_activatable: (gtk::EntryIconPosition::Secondary, true),
                        connect_icon_press[sender] => move |_, pos| {
                            if pos == gtk::EntryIconPosition::Secondary {
                                sender.input(WallpaperMenuWidgetInput::ClearSearch);
                            }
                        },
                    },

                    gtk::DropDown {
                        set_width_request: 150,
                        set_halign: gtk::Align::Start,
                        set_model: Some(&gtk::StringList::new(&ContentFit::display_names())),
                        #[watch]
                        #[block_signal(handler)]
                        set_selected: model.content_fit.to_index(),
                        connect_selected_notify[sender] => move |dd| {
                            sender.input(WallpaperMenuWidgetInput::ContentFitChanged(
                                ContentFit::from_index(dd.selected())
                            ));
                        } @handler,
                    },

                    // Brightness and colours: set once, then in the way of
                    // the pictures.
                    #[name = "adjust_button"]
                    gtk::ToggleButton {
                        add_css_class: "ok-button-surface",
                        set_label: "Adjust",
                        set_tooltip_text: Some("Brightness and colors"),
                    },
                },

                #[name = "adjust"]
                gtk::Revealer {
                    set_transition_type: gtk::RevealerTransitionType::SlideDown,
                    set_transition_duration: mshell_common::motion::MEDIUM_MS,

                    #[wrap(Some)]
                    set_child = &gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: kit::GAP,

                        #[name = "brightness_slot"]
                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                        },

                        gtk::Stack {
                            #[watch]
                            set_visible_child_name: model.settings_visible_child.as_str(),
                            set_transition_type: gtk::StackTransitionType::Crossfade,
                            set_vhomogeneous: false,

                            add_named[Some("static")] = &gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_hexpand: false,
                                set_width_request: 200,
                                set_halign: gtk::Align::Start,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Horizontal,
                                    set_spacing: 16,

                                    gtk::Label {
                                        add_css_class: "label-medium-bold",
                                        set_halign: gtk::Align::Start,
                                        set_label: "Theme filter",
                                        set_hexpand: true,
                                    },

                                    gtk::Switch {
                                        set_valign: gtk::Align::Center,
                                        #[watch]
                                        #[block_signal(apply_theme_filter_handler)]
                                        set_active: model.apply_theme_filter,
                                        connect_state_set[sender] => move |_, enabled| {
                                            sender.input(WallpaperMenuWidgetInput::ThemeFilterChanged(enabled));
                                            glib::Propagation::Proceed
                                        } @apply_theme_filter_handler,
                                    }
                                },

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Horizontal,
                                    set_spacing: 16,

                                    gtk::Label {
                                        add_css_class: "label-medium-bold",
                                        set_halign: gtk::Align::Start,
                                        set_label: "Strength",
                                        set_hexpand: true,
                                    },

                                    gtk::SpinButton {
                                        set_valign: gtk::Align::Center,
                                        set_range: (0.0, 1.0),
                                        set_increments: (0.1, 0.1),
                                        set_digits: 2,
                                        #[watch]
                                        #[block_signal(filter_strength_handler)]
                                        set_value: model.filter_strength,
                                        connect_value_changed[sender] => move |s| {
                                            sender.input(WallpaperMenuWidgetInput::FilterStrengthChanged(s.value()));
                                        } @filter_strength_handler,
                                    },
                                },
                            },

                            add_named[Some("wallpaper")] = &gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_hexpand: false,
                                set_width_request: 200,
                                set_halign: gtk::Align::Start,
                                set_spacing: 16,

                                #[name = "matugen_type_dropdown"]
                                gtk::DropDown {
                                    set_width_request: 200,
                                    set_valign: gtk::Align::Center,
                                    set_model: Some(&model.matugen_types),
                                    #[watch]
                                    #[block_signal(type_handler)]
                                    set_selected: MatugenType::all()
                                        .iter()
                                        .position(|k| k == &model.active_matugen_type)
                                        .unwrap_or(0) as u32,
                                    connect_selected_notify[sender] => move |dd| {
                                        let idx = dd.selected() as usize;
                                        if let Some(kind) = MatugenType::all().get(idx) {
                                            sender.input(WallpaperMenuWidgetInput::MatugenTypeSelected(*kind));
                                        }
                                    } @type_handler,
                                },

                                #[name = "matugen_preference_dropdown"]
                                gtk::DropDown {
                                    set_width_request: 200,
                                    set_valign: gtk::Align::Center,
                                    set_model: Some(&model.matugen_preferences),
                                    #[watch]
                                    #[block_signal(preference_handler)]
                                    set_selected: MatugenPreference::all()
                                        .iter()
                                        .position(|k| k == &model.active_matugen_preference)
                                        .unwrap_or(0) as u32,
                                    connect_selected_notify[sender] => move |dd| {
                                        let idx = dd.selected() as usize;
                                        if let Some(kind) = MatugenPreference::all().get(idx) {
                                            sender.input(WallpaperMenuWidgetInput::MatugenPreferenceSelected(*kind));
                                        }
                                    } @preference_handler,
                                },

                                #[name = "matugen_mode_dropdown"]
                                gtk::DropDown {
                                    set_width_request: 200,
                                    set_valign: gtk::Align::Center,
                                    set_model: Some(&model.matugen_modes),
                                    #[watch]
                                    #[block_signal(mode_handler)]
                                    set_selected: MatugenMode::all()
                                        .iter()
                                        .position(|k| k == &model.active_matugen_mode)
                                        .unwrap_or(0) as u32,
                                    connect_selected_notify[sender] => move |dd| {
                                        let idx = dd.selected() as usize;
                                        if let Some(kind) = MatugenMode::all().get(idx) {
                                            sender.input(WallpaperMenuWidgetInput::MatugenModeSelected(*kind));
                                        }
                                    } @mode_handler,
                                },

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Horizontal,
                                    set_spacing: 16,

                                    gtk::Label {
                                        add_css_class: "label-medium-bold",
                                        set_halign: gtk::Align::Start,
                                        set_label: "Contrast",
                                        set_hexpand: true,
                                    },

                                    gtk::SpinButton {
                                        set_valign: gtk::Align::Center,
                                        set_range: (-1.0, 1.0),
                                        set_increments: (0.1, 0.1),
                                        set_digits: 2,
                                        #[watch]
                                        #[block_signal(matugen_contrast_handler)]
                                        set_value: model.matugen_contrast,
                                        connect_value_changed[sender] => move |s| {
                                            sender.input(WallpaperMenuWidgetInput::MatugenContrastSelected(s.value()));
                                        } @matugen_contrast_handler,
                                    },
                                },
                            },

                            add_named[Some("none")] = &gtk::Box {}
                        },
                    },
                },

                // Today's daily wallpaper: what it shows, who took it, and
                // a link to the page about it (Bing / NASA).
                gtk::Box {
                    add_css_class: "wallpaper-daily-caption",
                    set_orientation: gtk::Orientation::Horizontal,
                    set_spacing: 12,
                    #[watch]
                    set_visible: model.caption.is_some(),

                    gtk::Image {
                        add_css_class: "wallpaper-daily-caption-icon",
                        set_valign: gtk::Align::Center,
                        set_icon_name: Some("image-x-generic-symbolic"),
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_hexpand: true,
                        set_valign: gtk::Align::Center,
                        set_spacing: 2,

                        gtk::Label {
                            add_css_class: "wallpaper-daily-caption-title",
                            set_xalign: 0.0,
                            set_wrap: true,
                            set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            #[watch]
                            set_label: model.caption.as_ref().map(|c| c.headline()).unwrap_or(""),
                        },
                        gtk::Label {
                            add_css_class: "wallpaper-daily-caption-detail",
                            set_xalign: 0.0,
                            set_wrap: true,
                            set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            #[watch]
                            set_visible: model.caption.as_ref().is_some_and(|c| !c.detail().is_empty()),
                            #[watch]
                            set_label: model.caption.as_ref().map(|c| c.detail()).unwrap_or(""),
                        },
                        gtk::Label {
                            add_css_class: "wallpaper-daily-caption-credit",
                            set_xalign: 0.0,
                            set_wrap: true,
                            set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            #[watch]
                            set_visible: model.caption.as_ref().is_some_and(|c| !c.credit.is_empty()),
                            #[watch]
                            set_label: model.caption.as_ref().map(|c| c.credit.as_str()).unwrap_or(""),
                        },
                    },

                    gtk::Button {
                        add_css_class: "ok-button-surface",
                        set_valign: gtk::Align::Center,
                        set_label: "Learn more",
                        set_tooltip_text: Some("Open the page about this image"),
                        #[watch]
                        set_visible: model.caption.as_ref().is_some_and(|c| !c.link.is_empty()),
                        connect_clicked[sender] => move |_| {
                            sender.input(WallpaperMenuWidgetInput::OpenCaptionLink);
                        },
                    },
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_height_request: (model.thumbnail_height * 3) + 24,

                gtk::Overlay {

                    add_overlay = &gtk::Box {
                        add_css_class: "wallpaper-shadow",
                        set_hexpand: true,
                        set_vexpand: true,
                        set_can_target: false,
                    },

                    #[name = "scroll_window"]
                    gtk::ScrolledWindow {
                        set_hexpand: true,
                        set_vexpand: false,
                        set_vscrollbar_policy: gtk::PolicyType::Never,
                        set_hscrollbar_policy: gtk::PolicyType::External,
                        // Needed for the scroller to take the grid's
                        // three-row height — without it the window
                        // collapses and no thumbnails are visible.
                        // Memory is bounded by the decode pool, not
                        // by starving the view of items.
                        set_propagate_natural_height: true,

                        #[name = "grid_view"]
                        gtk::GridView {
                            set_orientation: gtk::Orientation::Horizontal,
                            #[watch]
                            set_visible: !model.files.is_empty(),
                            set_max_columns: model.row_count,
                            set_min_columns: model.row_count,
                            add_css_class: "wallpaper-grid",
                        }
                    },
                },

                gtk::Label {
                    #[watch]
                    set_visible: model.files.is_empty(),
                    set_css_classes: &["wallpaper-empty-message", "label-medium-bold"],
                    set_label: "No wallpapers available",
                },
            },

            // Keyboard hints (shared `.kbd-chip` caps, as in Clipboard).
            #[name = "hint_bar"]
            gtk::FlowBox {
                add_css_class: "wallpaper-hint-bar",
                set_orientation: gtk::Orientation::Horizontal,
                set_selection_mode: gtk::SelectionMode::None,
                set_halign: gtk::Align::Start,
                set_max_children_per_line: 6,
                set_column_spacing: 8,
                set_row_spacing: 4,
                set_homogeneous: false,
                set_can_focus: false,
            },
        }
    }

    fn init(
        params: Self::Init,
        _root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let list_store = gio::ListStore::new::<gtk::StringObject>();
        let filter = gtk::CustomFilter::new(|_| true);
        let filter_model =
            gtk::FilterListModel::new(Some(list_store.clone()), Some(filter.clone()));
        let selection = gtk::SingleSelection::new(Some(filter_model.clone()));
        selection.set_autoselect(false);
        selection.set_can_unselect(true);

        let factory = gtk::SignalListItemFactory::new();
        let texture_cache: Arc<Mutex<HashMap<String, gdk::MemoryTexture>>> = Arc::default();

        factory.connect_setup(move |_, list_item| {
            let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
            let picture = gtk::Picture::new();
            picture.set_content_fit(gtk::ContentFit::Cover);
            picture.set_width_request(params.thumbnail_width);
            picture.add_css_class("wallpaper-thumbnail");
            list_item.set_child(Some(&picture));
        });

        let cache = texture_cache.clone();
        factory.connect_bind(move |_, list_item| {
            let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
            let string_obj = list_item
                .item()
                .and_downcast::<gtk::StringObject>()
                .unwrap();
            let path_str = string_obj.string().to_string();
            let picture = list_item.child().and_downcast::<gtk::Picture>().unwrap();

            // Clear any previous texture while we load
            picture.set_paintable(gdk::Paintable::NONE);

            // Store the path we're loading so we can check for staleness
            unsafe { picture.set_data::<String>("loading-path", path_str.clone()) };

            // Check cache first
            {
                let cache = cache.lock().unwrap();
                if let Some(texture) = cache.get(&path_str) {
                    picture.set_paintable(Some(texture));
                    return;
                }
            }

            // Decode the thumbnail on the bounded worker pool — never a
            // thread per item (see `decode_pool`) — and hand the result
            // back over a oneshot we *await* on the main loop (see the
            // `spawn_future_local` below for why awaiting, not a blocking
            // recv, is what keeps the first open responsive).
            let (tx, rx) = tokio::sync::oneshot::channel::<(
                String,
                Option<(glib::Bytes, i32, i32, i32, bool)>,
            )>();

            let thumbnail_height = params.thumbnail_height;
            let _ = decode_pool().send(Box::new(move || {
                let result =
                    gdk_pixbuf::Pixbuf::from_file_at_scale(&path_str, -1, thumbnail_height, true)
                        .ok()
                        .map(|pixbuf: gdk_pixbuf::Pixbuf| {
                            let width = pixbuf.width();
                            let height = pixbuf.height();
                            let rowstride = pixbuf.rowstride();
                            let has_alpha = pixbuf.has_alpha();
                            let bytes = pixbuf.pixel_bytes().unwrap();
                            (bytes, width, height, rowstride, has_alpha)
                        });
                let _ = tx.send((path_str, result));
            }));

            // Await the decode from the main loop. GTK can realize a few
            // hundred tiles in one pass on first show; a blocking `recv`
            // inside an idle callback would freeze the loop until every
            // decode landed — that was the slow-first-open symptom.
            // Awaiting yields back to the loop, so tiles stream in as
            // each decode finishes and the surface stays responsive.
            let cache_insert = cache.clone();
            glib::spawn_future_local(async move {
                let Ok((path_str, result)) = rx.await else {
                    return;
                };

                let still_current = unsafe {
                    picture
                        .data::<String>("loading-path")
                        .map(|p| p.as_ref() == &path_str)
                        .unwrap_or(false)
                };

                if still_current && let Some((bytes, width, height, rowstride, has_alpha)) = result
                {
                    let format = if has_alpha {
                        gdk::MemoryFormat::R8g8b8a8
                    } else {
                        gdk::MemoryFormat::R8g8b8
                    };
                    let texture =
                        gdk::MemoryTexture::new(width, height, format, &bytes, rowstride as usize);

                    {
                        let mut cache = cache_insert.lock().unwrap();
                        // Bound decoded-texture memory: this cache is keyed by
                        // path and never shrinks on its own, so browsing
                        // through many wallpaper folders over a long session
                        // would otherwise grow it forever. Not a proper LRU
                        // (no per-entry recency tracking) — a full clear on
                        // overflow is a rare, cheap-enough blip for a menu
                        // this infrequently opened, and far simpler to get
                        // right than hand-rolled eviction bookkeeping.
                        if cache.len() >= MAX_CACHED_THUMBNAILS {
                            cache.clear();
                        }
                        cache.insert(path_str, texture.clone());
                    }

                    picture.set_paintable(Some(&texture));
                }
            });
        });

        factory.connect_unbind(|_, list_item| {
            let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
            let picture = list_item.child().and_downcast::<gtk::Picture>().unwrap();
            if let Some(paintable) = picture.paintable().and_downcast::<ParallelogramPaintable>() {
                paintable.set_texture(None);
            }
            picture.set_paintable(gdk::Paintable::NONE);
            // Clear the loading-path so any in-flight async load becomes stale
            unsafe { picture.set_data::<String>("loading-path", String::new()) };
        });

        let matugen_preferences = gtk::StringList::new(
            &MatugenPreference::all()
                .iter()
                .map(|p| p.label())
                .collect::<Vec<_>>(),
        );

        let matugen_types = gtk::StringList::new(
            &MatugenType::all()
                .iter()
                .map(|p| p.label())
                .collect::<Vec<_>>(),
        );

        let matugen_modes = gtk::StringList::new(
            &MatugenMode::all()
                .iter()
                .map(|p| p.label())
                .collect::<Vec<_>>(),
        );

        let mut effects = EffectScope::new();
        // Each applied wallpaper bumps the revision; its caption (if it is
        // a daily one) is a small sidecar read.
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let _revision = wallpaper_store().revision().get();
            let caption = current_wallpaper_path().and_then(|p| daily_caption(&p));
            sender_clone.input(WallpaperMenuWidgetInput::CaptionEffect(caption));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let wallpaper_dir = config.wallpaper().wallpaper_dir().get();
            sender_clone.input(WallpaperMenuWidgetInput::DirectoryEffect(wallpaper_dir))
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager().config().wallpaper().content_fit().get();
            sender_clone.input(WallpaperMenuWidgetInput::ContentFitEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .wallpaper()
                .apply_theme_filter()
                .get();
            sender_clone.input(WallpaperMenuWidgetInput::ThemeFilterEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .wallpaper()
                .theme_filter_strength()
                .get();
            sender_clone.input(WallpaperMenuWidgetInput::FilterStrengthEffect(value.get()));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager().config().theme().theme().get();
            sender_clone.input(WallpaperMenuWidgetInput::ThemeEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().matugen().scheme_type().get();
            sender_clone.input(WallpaperMenuWidgetInput::MatugenTypeEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().matugen().preference().get();
            sender_clone.input(WallpaperMenuWidgetInput::MatugenPreferenceEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().matugen().mode().get();
            sender_clone.input(WallpaperMenuWidgetInput::MatugenModeEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().matugen().contrast().get();
            sender_clone.input(WallpaperMenuWidgetInput::MatugenContrastEffect(value.get()));
        });

        let model = WallpaperMenuWidgetModel {
            is_revealed: false,
            dir_monitor: None,
            files: Vec::new(),
            list_store,
            _thumbnail_width: params.thumbnail_width,
            thumbnail_height: params.thumbnail_height,
            row_count: params.row_count,
            filter,
            filter_model: filter_model.clone(),

            wallpaper_directory: "".to_string(),
            content_fit: config_manager()
                .config()
                .wallpaper()
                .content_fit()
                .get_untracked(),

            settings_visible_child: "none".to_string(),
            caption: None,
            apply_theme_filter: config_manager()
                .config()
                .wallpaper()
                .apply_theme_filter()
                .get_untracked(),
            filter_strength: config_manager()
                .config()
                .wallpaper()
                .theme_filter_strength()
                .get_untracked()
                .get(),

            matugen_preferences,
            active_matugen_preference: config_manager()
                .config()
                .theme()
                .matugen()
                .preference()
                .get_untracked(),
            matugen_types,
            active_matugen_type: config_manager()
                .config()
                .theme()
                .matugen()
                .scheme_type()
                .get_untracked(),
            matugen_modes,
            active_matugen_mode: config_manager()
                .config()
                .theme()
                .matugen()
                .mode()
                .get_untracked(),
            matugen_contrast: config_manager()
                .config()
                .theme()
                .matugen()
                .contrast()
                .get_untracked()
                .get(),

            _effects: effects,
        };

        let widgets = view_output!();
        kit::closed_revealer(&widgets.adjust);
        let adjust = widgets.adjust.clone();
        widgets.adjust_button.connect_toggled(move |button| {
            button.set_class_active("selected", button.is_active());
            kit::reveal(&adjust, button.is_active());
        });

        widgets
            .brightness_slot
            .append(&mshell_settings::wallpaper_brightness::brightness_row(true));

        widgets.grid_view.set_model(Some(&selection));
        widgets.grid_view.set_factory(Some(&factory));

        let filter_model_clone = filter_model.clone();
        let sender_clone = sender.clone();
        widgets.grid_view.set_single_click_activate(true);
        widgets.grid_view.connect_activate(move |_, position| {
            if let Some(item) = filter_model_clone.item(position) {
                let string_obj = item.downcast_ref::<gtk::StringObject>().unwrap();
                let path = PathBuf::from(string_obj.string().as_str());
                sender_clone.input(WallpaperMenuWidgetInput::FileClicked(path));
            }
        });

        wire_vertical_to_horizontal(&widgets.scroll_window, 64.0);

        // Carousel keys: Down leaves the search for the thumbnails, Space
        // on a thumbnail picks a random wallpaper. Capture phase on the
        // grid so Space beats the GridView's own select binding.
        let search_keys = gtk::EventControllerKey::new();
        let key_sender = sender.clone();
        search_keys.connect_key_pressed(move |_, key, _, _| {
            if carousel_key(key, true) == Some(CarouselKey::EnterGrid) {
                key_sender.input(WallpaperMenuWidgetInput::FocusGrid);
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        widgets.search_entry.add_controller(search_keys);

        let grid_keys = gtk::EventControllerKey::new();
        grid_keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let key_sender = sender.clone();
        grid_keys.connect_key_pressed(move |_, key, _, _| {
            if carousel_key(key, false) == Some(CarouselKey::Random) {
                key_sender.input(WallpaperMenuWidgetInput::RandomWallpaper);
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        widgets.grid_view.add_controller(grid_keys);

        for (caps, caption) in [
            (&["\u{2193}"][..], "Thumbnails"),
            (&["\u{2190}", "\u{2192}"][..], "Browse"),
            (&["\u{21B5}"][..], "Apply"),
            (&["Space"][..], "Random"),
        ] {
            widgets.hint_bar.insert(&kbd_chip(caps, caption), -1);
        }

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
            WallpaperMenuWidgetInput::ParentRevealChanged(revealed) => {
                // If state is changing from hidden to revealed
                if revealed && !self.is_revealed {
                    if let Some(window) = widgets.root.toplevel_window() {
                        window.set_keyboard_mode(KeyboardMode::OnDemand);
                    }
                    // The search is focused by the frame (`mshell_common::autofocus`).
                    // if state is change from revealed to hidden
                } else if !revealed && self.is_revealed {
                    if let Some(window) = widgets.root.toplevel_window() {
                        window.set_keyboard_mode(KeyboardMode::None);
                    }
                    let entry_widget = widgets.search_entry.clone();
                    glib::timeout_add_local_once(
                        std::time::Duration::from_millis(200),
                        move || {
                            entry_widget.set_text("");
                        },
                    );
                }
                self.is_revealed = revealed;
            }
            WallpaperMenuWidgetInput::DirectoryEffect(wallpaper_dir) => {
                self.dir_monitor = None;
                self.files.clear();
                info!("dir changed: {}", wallpaper_dir);

                let path = std::path::Path::new(&wallpaper_dir);
                if path.is_dir() {
                    let dir = gio::File::for_path(path);

                    if let Ok(enumerator) = dir.enumerate_children(
                        gio::FILE_ATTRIBUTE_STANDARD_NAME,
                        gio::FileQueryInfoFlags::NONE,
                        gio::Cancellable::NONE,
                    ) {
                        while let Ok(Some(info)) = enumerator.next_file(gio::Cancellable::NONE) {
                            let child_path = path.join(info.name());
                            if is_image_file(&child_path) {
                                self.files.push(child_path);
                            }
                        }
                    }

                    if let Ok(monitor) =
                        dir.monitor_directory(gio::FileMonitorFlags::NONE, gio::Cancellable::NONE)
                    {
                        let sender = sender.clone();
                        monitor.connect_changed(move |_, file, _, event| {
                            let path = file.path().unwrap();
                            match event {
                                gio::FileMonitorEvent::ChangesDoneHint => {
                                    sender.input(WallpaperMenuWidgetInput::FileAdded(path));
                                }
                                gio::FileMonitorEvent::Deleted => {
                                    sender.input(WallpaperMenuWidgetInput::FileRemoved(path));
                                }
                                _ => {}
                            }
                        });
                        self.dir_monitor = Some(monitor);
                    }
                }
                // Always (re)build — even with no/invalid dir — so the bundled
                // margo default still shows as the first tile.
                sender.input(WallpaperMenuWidgetInput::FilesUpdated);
                self.wallpaper_directory = wallpaper_dir;
            }

            WallpaperMenuWidgetInput::FileAdded(path) => {
                if is_image_file(&path) && !self.files.contains(&path) {
                    self.files.push(path.clone());
                    let path_str = path.to_string_lossy().to_string();
                    let mut insert_pos = self.list_store.n_items();
                    for i in 0..self.list_store.n_items() {
                        if let Some(item) = self.list_store.item(i) {
                            let existing = item.downcast_ref::<gtk::StringObject>().unwrap();
                            if path_str.as_str() < existing.string().as_str() {
                                insert_pos = i;
                                break;
                            }
                        }
                    }
                    let string_obj = gtk::StringObject::new(&path_str);
                    self.list_store.insert(insert_pos, &string_obj);
                }
            }

            WallpaperMenuWidgetInput::FileRemoved(path) => {
                self.files.retain(|p| p != &path);
                let path_str = path.to_string_lossy().to_string();
                for i in 0..self.list_store.n_items() {
                    if let Some(item) = self.list_store.item(i) {
                        let existing = item.downcast_ref::<gtk::StringObject>().unwrap();
                        if existing.string().as_str() == path_str {
                            self.list_store.remove(i);
                            break;
                        }
                    }
                }
            }

            WallpaperMenuWidgetInput::FilesUpdated => {
                self.list_store.remove_all();
                // Bundled margo default first, so it's always reachable — even
                // before a wallpaper directory is configured.
                if let Some(def) = default_wallpaper_path()
                    && !self.files.iter().any(|p| p == &def)
                {
                    self.list_store
                        .append(&gtk::StringObject::new(&def.to_string_lossy()));
                }
                let mut sorted: Vec<_> = self.files.iter().collect();
                sorted.sort();
                for file_path in sorted {
                    let string_obj = gtk::StringObject::new(&file_path.to_string_lossy());
                    self.list_store.append(&string_obj);
                }
            }
            WallpaperMenuWidgetInput::FileClicked(path) => {
                set_wallpaper(&path);
            }
            WallpaperMenuWidgetInput::ChangeWallpaperDirectoryClicked => {
                let dialog = gtk::FileDialog::builder()
                    .title("Choose Wallpaper Directory")
                    .modal(true)
                    .build();

                dialog.select_folder(gtk::Window::NONE, gio::Cancellable::NONE, move |result| {
                    if let Ok(file) = result
                        && let Some(path) = file.path()
                    {
                        config_manager().update_config(|config| {
                            config.wallpaper.wallpaper_dir = path.to_string_lossy().to_string();
                        });
                    }
                });
            }
            WallpaperMenuWidgetInput::ClearSearch => {
                widgets.search_entry.set_text("");
            }
            WallpaperMenuWidgetInput::ContentFitChanged(content_fit) => {
                config_manager().update_config(|config| {
                    config.wallpaper.content_fit = content_fit;
                });
            }
            WallpaperMenuWidgetInput::ThemeFilterChanged(apply) => {
                config_manager().update_config(|config| {
                    config.wallpaper.apply_theme_filter = apply;
                })
            }
            WallpaperMenuWidgetInput::FilterStrengthChanged(strength) => config_manager()
                .update_config(|config| {
                    config.wallpaper.theme_filter_strength = ThemeFilterStrength::new(strength)
                }),
            WallpaperMenuWidgetInput::MatugenPreferenceSelected(preference) => {
                config_manager().update_config(|config| {
                    config.theme.matugen.preference = preference;
                });
            }
            WallpaperMenuWidgetInput::MatugenTypeSelected(scheme_type) => {
                config_manager().update_config(|config| {
                    config.theme.matugen.scheme_type = scheme_type;
                });
            }
            WallpaperMenuWidgetInput::MatugenModeSelected(mode) => {
                config_manager().update_config(|config| {
                    config.theme.matugen.mode = mode;
                });
            }
            WallpaperMenuWidgetInput::MatugenContrastSelected(contrast) => {
                config_manager().update_config(|config| {
                    config.theme.matugen.contrast = MatugenContrast::new(contrast);
                });
            }

            WallpaperMenuWidgetInput::ContentFitEffect(content_fit) => {
                self.content_fit = content_fit;
            }
            WallpaperMenuWidgetInput::ThemeFilterEffect(filter) => {
                self.apply_theme_filter = filter;
            }
            WallpaperMenuWidgetInput::FilterStrengthEffect(filter) => {
                self.filter_strength = filter;
            }
            WallpaperMenuWidgetInput::SearchFilterActivate => {
                // Enter in the search applies the first match.
                if let Some(path) = self
                    .filter_model
                    .item(0)
                    .and_downcast::<gtk::StringObject>()
                    .map(|s| PathBuf::from(s.string().as_str()))
                {
                    set_wallpaper(&path);
                }
            }
            WallpaperMenuWidgetInput::FocusGrid => {
                let n = self.filter_model.n_items();
                if n > 0 {
                    let paths: Vec<String> = (0..n)
                        .filter_map(|i| {
                            self.filter_model
                                .item(i)
                                .and_downcast::<gtk::StringObject>()
                        })
                        .map(|s| s.string().to_string())
                        .collect();
                    let current =
                        current_wallpaper_path().map(|p| p.to_string_lossy().into_owned());
                    let pos = grid_focus_index(&paths, current.as_deref());
                    widgets.grid_view.scroll_to(
                        pos,
                        gtk::ListScrollFlags::FOCUS | gtk::ListScrollFlags::SELECT,
                        None,
                    );
                }
            }
            WallpaperMenuWidgetInput::RandomWallpaper => {
                cycle_wallpaper(CycleDirection::Random);
            }
            WallpaperMenuWidgetInput::OpenCaptionLink => {
                // `daily_caption` keeps only http(s) links.
                if let Some(link) = self.caption.as_ref().map(|c| c.link.as_str())
                    && !link.is_empty()
                    && let Err(e) = mshell_process::desktop::open(link)
                {
                    tracing::warn!("wallpaper caption: open {link}: {e}");
                }
            }
            WallpaperMenuWidgetInput::CaptionEffect(caption) => self.caption = caption,
            WallpaperMenuWidgetInput::SearchFilterChanged(text) => {
                let text_lower = text.to_lowercase();
                self.filter.set_filter_func(move |obj| {
                    if text_lower.is_empty() {
                        return true;
                    }
                    let string_obj = obj.downcast_ref::<gtk::StringObject>().unwrap();
                    let path = string_obj.string().to_lowercase();
                    // Match on the filename only, not the full path
                    std::path::Path::new(path.as_str())
                        .file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|name| name.contains(text_lower.as_str()))
                });
            }
            WallpaperMenuWidgetInput::ThemeEffect(theme) => {
                if theme == Themes::Wallpaper {
                    self.settings_visible_child = "wallpaper".to_string();
                } else if theme == Themes::Default {
                    self.settings_visible_child = "none".to_string();
                } else {
                    self.settings_visible_child = "static".to_string();
                }
            }
            WallpaperMenuWidgetInput::MatugenTypeEffect(matugen_type) => {
                self.active_matugen_type = matugen_type;
            }
            WallpaperMenuWidgetInput::MatugenPreferenceEffect(preference) => {
                self.active_matugen_preference = preference;
            }
            WallpaperMenuWidgetInput::MatugenModeEffect(matugen_mode) => {
                self.active_matugen_mode = matugen_mode;
            }
            WallpaperMenuWidgetInput::MatugenContrastEffect(matugen_contrast) => {
                self.matugen_contrast = matugen_contrast;
            }
        }

        self.update_view(widgets, sender);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn down_leaves_the_search_and_space_picks_random_in_the_grid() {
        assert_eq!(
            carousel_key(gdk::Key::Down, true),
            Some(CarouselKey::EnterGrid)
        );
        assert_eq!(
            carousel_key(gdk::Key::KP_Down, true),
            Some(CarouselKey::EnterGrid)
        );
        assert_eq!(
            carousel_key(gdk::Key::space, false),
            Some(CarouselKey::Random)
        );
        // In the search Space types a space; in the grid Down moves a row.
        assert_eq!(carousel_key(gdk::Key::space, true), None);
        assert_eq!(carousel_key(gdk::Key::Down, false), None);
        // Enter and the arrows are the GridView's own.
        assert_eq!(carousel_key(gdk::Key::Return, false), None);
        assert_eq!(carousel_key(gdk::Key::Left, false), None);
    }

    #[test]
    fn grid_focus_starts_on_the_current_wallpaper() {
        let paths = ["/w/a.jpg", "/w/b.jpg", "/w/c.jpg"].map(String::from);
        assert_eq!(grid_focus_index(&paths, Some("/w/b.jpg")), 1);
        assert_eq!(grid_focus_index(&paths, Some("/elsewhere.jpg")), 0);
        assert_eq!(grid_focus_index(&paths, None), 0);
        assert_eq!(grid_focus_index(&[], Some("/w/a.jpg")), 0);
    }
}
