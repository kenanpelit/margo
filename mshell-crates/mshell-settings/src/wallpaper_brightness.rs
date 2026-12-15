//! The wallpaper brightness slider (`wallpaper.brightness_percent`),
//! shared by Settings → Wallpaper and the Wallpaper menu. Moving it writes
//! the key after a short pause (each value re-decodes the wallpaper on
//! mshell-cache's worker, which skips straight to the newest request);
//! a change made elsewhere moves it back through a config effect.

use mshell_common::scoped_effects::EffectScope;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{ConfigStoreFields, WallpaperStoreFields};
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk;
use relm4::gtk::glib;
use relm4::gtk::prelude::{BoxExt, ButtonExt, RangeExt, ScaleExt, WidgetExt};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

pub const MIN: f64 = 20.0;
pub const MAX: f64 = 150.0;

/// The neutral value (the image as it is); the reset button returns here.
pub const NEUTRAL: u32 = 100;

/// The readout next to the slider, in the shell's slider style (`80%`).
pub fn format_percent(v: u32) -> String {
    format!("{v}%")
}

/// Slider position → stored percent: rounded and clamped to the range.
pub fn percent_of(value: f64) -> u32 {
    value.round().clamp(MIN, MAX) as u32
}

/// `Brightness  [----o-----] 80%  [reset]`. `compact` (the Wallpaper menu)
/// swaps the title + description for a leading icon so the row reads like
/// the Control Center's volume / brightness rows.
pub fn brightness_row(compact: bool) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, if compact { 8 } else { 12 });
    row.add_css_class("wallpaper-brightness-row");
    if compact {
        row.add_css_class("compact");
    } else {
        row.add_css_class("action-row");
    }
    row.set_widget_name("setting:/wallpaper/brightness_percent");

    if compact {
        let icon = gtk::Image::from_icon_name("display-brightness-symbolic");
        icon.add_css_class("wallpaper-brightness-icon");
        icon.set_valign(gtk::Align::Center);
        icon.set_tooltip_text(Some("Wallpaper brightness"));
        row.append(&icon);
    } else {
        let text = gtk::Box::new(gtk::Orientation::Vertical, 0);
        text.set_valign(gtk::Align::Center);
        text.set_hexpand(true);
        let title = gtk::Label::new(Some("Brightness"));
        title.add_css_class("label-medium-bold");
        title.set_halign(gtk::Align::Start);
        text.append(&title);
        let desc = gtk::Label::new(Some(
            "Dim (or brighten) the wallpaper; kept across wallpaper changes. The image files are not changed.",
        ));
        desc.add_css_class("label-small");
        desc.set_halign(gtk::Align::Start);
        desc.set_xalign(0.0);
        desc.set_wrap(true);
        text.append(&desc);
        row.append(&text);
    }

    let current = config_manager()
        .config()
        .wallpaper()
        .brightness_percent()
        .get_untracked();
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, MIN, MAX, 5.0);
    // Shared slider look (6 px pill trough, --primary fill + knob); without a
    // class the Scale has no trough/highlight styling at all.
    scale.add_css_class("settings-slider");
    scale.set_value(f64::from(current));
    scale.set_draw_value(false);
    scale.set_hexpand(compact);
    if !compact {
        scale.set_width_request(200);
    }
    scale.set_valign(gtk::Align::Center);
    mshell_common::a11y::name(&scale, "Wallpaper brightness");
    let value = gtk::Label::new(Some(&format_percent(current)));
    value.add_css_class(if compact {
        "wallpaper-brightness-value"
    } else {
        "action-row-value"
    });
    value.set_width_chars(4);
    value.set_xalign(1.0);
    value.set_valign(gtk::Align::Center);
    let reset = gtk::Button::from_icon_name("edit-undo-symbolic");
    mshell_common::a11y::name(&reset, "Reset the wallpaper brightness");
    reset.add_css_class("ok-button-flat");
    reset.add_css_class("wallpaper-brightness-reset");
    reset.set_valign(gtk::Align::Center);
    reset.set_tooltip_text(Some("Back to 100%"));
    reset.set_sensitive(current != NEUTRAL);
    row.append(&scale);
    row.append(&value);
    row.append(&reset);

    // Programmatic moves (the effect) must not write back.
    let syncing = Rc::new(Cell::new(false));
    let generation = Rc::new(Cell::new(0u64));
    {
        let (syncing, generation, value, reset) = (
            syncing.clone(),
            generation.clone(),
            value.clone(),
            reset.clone(),
        );
        scale.connect_value_changed(move |s| {
            let v = percent_of(s.value());
            value.set_label(&format_percent(v));
            reset.set_sensitive(v != NEUTRAL);
            if syncing.get() {
                return;
            }
            generation.set(generation.get().wrapping_add(1));
            let mine = generation.get();
            let generation = generation.clone();
            glib::timeout_add_local_once(Duration::from_millis(150), move || {
                if generation.get() == mine {
                    config_manager().update_config(move |c| c.wallpaper.brightness_percent = v);
                }
            });
        });
    }
    {
        let scale = scale.clone();
        reset.connect_clicked(move |_| scale.set_value(f64::from(NEUTRAL)));
    }
    let mut effects = EffectScope::new();
    {
        let (scale, syncing) = (scale.clone(), syncing.clone());
        effects.push(move |_| {
            let v = config_manager()
                .config()
                .wallpaper()
                .brightness_percent()
                .get();
            if percent_of(scale.value()) != v {
                syncing.set(true);
                scale.set_value(f64::from(v));
                syncing.set(false);
            }
        });
    }
    // The effects live as long as the row.
    let keep = RefCell::new(Some(effects));
    row.connect_destroy(move |_| {
        keep.borrow_mut().take();
    });
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readout_matches_the_shell_slider_style() {
        assert_eq!(format_percent(80), "80%");
        assert_eq!(format_percent(NEUTRAL), "100%");
    }

    #[test]
    fn slider_values_round_and_clamp_to_the_range() {
        assert_eq!(percent_of(79.6), 80);
        assert_eq!(percent_of(5.0), MIN as u32);
        assert_eq!(percent_of(400.0), MAX as u32);
    }
}
