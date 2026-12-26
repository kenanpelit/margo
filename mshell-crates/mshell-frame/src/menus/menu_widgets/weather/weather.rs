use crate::menus::menu_widgets::weather::current::{CurrentInit, CurrentInput, CurrentModel};
use crate::menus::menu_widgets::weather::daily::{DailyInit, DailyInput, DailyModel};
use crate::menus::menu_widgets::weather::hourly::{HourlyInit, HourlyInput, HourlyModel};
use mshell_common::scoped_effects::EffectScope;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{ConfigStoreFields, GeneralStoreFields, SavedLocation};
use mshell_services::weather_service;
use mshell_utils::weather::{load_weather_cache, spawn_weather_watcher};
use reactive_graph::traits::Get;
use relm4::gtk::prelude::{
    AccessibleExtManual, BoxExt, ButtonExt, ListModelExt, OrientableExt, WidgetExt,
};
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};
use std::ops::Not;
use std::time::Duration;
use wayle_weather::{WeatherErrorKind, WeatherStatus};

const PAGE_CURRENT: &str = "current";
const PAGE_HOURLY: &str = "hourly";
const PAGE_DAILY: &str = "daily";

enum LoadingState {
    Loading,
    Loaded,
    Error,
}

pub(crate) struct WeatherModel {
    current_weather_controller: Option<Controller<CurrentModel>>,
    hourly_controller: Option<Controller<HourlyModel>>,
    daily_controller: Option<Controller<DailyModel>>,
    location: String,
    /// `true` for the standalone weather menu (bar pill) — Current,
    /// Hourly and Daily stack vertically, all visible at once. `false`
    /// for the dashboard embed — the original compact paged view behind
    /// prev/next buttons, so the dashboard layout stays unchanged.
    all_in_one: bool,
    current_page: WeatherPage,
    previous_button_sensitive: bool,
    next_button_sensitive: bool,
    loading_state: LoadingState,
    error_msg: String,
    /// Saved-location bookmarks + the dropdown's backing string list.
    /// The list is spliced in place on change (never `set_model` under
    /// `#[watch]`, which spins the main loop — see the reactive-store
    /// loop note). The switcher only shows with ≥2 bookmarks.
    saved_locations: Vec<SavedLocation>,
    location_names: gtk::StringList,
    active_location_idx: u32,
    _effects: EffectScope,
}

#[derive(Debug, PartialEq, Clone)]
enum WeatherPage {
    Current,
    Hourly,
    Daily,
}

impl WeatherPage {
    fn stack_name(&self) -> &'static str {
        match self {
            WeatherPage::Current => PAGE_CURRENT,
            WeatherPage::Hourly => PAGE_HOURLY,
            WeatherPage::Daily => PAGE_DAILY,
        }
    }
}

#[derive(Debug)]
pub(crate) enum WeatherInput {
    PreviousClicked,
    NextClicked,
    RetryClicked,
    /// Saved bookmarks (and/or the active query) changed in config —
    /// resync the dropdown list + selected index.
    SavedLocationsChanged,
    /// The user picked bookmark `idx` from the switcher: write its
    /// query into the active `weather_location_query`.
    LocationSelected(usize),
}

#[derive(Debug)]
pub(crate) enum WeatherOutput {}

pub(crate) struct WeatherInit {
    /// See [`WeatherModel::all_in_one`].
    pub all_in_one: bool,
}

#[derive(Debug)]
pub(crate) enum WeatherCommandOutput {
    WeatherChanged,
}

#[relm4::component(pub)]
impl Component for WeatherModel {
    type CommandOutput = WeatherCommandOutput;
    type Input = WeatherInput;
    type Output = WeatherOutput;
    type Init = WeatherInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 10,
            // Fill the column slot in both axes: the dashboard makes
            // Weather the left column's anchor (last child + fill), so
            // the card must stretch to the shared bottom edge — wrapping
            // the Stack in this Box dropped that expansion (§7).
            set_hexpand: true,
            set_vexpand: true,

            // ── §12 panel header ──
            gtk::Box {
                add_css_class: "panel-header",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 12,
                gtk::Image {
                    add_css_class: "panel-header-icon",
                    set_valign: gtk::Align::Center,
                    set_icon_name: Some("weather-clear-day-symbolic"),
                },
                gtk::Label {
                    add_css_class: "panel-title",
                    set_label: "Weather",
                    set_halign: gtk::Align::Start,
                    set_hexpand: true,
                    set_valign: gtk::Align::Center,
                },
            },

            gtk::Stack {
                add_css_class: "weather-menu-widget",
                // Stretch to fill the (now vexpanded) wrapper Box so the
                // weather card reaches the column's bottom edge.
                set_hexpand: true,
                set_vexpand: true,
                set_transition_type: gtk::StackTransitionType::Crossfade,
            set_transition_duration: mshell_common::motion::MEDIUM_MS,
            set_vhomogeneous: false,
            #[watch]
            set_visible_child_name: match model.loading_state {
                LoadingState::Loading => "loading",
                LoadingState::Loaded => "loaded",
                LoadingState::Error => "error",
            },

            add_named[Some("loading")] = &gtk::Box {
                set_hexpand: true,

                gtk::Label {
                    add_css_class: "label-medium-bold",
                    set_label: "Weather loading…",
                    set_hexpand: true,
                    set_xalign: 0.5,
                }
            },

            add_named[Some("error")] = &gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_hexpand: true,
                set_spacing: 8,

                gtk::Label {
                    add_css_class: "label-medium-bold-error",
                    #[watch]
                    set_label: model.error_msg.as_str(),
                    set_hexpand: true,
                    set_xalign: 0.5,
                },

                gtk::Button {
                    add_css_class: "ok-button-surface",
                    add_css_class: "ok-button-cell",
                    set_hexpand: false,
                    set_halign: gtk::Align::Center,
                    connect_clicked[sender] => move |_| {
                        sender.input(WeatherInput::RetryClicked);
                    },

                    gtk::Label {
                        add_css_class: "label-small",
                        set_label: "Retry",
                    },
                },
            },

            add_named[Some("loaded")] = &gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 10,

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_spacing: 8,

                    // Saved-location switcher — only shown when the user
                    // has bookmarked ≥2 places. Picking one rewrites the
                    // active query; the live set_location effect refetches.
                    #[name = "location_switcher"]
                    gtk::DropDown {
                        add_css_class: "ok-button-surface",
                        set_valign: gtk::Align::Center,
                        set_model: Some(&model.location_names),
                        #[watch]
                        set_visible: model.saved_locations.len() >= 2,
                        #[watch]
                        #[block_signal(loc_handler)]
                        set_selected: model.active_location_idx,
                        connect_selected_notify[sender] => move |dd| {
                            sender.input(WeatherInput::LocationSelected(dd.selected() as usize));
                        } @loc_handler,
                    },

                    gtk::Label {
                        add_css_class: "label-small-bold-variant",
                        #[watch]
                        set_label: model.location.as_str(),
                        set_hexpand: true,
                        set_xalign: 0.0
                    },

                    // Paging controls — hidden in the all-in-one
                    // (standalone) variant where every section is shown.
                    gtk::Button {
                        set_tooltip_text: Some("Previous"),
                        update_property: &[gtk::accessible::Property::Label("Previous")],
                        add_css_class: "ok-button-surface",
                        set_hexpand: false,
                        set_vexpand: false,
                        #[watch]
                        set_visible: !model.all_in_one,
                        #[watch]
                        set_sensitive: model.previous_button_sensitive,
                        connect_clicked[sender] => move |_| {
                            sender.input(WeatherInput::PreviousClicked);
                        },

                        gtk::Image {
                            set_hexpand: true,
                            set_vexpand: true,
                            set_halign: gtk::Align::Center,
                            set_valign: gtk::Align::Center,
                            set_icon_name: Some("go-previous-symbolic"),
                        },
                    },

                    gtk::Button {
                        set_tooltip_text: Some("Next"),
                        update_property: &[gtk::accessible::Property::Label("Next")],
                        add_css_class: "ok-button-surface",
                        set_hexpand: false,
                        set_vexpand: false,
                        #[watch]
                        set_visible: !model.all_in_one,
                        #[watch]
                        set_sensitive: model.next_button_sensitive,
                        connect_clicked[sender] => move |_| {
                            sender.input(WeatherInput::NextClicked);
                        },

                        gtk::Image {
                            set_hexpand: true,
                            set_vexpand: true,
                            set_halign: gtk::Align::Center,
                            set_valign: gtk::Align::Center,
                            set_icon_name: Some("go-next-symbolic"),
                        },
                    },
                },

                // Dashboard (paged) variant: one page at a time.
                #[name = "stack"]
                gtk::Stack {
                    set_transition_type: gtk::StackTransitionType::SlideLeftRight,
                    set_transition_duration: mshell_common::motion::MEDIUM_MS,
                    set_hexpand: true,
                    set_vexpand: false,
                    #[watch]
                    set_visible: !model.all_in_one,
                },

                // Standalone variant: Current + Hourly + Daily stacked.
                #[name = "sections"]
                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 10,
                    set_hexpand: true,
                    #[watch]
                    set_visible: model.all_in_one,
                },
            },
        }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_weather_watcher(&sender, || WeatherCommandOutput::WeatherChanged);

        // Track the saved-location list + active query reactively so the
        // switcher resyncs when the user edits bookmarks in Settings.
        let mut effects = EffectScope::new();
        let sender_clone = sender.clone();
        effects.push(move |_| {
            // Subscribe to both the bookmark list and the active query
            // (each `general()` call consumes the store handle).
            let _ = config_manager()
                .config()
                .general()
                .weather_saved_locations()
                .get();
            let _ = config_manager()
                .config()
                .general()
                .weather_location_query()
                .get();
            sender_clone.input(WeatherInput::SavedLocationsChanged);
        });

        let mut model = WeatherModel {
            current_weather_controller: None,
            hourly_controller: None,
            daily_controller: None,
            location: "".to_string(),
            all_in_one: params.all_in_one,
            current_page: WeatherPage::Current,
            previous_button_sensitive: false,
            next_button_sensitive: false,
            loading_state: LoadingState::Loading,
            error_msg: "Error loading weather".to_string(),
            saved_locations: Vec::new(),
            location_names: gtk::StringList::new(&[]),
            active_location_idx: 0,
            _effects: effects,
        };
        model.resync_locations();

        let widgets = view_output!();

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
            WeatherInput::PreviousClicked => {
                self.current_page = match self.current_page {
                    WeatherPage::Current => WeatherPage::Current,
                    WeatherPage::Hourly => WeatherPage::Current,
                    WeatherPage::Daily => WeatherPage::Hourly,
                };
            }
            WeatherInput::NextClicked => {
                self.current_page = match self.current_page {
                    WeatherPage::Current => WeatherPage::Hourly,
                    WeatherPage::Hourly => WeatherPage::Daily,
                    WeatherPage::Daily => WeatherPage::Daily,
                };
            }
            WeatherInput::RetryClicked => {
                // there is no retry, so set the poll interval to the same normal value to
                // kick off restarting the polling service.
                weather_service().set_poll_interval(Duration::from_mins(15));
            }
            WeatherInput::SavedLocationsChanged => {
                self.resync_locations();
            }
            WeatherInput::LocationSelected(idx) => {
                if let Some(loc) = self.saved_locations.get(idx) {
                    let query = loc.query.clone();
                    config_manager().update_config(move |config| {
                        config.general.weather_location_query = query;
                    });
                }
            }
        }

        if !self.all_in_one {
            self.update_page_state(&widgets.stack);
        }
        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            WeatherCommandOutput::WeatherChanged => {
                let service = weather_service();

                let live_status = service.status.get();
                // Last-good reading: in-memory (retained on error) or the
                // on-disk cache (which also survives restarts). Lets an outage
                // or rate-limit keep showing the previous weather instead of
                // blanking the menu to an error.
                let cached = service
                    .weather
                    .get()
                    .map(|arc| (*arc).clone())
                    .or_else(load_weather_cache);

                if let Some(weather) = cached {
                    if self.current_weather_controller.is_some() {
                        if let Some(controller) = &self.current_weather_controller {
                            controller.emit(CurrentInput::Update(
                                weather.current.clone(),
                                weather.astronomy.clone(),
                            ));
                        }
                        if let Some(controller) = &self.hourly_controller {
                            controller.emit(HourlyInput::Update(weather.hourly.clone()));
                        }

                        if let Some(controller) = &self.daily_controller {
                            controller.emit(DailyInput::Update(weather.daily.clone()));
                        }
                    } else {
                        let current_controller = CurrentModel::builder()
                            .launch(CurrentInit {
                                current_weather: weather.current.clone(),
                                astronomy: weather.astronomy.clone(),
                            })
                            .detach();

                        let hourly_controller = HourlyModel::builder()
                            .launch(HourlyInit {
                                hourly: weather.hourly.clone(),
                            })
                            .detach();

                        let daily_controller = DailyModel::builder()
                            .launch(DailyInit {
                                daily: weather.daily.clone(),
                            })
                            .detach();

                        if self.all_in_one {
                            // Standalone: stack every section.
                            widgets.sections.append(current_controller.widget());
                            widgets.sections.append(hourly_controller.widget());
                            widgets.sections.append(daily_controller.widget());
                        } else {
                            // Dashboard: page behind prev/next.
                            widgets.stack.add_titled(
                                current_controller.widget(),
                                Some(PAGE_CURRENT),
                                "Current",
                            );
                            widgets.stack.add_titled(
                                hourly_controller.widget(),
                                Some(PAGE_HOURLY),
                                "Hourly",
                            );
                            widgets.stack.add_titled(
                                daily_controller.widget(),
                                Some(PAGE_DAILY),
                                "Daily",
                            );
                        }

                        self.current_weather_controller = Some(current_controller);
                        self.hourly_controller = Some(hourly_controller);
                        self.daily_controller = Some(daily_controller);

                        if !self.all_in_one {
                            self.update_page_state(&widgets.stack);
                        }
                    }

                    if weather.location.city.is_empty().not() {
                        self.location = format!(
                            "{}, {}",
                            weather.location.city.clone(),
                            if let Some(region) = &weather.location.region {
                                region
                            } else {
                                &weather.location.country
                            }
                        );
                    } else {
                        self.location = format!(
                            "{}, {}",
                            weather.location.lat.clone(),
                            weather.location.lon.clone(),
                        );
                    }

                    self.loading_state = LoadingState::Loaded;
                } else {
                    // No data anywhere (never fetched + nothing cached): keep
                    // the loading/error states for first-run feedback.
                    match live_status {
                        WeatherStatus::Loading => self.loading_state = LoadingState::Loading,
                        WeatherStatus::Loaded => {}
                        WeatherStatus::Error(error) => {
                            self.loading_state = LoadingState::Error;
                            match error {
                                WeatherErrorKind::Network => {
                                    self.error_msg =
                                        "Error loading weather. Check network.".to_string();
                                }
                                WeatherErrorKind::ApiKeyMissing { provider: _ } => {
                                    self.error_msg =
                                        "Error loading weather. Api key missing.".to_string();
                                }
                                WeatherErrorKind::LocationNotFound { query: _ } => {
                                    self.error_msg =
                                        "Error loading weather. Location not found.".to_string();
                                }
                                WeatherErrorKind::RateLimited => {
                                    self.error_msg =
                                        "Error loading weather. Too many requests.".to_string();
                                }
                                WeatherErrorKind::Other => {
                                    self.error_msg = "Error loading weather.".to_string();
                                }
                            };
                        }
                    }
                }
            }
        }

        self.update_view(widgets, sender);
    }
}

impl WeatherModel {
    /// Pull the saved-location bookmarks + active query from config,
    /// splice the dropdown's backing string list in place (never
    /// `set_model`), and mark the active entry selected.
    fn resync_locations(&mut self) {
        let saved = config_manager()
            .config()
            .general()
            .weather_saved_locations()
            .get();
        let active = config_manager()
            .config()
            .general()
            .weather_location_query()
            .get();

        let names: Vec<String> = saved.iter().map(|l| l.name.clone()).collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let old_count = self.location_names.n_items();
        self.location_names.splice(0, old_count, &refs);

        self.active_location_idx = saved.iter().position(|l| l.query == active).unwrap_or(0) as u32;
        self.saved_locations = saved;
    }

    fn update_page_state(&mut self, stack: &gtk::Stack) {
        let has_pages = self.current_weather_controller.is_some();
        self.previous_button_sensitive = has_pages && self.current_page != WeatherPage::Current;
        self.next_button_sensitive = has_pages && self.current_page != WeatherPage::Daily;
        if has_pages {
            stack.set_visible_child_name(self.current_page.stack_name());
        }
    }
}
