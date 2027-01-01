//! Talk while a key is held, or tap it twice and talk with both hands free.
//!
//! margo reports what happens to the key and that something else was typed
//! meanwhile; this turns it into dictations. A key worth holding is usually a
//! modifier, and on most layouts Right Alt is AltGr, the way to "@" and "€". So
//! a recording starts only once the key has been down for a moment with nothing
//! else pressed, and one that had just started when a character was typed after
//! all is thrown away.

/// Down for this long it is held; let go earlier it was a tap.
pub const HOLD_MS: u64 = 200;
/// Two taps this close, from the end of one to the start of the next, are one
/// gesture.
const DOUBLE_MS: u64 = 400;
/// Another key this soon after the press means that a character was typed with
/// it. Later it is a brush of the keyboard, and not worth the dictation.
const CHORD_MS: u64 = 1000;

/// Which of the two hold keys: the one for the main language or the second.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Main,
    Second,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Down(Key),
    Up(Key),
    /// Some other key went down while one of them is.
    Typed,
}

/// What the dictation has to do about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    Started(Key),
    Stopped(Key),
    /// A character was typed with it after all.
    Dropped(Key),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Idle,
    /// Down, not yet long enough to be held.
    Waiting,
    /// Recording for as long as it is down.
    Holding,
    /// Down, and typed with: nothing until it is up.
    Spoiled,
    /// Recording after two taps, with the key up.
    Free,
    /// Down again in `Free`: let go, it ends the recording.
    Ending,
}

/// Times are milliseconds of any steady clock.
#[derive(Debug)]
pub struct HoldKey {
    state: State,
    key: Key,
    since: u64,
    /// A tap that may be the first of two, and when it ended.
    tapped: Option<(Key, u64)>,
}

impl Default for HoldKey {
    fn default() -> Self {
        HoldKey {
            state: State::Idle,
            key: Key::Main,
            since: 0,
            tapped: None,
        }
    }
}

impl HoldKey {
    pub fn reset(&mut self) {
        *self = HoldKey::default();
    }

    /// Whether the recording lasts for as long as a key is down.
    pub fn holding(&self) -> bool {
        self.state == State::Holding
    }

    /// When [`HoldKey::timeout`] wants to be called, if at all.
    pub fn due(&self) -> Option<u64> {
        (self.state == State::Waiting).then_some(self.since + HOLD_MS)
    }

    pub fn timeout(&mut self, now: u64) -> Option<Signal> {
        if self.due().is_none_or(|due| now < due) {
            return None;
        }
        self.state = State::Holding;
        self.tapped = None;
        Some(Signal::Started(self.key))
    }

    /// `recording` says whether a dictation is being recorded: one can end
    /// without the key, by a discard or at its longest, and then there is none
    /// to stop.
    pub fn feed(&mut self, event: Event, now: u64, recording: bool) -> Option<Signal> {
        match event {
            Event::Down(key) => {
                self.down(key, now, recording);
                None
            }
            Event::Up(key) if key == self.key => self.up(now),
            Event::Up(_) => None,
            Event::Typed => self.typed(now),
        }
    }

    fn down(&mut self, key: Key, now: u64, recording: bool) {
        if self.state == State::Free {
            if recording {
                if key == self.key {
                    self.state = State::Ending;
                }
                return;
            }
            self.state = State::Idle;
        }
        // A keyboard with two event nodes reports every press twice.
        if self.state != State::Idle {
            return;
        }
        self.state = State::Waiting;
        self.key = key;
        self.since = now;
    }

    fn up(&mut self, now: u64) -> Option<Signal> {
        match std::mem::replace(&mut self.state, State::Idle) {
            State::Waiting => {
                let second = self.tapped.replace((self.key, now)).is_some_and(|(k, at)| {
                    k == self.key && self.since.saturating_sub(at) <= DOUBLE_MS
                });
                if !second {
                    return None;
                }
                self.state = State::Free;
                self.tapped = None;
                Some(Signal::Started(self.key))
            }
            State::Holding | State::Ending => Some(Signal::Stopped(self.key)),
            State::Free => {
                self.state = State::Free;
                None
            }
            State::Idle | State::Spoiled => None,
        }
    }

    fn typed(&mut self, now: u64) -> Option<Signal> {
        match self.state {
            State::Waiting => {
                self.state = State::Spoiled;
                self.tapped = None;
                None
            }
            State::Ending => {
                self.state = State::Free;
                None
            }
            State::Holding if now.saturating_sub(self.since) < CHORD_MS => {
                self.state = State::Spoiled;
                Some(Signal::Dropped(self.key))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Event::{Down, Typed, Up};
    use Key::{Main, Second};

    /// Feed `events`, firing the timer where it is due, and collect the signals.
    fn run(events: &[(u64, Event)], recording: bool) -> Vec<Signal> {
        let mut key = HoldKey::default();
        let mut out = Vec::new();
        for &(at, event) in events {
            if let Some(due) = key.due().filter(|&due| due <= at) {
                out.extend(key.timeout(due));
            }
            out.extend(key.feed(event, at, recording));
        }
        if let Some(due) = key.due() {
            out.extend(key.timeout(due));
        }
        out
    }

    #[test]
    fn held_it_records_until_let_go() {
        assert_eq!(
            run(&[(0, Down(Main)), (900, Up(Main))], true),
            [Signal::Started(Main), Signal::Stopped(Main)]
        );
    }

    #[test]
    fn one_tap_does_nothing() {
        assert_eq!(run(&[(0, Down(Main)), (80, Up(Main))], true), []);
    }

    #[test]
    fn two_taps_record_until_the_next_one() {
        let taps = [
            (0, Down(Main)),
            (80, Up(Main)),
            (200, Down(Main)),
            (280, Up(Main)),
            (5000, Down(Main)),
            (5080, Up(Main)),
        ];
        assert_eq!(run(&taps[..4], true), [Signal::Started(Main)]);
        assert_eq!(
            run(&taps, true),
            [Signal::Started(Main), Signal::Stopped(Main)]
        );
    }

    #[test]
    fn two_slow_taps_or_two_different_keys_are_two_single_taps() {
        let slow = [
            (0, Down(Main)),
            (80, Up(Main)),
            (600, Down(Main)),
            (680, Up(Main)),
        ];
        assert_eq!(run(&slow, true), []);
        let other = [
            (0, Down(Main)),
            (80, Up(Main)),
            (200, Down(Second)),
            (280, Up(Second)),
        ];
        assert_eq!(run(&other, true), []);
    }

    #[test]
    fn a_character_typed_with_it_is_left_alone() {
        assert_eq!(
            run(&[(0, Down(Main)), (100, Typed), (900, Up(Main))], true),
            []
        );
        assert_eq!(
            run(&[(0, Down(Main)), (500, Typed), (900, Up(Main))], true),
            [Signal::Started(Main), Signal::Dropped(Main)]
        );
    }

    #[test]
    fn a_late_brush_of_the_keyboard_keeps_the_dictation() {
        assert_eq!(
            run(&[(0, Down(Main)), (1500, Typed), (3000, Up(Main))], true),
            [Signal::Started(Main), Signal::Stopped(Main)]
        );
    }

    #[test]
    fn after_a_discarded_dictation_the_key_starts_a_new_one() {
        let events = [
            (0, Down(Main)),
            (80, Up(Main)),
            (200, Down(Main)),
            (280, Up(Main)),
            (5000, Down(Main)),
            (6000, Up(Main)),
        ];
        assert_eq!(
            run(&events, false),
            [
                Signal::Started(Main),
                Signal::Started(Main),
                Signal::Stopped(Main)
            ]
        );
    }

    #[test]
    fn typing_while_hands_free_does_not_end_it() {
        let events = [
            (0, Down(Main)),
            (80, Up(Main)),
            (200, Down(Main)),
            (280, Up(Main)),
            (3000, Down(Main)),
            (3100, Typed),
            (3200, Up(Main)),
        ];
        assert_eq!(run(&events, true), [Signal::Started(Main)]);
    }
}
