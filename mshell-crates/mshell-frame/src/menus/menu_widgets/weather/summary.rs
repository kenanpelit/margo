//! The weather in one row, for a menu that is about something else (the clock):
//! what it is like now and today's range. A click opens the Weather menu, which
//! has the rest.

use crate::menus::kit;
use mshell_common::scoped_effects::EffectScope;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{ConfigStoreFields, GeneralStoreFields};
use mshell_services::weather_service;
use mshell_utils::weather::{
    condition_label, get_degrees_string, get_temperature_string, get_weather_icon_name,
    load_weather_cache, spawn_weather_watcher,
};
use reactive_graph::traits::{Get, GetUntracked};
use relm4::gtk::prelude::{BoxExt, ButtonExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use wayle_weather::{TemperatureUnit, Weather};

pub(crate) struct WeatherRowModel {
    row: kit::Row,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum WeatherRowInput {
    Refresh,
}

#[derive(Debug)]
pub(crate) enum WeatherRowOutput {
    OpenWeather,
}

pub(crate) struct WeatherRowInit {}

#[derive(Debug)]
pub(crate) enum WeatherRowCommandOutput {
    WeatherChanged,
}

#[relm4::component(pub)]
impl Component for WeatherRowModel {
    type CommandOutput = WeatherRowCommandOutput;
    type Input = WeatherRowInput;
    type Output = WeatherRowOutput;
    type Init = WeatherRowInit;

    view! {
        #[root]
        gtk::Box {
            set_css_classes: &kit::LIST,
            set_orientation: gtk::Orientation::Vertical,
            set_hexpand: true,
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_weather_watcher(&sender, || WeatherRowCommandOutput::WeatherChanged);

        let mut effects = EffectScope::new();
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let _ = config_manager().config().general().temperature_unit().get();
            sender_clone.input(WeatherRowInput::Refresh);
        });

        let row = kit::row("weather-clear-day-symbolic", "Weather", "");
        let button = kit::row_button(&row);
        button.set_tooltip_text(Some("Open Weather"));
        button.connect_clicked(move |_| {
            let _ = sender.output(WeatherRowOutput::OpenWeather);
        });
        root.append(&button);

        let model = WeatherRowModel {
            row,
            _effects: effects,
        };
        model.refresh();
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            WeatherRowInput::Refresh => self.refresh(),
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            WeatherRowCommandOutput::WeatherChanged => self.refresh(),
        }
    }
}

impl WeatherRowModel {
    /// The last good reading, like the Weather menu: an outage keeps it.
    fn refresh(&self) {
        let weather = weather_service()
            .weather
            .get()
            .map(|weather| (*weather).clone())
            .or_else(load_weather_cache);
        let Some(weather) = weather else {
            self.row.title.set_label("Weather");
            self.row.detail.set_label("No reading yet");
            self.row.value.set_label("");
            return;
        };
        let unit = TemperatureUnit::from(
            config_manager()
                .config()
                .general()
                .temperature_unit()
                .get_untracked(),
        );
        let now = &weather.current;
        self.row
            .icon
            .set_icon_name(Some(get_weather_icon_name(&now.condition, now.is_day)));
        self.row
            .title
            .set_label(condition_label(&now.condition, now.is_day));
        self.row.detail.set_label(&detail(&weather, &unit));
        self.row
            .value
            .set_label(&get_temperature_string(&now.temperature, &unit));
    }
}

/// "Istanbul · 3° to 9°"; what is not known is left out.
fn detail(weather: &Weather, unit: &TemperatureUnit) -> String {
    let range = weather.daily.first().map(|today| {
        format!(
            "{} to {}",
            get_degrees_string(&today.temp_low, unit),
            get_degrees_string(&today.temp_high, unit)
        )
    });
    [Some(weather.location.city.clone()), range]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}
