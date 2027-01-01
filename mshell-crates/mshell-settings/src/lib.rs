//! Settings panel — pluggable into the frame's menu stack.
//!
//! Settings used to launch as its own `gtk::Window` toplevel.
//! That made the panel feel like a different app from the rest
//! of the shell, took longer to open (the compositor had to
//! allocate a new surface + ack a configure), and made the
//! decoration / titlebar fight the rest of the layer-shell UI.
//!
//! Now it lives in the frame's menu stack like every other menu
//! surface. The frame registers itself as the toggle backend via
//! [`set_toggle_backend`]; quick-action buttons and the
//! `mshellctl settings open` IPC call route through that backend
//! to flip the menu's reveal state.

use std::sync::OnceLock;

// Declared first so `reactive_settings!` is in textual scope for every page module
// below (`#[macro_use]` scoping is order-sensitive).
#[macro_use]
mod reactive_settings;

mod about_settings;
mod ai_settings;
mod animations_settings;
mod appearance_settings;
mod backup_settings;
mod bar_pill_settings;
mod bar_settings;
mod behaviour_settings;
mod bluetooth_settings;
mod calendar_settings;
mod catwalk_settings;
mod cc_tiles_settings;
mod clipboard_settings;
mod color_input;
mod compositor_conf;
mod cpu_dashboard_pill_settings;
mod cursor_settings;
mod date_time_settings;
mod default_apps_settings;
mod dictation_settings;
mod discord_settings;
mod display_profiles;
mod display_profiles_watch;
mod display_settings;
mod dock_settings;
mod downloads_settings;
mod effects_settings;
mod eyecare_settings;
mod fonts_settings;
mod game_mode_extras;
mod game_mode_settings;
mod general_settings;
mod github_settings;
pub mod guide;
mod guide_settings;
mod helium_theme_settings;
mod hidden_bar_settings;
mod icon_settings;
mod idle_settings;
mod input_settings;
mod keybinds_settings;
mod mtune_settings;
mod page_defaults;
mod screen_time_settings;
mod sleep_timer_settings;
mod storage_settings;
/// Fire a startup toast when a keybind is bound twice across active sources.
pub use keybinds_settings::warn_conflicts_toast;
mod agents_settings;
mod drive_health_settings;
mod keyboard_settings;
mod launcher_settings;
mod layer_rules_settings;
mod layout_settings;
mod lock_settings;
mod logging_settings;
mod login_settings;
mod logo_led_settings;
mod lyrics_settings;
mod margo_tags_settings;
mod mdash_buttons_settings;
mod mdash_tabs_settings;
mod media_player_settings;
mod menu_settings;
mod mlogind_conf;
mod monitors_arrange;
mod monitors_settings;
mod net;
mod network_settings;
mod notes_settings;
mod notification_settings;
mod notification_sound_rules;
mod osd_settings;
mod overview_settings;
mod plugins_settings;
mod pomodoro_settings;
mod power_settings;
mod privacy_pill_settings;
mod privacy_settings;
mod region_settings;
pub mod reorder_dnd;
mod row;
mod rss_settings;
mod screen_settings;
mod session_settings;
pub mod settings;
mod setup_settings;
mod sound_settings;
mod startup_env_settings;
mod summon_settings;
mod sys;
mod system_tray_settings;
mod system_update_settings;
mod tag_layout_settings;
mod tag_rules_settings;
mod theme_bundle_settings;
mod theme_files;
mod theme_settings;
/// Theme palette preview shared with the frame's theme picker.
pub mod theme_swatch;
mod timer_settings;
mod toast_settings;
mod translate_settings;
mod tune_bar_settings;
mod ufw_settings;
mod users_settings;
mod valent_mirror_settings;
mod vpn_settings;
pub mod wallpaper_brightness;
mod wallpaper_settings;
mod weather_settings;
mod widget_menu_settings;
mod window_rules_settings;
mod window_switcher_settings;
mod world_clock_settings;

pub use display_profiles_watch::display_outputs_changed;
pub use settings::{
    SettingsWindowCommandOutput, SettingsWindowInit, SettingsWindowInput, SettingsWindowModel,
    SettingsWindowOutput,
};

/// Toggle backend: a thunk the frame registers so external
/// callers (quick-action button, IPC) can flip the settings
/// menu's reveal state without owning a `Sender<FrameInput>`
/// directly.
type ToggleBackend = Box<dyn Fn() + Send + Sync + 'static>;
static TOGGLE_BACKEND: OnceLock<ToggleBackend> = OnceLock::new();

/// Register the toggle backend. Called once by the frame at
/// startup. Idempotent: a second call is silently ignored.
pub fn set_toggle_backend<F>(f: F)
where
    F: Fn() + Send + Sync + 'static,
{
    let _ = TOGGLE_BACKEND.set(Box::new(f));
}

/// External-facing toggle. Called by the quick-action button and
/// by the IPC layer. Routes to the frame's `ToggleSettingsMenu`
/// if a backend is registered; otherwise logs a warning and
/// does nothing (the shell hasn't finished constructing the
/// frame yet, which would only happen if a hot path opened
/// settings before the layer surface was up).
pub fn open_settings() {
    if let Some(toggle) = TOGGLE_BACKEND.get() {
        toggle();
    } else {
        tracing::warn!("settings: toggle backend not registered yet");
    }
}

/// Backwards-compatibility shim for the old "close" IPC. Since
/// the panel is a menu now, "close" is just another toggle —
/// the frame's `toggle_menu` flips visible menus off.
pub fn close_settings() {
    open_settings();
}

/// Wizard-menu toggle backend — same bridge pattern as the settings
/// toggle. The frame registers a thunk that flips the in-shell setup
/// wizard menu (a layer-shell surface, never a window).
type WizardBackend = Box<dyn Fn() + Send + Sync + 'static>;
static WIZARD_BACKEND: OnceLock<WizardBackend> = OnceLock::new();

/// Register the wizard-toggle backend. Called once at startup. Idempotent.
pub fn set_wizard_backend<F>(f: F)
where
    F: Fn() + Send + Sync + 'static,
{
    let _ = WIZARD_BACKEND.set(Box::new(f));
}

/// Open (toggle) the in-shell setup wizard menu. Called by the Setup-page
/// button and the `mshellctl wizard` IPC.
pub fn open_wizard() {
    if let Some(toggle) = WIZARD_BACKEND.get() {
        toggle();
    } else {
        tracing::warn!("wizard: toggle backend not registered yet");
    }
}

/// Section-navigation backend: a thunk the frame registers so
/// external callers can jump to a specific Settings sidebar
/// section without owning a `Sender<SettingsWindowInput>`. The
/// backend's argument is the stack-child name
/// (`general`/`setup`/`bar`/`display`/`fonts`/`idle`/`menus`/`theme`/
/// `wallpaper`/`widgets`) — anything else is silently ignored
/// inside the settings widget.
type SectionBackend = Box<dyn Fn(&str) + Send + Sync + 'static>;
static SECTION_BACKEND: OnceLock<SectionBackend> = OnceLock::new();

/// Register the section-navigation backend. Called once by the
/// frame at startup. Idempotent.
pub fn set_section_backend<F>(f: F)
where
    F: Fn(&str) + Send + Sync + 'static,
{
    let _ = SECTION_BACKEND.set(Box::new(f));
}

/// External-facing section navigator. Activates the matching
/// sidebar button and ensures Settings is visible. Used by the
/// launcher's Settings provider via the per-frame routing chain.
///
/// We deliberately do NOT also call [`open_settings`] here —
/// `SECTION_BACKEND` ends up at `FrameInput::OpenSettingsAtSection`
/// which already ensures the panel is visible before forwarding
/// the section. Calling `open_settings` too would push a second
/// toggle message onto the queue, processed after the section
/// open, which would flip the freshly-opened panel back off.
pub fn open_settings_at_section(section: &str) {
    if let Some(backend) = SECTION_BACKEND.get() {
        backend(section);
    } else {
        // No backend registered yet (frame still booting) —
        // fall back to a plain toggle so the user at least sees
        // Settings open, even without the right section.
        tracing::warn!(section, "settings: section backend not registered yet");
        open_settings();
    }
}
