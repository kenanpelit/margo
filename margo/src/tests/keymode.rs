//! The keymode (`setkeymode`) and the session lock.
//!
//! Over the lock screen only `force_unlock` and `l` (lock_apply) binds may
//! run. They used to be looked up in the current keymode only, so in a
//! "passthrough"/"resize" mode the volume keys and the `force_unlock`
//! recovery bind were dead on the lock screen. A keymode that has no binds
//! (a `setkeymode` typo, or a mode a reload removed) left only the
//! `common` binds live, with no key to get back to `default`.

use super::fixture::Fixture;
use crate::dispatch::dispatch_action;
use crate::input::{find_keybinding_in_modes, find_lock_binding};
use margo_config::{Arg, KeyBinding, Modifiers};
use std::time::{Duration, Instant};

const BACKSPACE: u32 = 0xff08;
const VOLUME_UP: u32 = 0x1008_ff13;
const RETURN: u32 = 0xff0d;
const ESCAPE: u32 = 0xff1b;

const BINDS: &str = "\
bind = super+ctrl+alt,BackSpace,force_unlock
bindl = none,XF86AudioRaiseVolume,spawn,volume-up
bind = super,Return,spawn,terminal
keymode = passthrough
bind = super,Escape,setkeymode,default
bind = none,XF86AudioRaiseVolume,spawn,vm-volume
";

fn config() -> margo_config::Config {
    margo_config::parse_config_str(BINDS, None).expect("test binds parse")
}

fn action(kb: Option<&margo_config::KeyBinding>) -> Option<(&str, Option<&str>)> {
    kb.map(|kb| (kb.action.as_str(), kb.arg.v.as_deref()))
}

#[test]
fn lock_binds_resolve_from_the_default_mode_in_another_keymode() {
    let cfg = config();
    let binds = &cfg.key_bindings;
    let hyper = Modifiers::LOGO | Modifiers::CTRL | Modifiers::ALT;
    for mode in ["default", "passthrough", "no-such-mode"] {
        assert_eq!(
            action(find_lock_binding(binds, hyper, &[BACKSPACE], 0, mode)),
            Some(("force_unlock", None)),
            "force_unlock in mode {mode}"
        );
        assert_eq!(
            action(find_lock_binding(
                binds,
                Modifiers::empty(),
                &[VOLUME_UP],
                0,
                mode
            )),
            Some(("spawn", Some("volume-up"))),
            "lock_apply volume bind in mode {mode}: the passthrough mode's \
             own (not lock_apply) bind must not shadow it"
        );
    }
}

#[test]
fn ordinary_binds_never_resolve_over_the_lock() {
    let cfg = config();
    let binds = &cfg.key_bindings;
    for mode in ["default", "passthrough"] {
        assert_eq!(
            action(find_lock_binding(
                binds,
                Modifiers::LOGO,
                &[RETURN],
                0,
                mode
            )),
            None
        );
        assert_eq!(
            action(find_lock_binding(
                binds,
                Modifiers::LOGO,
                &[ESCAPE],
                0,
                mode
            )),
            None
        );
    }
}

#[test]
fn a_later_keysym_candidate_still_matches() {
    // The handler passes the modified sym first, then the raw/latin syms.
    let cfg = config();
    let hyper = Modifiers::LOGO | Modifiers::CTRL | Modifiers::ALT;
    assert_eq!(
        action(find_lock_binding(
            &cfg.key_bindings,
            hyper,
            &[0x61, BACKSPACE],
            0,
            "passthrough"
        )),
        Some(("force_unlock", None))
    );
}

fn setkeymode(fx: &mut Fixture, mode: &str) {
    let arg = Arg {
        v: Some(mode.to_string()),
        ..Default::default()
    };
    dispatch_action(&mut fx.server.state, "setkeymode", &arg);
}

#[test]
fn setkeymode_refuses_a_mode_without_binds() {
    let mut fx = Fixture::with_config(config());
    setkeymode(&mut fx, "passthrough");
    assert_eq!(fx.server.state.input_keyboard.mode, "passthrough");
    fx.server.state.state_dirty.set(false);
    setkeymode(&mut fx, "pasthrough");
    assert_eq!(
        fx.server.state.input_keyboard.mode, "passthrough",
        "a typo must not strand the keyboard in a mode with no binds"
    );
    assert!(!fx.server.state.state_dirty.get());
    setkeymode(&mut fx, "default");
    assert_eq!(fx.server.state.input_keyboard.mode, "default");
}

#[test]
fn a_reload_that_drops_the_current_keymode_returns_to_default() {
    let dir = std::env::temp_dir().join(format!("margo-keymode-reload-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.conf");
    std::fs::write(&path, BINDS).unwrap();

    let mut fx = Fixture::new();
    fx.add_keyboard();
    fx.server.state.config_path = Some(path.clone());
    fx.server.state.generations_dir = dir.join("generations");
    fx.server.state.reload_config().unwrap();
    setkeymode(&mut fx, "passthrough");
    assert_eq!(fx.server.state.input_keyboard.mode, "passthrough");

    // Same mode still defined: a reload keeps it.
    fx.server.state.reload_config().unwrap();
    assert_eq!(fx.server.state.input_keyboard.mode, "passthrough");

    std::fs::write(&path, "bind = super,Return,spawn,terminal\n").unwrap();
    fx.server.state.state_dirty.set(false);
    fx.server.state.reload_config().unwrap();
    assert_eq!(fx.server.state.input_keyboard.mode, "default");
    assert!(
        fx.server.state.state_dirty.get(),
        "the keymode pill must update"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

// ── keymoderule ──────────────────────────────────────────────────────────

const LETTER_P: u32 = 0x70;

const MODES: &str = "\
bind = super,Return,spawn,terminal
bind = none,p,spawn,default-p
keymode = plain
bind = none,p,spawn,plain-p
keymode = mpv
bind = none,p,spawn,toggle
bind = super,Return,spawn,mpv-return
keymode = shot
bind = none,p,spawn,region
bind = none,Escape,setkeymode,default
keymode = default
keymoderule = name:mpv,fallthrough:1,swallow:1,timeout:60
keymoderule = name:shot,once:1
";

fn modes_fixture() -> Fixture {
    Fixture::with_config(margo_config::parse_config_str(MODES, None).expect("test binds parse"))
}

/// The bind a key press would run in the active mode.
fn pressed(fx: &Fixture, mods: Modifiers, sym: u32) -> Option<KeyBinding> {
    let state = &fx.server.state;
    find_keybinding_in_modes(
        &state.config.key_bindings,
        mods,
        &[sym],
        0,
        &state.keymode_lookup(),
    )
    .cloned()
}

fn command(kb: Option<KeyBinding>) -> Option<String> {
    kb.and_then(|kb| kb.arg.v)
}

#[test]
fn a_fallthrough_mode_keeps_the_default_binds_behind_its_own() {
    let mut fx = modes_fixture();
    setkeymode(&mut fx, "mpv");
    let p = command(pressed(&fx, Modifiers::empty(), LETTER_P));
    assert_eq!(p.as_deref(), Some("toggle"));
    let ret = command(pressed(&fx, Modifiers::LOGO, RETURN));
    assert_eq!(ret.as_deref(), Some("mpv-return"), "the mode's own first");

    // Without the rule a mode shows only its own binds, as before.
    setkeymode(&mut fx, "plain");
    assert!(pressed(&fx, Modifiers::LOGO, RETURN).is_none());
}

#[test]
fn a_swallow_mode_drops_plain_keys_only() {
    let mut fx = modes_fixture();
    assert!(!fx.server.state.keymode_swallows(Modifiers::empty()));
    setkeymode(&mut fx, "mpv");
    assert!(fx.server.state.keymode_swallows(Modifiers::empty()));
    assert!(fx.server.state.keymode_swallows(Modifiers::SHIFT));
    assert!(!fx.server.state.keymode_swallows(Modifiers::CTRL));
    setkeymode(&mut fx, "plain");
    assert!(!fx.server.state.keymode_swallows(Modifiers::empty()));
}

#[test]
fn a_once_mode_ends_with_its_first_bind() {
    let mut fx = modes_fixture();
    setkeymode(&mut fx, "shot");
    let escape = pressed(&fx, Modifiers::empty(), ESCAPE).unwrap();
    fx.server.state.keymode_bind_used(&escape);
    assert_eq!(
        fx.server.state.input_keyboard.mode, "shot",
        "setkeymode picks the next mode itself"
    );
    let region = pressed(&fx, Modifiers::empty(), LETTER_P).unwrap();
    fx.server.state.keymode_bind_used(&region);
    assert_eq!(fx.server.state.input_keyboard.mode, "default");
}

#[test]
fn a_mode_with_a_timeout_returns_to_default() {
    let mut fx = modes_fixture();
    setkeymode(&mut fx, "mpv");
    let bind = pressed(&fx, Modifiers::empty(), LETTER_P).unwrap();
    let start = Instant::now();
    // Using the mode's binds keeps it open past the timeout.
    while start.elapsed() < Duration::from_millis(120) {
        fx.server.state.keymode_bind_used(&bind);
        fx.dispatch();
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(fx.server.state.input_keyboard.mode, "mpv");
    let idle = Instant::now();
    while fx.server.state.input_keyboard.mode != "default" {
        assert!(idle.elapsed() < Duration::from_secs(5), "never timed out");
        fx.dispatch();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(fx.server.state.input_keyboard.mode_timeout.is_none());

    // No rule, no timer.
    setkeymode(&mut fx, "plain");
    assert!(fx.server.state.input_keyboard.mode_timeout.is_none());
}

#[test]
fn a_layer_that_takes_the_keyboard_ends_a_fallthrough_mode() {
    let mut fx = modes_fixture();
    setkeymode(&mut fx, "mpv");
    fx.server.state.keymode_yield_to_layer();
    assert_eq!(fx.server.state.input_keyboard.mode, "default");
    // A plain mode (a VM's "passthrough") stays until it is left.
    setkeymode(&mut fx, "plain");
    fx.server.state.keymode_yield_to_layer();
    assert_eq!(fx.server.state.input_keyboard.mode, "plain");
}
