//! The pages of the wizard, in the order they are visited. What this machine
//! has no hardware for is left out.

use super::hw_info::HwInfo;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Start,
    Look,
    Keyboard,
    Screen,
    Wifi,
    Summary,
}

impl Page {
    /// The name of its child in the `gtk::Stack`.
    pub(crate) fn token(self) -> &'static str {
        match self {
            Page::Start => "start",
            Page::Look => "look",
            Page::Keyboard => "keyboard",
            Page::Screen => "screen",
            Page::Wifi => "wifi",
            Page::Summary => "summary",
        }
    }

    pub(crate) fn title(self, hw: &HwInfo) -> &'static str {
        match self {
            Page::Start => "Welcome to margo",
            Page::Look => "Look",
            Page::Keyboard if hw.has_touchpad => "Keyboard and touchpad",
            Page::Keyboard => "Keyboard",
            Page::Screen if hw.has_battery => "Screen and power",
            Page::Screen => "Screen",
            Page::Wifi => "Wi-Fi",
            Page::Summary => "Summary",
        }
    }

    pub(crate) fn icon(self) -> &'static str {
        match self {
            Page::Start => "margo",
            Page::Look => "palette-symbolic",
            Page::Keyboard => "input-keyboard-symbolic",
            Page::Screen => "video-display-symbolic",
            Page::Wifi => "network-wireless-signal-excellent-symbolic",
            Page::Summary => "check-circle-symbolic",
        }
    }
}

pub(crate) fn pages(hw: &HwInfo) -> Vec<Page> {
    let mut pages = vec![Page::Start, Page::Look, Page::Keyboard, Page::Screen];
    if hw.has_wifi {
        pages.push(Page::Wifi);
    }
    pages.push(Page::Summary);
    pages
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAPTOP: HwInfo = HwInfo {
        has_touchpad: true,
        has_wifi: true,
        has_battery: true,
        monitor_count: 2,
    };
    const DESKTOP: HwInfo = HwInfo {
        has_touchpad: false,
        has_wifi: false,
        has_battery: false,
        monitor_count: 1,
    };

    #[test]
    fn a_page_is_there_only_for_what_the_machine_has() {
        assert_eq!(pages(&LAPTOP).len(), 6);
        let desktop = pages(&DESKTOP);
        assert!(!desktop.contains(&Page::Wifi));
        assert_eq!(desktop.first(), Some(&Page::Start));
        assert_eq!(desktop.last(), Some(&Page::Summary));
    }

    #[test]
    fn a_title_names_only_what_the_page_shows() {
        assert_eq!(Page::Keyboard.title(&LAPTOP), "Keyboard and touchpad");
        assert_eq!(Page::Keyboard.title(&DESKTOP), "Keyboard");
        assert_eq!(Page::Screen.title(&DESKTOP), "Screen");
    }

    #[test]
    fn every_page_has_its_own_token() {
        let mut tokens: Vec<_> = pages(&LAPTOP).iter().map(|p| p.token()).collect();
        tokens.sort_unstable();
        tokens.dedup();
        assert_eq!(tokens.len(), 6);
    }
}
