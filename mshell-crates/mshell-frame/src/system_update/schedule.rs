//! When the next automatic update check is due.
//!
//! One [`Schedule`] is shared by every pill, so a multi-monitor setup runs
//! one check per interval. A check that failed is not a check done: without
//! a network it is repeated as soon as a default route is back (a laptop
//! often starts or resumes before its Wi-Fi), otherwise after a quarter of
//! an hour, doubling up to the interval.

/// How often a pill looks at the clock while it waits. Timers stand still
/// during a suspend, so one long sleep would be late by the whole night.
const LOOK_SECS: u64 = 300;
/// How often it looks for a route after a check failed without one.
const ROUTE_LOOK_SECS: u64 = 10;
/// A route has to hold this long before the check is repeated: DNS comes
/// up after it.
const ROUTE_SETTLE_SECS: u64 = 10;
/// Wait after a check that failed although there was a network.
const RETRY_SECS: u64 = 15 * 60;

#[derive(Debug, Default)]
pub(super) struct Schedule {
    /// Unix seconds of the last check, whatever came of it (0 = none).
    last: u64,
    /// Failed checks since the last good one.
    failures: u32,
    /// The last check failed without a network.
    offline: bool,
    /// Since when the route is back.
    route_since: Option<u64>,
}

impl Schedule {
    pub(super) const fn new() -> Self {
        Self {
            last: 0,
            failures: 0,
            offline: false,
            route_since: None,
        }
    }

    /// Seconds between the last check and the next one.
    fn wait(&self, interval: u64) -> u64 {
        match self.failures {
            0 => interval,
            n => (RETRY_SECS << (n - 1).min(8)).min(interval),
        }
    }

    /// A check made before this run of the shell (the cache's time).
    pub(super) fn seed(&mut self, checked_at: u64) {
        self.last = self.last.max(checked_at);
    }

    /// Seconds until a pill should call [`Self::claim`] again.
    pub(super) fn next_look(&self, now: u64, interval: u64) -> u64 {
        let due = (self.last + self.wait(interval)).saturating_sub(now);
        let look = if self.offline {
            ROUTE_LOOK_SECS
        } else {
            LOOK_SECS
        };
        due.clamp(1, look)
    }

    /// Take the check that is due; the caller that gets `true` runs it.
    /// `online` is only asked after a check failed without a network.
    pub(super) fn claim(&mut self, now: u64, interval: u64, online: impl FnOnce() -> bool) -> bool {
        // The clock went back behind the last check: don't wait for it.
        let due = now < self.last || now - self.last >= self.wait(interval);
        let take = due || (self.offline && self.route_is_back(now, online));
        if take {
            self.start(now);
        }
        take
    }

    fn route_is_back(&mut self, now: u64, online: impl FnOnce() -> bool) -> bool {
        if !online() {
            self.route_since = None;
            return false;
        }
        let since = *self.route_since.get_or_insert(now);
        now.saturating_sub(since) >= ROUTE_SETTLE_SECS
    }

    /// A check starts now (also one the user asked for).
    pub(super) fn start(&mut self, now: u64) {
        self.last = now;
        self.offline = false;
        self.route_since = None;
    }

    /// The check is over. `online` only counts for a failed one.
    pub(super) fn finish(&mut self, now: u64, ok: bool, online: bool) {
        self.start(now);
        self.failures = if ok {
            0
        } else {
            self.failures.saturating_add(1)
        };
        self.offline = !ok && !online;
    }
}

/// Is there a default route? Reads `/proc` only: no process, no traffic.
/// "Yes" when neither table can be read, the check then finds out.
pub(super) fn online() -> bool {
    let read = |p: &str| std::fs::read_to_string(p).ok();
    let (v4, v6) = (read("/proc/net/route"), read("/proc/net/ipv6_route"));
    (v4.is_none() && v6.is_none())
        || v4.as_deref().is_some_and(default_route_v4)
        || v6.as_deref().is_some_and(default_route_v6)
}

/// `RTF_REJECT`: an unreachable / blackhole route.
const REJECT: u32 = 0x0200;

fn usable(iface: &str, flags: &str) -> bool {
    iface != "lo" && iface != "*" && u32::from_str_radix(flags, 16).is_ok_and(|f| f & REJECT == 0)
}

/// `Iface Destination Gateway Flags RefCnt Use Metric Mask …`
fn default_route_v4(table: &str) -> bool {
    table.lines().skip(1).any(|line| {
        let f: Vec<&str> = line.split_whitespace().collect();
        f.len() > 7 && f[1] == "00000000" && f[7] == "00000000" && usable(f[0], f[3])
    })
}

/// `dest prefix src prefix next_hop metric refcnt use flags iface`
fn default_route_v6(table: &str) -> bool {
    table.lines().any(|line| {
        let f: Vec<&str> = line.split_whitespace().collect();
        f.len() == 10 && f[0].bytes().all(|b| b == b'0') && f[1] == "00" && usable(f[9], f[8])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: u64 = 3600;
    const NOW: u64 = 1_800_000_000;
    /// Twelve hours between checks.
    const INTERVAL: u64 = 12 * HOUR;

    fn never() -> bool {
        panic!("asked for the network")
    }

    fn checked(ok: bool, online: bool) -> Schedule {
        let mut s = Schedule::new();
        s.start(NOW);
        s.finish(NOW, ok, online);
        s
    }

    #[test]
    fn a_good_check_holds_for_the_interval() {
        let mut s = checked(true, true);
        assert!(!s.claim(NOW + INTERVAL - 1, INTERVAL, never));
        assert!(s.claim(NOW + INTERVAL, INTERVAL, never));
        assert!(
            !s.claim(NOW + INTERVAL, INTERVAL, never),
            "the second monitor's pill finds it taken"
        );
    }

    #[test]
    fn the_first_check_and_an_old_cache_are_due_at_once() {
        assert!(Schedule::new().claim(NOW, INTERVAL, never));
        let mut s = Schedule::new();
        s.seed(NOW - INTERVAL);
        assert!(s.claim(NOW, INTERVAL, never));
        let mut s = Schedule::new();
        s.seed(NOW - HOUR);
        assert!(!s.claim(NOW, INTERVAL, never));
    }

    #[test]
    fn a_check_without_a_network_is_repeated_when_the_route_holds() {
        let mut s = checked(false, false);
        assert_eq!(s.next_look(NOW, INTERVAL), ROUTE_LOOK_SECS);
        assert!(!s.claim(NOW + 10, INTERVAL, || false));
        assert!(!s.claim(NOW + 20, INTERVAL, || true), "just came up");
        assert!(!s.claim(NOW + 25, INTERVAL, || false), "and went");
        assert!(!s.claim(NOW + 30, INTERVAL, || true));
        assert!(s.claim(NOW + 40, INTERVAL, || true));
        assert!(!s.claim(NOW + 50, INTERVAL, never), "once, not every look");
    }

    #[test]
    fn a_check_that_fails_online_waits_longer_each_time() {
        let mut s = checked(false, true);
        let mut now = NOW;
        for minutes in [15, 30, 60, 120, 240, 480, 720, 720] {
            assert!(!s.claim(now + minutes * 60 - 1, INTERVAL, never));
            now += minutes * 60;
            assert!(s.claim(now, INTERVAL, never), "after {minutes} min");
            s.finish(now, false, true);
        }
        s.finish(now, true, true);
        assert!(!s.claim(now + INTERVAL - 1, INTERVAL, never));
    }

    #[test]
    fn a_short_interval_is_never_stretched_by_a_failure() {
        let mut s = checked(false, true);
        assert!(s.claim(NOW + 300, 300, never));
    }

    #[test]
    fn the_clock_is_looked_at_often_enough_after_a_suspend() {
        let s = checked(true, true);
        assert_eq!(s.next_look(NOW, INTERVAL), LOOK_SECS);
        assert_eq!(s.next_look(NOW + INTERVAL - 7, INTERVAL), 7);
        assert_eq!(s.next_look(NOW + 9 * INTERVAL, INTERVAL), 1);
    }

    #[test]
    fn a_clock_set_back_does_not_stop_the_checks() {
        let mut s = checked(true, true);
        assert!(s.claim(NOW - HOUR, INTERVAL, never));
    }

    #[test]
    fn default_routes() {
        let head =
            "Iface\tDestination\tGateway\tFlags\tRefCnt\tUse\tMetric\tMask\tMTU\tWindow\tIRTT\n";
        let lan = "wlan0\t0000A8C0\t00000000\t0001\t0\t0\t600\t00FFFFFF\t0\t0\t0\n";
        let gw = "wlan0\t00000000\t0100A8C0\t0003\t0\t0\t600\t00000000\t0\t0\t0\n";
        let reject = "*\t00000000\t00000000\t0200\t0\t0\t0\t00000000\t0\t0\t0\n";
        assert!(default_route_v4(&format!("{head}{gw}{lan}")));
        assert!(!default_route_v4(&format!("{head}{lan}")));
        assert!(!default_route_v4(&format!("{head}{reject}")));
        assert!(!default_route_v4(head));

        let zero = "0".repeat(32);
        let hop = "fe800000000000000000000000000001";
        let v6 = |prefix: &str, flags: &str, iface: &str| {
            format!("{zero} {prefix} {zero} 00 {hop} 00000400 00000001 00000000 {flags} {iface}\n")
        };
        assert!(default_route_v6(&v6("00", "00000003", "wlan0")));
        // What every host has, network or not.
        assert!(!default_route_v6(&v6("00", "00200200", "lo")));
        assert!(!default_route_v6(&v6("40", "00000001", "wlan0")));
    }
}
