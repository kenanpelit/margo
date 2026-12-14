use crate::common_widgets::big_button::BigButton;
use crate::common_widgets::option_list::OptionsListOutput;
use crate::common_widgets::revealer_row::revealer_row::{
    RevealerRowInit, RevealerRowInput, RevealerRowModel,
};
use crate::common_widgets::revealer_row::revealer_row_label::{
    RevealerRowLabelInit, RevealerRowLabelInput, RevealerRowLabelModel,
};
use crate::menus::menu_widgets::capture_keys::{
    CaptureTarget, ScreenshotKey, attach_to_menu_window, screenshot_key,
};
use crate::menus::menu_widgets::screenshot::delay_option::{DelayOption, DelayOptionsList};
use crate::menus::menu_widgets::screenshot::region_tools::{self, RegionTool};
use crate::menus::menu_widgets::screenshot::save_option::{SaveOptionRow, SaveOptionsList};
use mshell_screenshot::{
    CaptureArea, OutputTarget, ScreenshotRequest, ScreenshotResult, take_screenshot,
};
use mshell_sounds::play_shutter;
use mshell_utils::notifications::show_file_saved_notification;
use notify_rust::Notification;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};
use std::time::Duration;

pub(crate) struct ScreenshotMenuWidgetModel {
    delay: u32,
    delay_row: Controller<RevealerRowModel<RevealerRowLabelModel, DelayOptionsList>>,
    save_option: OutputTarget,
    save_row: Controller<RevealerRowModel<RevealerRowLabelModel, SaveOptionsList>>,
    /// `(sensitive, tooltip)` per region tool, re-probed on every open.
    tools: region_tools::ToolStates,
}

#[derive(Debug)]
pub(crate) enum ScreenshotMenuWidgetInput {
    DelaySelected(DelayOption),
    SaveOptionSelected(SaveOptionRow),
    AllClicked,
    MonitorClicked,
    WindowClicked,
    AreaClicked,
    ToolClicked(RegionTool),
    /// T / Q / P pressed; launches the tool if it is available now.
    ToolKey(char),
    /// The hosting menu opened / closed: re-probe the region tools on open.
    ParentRevealChanged(bool),
}

#[derive(Debug)]
pub(crate) enum ScreenshotMenuWidgetOutput {
    CloseMenu,
}

pub(crate) struct ScreenshotMenuWidgetInit {}

#[derive(Debug)]
pub(crate) enum ScreenshotMenuWidgetCommandOutput {}

#[relm4::component(pub)]
impl Component for ScreenshotMenuWidgetModel {
    type CommandOutput = ScreenshotMenuWidgetCommandOutput;
    type Input = ScreenshotMenuWidgetInput;
    type Output = ScreenshotMenuWidgetOutput;
    type Init = ScreenshotMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "screenshot-menu-widget",
            set_hexpand: false,
            set_orientation: gtk::Orientation::Vertical,

            // ── §12 panel header ──
            gtk::Box {
                add_css_class: "panel-header",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 12,
                set_margin_bottom: 8,
                gtk::Image {
                    add_css_class: "panel-header-icon",
                    set_valign: gtk::Align::Center,
                    set_icon_name: Some("camera-photo-symbolic"),
                },
                gtk::Label {
                    add_css_class: "panel-title",
                    set_label: "Screenshot",
                    set_halign: gtk::Align::Start,
                    set_hexpand: true,
                    set_valign: gtk::Align::Center,
                },
            },

            model.delay_row.widget().clone() {},
            model.save_row.widget().clone() {},

            gtk::Box {
                set_margin_top: 8,
                set_orientation: gtk::Orientation::Vertical,
                set_halign: gtk::Align::Center,
                set_spacing: 16,

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_spacing: 32,

                    #[template]
                    BigButton {
                        connect_clicked[sender] => move |_| {
                            sender.input(ScreenshotMenuWidgetInput::AllClicked);
                        },

                        #[template_child]
                        icon {
                            set_icon_name: Some("screenshot-all-symbolic"),
                        },
                        #[template_child]
                        label {
                            set_label: "All",
                        },
                    },

                    #[template]
                    BigButton {
                        connect_clicked[sender] => move |_| {
                            sender.input(ScreenshotMenuWidgetInput::MonitorClicked);
                        },

                        #[template_child]
                        icon {
                            set_icon_name: Some("screenshot-monitor-symbolic"),
                        },
                        #[template_child]
                        label {
                            set_label: "Monitor",
                        },
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_spacing: 32,

                    #[template]
                    BigButton {
                        connect_clicked[sender] => move |_| {
                            sender.input(ScreenshotMenuWidgetInput::WindowClicked);
                        },

                        #[template_child]
                        icon {
                            set_icon_name: Some("screenshot-window-symbolic"),
                        },
                        #[template_child]
                        label {
                            set_label: "Window",
                        },
                    },

                    #[template]
                    BigButton {
                        connect_clicked[sender] => move |_| {
                            sender.input(ScreenshotMenuWidgetInput::AreaClicked);
                        },

                        #[template_child]
                        icon {
                            set_icon_name: Some("screenshot-area-symbolic"),
                        },
                        #[template_child]
                        label {
                            set_label: "Area",
                        },
                    },
                },
            },

            // ── Region tools: select an area → extract from it ──
            gtk::Label {
                add_css_class: "section-label-menu-widget",
                set_label: "Extract from area",
                set_xalign: 0.0,
                set_margin_top: 16,
            },

            gtk::Box {
                set_margin_top: 8,
                set_orientation: gtk::Orientation::Horizontal,
                set_halign: gtk::Align::Center,
                set_spacing: 32,

                #[template]
                BigButton {
                    #[watch]
                    set_sensitive: model.tools.ocr.0,
                    #[watch]
                    set_tooltip_text: Some(&model.tools.ocr.1),
                    connect_clicked[sender] => move |_| {
                        sender.input(ScreenshotMenuWidgetInput::ToolClicked(RegionTool::Ocr));
                    },

                    #[template_child]
                    icon {
                        set_icon_name: Some("screenshot-text-symbolic"),
                    },
                    #[template_child]
                    label {
                        set_label: "Text",
                    },
                },

                #[template]
                BigButton {
                    #[watch]
                    set_sensitive: model.tools.qr.0,
                    #[watch]
                    set_tooltip_text: Some(&model.tools.qr.1),
                    connect_clicked[sender] => move |_| {
                        sender.input(ScreenshotMenuWidgetInput::ToolClicked(RegionTool::Qr));
                    },

                    #[template_child]
                    icon {
                        set_icon_name: Some("screenshot-qr-symbolic"),
                    },
                    #[template_child]
                    label {
                        set_label: "QR code",
                    },
                },

                #[template]
                BigButton {
                    #[watch]
                    set_sensitive: model.tools.palette.0,
                    #[watch]
                    set_tooltip_text: Some(&model.tools.palette.1),
                    connect_clicked[sender] => move |_| {
                        sender.input(ScreenshotMenuWidgetInput::ToolClicked(RegionTool::Palette));
                    },

                    #[template_child]
                    icon {
                        set_icon_name: Some("palette-symbolic"),
                    },
                    #[template_child]
                    label {
                        set_label: "Palette",
                    },
                },
            },

            // Keyboard-shortcut hint (the keys are wired in `init`).
            gtk::Label {
                add_css_class: "label-small",
                add_css_class: "dim-label",
                set_label: "A all · M monitor · W window · R area · T text · Q code · P palette · Esc close",
                set_halign: gtk::Align::Center,
                set_margin_top: 12,
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let delay_row_content = RevealerRowLabelModel::builder()
            .launch(RevealerRowLabelInit {
                label: "Delay: 0 seconds".to_string(),
            })
            .detach();

        let delay_row_revealed_content = DelayOptionsList::builder()
            .launch(vec![
                DelayOption {
                    value: 0,
                    icon_name: "timer-symbolic".into(),
                },
                DelayOption {
                    value: 1,
                    icon_name: "timer-symbolic".into(),
                },
                DelayOption {
                    value: 3,
                    icon_name: "timer-symbolic".into(),
                },
                DelayOption {
                    value: 5,
                    icon_name: "timer-symbolic".into(),
                },
                DelayOption {
                    value: 10,
                    icon_name: "timer-symbolic".into(),
                },
            ])
            .forward(sender.input_sender(), |msg| match msg {
                OptionsListOutput::Selected(opt) => ScreenshotMenuWidgetInput::DelaySelected(opt),
            });

        let delay_row = RevealerRowModel::<RevealerRowLabelModel, DelayOptionsList>::builder()
            .launch(RevealerRowInit {
                icon_name: "timer-symbolic".into(),
                action_button_sensitive: false,
                content: delay_row_content,
                revealed_content: delay_row_revealed_content,
            })
            .detach();

        let save_option_row_content = RevealerRowLabelModel::builder()
            .launch(RevealerRowLabelInit {
                label: "Save to file and clipboard".to_string(),
            })
            .detach();

        let save_option_row_revealed_content = SaveOptionsList::builder()
            .launch(vec![
                SaveOptionRow {
                    value: OutputTarget::FileAndClipboard,
                    icon_name: "screenshot-save-both-symbolic".into(),
                },
                SaveOptionRow {
                    value: OutputTarget::Clipboard,
                    icon_name: "screenshot-save-clipboard-symbolic".into(),
                },
                SaveOptionRow {
                    value: OutputTarget::File,
                    icon_name: "screenshot-save-file-symbolic".into(),
                },
                SaveOptionRow {
                    value: OutputTarget::EditAndSave(None),
                    icon_name: "document-edit-symbolic".into(),
                },
                SaveOptionRow {
                    value: OutputTarget::Pin,
                    icon_name: "view-pin-symbolic".into(),
                },
            ])
            .forward(sender.input_sender(), |msg| match msg {
                OptionsListOutput::Selected(opt) => {
                    ScreenshotMenuWidgetInput::SaveOptionSelected(opt)
                }
            });

        let save_option_row = RevealerRowModel::<RevealerRowLabelModel, SaveOptionsList>::builder()
            .launch(RevealerRowInit {
                icon_name: "screenshot-save-both-symbolic".into(),
                action_button_sensitive: false,
                content: save_option_row_content,
                revealed_content: save_option_row_revealed_content,
            })
            .detach();

        let model = ScreenshotMenuWidgetModel {
            delay: 0,
            delay_row,
            save_option: OutputTarget::FileAndClipboard,
            save_row: save_option_row,
            tools: region_tools::ToolStates::probe(margo_fs::path::on_path),
        };

        let widgets = view_output!();

        // Keyboard shortcuts while the menu is open (DMS-style): plain
        // letters per capture target + Escape to dismiss. Shift + letter
        // belongs to Screen Recording (see `capture_keys`). The controller
        // sits on the menu window so it works wherever the focus is, and
        // only acts while this widget is mapped (its menu revealed).
        {
            let sender = sender.clone();
            let this = root.downgrade();
            let kc = gtk::EventControllerKey::new();
            kc.set_propagation_phase(gtk::PropagationPhase::Capture);
            kc.connect_key_pressed(move |_, keyval, _, state| {
                use relm4::gtk::glib::Propagation;
                if !this.upgrade().is_some_and(|w| w.is_mapped()) {
                    return Propagation::Proceed;
                }
                if keyval == gtk::gdk::Key::Escape {
                    let _ = sender.output(ScreenshotMenuWidgetOutput::CloseMenu);
                    return Propagation::Stop;
                }
                let shift = state.contains(gtk::gdk::ModifierType::SHIFT_MASK);
                let input = keyval
                    .to_unicode()
                    .and_then(|ch| screenshot_key(ch, shift))
                    .map(|key| match key {
                        ScreenshotKey::Capture(CaptureTarget::All) => {
                            ScreenshotMenuWidgetInput::AllClicked
                        }
                        ScreenshotKey::Capture(CaptureTarget::Monitor) => {
                            ScreenshotMenuWidgetInput::MonitorClicked
                        }
                        ScreenshotKey::Capture(CaptureTarget::Window) => {
                            ScreenshotMenuWidgetInput::WindowClicked
                        }
                        ScreenshotKey::Capture(CaptureTarget::Area) => {
                            ScreenshotMenuWidgetInput::AreaClicked
                        }
                        // Availability is decided by the model at press
                        // time (tools are re-probed on every open).
                        ScreenshotKey::Tool(c) => ScreenshotMenuWidgetInput::ToolKey(c),
                    });
                if let Some(i) = input {
                    sender.input(i);
                    Propagation::Stop
                } else {
                    Propagation::Proceed
                }
            });
            attach_to_menu_window(&root, kc);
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
            ScreenshotMenuWidgetInput::DelaySelected(opt) => {
                self.delay = opt.value;
                self.delay_row
                    .model()
                    .content
                    .emit(RevealerRowLabelInput::SetLabel(if opt.value == 1 {
                        format!("Delay: {} second", opt.value)
                    } else {
                        format!("Delay: {} seconds", opt.value)
                    }));
                self.delay_row.emit(RevealerRowInput::SetRevealed(false));
            }
            ScreenshotMenuWidgetInput::SaveOptionSelected(opt) => {
                self.save_option = opt.value.clone();
                self.save_row
                    .model()
                    .content
                    .emit(RevealerRowLabelInput::SetLabel(match opt.value {
                        OutputTarget::FileAndClipboard => "Save to file and clipboard".to_string(),
                        OutputTarget::File => "Save to file".to_string(),
                        OutputTarget::Clipboard => "Save to clipboard".to_string(),
                        OutputTarget::EditAndSave(_) => "Edit (satty / swappy) → save".to_string(),
                        OutputTarget::Pin => "Pin on screen".to_string(),
                    }));
                self.save_row
                    .emit(RevealerRowInput::UpdateActionIconName(opt.icon_name));
                self.save_row.emit(RevealerRowInput::SetRevealed(false));
            }
            ScreenshotMenuWidgetInput::AllClicked => {
                let _ = sender.output(ScreenshotMenuWidgetOutput::CloseMenu);
                take_screenshot(
                    ScreenshotRequest {
                        area: CaptureArea::All,
                        target: self.save_option.clone(),
                    },
                    Duration::from_secs(self.delay as u64).max(Duration::from_millis(500)),
                    |result| match result {
                        Ok(r) => complete_screenshot(r),
                        Err(e) => eprintln!("screenshot failed: {e}"),
                    },
                );
            }
            ScreenshotMenuWidgetInput::MonitorClicked => {
                let _ = sender.output(ScreenshotMenuWidgetOutput::CloseMenu);
                take_screenshot(
                    ScreenshotRequest {
                        area: CaptureArea::SelectMonitor,
                        target: self.save_option.clone(),
                    },
                    Duration::from_secs(self.delay as u64),
                    move |result| match result {
                        Ok(r) => complete_screenshot(r),
                        Err(e) => eprintln!("screenshot failed: {e}"),
                    },
                );
            }
            ScreenshotMenuWidgetInput::WindowClicked => {
                let _ = sender.output(ScreenshotMenuWidgetOutput::CloseMenu);
                take_screenshot(
                    ScreenshotRequest {
                        area: CaptureArea::SelectWindow,
                        target: self.save_option.clone(),
                    },
                    Duration::from_secs(self.delay as u64),
                    move |result| match result {
                        Ok(r) => complete_screenshot(r),
                        Err(e) => eprintln!("screenshot failed: {e}"),
                    },
                );
            }
            ScreenshotMenuWidgetInput::ToolClicked(tool) => {
                if self.tools.enabled(tool) {
                    let _ = sender.output(ScreenshotMenuWidgetOutput::CloseMenu);
                    region_tools::launch(tool);
                }
            }
            ScreenshotMenuWidgetInput::ToolKey(key) => {
                if let Some(tool) = region_tools::tool_for_key(key, &self.tools) {
                    let _ = sender.output(ScreenshotMenuWidgetOutput::CloseMenu);
                    region_tools::launch(tool);
                }
            }
            ScreenshotMenuWidgetInput::ParentRevealChanged(visible) => {
                if visible {
                    self.tools = region_tools::ToolStates::probe(margo_fs::path::on_path);
                }
            }
            ScreenshotMenuWidgetInput::AreaClicked => {
                let _ = sender.output(ScreenshotMenuWidgetOutput::CloseMenu);
                take_screenshot(
                    ScreenshotRequest {
                        area: CaptureArea::SelectRegion,
                        target: self.save_option.clone(),
                    },
                    Duration::from_secs(self.delay as u64),
                    |result| match result {
                        Ok(r) => complete_screenshot(r),
                        Err(e) => eprintln!("screenshot failed: {e}"),
                    },
                );
            }
        }
        self.update_view(widgets, sender);
    }
}

/// Headless capture — the exact engine + delivery the menu buttons use,
/// but driven from a keybind / the CLI (via `mshellctl screenshot`) with no
/// menu surface. Kept here so it shares `complete_screenshot`.
pub(crate) fn capture(area: CaptureArea, target: OutputTarget, delay: Duration) {
    take_screenshot(
        ScreenshotRequest { area, target },
        delay,
        |result| match result {
            Ok(r) => complete_screenshot(r),
            Err(e) => eprintln!("screenshot failed: {e}"),
        },
    );
}

fn complete_screenshot(result: ScreenshotResult) {
    play_shutter();

    match (result.saved_path, result.in_clipboard) {
        (Some(path), true) => {
            show_file_saved_notification("Screenshot saved & copied".to_string(), path);
        }
        (Some(path), false) => {
            show_file_saved_notification("Screenshot saved".to_string(), path);
        }
        (None, true) => {
            Notification::new()
                .summary("Screenshot copied to clipboard")
                .appname("mshell")
                .show()
                .ok();
        }
        (None, false) => {}
    }
}
