//! The **Tools** tab: the shell's menus as launchers, one named row per kind.
//! The name stands at the left of its row, so a tool is found by its row
//! first. Opening one closes mdash and opens the menu in its own place (the
//! menu-launcher quick action's `OpenMenu` path). Settings is in the header.

use super::card::GAP;
use crate::frame::MenuId;
use relm4::gtk;
use relm4::gtk::prelude::{BoxExt, ButtonExt, GridExt, WidgetExt};
use std::rc::Rc;

/// One launcher: icon, label, menu.
pub(crate) struct Tool {
    pub(crate) icon: &'static str,
    pub(crate) label: &'static str,
    pub(crate) menu: MenuId,
}

const fn tool(icon: &'static str, label: &'static str, menu: MenuId) -> Tool {
    Tool { icon, label, menu }
}

/// Tools in a row.
pub(crate) const COLUMNS: usize = 6;

/// Every tool by kind; a kind is one full row.
pub(crate) const TOOLS: &[(&str, [Tool; COLUMNS])] = &[
    (
        "Capture",
        [
            tool("screenshot-area-symbolic", "Screenshot", MenuId::Screenshot),
            tool("color-select-symbolic", "Color Picker", MenuId::ColorPicker),
            tool("screenshot-qr-symbolic", "QR Code", MenuId::Qr),
            tool("edit-paste-symbolic", "Clipboard", MenuId::Clipboard),
            tool("view-list-symbolic", "Shelf", MenuId::Shelf),
            tool("folder-download-symbolic", "Downloads", MenuId::Downloads),
        ],
    ),
    (
        "Everyday",
        [
            tool("system-search-symbolic", "Launcher", MenuId::AppLauncher),
            tool("notes-symbolic", "Notes", MenuId::Notes),
            tool(
                "preferences-desktop-locale-symbolic",
                "Translate",
                MenuId::Translate,
            ),
            tool("alarm-symbolic", "Alarm Clock", MenuId::AlarmClock),
            tool(
                "preferences-system-time-symbolic",
                "Screen Time",
                MenuId::ScreenTime,
            ),
            tool("input-keyboard-symbolic", "Keybinds", MenuId::Keybinds),
        ],
    ),
    (
        "Network",
        [
            tool("network-wireless-symbolic", "Network", MenuId::Network),
            tool("bluetooth-active-symbolic", "Bluetooth", MenuId::Bluetooth),
            tool("vpn-symbolic", "VPN", MenuId::Vpn),
            tool("globe-symbolic", "DNS", MenuId::Dns),
            tool("network-server-symbolic", "Public IP", MenuId::Ip),
            tool("phone-symbolic", "Phone", MenuId::Valent),
        ],
    ),
    (
        "System",
        [
            tool("cpu-symbolic", "Monitor", MenuId::CpuDashboard),
            tool("drive-harddisk-symbolic", "Storage", MenuId::Storage),
            tool(
                "software-update-available-symbolic",
                "Updates",
                MenuId::SystemUpdate,
            ),
            tool("drive-removable-media-symbolic", "USB", MenuId::Usb),
            tool("camera-video-symbolic", "Privacy", MenuId::Privacy),
            tool("dialog-warning-symbolic", "Crashes", MenuId::Crashes),
        ],
    ),
    (
        "Developer",
        [
            tool("ai-agents-symbolic", "AI Agents", MenuId::Agents),
            tool("starred-symbolic", "AI Chat", MenuId::Ai),
            tool("github-symbolic", "GitHub", MenuId::Github),
            tool("package-symbolic", "Podman", MenuId::Podman),
            tool("utilities-terminal-symbolic", "SSH", MenuId::SshSessions),
            tool("server-symbolic", "Hosts", MenuId::HostMonitor),
        ],
    ),
    (
        "Look & sound",
        [
            tool("wallpaper-symbolic", "Theme", MenuId::Wallpaper),
            tool("layout-tile-symbolic", "Layouts", MenuId::MargoLayout),
            tool("nightlight-symbolic", "Night Light", MenuId::Twilight),
            tool(
                "audio-volume-high-symbolic",
                "Audio",
                MenuId::AudioDashboard,
            ),
            tool("audio-x-generic-symbolic", "Music", MenuId::Mtune),
            tool("lyrics-symbolic", "Lyrics", MenuId::Lyrics),
        ],
    ),
];

pub(crate) struct ToolsTab {
    pub(crate) root: gtk::Box,
}

impl ToolsTab {
    pub(crate) fn new(open: impl Fn(MenuId) + 'static) -> Self {
        let open: Rc<dyn Fn(MenuId)> = Rc::new(open);
        let root = gtk::Box::new(gtk::Orientation::Vertical, GAP);
        root.add_css_class("mdash-tools");
        let names = gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal);
        for (kind, tools) in TOOLS {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, GAP);
            let name = gtk::Label::new(Some(kind));
            name.add_css_class("mdash-section-caption");
            name.add_css_class("mdash-tools-kind");
            name.set_xalign(0.0);
            name.set_valign(gtk::Align::Center);
            names.add_widget(&name);
            row.append(&name);
            // Six equal columns, one gap, natural height: the rows never
            // spread to fill a taller tab.
            let grid = gtk::Grid::new();
            grid.set_hexpand(true);
            grid.set_column_homogeneous(true);
            grid.set_column_spacing(GAP.unsigned_abs());
            for (col, t) in tools.iter().enumerate() {
                grid.attach(&tool_button(t, &open), col as i32, 0, 1, 1);
            }
            row.append(&grid);
            root.append(&row);
        }
        Self { root }
    }
}

fn tool_button(t: &Tool, open: &Rc<dyn Fn(MenuId)>) -> gtk::Button {
    let button = gtk::Button::new();
    button.add_css_class("mdash-tool");
    let content = gtk::Box::new(gtk::Orientation::Vertical, 4);
    content.set_valign(gtk::Align::Center);
    let icon = gtk::Image::from_icon_name(t.icon);
    icon.add_css_class("mdash-tool-icon");
    content.append(&icon);
    let label = gtk::Label::new(Some(t.label));
    label.add_css_class("mdash-tool-label");
    label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    content.append(&label);
    button.set_child(Some(&content));
    button.set_tooltip_text(Some(&format!("Open {}", t.label)));
    mshell_common::a11y::name(&button, &format!("Open {}", t.label));
    let (open, menu) = (open.clone(), t.menu);
    button.connect_clicked(move |_| open(menu));
    button
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menus::menu_widgets::control_center::tiles::dash_layout::tile_for_quick_action;
    use mshell_config::schema::menu_widgets::QuickActionWidget;
    use std::collections::HashSet;

    #[test]
    fn no_tool_stands_there_twice() {
        let mut seen = HashSet::new();
        for t in TOOLS.iter().flat_map(|(_, tools)| tools) {
            assert!(seen.insert(format!("{:?}", t.menu)), "{} twice", t.label);
            assert!(!t.label.is_empty() && t.icon.ends_with("-symbolic"));
        }
    }

    /// Every old quick action has a home on the new dashboard: a Controls
    /// tile (toggles), a Tools launcher (menus), or the header (power).
    #[test]
    fn every_quick_action_is_covered() {
        let in_tools = |m: MenuId| {
            TOOLS
                .iter()
                .flat_map(|(_, tools)| tools)
                .any(|t| t.menu == m)
        };
        for qa in QuickActionWidget::all() {
            use QuickActionWidget as Q;
            let covered = match qa {
                // The header: Settings and the power button.
                Q::Lock | Q::Logout | Q::Reboot | Q::Shutdown | Q::Session | Q::Settings => true,
                Q::Wallpaper => in_tools(MenuId::Wallpaper),
                Q::Screenshot => in_tools(MenuId::Screenshot),
                Q::Network => in_tools(MenuId::Network),
                Q::Bluetooth => in_tools(MenuId::Bluetooth),
                Q::CpuDashboard => in_tools(MenuId::CpuDashboard),
                Q::AudioDashboard => in_tools(MenuId::AudioDashboard),
                Q::Vpn => in_tools(MenuId::Vpn),
                Q::Dns => in_tools(MenuId::Dns),
                Q::Ip => in_tools(MenuId::Ip),
                Q::AlarmClock => in_tools(MenuId::AlarmClock),
                Q::SystemUpdate => in_tools(MenuId::SystemUpdate),
                Q::Keybinds => in_tools(MenuId::Keybinds),
                Q::Twilight => in_tools(MenuId::Twilight),
                // Power: the battery card; Control Center: its tiles ARE
                // the Controls tab.
                Q::Power | Q::ControlCenter => true,
                toggle => tile_for_quick_action(toggle).is_some(),
            };
            assert!(covered, "{qa:?} has no place on the dashboard");
        }
    }
}
