//! Delayed shots that still wait for their moment: what the bar shows while
//! the seconds run down, and the way to call one off.

use relm4::tokio::sync::watch;
use std::sync::mpsc;
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// A shorter delay only lets a menu close, there is nothing to count.
const SHOWN_FROM: Duration = Duration::from_secs(1);
/// The countdown leaves the bar this long before the shot, so that it is
/// not in the picture (the drawer it may sit in takes 250 ms to close).
const CLEAR: Duration = Duration::from_millis(500);

struct Waiting {
    id: u64,
    fires_at: Instant,
    /// Dropping it wakes the waiting thread: called off.
    _hold: mpsc::Sender<()>,
}

#[derive(Default)]
struct Shots {
    last_id: u64,
    waiting: Vec<Waiting>,
}

static SHOTS: LazyLock<Mutex<Shots>> = LazyLock::new(Mutex::default);
static NEXT: LazyLock<watch::Sender<Option<Instant>>> = LazyLock::new(|| watch::Sender::new(None));

fn shots() -> MutexGuard<'static, Shots> {
    SHOTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Shots {
    fn add(&mut self, fires_at: Instant) -> (u64, mpsc::Receiver<()>) {
        let (hold, called_off) = mpsc::channel();
        self.last_id += 1;
        self.waiting.push(Waiting {
            id: self.last_id,
            fires_at,
            _hold: hold,
        });
        (self.last_id, called_off)
    }

    fn remove(&mut self, id: u64) {
        self.waiting.retain(|w| w.id != id);
    }

    fn next(&self) -> Option<Instant> {
        self.waiting.iter().map(|w| w.fires_at).min()
    }

    /// Call the next shot off.
    fn cancel(&mut self) -> bool {
        let next = self.waiting.iter().min_by_key(|w| w.fires_at).map(|w| w.id);
        next.map(|id| self.remove(id)).is_some()
    }
}

/// When the next delayed shot is taken, `None` while none waits.
pub fn watch() -> watch::Receiver<Option<Instant>> {
    NEXT.subscribe()
}

/// Call the next delayed shot off. `false` when none waits.
pub fn cancel() -> bool {
    let mut shots = shots();
    let cancelled = shots.cancel();
    NEXT.send_replace(shots.next());
    cancelled
}

/// Whole seconds left until `at`, counted as people do: 3, 2, 1.
pub fn seconds_left(at: Instant, now: Instant) -> u64 {
    at.saturating_duration_since(now).as_millis().div_ceil(1000) as u64
}

/// Wait out `delay` on a worker thread. `false` when the shot was called
/// off meanwhile.
pub(crate) fn wait(delay: Duration) -> bool {
    if delay < SHOWN_FROM {
        std::thread::sleep(delay);
        return true;
    }
    let (id, called_off) = {
        let mut shots = shots();
        let added = shots.add(Instant::now() + delay);
        NEXT.send_replace(shots.next());
        added
    };
    if called_off.recv_timeout(delay - CLEAR) != Err(mpsc::RecvTimeoutError::Timeout) {
        return false;
    }
    {
        let mut shots = shots();
        // Called off in the very last moment.
        if !shots.waiting.iter().any(|w| w.id == id) {
            return false;
        }
        shots.remove(id);
        NEXT.send_replace(shots.next());
    }
    std::thread::sleep(CLEAR);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seconds_run_down_to_one() {
        let now = Instant::now();
        let left = |ms| seconds_left(now + Duration::from_millis(ms), now);
        assert_eq!(left(3000), 3);
        assert_eq!(left(2999), 3);
        assert_eq!(left(2000), 2);
        assert_eq!(left(1), 1);
        assert_eq!(seconds_left(now, now + Duration::from_secs(1)), 0);
    }

    #[test]
    fn the_next_shot_counts_and_is_the_one_called_off() {
        let now = Instant::now();
        let mut shots = Shots::default();
        assert_eq!(shots.next(), None);
        assert!(!shots.cancel());
        let (_, late) = shots.add(now + Duration::from_secs(10));
        let (_, soon) = shots.add(now + Duration::from_secs(3));
        assert_eq!(shots.next(), Some(now + Duration::from_secs(3)));
        assert!(shots.cancel());
        assert_eq!(soon.try_recv(), Err(mpsc::TryRecvError::Disconnected));
        assert_eq!(late.try_recv(), Err(mpsc::TryRecvError::Empty));
        assert_eq!(shots.next(), Some(now + Duration::from_secs(10)));
    }

    /// The only test that goes through the shared state.
    #[test]
    fn a_waiting_shot_is_announced_and_can_be_called_off() {
        let mut next = watch();
        assert_eq!(*next.borrow_and_update(), None);
        assert!(wait(Duration::from_millis(1)), "too short to count");
        assert!(!next.has_changed().unwrap());

        let start = Instant::now();
        let shot = std::thread::spawn(|| wait(Duration::from_secs(60)));
        while next.borrow_and_update().is_none() {
            assert!(start.elapsed() < Duration::from_secs(20));
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(cancel());
        assert!(!shot.join().unwrap(), "called off");
        assert_eq!(*next.borrow_and_update(), None);
        assert!(start.elapsed() < Duration::from_secs(30));

        let start = Instant::now();
        let shot = std::thread::spawn(|| wait(Duration::from_secs(1)));
        assert!(shot.join().unwrap());
        assert!(start.elapsed() >= Duration::from_secs(1));
        assert_eq!(*next.borrow_and_update(), None, "gone before the shot");
    }
}
