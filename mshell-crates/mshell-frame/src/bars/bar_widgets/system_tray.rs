use crate::bars::bar_widgets::system_tray_item::SystemTrayItemModel;
use mshell_common::dynamic_box::dynamic_box::{
    DynamicBoxFactory, DynamicBoxInit, DynamicBoxInput, DynamicBoxModel,
};
use mshell_common::dynamic_box::generic_widget_controller::GenericWidgetController;
use mshell_common::scoped_effects::EffectScope;
use mshell_common::watch;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{ConfigStoreFields, SystemTrayStoreFields};
use mshell_services::sys_tray_service;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::prelude::*;
use relm4::gtk::{Orientation, RevealerTransitionType};
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};
use std::sync::Arc;
use wayle_systray::core::item::TrayItem;

pub(crate) struct SystemTrayModel {
    dynamic_box: Controller<DynamicBoxModel<Arc<TrayItem>, String>>,
    revealed: bool,
    orientation: Orientation,
    /// Keeps the config-watch effect alive for the widget's lifetime.
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum SystemTrayInput {
    Clicked,
    /// Reveal state pushed by the `system_tray.default_expanded` config
    /// effect (Settings toggle) — previews the new default live.
    SetRevealed(bool),
}

#[derive(Debug)]
pub(crate) enum SystemTrayOutput {}

pub(crate) struct SystemTrayInit {
    pub(crate) orientation: Orientation,
}

#[derive(Debug)]
pub(crate) enum SystemTrayCommandOutput {
    ItemsChanged(Vec<Arc<TrayItem>>),
}

#[relm4::component(pub)]
impl Component for SystemTrayModel {
    type CommandOutput = SystemTrayCommandOutput;
    type Input = SystemTrayInput;
    type Output = SystemTrayOutput;
    type Init = SystemTrayInit;

    view! {
        #[root]
        #[name = "root"]
        gtk::Box {
            add_css_class: "system-tray-bar-widget",
            set_visible: false,
            set_hexpand: model.orientation == Orientation::Vertical,
            set_vexpand: model.orientation == Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,

            gtk::Revealer {
                set_transition_type: if model.orientation == Orientation::Vertical {
                    gtk::RevealerTransitionType::SlideUp
                } else {
                    gtk::RevealerTransitionType::SlideLeft
                },
                #[watch]
                set_reveal_child: model.revealed,

                #[name = "system_tray_box"]
                gtk::Box {},
            },

            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-bar-widget"],
                set_hexpand: false,
                set_vexpand: false,
                connect_clicked[sender] => move |_| {
                    sender.input(SystemTrayInput::Clicked);
                },

                #[name="image"]
                gtk::Image {
                    set_hexpand: true,
                    set_vexpand: true,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                    set_icon_name: Some("tray-symbolic"),
                }
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        Self::spawn_system_tray_watcher(&sender);

        // Initial reveal state follows `system_tray.default_expanded`. The
        // effect re-applies it whenever the Settings toggle flips, so the
        // change previews without a restart; the tray button still toggles
        // `revealed` at runtime independently of this signal.
        let mut effects = EffectScope::new();
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let expanded = config_manager()
                .config()
                .system_tray()
                .default_expanded()
                .get();
            sender_clone.input(SystemTrayInput::SetRevealed(expanded));
        });

        let factory = DynamicBoxFactory::<Arc<TrayItem>, String> {
            id: Box::new(|item| item.id.get()),
            create: Box::new(move |item| {
                let controller: Controller<SystemTrayItemModel> =
                    SystemTrayItemModel::builder().launch(item.clone()).detach();
                Box::new(controller) as Box<dyn GenericWidgetController>
            }),
            update: None,
        };

        let transition_type = if params.orientation == Orientation::Horizontal {
            RevealerTransitionType::SwingLeft
        } else {
            RevealerTransitionType::SwingUp
        };

        let dynamic: Controller<DynamicBoxModel<Arc<TrayItem>, String>> =
            DynamicBoxModel::builder()
                .launch(DynamicBoxInit {
                    factory,
                    orientation: params.orientation,
                    spacing: 0,
                    transition_type,
                    transition_duration_ms: mshell_common::motion::MEDIUM_MS,
                    reverse: false,
                    retain_entries: false,
                    allow_drag_and_drop: false,
                })
                .detach();

        let model = SystemTrayModel {
            dynamic_box: dynamic,
            revealed: config_manager()
                .config()
                .system_tray()
                .default_expanded()
                .get_untracked(),
            orientation: params.orientation,
            _effects: effects,
        };

        let widgets = view_output!();

        widgets.root.set_orientation(params.orientation);

        widgets.system_tray_box.append(model.dynamic_box.widget());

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
            SystemTrayInput::Clicked => {
                self.revealed = !self.revealed;
            }
            SystemTrayInput::SetRevealed(v) => {
                self.revealed = v;
            }
        }
        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            SystemTrayCommandOutput::ItemsChanged(items) => {
                widgets.root.set_visible(!items.is_empty());
                self.dynamic_box
                    .sender()
                    .send(DynamicBoxInput::SetItems(items))
                    .unwrap();
            }
        }
    }
}

impl SystemTrayModel {
    fn spawn_system_tray_watcher(sender: &ComponentSender<Self>) {
        let Some(service) = sys_tray_service() else {
            // No StatusNotifier host (build failed at startup) — the tray
            // pill just stays empty rather than the shell refusing to start.
            return;
        };
        let items = service.items.clone();

        watch!(sender, [items.watch()], |out| {
            let _ = out.send(SystemTrayCommandOutput::ItemsChanged(items.get()));
        })
    }
}
