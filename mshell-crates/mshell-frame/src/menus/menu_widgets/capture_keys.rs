//! Keyboard shortcuts of the capture menu widgets (Screenshots and Screen
//! Recording).
//!
//! The default screenshot menu stacks both widgets, and each offers the same
//! four targets (all / monitor / window / area). They used to share the
//! letters, and each widget's key controller sat on its own subtree, so a key
//! reached whichever widget held the focus: R in the combined menu always
//! took a screenshot and the recording keys were unreachable. Now:
//!
//! * Screenshots: plain letters — A M W R (S = R), T Q P for the tools.
//! * Screen Recording: Shift + A M W R to start; Space or Shift+S stops.
//! * Esc closes the menu in both.
//!
//! The tables are pure ([`screenshot_key`], [`record_key`]) and tested to be
//! disjoint. [`attach_to_menu_window`] puts a widget's controller on its
//! toplevel so it sees the keys wherever the focus sits, gated on the
//! widget being mapped (its menu revealed) because every menu of an output
//! shares that toplevel.

use relm4::gtk::{self, glib, prelude::*};
use std::cell::RefCell;
use std::rc::Rc;

/// What a capture shortcut aims at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CaptureTarget {
    All,
    Monitor,
    Window,
    Area,
}

/// A Screenshots shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScreenshotKey {
    Capture(CaptureTarget),
    /// Region tool by its lowercase letter (t / q / p).
    Tool(char),
}

/// A Screen Recording shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RecordKey {
    Start(CaptureTarget),
    Stop,
}

/// Hint line shown under the Screen Recording buttons.
pub(crate) const RECORD_HINT: &str =
    "Shift + A all · M monitor · W window · R area · Space stop · Esc close";

fn target_for(c: char) -> Option<CaptureTarget> {
    match c.to_ascii_lowercase() {
        'a' => Some(CaptureTarget::All),
        'm' => Some(CaptureTarget::Monitor),
        'w' => Some(CaptureTarget::Window),
        'r' => Some(CaptureTarget::Area),
        _ => None,
    }
}

/// Screenshots: unshifted letters only (Caps Lock still counts as
/// unshifted — the decision is the Shift modifier, not the letter case).
pub(crate) fn screenshot_key(ch: char, shift: bool) -> Option<ScreenshotKey> {
    if shift {
        return None;
    }
    match ch.to_ascii_lowercase() {
        's' => Some(ScreenshotKey::Capture(CaptureTarget::Area)),
        c @ ('t' | 'q' | 'p') => Some(ScreenshotKey::Tool(c)),
        c => target_for(c).map(ScreenshotKey::Capture),
    }
}

/// Screen Recording: Shift + a target letter starts (when idle); Space or
/// Shift+S stops (while recording).
pub(crate) fn record_key(ch: char, shift: bool, recording: bool) -> Option<RecordKey> {
    if recording {
        let stop = ch == ' ' || (shift && ch.eq_ignore_ascii_case(&'s'));
        return stop.then_some(RecordKey::Stop);
    }
    if !shift {
        return None;
    }
    target_for(ch).map(RecordKey::Start)
}

/// Attach `controller` to `widget`'s toplevel each time it is realized
/// (menu overlays are unrealized while closed, so this re-runs per open;
/// the same toplevel is not attached twice). Handlers should bail out
/// unless `widget.is_mapped()`.
pub(crate) fn attach_to_menu_window(
    widget: &impl IsA<gtk::Widget>,
    controller: gtk::EventControllerKey,
) {
    let attached: Rc<RefCell<Option<glib::WeakRef<gtk::Widget>>>> = Rc::default();
    widget.as_ref().connect_realize(move |w| {
        let Some(root) = w.root() else {
            return;
        };
        let root: gtk::Widget = root.upcast();
        let mut slot = attached.borrow_mut();
        let current = slot.as_ref().and_then(|weak| weak.upgrade());
        if current.as_ref() == Some(&root) {
            return;
        }
        if let Some(old) = current {
            old.remove_controller(&controller);
        }
        root.add_controller(controller.clone());
        *slot = Some(root.downgrade());
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every key the two tables might see: letters, Space, digits.
    fn keys() -> impl Iterator<Item = char> {
        ('a'..='z').chain('A'..='Z').chain([' ']).chain('0'..='9')
    }

    #[test]
    fn screenshot_and_record_keys_never_overlap() {
        for ch in keys() {
            for shift in [false, true] {
                for recording in [false, true] {
                    let shot = screenshot_key(ch, shift);
                    let rec = record_key(ch, shift, recording);
                    assert!(
                        shot.is_none() || rec.is_none(),
                        "{ch:?} shift={shift} recording={recording}: {shot:?} vs {rec:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn screenshot_uses_plain_letters() {
        use CaptureTarget::*;
        assert_eq!(
            screenshot_key('a', false),
            Some(ScreenshotKey::Capture(All))
        );
        assert_eq!(
            screenshot_key('m', false),
            Some(ScreenshotKey::Capture(Monitor))
        );
        assert_eq!(
            screenshot_key('w', false),
            Some(ScreenshotKey::Capture(Window))
        );
        assert_eq!(
            screenshot_key('r', false),
            Some(ScreenshotKey::Capture(Area))
        );
        assert_eq!(
            screenshot_key('s', false),
            Some(ScreenshotKey::Capture(Area))
        );
        // Caps Lock: upper-case letter, no Shift.
        assert_eq!(
            screenshot_key('R', false),
            Some(ScreenshotKey::Capture(Area))
        );
        assert_eq!(screenshot_key('T', false), Some(ScreenshotKey::Tool('t')));
        assert_eq!(screenshot_key('q', false), Some(ScreenshotKey::Tool('q')));
        assert_eq!(screenshot_key('p', false), Some(ScreenshotKey::Tool('p')));
        assert_eq!(screenshot_key('R', true), None);
        assert_eq!(screenshot_key(' ', false), None);
    }

    #[test]
    fn record_uses_shift_letters_and_space_stops() {
        use CaptureTarget::*;
        assert_eq!(record_key('A', true, false), Some(RecordKey::Start(All)));
        assert_eq!(
            record_key('M', true, false),
            Some(RecordKey::Start(Monitor))
        );
        assert_eq!(record_key('W', true, false), Some(RecordKey::Start(Window)));
        assert_eq!(record_key('R', true, false), Some(RecordKey::Start(Area)));
        assert_eq!(record_key('r', false, false), None);
        // Nothing to stop while idle; no starting a second clip.
        assert_eq!(record_key(' ', false, false), None);
        assert_eq!(record_key('R', true, true), None);
        assert_eq!(record_key(' ', false, true), Some(RecordKey::Stop));
        assert_eq!(record_key('S', true, true), Some(RecordKey::Stop));
        assert_eq!(record_key('s', false, true), None);
    }
}
