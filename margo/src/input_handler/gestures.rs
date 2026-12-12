//! Touchpad swipe / pinch / hold gestures and switch-free gesture binds:
//! begin/update/end tracking, the motion-code classifier and the swipe
//! dispatcher shared with touchscreen gestures.

use smithay::{backend::input::InputTime, utils::SERIAL_COUNTER};
use tracing::{debug, info};

use super::keyboard::smithay_mods_to_margo;
use crate::state::MargoState;

// ── Touchpad swipe gestures ──────────────────────────────────────────────────
//
// We accumulate dx/dy across the gesture, then on End we resolve a cardinal
// direction (or diagonal) and look up `gesturebind` from the config. This
// mirrors how mango (C) and niri handle touchpad swipes.

/// Hardcoded fallback when `Config::swipe_min_threshold` isn't set (or is
/// set to its default of 1, which is too aggressive for natural use).
/// Mango's C version uses ~30 px and that feels right; the config knob
/// gives users with very-short-throw swipes a way to lower it.
const SWIPE_MIN_DISTANCE_DEFAULT: f64 = 30.0;

/// A touchpad swipe with `fingers` belongs to margo when any `gesturebind`
/// uses that finger count; otherwise it goes to the client (browser
/// back/forward, GTK swipes). Decided at begin: the direction a bind
/// matches on is only known at the end.
fn swipe_is_bound(config: &margo_config::Config, fingers: u32) -> bool {
    config
        .gesture_bindings
        .iter()
        .any(|b| b.fingers == fingers && !matches!(b.motion, PINCH_INWARD | PINCH_OUTWARD))
}

/// The pointer that gesture events go to, unless the session is locked.
fn gesture_pointer(
    state: &MargoState,
) -> Option<smithay::input::pointer::PointerHandle<MargoState>> {
    if state.session_locked {
        return None;
    }
    state.seat.get_pointer()
}

pub(crate) fn gesture_swipe_begin(state: &mut MargoState, fingers: u32, time_ms: u32) {
    use smithay::input::pointer::GestureSwipeBeginEvent;
    state.input_gesture = Default::default();
    state.input_gesture.fingers = fingers;
    // No swipe binds behind the lock (niri eff4211b).
    if !state.session_locked && swipe_is_bound(&state.config, fingers) {
        state.input_gesture.swipe_active = true;
        return;
    }
    let Some(pointer) = gesture_pointer(state) else {
        return;
    };
    state.input_gesture.swipe_forwarded = true;
    pointer.gesture_swipe_begin(
        state,
        &GestureSwipeBeginEvent {
            serial: SERIAL_COUNTER.next_serial(),
            time: InputTime::from_millis(time_ms),
            fingers,
        },
    );
}

pub(crate) fn gesture_swipe_update(state: &mut MargoState, time_ms: u32, delta: (f64, f64)) {
    use smithay::input::pointer::GestureSwipeUpdateEvent;
    if state.input_gesture.swipe_active {
        state.input_gesture.dx += delta.0;
        state.input_gesture.dy += delta.1;
    } else if state.input_gesture.swipe_forwarded
        && let Some(pointer) = state.seat.get_pointer()
    {
        pointer.gesture_swipe_update(
            state,
            &GestureSwipeUpdateEvent {
                time: InputTime::from_millis(time_ms),
                delta: delta.into(),
            },
        );
    }
}

pub(crate) fn gesture_swipe_end(state: &mut MargoState, time_ms: u32, cancelled: bool) {
    use smithay::input::pointer::GestureSwipeEndEvent;
    let g = std::mem::take(&mut state.input_gesture);
    if g.swipe_active {
        if !cancelled {
            dispatch_swipe(state, g.dx, g.dy, g.fingers, "touchpad");
        }
    } else if g.swipe_forwarded
        && let Some(pointer) = state.seat.get_pointer()
    {
        pointer.gesture_swipe_end(
            state,
            &GestureSwipeEndEvent {
                serial: SERIAL_COUNTER.next_serial(),
                time: InputTime::from_millis(time_ms),
                cancelled,
            },
        );
    }
}

/// `gesturebind` motion codes of a pinch (`parse_motion`'s `inward` /
/// `outward`, mango `6736a9ce`).
pub(crate) const PINCH_INWARD: u32 = 9;
pub(crate) const PINCH_OUTWARD: u32 = 10;
/// How far the fingers' spread must change (a 10 % scale step) before a
/// pinch counts as inward or outward — mango's `PINCH_SCALE_THRESHOLD`.
const PINCH_SCALE_THRESHOLD: f64 = 0.1;

/// A touchpad pinch with `fingers` belongs to margo when a `gesturebind`
/// pinches with that finger count; otherwise it goes to the client
/// (browser / image-viewer zoom).
fn pinch_is_bound(config: &margo_config::Config, fingers: u32) -> bool {
    config
        .gesture_bindings
        .iter()
        .any(|b| b.fingers == fingers && matches!(b.motion, PINCH_INWARD | PINCH_OUTWARD))
}

/// The pinch motion a cumulative libinput `scale` (1.0 at the start) has
/// reached, if it moved past the threshold.
fn pinch_motion(scale: f64) -> Option<u32> {
    if !scale.is_finite() || scale <= 0.0 {
        None
    } else if scale > 1.0 + PINCH_SCALE_THRESHOLD {
        Some(PINCH_OUTWARD)
    } else if scale < 1.0 - PINCH_SCALE_THRESHOLD {
        Some(PINCH_INWARD)
    } else {
        None
    }
}

pub(crate) fn gesture_pinch_begin(state: &mut MargoState, fingers: u32, time_ms: u32) {
    use smithay::input::pointer::GesturePinchBeginEvent;
    state.input_gesture = Default::default();
    state.input_gesture.fingers = fingers;
    if !state.session_locked && pinch_is_bound(&state.config, fingers) {
        state.input_gesture.pinch_active = true;
        return;
    }
    let Some(pointer) = gesture_pointer(state) else {
        return;
    };
    state.input_gesture.pinch_forwarded = true;
    pointer.gesture_pinch_begin(
        state,
        &GesturePinchBeginEvent {
            serial: SERIAL_COUNTER.next_serial(),
            time: InputTime::from_millis(time_ms),
            fingers,
        },
    );
}

pub(crate) fn gesture_pinch_update(
    state: &mut MargoState,
    time_ms: u32,
    delta: (f64, f64),
    scale: f64,
    rotation: f64,
) {
    use smithay::input::pointer::GesturePinchUpdateEvent;
    if state.input_gesture.pinch_active {
        // Fire once, the moment the pinch is clearly inward or outward,
        // rather than on lift: the overview opens under the fingers.
        if !state.input_gesture.pinch_fired
            && let Some(motion) = pinch_motion(scale)
        {
            let fingers = state.input_gesture.fingers;
            if dispatch_gesture(state, motion, fingers, "pinch") {
                state.input_gesture.pinch_fired = true;
            }
        }
        return;
    }
    if !state.input_gesture.pinch_forwarded {
        return;
    }
    let Some(pointer) = state.seat.get_pointer() else {
        return;
    };
    pointer.gesture_pinch_update(
        state,
        &GesturePinchUpdateEvent {
            time: InputTime::from_millis(time_ms),
            delta: delta.into(),
            scale,
            rotation,
        },
    );
}

pub(crate) fn gesture_pinch_end(state: &mut MargoState, time_ms: u32, cancelled: bool) {
    use smithay::input::pointer::GesturePinchEndEvent;
    if state.input_gesture.pinch_active {
        state.input_gesture = Default::default();
        return;
    }
    if !std::mem::take(&mut state.input_gesture.pinch_forwarded) {
        return;
    }
    let Some(pointer) = state.seat.get_pointer() else {
        return;
    };
    pointer.gesture_pinch_end(
        state,
        &GesturePinchEndEvent {
            serial: SERIAL_COUNTER.next_serial(),
            time: InputTime::from_millis(time_ms),
            cancelled,
        },
    );
}

pub(crate) fn gesture_hold_begin(state: &mut MargoState, fingers: u32, time_ms: u32) {
    use smithay::input::pointer::GestureHoldBeginEvent;
    let Some(pointer) = gesture_pointer(state) else {
        return;
    };
    state.input_gesture.hold_forwarded = true;
    pointer.gesture_hold_begin(
        state,
        &GestureHoldBeginEvent {
            serial: SERIAL_COUNTER.next_serial(),
            time: InputTime::from_millis(time_ms),
            fingers,
        },
    );
}

pub(crate) fn gesture_hold_end(state: &mut MargoState, time_ms: u32, cancelled: bool) {
    use smithay::input::pointer::GestureHoldEndEvent;
    if !std::mem::take(&mut state.input_gesture.hold_forwarded) {
        return;
    }
    let Some(pointer) = state.seat.get_pointer() else {
        return;
    };
    pointer.gesture_hold_end(
        state,
        &GestureHoldEndEvent {
            serial: SERIAL_COUNTER.next_serial(),
            time: InputTime::from_millis(time_ms),
            cancelled,
        },
    );
}

/// Map a 2D displacement into the 0..=7 motion code the gesture
/// binding table uses (matches `margo-config::parse_motion()`):
/// UP=0, DOWN=1, RIGHT=2, LEFT=3, UP_RIGHT=4, UP_LEFT=5, DOWN_LEFT=6,
/// DOWN_RIGHT=7. Diagonal threshold: each axis must contribute > 40 %
/// of the total magnitude.
fn derive_motion_code(dx: f64, dy: f64) -> u32 {
    let total = (dx * dx + dy * dy).sqrt();
    let ax = dx.abs();
    let ay = dy.abs();
    let diag = ax > 0.4 * total && ay > 0.4 * total;
    if diag {
        match (dx.is_sign_positive(), dy.is_sign_positive()) {
            (true, false) => 4,  // UP_RIGHT
            (false, false) => 5, // UP_LEFT
            (false, true) => 6,  // DOWN_LEFT
            (true, true) => 7,   // DOWN_RIGHT
        }
    } else if ax > ay {
        if dx > 0.0 { 2 } else { 3 } // RIGHT / LEFT
    } else if dy < 0.0 {
        0 // UP
    } else {
        1 // DOWN
    }
}

/// Common dispatch path used by **both** the touchpad swipe gesture
/// (libinput `GestureSwipeEnd`) and the touchscreen multi-finger
/// swipe (`InputEvent::TouchUp` after ≥ 2 fingers had touched). Looks
/// up `(fingers, motion, mods)` in `Config::gesture_bindings` and
/// fires the matched action.
///
/// `source` is just a log tag so the trace clearly says which input
/// path matched — handy when binding-debugging on a 2-in-1 with both
/// a touchpad and a touchscreen.
pub(crate) fn dispatch_swipe(
    state: &mut MargoState,
    dx: f64,
    dy: f64,
    fingers: u32,
    source: &'static str,
) {
    if state.session_locked {
        return;
    }
    let total = (dx * dx + dy * dy).sqrt();
    let cfg_threshold = state.config.swipe_min_threshold as f64;
    let threshold = if cfg_threshold > 1.0 {
        cfg_threshold
    } else {
        SWIPE_MIN_DISTANCE_DEFAULT
    };
    if total < threshold {
        debug!(
            "{source} swipe ignored (too short): total={:.1} threshold={:.1} fingers={}",
            total, threshold, fingers
        );
        return;
    }
    let motion = derive_motion_code(dx, dy);
    dispatch_gesture(state, motion, fingers, source);
}

/// The swipe motion code (`parse_motion`: 0 up, 1 down, 2 right, 3 left)
/// of a two-finger touchpad scroll and its sign; vertical wins when both
/// axes move. `None` for the zero-amount event that ends a scroll.
fn two_finger_motion(horizontal: f64, vertical: f64) -> Option<(u32, i8)> {
    if vertical != 0.0 {
        Some(if vertical > 0.0 { (1, 1) } else { (0, -1) })
    } else if horizontal != 0.0 {
        Some(if horizontal > 0.0 { (2, 1) } else { (3, -1) })
    } else {
        None
    }
}

/// Whether a two-finger `gesturebind` matches `motion` with `mods` held.
fn two_finger_bound(
    config: &margo_config::Config,
    mods: margo_config::Modifiers,
    motion: u32,
) -> bool {
    config
        .gesture_bindings
        .iter()
        .any(|b| b.fingers == 2 && b.motion == motion && b.modifiers == mods)
}

/// Two-finger touchpad `gesturebind`s (mango 55da5501): libinput reports a
/// two-finger swipe as scrolling, so a matching bind is run from the scroll
/// itself — at most once per `axis_bind_apply_timeout` ms while it goes on,
/// at once when it turns around — and the scroll does not reach the app.
/// Without a matching bind the scroll is the app's, as before. Returns
/// whether the scroll was taken.
pub(crate) fn run_two_finger_gesture(
    state: &mut MargoState,
    horizontal: f64,
    vertical: f64,
    time_ms: u32,
) -> bool {
    if state.session_locked {
        return false;
    }
    let Some((motion, sign)) = two_finger_motion(horizontal, vertical) else {
        return false;
    };
    let mods = state
        .seat
        .get_keyboard()
        .map(|k| smithay_mods_to_margo(&k.modifier_state()))
        .unwrap_or_else(margo_config::Modifiers::empty);
    if !two_finger_bound(&state.config, mods, motion) {
        return false;
    }
    let timers = &mut state.input_timers;
    let reversed = timers.axis_bind_dir != 0 && timers.axis_bind_dir != sign;
    let due = time_ms.wrapping_sub(timers.axis_bind_time) > state.config.axis_bind_apply_timeout;
    timers.axis_bind_time = time_ms;
    timers.axis_bind_dir = sign;
    if due || reversed {
        dispatch_gesture(state, motion, 2, "touchpad two-finger");
    }
    true
}

/// Run the `gesturebind` for `(fingers, motion, held modifiers)`, if any;
/// whether one matched.
fn dispatch_gesture(state: &mut MargoState, motion: u32, fingers: u32, source: &str) -> bool {
    let mods = state
        .seat
        .get_keyboard()
        .map(|k| smithay_mods_to_margo(&k.modifier_state()))
        .unwrap_or_else(margo_config::Modifiers::empty);

    let binding = state
        .config
        .gesture_bindings
        .iter()
        .find(|b| b.fingers == fingers && b.motion == motion && b.modifiers == mods);

    if let Some(binding) = binding {
        info!(
            source = source,
            fingers = fingers,
            motion = motion,
            mods = ?mods,
            action = ?binding.action,
            "gesture match",
        );
        let action = binding.action.clone();
        let arg = binding.arg.clone();
        crate::dispatch::dispatch_action(state, &action, &arg);
        state.request_repaint();
        true
    } else {
        debug!(
            "{source} gesture unmatched: fingers={} motion={} mods={:?}",
            fingers, motion, mods
        );
        false
    }
}

#[cfg(test)]
mod gesture_tests {
    use super::{
        PINCH_INWARD, PINCH_OUTWARD, derive_motion_code, pinch_motion, two_finger_bound,
        two_finger_motion,
    };

    #[test]
    fn a_two_finger_scroll_maps_to_a_swipe_motion() {
        assert_eq!(two_finger_motion(0.0, 3.0), Some((1, 1)), "down");
        assert_eq!(two_finger_motion(0.0, -3.0), Some((0, -1)), "up");
        assert_eq!(two_finger_motion(2.0, 0.0), Some((2, 1)), "right");
        assert_eq!(two_finger_motion(-2.0, 0.0), Some((3, -1)), "left");
        assert_eq!(two_finger_motion(2.0, -1.0), Some((0, -1)), "vertical wins");
        assert_eq!(two_finger_motion(0.0, 0.0), None, "the end of a scroll");
    }

    #[test]
    fn only_a_two_finger_bind_with_the_held_mods_takes_the_scroll() {
        let config = margo_config::parse_config_str(
            "gesturebind = SUPER, left, 2, focusdir, left\ngesturebind = NONE, up, 3, toggleoverview\n",
            None,
        )
        .unwrap();
        let sup = margo_config::Modifiers::LOGO;
        let none = margo_config::Modifiers::empty();
        assert!(
            two_finger_bound(&config, sup, 3),
            "Super + two fingers left"
        );
        assert!(
            !two_finger_bound(&config, none, 3),
            "without Super the app scrolls"
        );
        assert!(!two_finger_bound(&config, sup, 2), "right is not bound");
        assert!(
            !two_finger_bound(&config, none, 0),
            "a three-finger bind is not a two-finger one"
        );
    }

    #[test]
    fn a_pinch_counts_once_its_spread_changes_by_a_tenth() {
        assert_eq!(pinch_motion(1.0), None);
        assert_eq!(pinch_motion(1.05), None);
        assert_eq!(pinch_motion(0.95), None);
        assert_eq!(pinch_motion(1.2), Some(PINCH_OUTWARD));
        assert_eq!(pinch_motion(0.8), Some(PINCH_INWARD));
        assert_eq!(pinch_motion(f64::NAN), None);
        assert_eq!(pinch_motion(0.0), None);
    }

    #[test]
    fn pinch_codes_match_the_parser() {
        let cfg = margo_config::parse_config_str(
            "gesturebind = none,inward,2,toggle_overview\ngesturebind = none,outward,3,toggle_overview\n",
            None,
        )
        .unwrap();
        assert_eq!(cfg.gesture_bindings[0].motion, PINCH_INWARD);
        assert_eq!(cfg.gesture_bindings[1].motion, PINCH_OUTWARD);
    }

    #[test]
    fn cardinal_directions_map_to_codes_0_through_3() {
        assert_eq!(derive_motion_code(0.0, -100.0), 0); // UP
        assert_eq!(derive_motion_code(0.0, 100.0), 1); // DOWN
        assert_eq!(derive_motion_code(100.0, 0.0), 2); // RIGHT
        assert_eq!(derive_motion_code(-100.0, 0.0), 3); // LEFT
    }

    #[test]
    fn balanced_diagonals_map_to_codes_4_through_7() {
        assert_eq!(derive_motion_code(70.0, -70.0), 4); // UP_RIGHT
        assert_eq!(derive_motion_code(-70.0, -70.0), 5); // UP_LEFT
        assert_eq!(derive_motion_code(-70.0, 70.0), 6); // DOWN_LEFT
        assert_eq!(derive_motion_code(70.0, 70.0), 7); // DOWN_RIGHT
    }

    #[test]
    fn small_off_axis_component_is_not_diagonal() {
        // 80 px right, 20 px down — secondary axis at 25 % of magnitude,
        // below the 40 % threshold. Should resolve to a pure direction.
        assert_eq!(derive_motion_code(80.0, 20.0), 2); // RIGHT, not DOWN_RIGHT
        assert_eq!(derive_motion_code(20.0, -80.0), 0); // UP, not UP_RIGHT
    }

    #[test]
    fn zero_displacement_falls_through_to_down() {
        // Defensive: an exact-zero swipe shouldn't crash. The current
        // code path lands on DOWN (1) — we just lock in that the
        // function is total over (0, 0).
        assert_eq!(derive_motion_code(0.0, 0.0), 1);
    }
}
