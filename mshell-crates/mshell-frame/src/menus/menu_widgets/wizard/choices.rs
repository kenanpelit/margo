//! Everything the wizard asks, as one value. It keeps the one it opened with
//! beside the one being edited: their difference is what gets written, what the
//! last page lists, and what Cancel takes back.

use super::conf::Compositor;
use super::pages::Page;
use super::xkb::{self, Layout};
use mshell_config::schema::themes::{MatugenMode, Themes};

/// What margo does with the power profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Power {
    Automatic,
    Balanced,
    Saver,
}

impl Power {
    pub(crate) const ALL: [Power; 3] = [Power::Automatic, Power::Balanced, Power::Saver];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Power::Automatic => "Automatic",
            Power::Balanced => "Balanced",
            Power::Saver => "Power saver",
        }
    }

    /// The arguments of `mpower` that bring it about.
    pub(crate) fn command(self) -> &'static [&'static str] {
        match self {
            Power::Automatic => &["auto"],
            Power::Balanced => &["set", "balanced"],
            Power::Saver => &["set", "power-saver"],
        }
    }
}

/// The key options worth offering, "none" first. Others are kept as they are.
pub(crate) const KEY_OPTIONS: [(&str, &str); 7] = [
    ("", "None"),
    ("ctrl:nocaps", "Caps Lock is Ctrl"),
    ("ctrl:swapcaps", "Swap Caps Lock and Ctrl"),
    ("caps:escape", "Caps Lock is Escape"),
    ("altwin:swap_alt_win", "Swap Alt and Super"),
    ("compose:ralt", "Right Alt is Compose"),
    ("grp:alt_shift_toggle", "Alt+Shift switches the layout"),
];

/// The name of an options value; one that is not offered stands for itself.
pub(crate) fn key_option_name(options: &str) -> &str {
    KEY_OPTIONS
        .iter()
        .find(|(code, _)| *code == options)
        .map_or(options, |(_, name)| name)
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Choices {
    /// The shell profile in use, or the one to build on instead.
    pub profile: String,
    pub mode: MatugenMode,
    pub theme: Themes,
    pub font_scale: f64,
    pub clock_24h: bool,
    pub wallpaper_dir: String,
    pub bar_at_bottom: bool,
    /// `None`: held by hand right now, and left alone unless one is picked.
    pub power: Option<Power>,
    pub compositor: Compositor,
}

/// One thing picked on a page.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Edit {
    Profile(String),
    Mode(MatugenMode),
    Theme(Themes),
    TextSize(f64),
    BarAtBottom(bool),
    Clock24h(bool),
    Wallpapers(String),
    Layout(String),
    Variant(String),
    KeyOptions(String),
    TapToClick(bool),
    NaturalScroll(bool),
    OffWhileTyping(bool),
    NightLight(bool),
    Power(Power),
}

impl Choices {
    pub(crate) fn edit(&mut self, edit: Edit) {
        match edit {
            Edit::Profile(v) => self.profile = v,
            Edit::Mode(v) => self.mode = v,
            Edit::Theme(v) => self.theme = v,
            Edit::TextSize(v) => self.font_scale = v,
            Edit::BarAtBottom(v) => self.bar_at_bottom = v,
            Edit::Clock24h(v) => self.clock_24h = v,
            Edit::Wallpapers(v) => self.wallpaper_dir = v,
            Edit::Layout(v) if v == self.compositor.layout => {}
            Edit::Layout(v) => {
                // A variant belongs to its layout.
                self.compositor.layout = v;
                self.compositor.variant.clear();
            }
            Edit::Variant(v) => self.compositor.variant = v,
            Edit::KeyOptions(v) => self.compositor.options = v,
            Edit::TapToClick(v) => self.compositor.tap_to_click = v,
            Edit::NaturalScroll(v) => self.compositor.natural_scroll = v,
            Edit::OffWhileTyping(v) => self.compositor.disable_while_typing = v,
            Edit::NightLight(v) => self.compositor.twilight = v,
            Edit::Power(v) => self.power = Some(v),
        }
    }
}

/// One line of the last page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Change {
    pub page: Page,
    pub name: &'static str,
    /// Empty where only the new value is worth the room.
    pub from: String,
    pub to: String,
}

impl Choices {
    /// What leads from `self` to `now`, in the order of the pages.
    pub(crate) fn changes(&self, now: &Self, layouts: &[Layout]) -> Vec<Change> {
        let switch = |on: bool| if on { "On" } else { "Off" }.to_string();
        let mode = |m: &MatugenMode| match m {
            MatugenMode::Dark => "Dark".to_string(),
            MatugenMode::Light => "Light".to_string(),
        };
        let percent = |scale: f64| format!("{:.0}%", scale * 100.0);
        let clock = |c: &Self| if c.clock_24h { "24-hour" } else { "12-hour" }.to_string();
        let bar = |c: &Self| if c.bar_at_bottom { "Bottom" } else { "Top" }.to_string();
        let power = |p: Option<Power>| p.map_or("Set by hand", Power::label).to_string();
        let keys = |c: &Compositor| xkb::describe(layouts, &c.layout, &c.variant);
        let (a, b) = (&self.compositor, &now.compositor);

        [
            (
                Page::Start,
                "Profile",
                self.profile.clone(),
                now.profile.clone(),
            ),
            (Page::Look, "Colors", mode(&self.mode), mode(&now.mode)),
            (
                Page::Look,
                "Theme",
                self.theme.label().to_string(),
                now.theme.label().to_string(),
            ),
            (
                Page::Look,
                "Text size",
                percent(self.font_scale),
                percent(now.font_scale),
            ),
            (Page::Look, "Bar", bar(self), bar(now)),
            (Page::Look, "Clock", clock(self), clock(now)),
            (
                Page::Look,
                "Wallpapers",
                self.wallpaper_dir.clone(),
                now.wallpaper_dir.clone(),
            ),
            (Page::Keyboard, "Layout", keys(a), keys(b)),
            (
                Page::Keyboard,
                "Special keys",
                key_option_name(&a.options).to_string(),
                key_option_name(&b.options).to_string(),
            ),
            (
                Page::Keyboard,
                "Tap to click",
                switch(a.tap_to_click),
                switch(b.tap_to_click),
            ),
            (
                Page::Keyboard,
                "Natural scrolling",
                switch(a.natural_scroll),
                switch(b.natural_scroll),
            ),
            (
                Page::Keyboard,
                "Off while typing",
                switch(a.disable_while_typing),
                switch(b.disable_while_typing),
            ),
            (
                Page::Screen,
                "Night light",
                switch(a.twilight),
                switch(b.twilight),
            ),
            (Page::Screen, "Power", power(self.power), power(now.power)),
        ]
        .into_iter()
        .filter(|(_, _, from, to)| from != to)
        .map(|(page, name, from, to)| Change {
            page,
            name,
            // Two paths don't fit side by side.
            from: if name == "Wallpapers" {
                String::new()
            } else {
                from
            },
            to,
        })
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choices() -> Choices {
        Choices {
            profile: "work".into(),
            mode: MatugenMode::Dark,
            theme: Themes::Margo,
            font_scale: 1.0,
            clock_24h: true,
            wallpaper_dir: "/home/me/Pictures".into(),
            bar_at_bottom: false,
            power: None,
            compositor: Compositor {
                layout: "tr".into(),
                variant: "f".into(),
                options: "ctrl:nocaps".into(),
                tap_to_click: true,
                natural_scroll: false,
                disable_while_typing: true,
                twilight: true,
            },
        }
    }

    #[test]
    fn nothing_touched_is_nothing_to_list() {
        assert!(choices().changes(&choices(), &[]).is_empty());
    }

    #[test]
    fn a_change_is_listed_in_words_under_its_page() {
        let layouts = xkb::parse(
            "! layout\n  tr Turkish\n  us English (US)\n! variant\n  f tr: Turkish (F)\n",
        );
        let mut now = choices();
        now.font_scale = 1.1;
        now.compositor.layout = "us".into();
        now.compositor.variant = String::new();
        now.compositor.options = "grp:win_space_toggle".into();
        now.power = Some(Power::Automatic);
        let list = choices().changes(&now, &layouts);
        let lines: Vec<_> = list
            .iter()
            .map(|c| (c.page, c.name, c.from.as_str(), c.to.as_str()))
            .collect();
        assert_eq!(
            lines,
            [
                (Page::Look, "Text size", "100%", "110%"),
                (Page::Keyboard, "Layout", "Turkish (F)", "English (US)"),
                (
                    Page::Keyboard,
                    "Special keys",
                    "Caps Lock is Ctrl",
                    "grp:win_space_toggle"
                ),
                (Page::Screen, "Power", "Set by hand", "Automatic"),
            ]
        );
    }
}
