use crate::menus::kit;
use crate::menus::menu_widgets::theme_picker::bundle_card::bundle_card;
use crate::menus::menu_widgets::theme_picker::theme_card::{
    ThemeCardInput, ThemeCardModel, ThemeCardOutput,
};
use mshell_common::scoped_effects::EffectScope;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{ConfigStoreFields, ThemeBundle, ThemeStoreFields};
use mshell_config::schema::themes::Themes;
use mshell_utils::scroll_extensions::{
    can_scroll, place_when_laid_out, wire_vertical_to_horizontal,
};
use reactive_graph::prelude::Get;
use relm4::factory::FactoryVecDeque;
use relm4::gtk::prelude::{AdjustmentExt, BoxExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub(crate) struct ThemePickerMenuWidgetModel {
    theme_cards: Option<FactoryVecDeque<ThemeCardModel>>,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum ThemePickerMenuWidgetInput {
    ThemeSelected(Themes),
    ThemeEffect(Themes),
    /// The saved bundles or the active one changed: rebuild the strip.
    BundlesChanged(Vec<ThemeBundle>, String),
    ApplyBundle(String),
}

#[derive(Debug)]
pub(crate) enum ThemePickerMenuWidgetOutput {}

pub(crate) struct ThemePickerMenuWidgetInit {}

#[derive(Debug)]
pub(crate) enum ThemePickerMenuWidgetCommandOutput {}

#[relm4::component(pub)]
impl Component for ThemePickerMenuWidgetModel {
    type CommandOutput = ThemePickerMenuWidgetCommandOutput;
    type Input = ThemePickerMenuWidgetInput;
    type Output = ThemePickerMenuWidgetOutput;
    type Init = ThemePickerMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "theme-picker-menu-widget",
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: kit::GAP,
            // It stands under another widget of the menu, which has no gaps
            // of its own between them.
            set_margin_top: kit::GAP,

            #[template]
            kit::Section { set_label: "Color scheme" },

            // Saved theme bundles (Settings → Theme → Bundles); hidden
            // until one exists.
            #[name = "bundle_section"]
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: kit::GAP,
                set_visible: false,

                #[template]
                kit::Section { set_label: "Bundles" },

                #[name = "bundle_scroll"]
                gtk::ScrolledWindow {
                    set_hexpand: true,
                    set_vscrollbar_policy: gtk::PolicyType::Never,
                    set_hscrollbar_policy: gtk::PolicyType::External,
                    set_propagate_natural_height: true,

                    #[name = "bundle_row"]
                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 8,
                    }
                },
            },

            #[name = "scroll_window"]
            gtk::ScrolledWindow {
                set_hexpand: true,
                set_vexpand: false,
                set_vscrollbar_policy: gtk::PolicyType::Never,
                set_hscrollbar_policy: gtk::PolicyType::External,
                set_propagate_natural_height: true,

                #[name = "flow_box"]
                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_spacing: kit::TILE_GAP,
                }
            }
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut effects = EffectScope::new();

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().theme().get();
            sender_clone.input(ThemePickerMenuWidgetInput::ThemeEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let bundles = config.clone().theme().bundles().get();
            let active = config.theme().active_bundle().get();
            sender_clone.input(ThemePickerMenuWidgetInput::BundlesChanged(bundles, active));
        });

        let mut model = ThemePickerMenuWidgetModel {
            theme_cards: None,
            _effects: effects,
        };

        let widgets = view_output!();

        let mut theme_cards = FactoryVecDeque::builder()
            .launch(widgets.flow_box.clone())
            .forward(sender.input_sender(), |msg| match msg {
                ThemeCardOutput::Selected(theme) => {
                    ThemePickerMenuWidgetInput::ThemeSelected(theme)
                }
            });

        {
            let mut guard = theme_cards.guard();
            for theme in Themes::all() {
                guard.push_back(*theme);
            }
        }

        model.theme_cards = Some(theme_cards);

        wire_vertical_to_horizontal(&widgets.scroll_window, 64.0);
        let cards = widgets.flow_box.clone();
        widgets
            .scroll_window
            .connect_map(move |scroller| show_selected(scroller, &cards));
        wire_vertical_to_horizontal(&widgets.bundle_scroll, 64.0);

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
            ThemePickerMenuWidgetInput::ThemeSelected(theme) => {
                config_manager().update_config(|config| {
                    config.theme.theme = theme;
                });

                if let Some(theme_cards) = &mut self.theme_cards {
                    let guard = theme_cards.guard();
                    for i in 0..guard.len() {
                        guard.send(i, ThemeCardInput::SelectionChanged(theme));
                    }
                }
            }
            ThemePickerMenuWidgetInput::ThemeEffect(theme) => {
                if let Some(theme_cards) = &mut self.theme_cards {
                    let guard = theme_cards.guard();
                    for i in 0..guard.len() {
                        guard.send(i, ThemeCardInput::SelectionChanged(theme));
                    }
                }
            }
            ThemePickerMenuWidgetInput::BundlesChanged(bundles, active) => {
                while let Some(child) = widgets.bundle_row.first_child() {
                    widgets.bundle_row.remove(&child);
                }
                for bundle in &bundles {
                    let sender = sender.clone();
                    widgets.bundle_row.append(&bundle_card(
                        bundle,
                        bundle.name == active,
                        move |name| sender.input(ThemePickerMenuWidgetInput::ApplyBundle(name)),
                    ));
                }
                widgets.bundle_section.set_visible(!bundles.is_empty());
            }
            ThemePickerMenuWidgetInput::ApplyBundle(name) => {
                if let Err(e) = mshell_cache::theme_bundle::apply_theme_bundle(&name) {
                    tracing::warn!(error = %e, "theme picker: bundle not applied");
                }
            }
        }

        self.update_view(widgets, sender);
    }
}

/// Scroll the strip so that the theme in use stands in the middle.
fn show_selected(scroller: &gtk::ScrolledWindow, cards: &gtk::Box) {
    let cards = cards.clone();
    place_when_laid_out(scroller, move |scroller, _| {
        let place = std::iter::successors(cards.first_child(), |card| card.next_sibling())
            .find(|card| card.has_css_class("selected"))
            .and_then(|card| card.compute_bounds(&cards))
            .filter(|bounds| bounds.width() > 0.0);
        let strip = scroller.hadjustment();
        let Some(bounds) = place.filter(|_| can_scroll(&strip)) else {
            return false;
        };
        let middle = f64::from(bounds.x() + bounds.width() / 2.0);
        strip.set_value(middle - strip.page_size() / 2.0);
        true
    });
}
