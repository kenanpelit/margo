//! Sleep timer arithmetic and the `mshellctl sleep-timer` grammar — pure, no
//! clock reads (every entry point takes `now` in unix seconds).

use mshell_config::schema::config::SleepEndAction;
use serde::{Deserialize, Serialize};

/// Preset lengths offered by the menu, in minutes.
pub const PRESETS: [i64; 5] = [15, 30, 45, 60, 90];
/// The menu's `+5 min` / `−5 min` step.
pub const STEP_MINUTES: i64 = 5;
/// The notification's "+10 min" step.
pub const SNOOZE_MINUTES: i64 = 10;
/// The fade runs over this many seconds before the end.
pub const FADE_SECS: i64 = 30;
/// The "1 minute left" notification fires this long before the end.
pub const WARN_SECS: i64 = 60;
/// `−5 min` never leaves less than this.
pub const MIN_LEFT_SECS: i64 = 60;
/// Longest timer: 12 hours.
pub const MAX_MINUTES: i64 = 12 * 60;

/// What is saved in `$XDG_STATE_HOME/margo/sleep-timer.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Saved {
    /// End time, unix seconds.
    pub deadline: i64,
}

/// The deadline of a timer started now for `minutes` (clamped to
/// 1..=[`MAX_MINUTES`]).
pub fn start_deadline(now: i64, minutes: i64) -> i64 {
    now + minutes.clamp(1, MAX_MINUTES) * 60
}

/// `deadline` moved by `delta_minutes`, kept between [`MIN_LEFT_SECS`] and
/// [`MAX_MINUTES`] from `now`.
pub fn adjusted(deadline: i64, now: i64, delta_minutes: i64) -> i64 {
    let lo = now + MIN_LEFT_SECS;
    let hi = now + MAX_MINUTES * 60;
    (deadline.max(now) + delta_minutes * 60).clamp(lo, hi)
}

/// The deadline to re-arm after an mshell restart: only one still ahead
/// (by more than a few seconds). A timer that ended while mshell was not
/// running is dropped, never fired late: a suspend minutes after logging
/// back in would be a surprise.
pub fn restorable(saved: Option<Saved>, now: i64) -> Option<i64> {
    saved.map(|s| s.deadline).filter(|d| *d > now + 5)
}

/// Seconds left, never negative.
pub fn left(deadline: i64, now: i64) -> i64 {
    (deadline - now).max(0)
}

/// Menu countdown: `29:59`, `1:05:00`.
pub fn format_clock(secs: i64) -> String {
    let s = secs.max(0);
    let (h, m, s) = (s / 3600, (s % 3600) / 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// Pill label: whole minutes left, rounded up (`30m`); seconds in the last
/// minute (`45s`).
pub fn pill_label(secs: i64) -> String {
    let s = secs.max(0);
    if s < 60 {
        format!("{s}s")
    } else {
        format!("{}m", (s + 59) / 60)
    }
}

/// Volume factor during the fade: 1.0 at [`FADE_SECS`] left, 0.0 at the
/// end, linear in between.
pub fn fade_factor(left_secs: f64) -> f64 {
    (left_secs / FADE_SECS as f64).clamp(0.0, 1.0)
}

/// What a `mshellctl sleep-timer` call asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Start (or restart) for this many minutes.
    Start(i64),
    /// Move the end by this many minutes (negative = sooner).
    Adjust(i64),
    /// Cancel the running timer.
    Stop,
    /// Print the status line.
    Status,
    /// Set the end action (also saved to the config).
    Action(SleepEndAction),
}

impl Command {
    /// Parse `<verb> [arg]`. `start` takes minutes (`30`, `30m`, `1h`).
    pub fn parse(verb: &str, arg: &str) -> Result<Self, String> {
        let arg = arg.trim();
        match verb.trim() {
            "start" => parse_minutes(arg).map(Self::Start),
            "add" | "extend" => {
                let a = if arg.is_empty() { "5" } else { arg };
                parse_signed_minutes(a).map(Self::Adjust)
            }
            "stop" | "cancel" => Ok(Self::Stop),
            "" | "status" => Ok(Self::Status),
            "action" => SleepEndAction::parse(arg)
                .map(Self::Action)
                .ok_or_else(|| format!("unknown end action `{arg}` (nothing, suspend, poweroff)")),
            other => Err(format!(
                "unknown verb `{other}` (start <minutes>, add <±minutes>, stop, status, action <a>)"
            )),
        }
    }
}

/// `30`, `30m`, `90min`, `1h`, `1h30m` → minutes (1..=[`MAX_MINUTES`]).
pub fn parse_minutes(s: &str) -> Result<i64, String> {
    let t = s.trim().to_ascii_lowercase();
    if t.is_empty() {
        return Err("give the minutes, e.g. `start 30`".to_string());
    }
    let mut total = 0i64;
    let mut num = String::new();
    let mut seen_unit = false;
    let mut rest = t.as_str();
    while let Some(c) = rest.chars().next() {
        if c.is_ascii_digit() {
            num.push(c);
            rest = &rest[1..];
            continue;
        }
        let n: i64 = num.parse().map_err(|_| format!("bad duration `{s}`"))?;
        num.clear();
        if let Some(r) = rest.strip_prefix("min") {
            total += n;
            rest = r;
        } else if let Some(r) = rest.strip_prefix('m') {
            total += n;
            rest = r;
        } else if let Some(r) = rest.strip_prefix('h') {
            total += n * 60;
            rest = r;
        } else {
            return Err(format!("bad duration `{s}`"));
        }
        seen_unit = true;
    }
    if !num.is_empty() {
        if seen_unit {
            return Err(format!("bad duration `{s}`"));
        }
        total += num
            .parse::<i64>()
            .map_err(|_| format!("bad duration `{s}`"))?;
    }
    if !(1..=MAX_MINUTES).contains(&total) {
        return Err(format!("duration must be 1..={MAX_MINUTES} minutes"));
    }
    Ok(total)
}

fn parse_signed_minutes(s: &str) -> Result<i64, String> {
    let s = s.trim();
    if let Some(r) = s.strip_prefix('-') {
        parse_minutes(r).map(|m| -m)
    } else {
        parse_minutes(s.strip_prefix('+').unwrap_or(s))
    }
}

/// `mshellctl sleep-timer status` line.
pub fn status_line(left_secs: Option<i64>, action: SleepEndAction) -> String {
    match left_secs {
        None => "off".to_string(),
        Some(s) => {
            let then = match action {
                SleepEndAction::Nothing => "pause",
                SleepEndAction::Suspend => "pause + suspend",
                SleepEndAction::Poweroff => "pause + power off",
            };
            format!("{} left, then {then}", format_clock(s))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_clamps_the_length() {
        assert_eq!(start_deadline(1000, 30), 1000 + 1800);
        assert_eq!(start_deadline(0, 0), 60);
        assert_eq!(start_deadline(0, 10_000), MAX_MINUTES * 60);
    }

    #[test]
    fn adjust_moves_and_keeps_a_minute() {
        let now = 1_000;
        assert_eq!(adjusted(now + 600, now, 5), now + 900);
        assert_eq!(adjusted(now + 600, now, -5), now + 300);
        // −5 with 2 min left leaves the 1-minute floor, not a past deadline.
        assert_eq!(adjusted(now + 120, now, -5), now + MIN_LEFT_SECS);
        // A deadline already passed extends from now.
        assert_eq!(adjusted(now - 50, now, 10), now + 600);
        assert_eq!(adjusted(now, now, 100_000), now + MAX_MINUTES * 60);
    }

    #[test]
    fn restore_only_future_deadlines() {
        let now = 5_000;
        assert_eq!(
            restorable(
                Some(Saved {
                    deadline: now + 300
                }),
                now
            ),
            Some(now + 300)
        );
        assert_eq!(restorable(Some(Saved { deadline: now - 1 }), now), None);
        assert_eq!(restorable(Some(Saved { deadline: now + 3 }), now), None);
        assert_eq!(restorable(None, now), None);
    }

    #[test]
    fn saved_round_trips_as_json() {
        let s = Saved { deadline: 123 };
        let j = serde_json::to_string(&s).unwrap();
        assert_eq!(j, r#"{"deadline":123}"#);
        assert_eq!(serde_json::from_str::<Saved>(&j).unwrap(), s);
    }

    #[test]
    fn clock_and_pill_wording() {
        assert_eq!(format_clock(1799), "29:59");
        assert_eq!(format_clock(3900), "1:05:00");
        assert_eq!(format_clock(-4), "00:00");
        assert_eq!(pill_label(1800), "30m");
        assert_eq!(pill_label(1741), "30m");
        assert_eq!(pill_label(61), "2m");
        assert_eq!(pill_label(45), "45s");
    }

    #[test]
    fn fade_is_linear_over_the_last_30s() {
        assert_eq!(fade_factor(60.0), 1.0);
        assert_eq!(fade_factor(30.0), 1.0);
        assert!((fade_factor(15.0) - 0.5).abs() < 1e-9);
        assert_eq!(fade_factor(0.0), 0.0);
        assert_eq!(fade_factor(-3.0), 0.0);
    }

    #[test]
    fn minutes_grammar() {
        assert_eq!(parse_minutes("30"), Ok(30));
        assert_eq!(parse_minutes("30m"), Ok(30));
        assert_eq!(parse_minutes("90min"), Ok(90));
        assert_eq!(parse_minutes("1h"), Ok(60));
        assert_eq!(parse_minutes("1h30m"), Ok(90));
        assert!(parse_minutes("").is_err());
        assert!(parse_minutes("0").is_err());
        assert!(parse_minutes("abc").is_err());
        assert!(parse_minutes("1h30").is_err());
        assert!(parse_minutes("9999").is_err());
    }

    #[test]
    fn command_grammar() {
        assert_eq!(Command::parse("start", "30"), Ok(Command::Start(30)));
        assert_eq!(Command::parse("add", "-5"), Ok(Command::Adjust(-5)));
        assert_eq!(Command::parse("add", "+10"), Ok(Command::Adjust(10)));
        assert_eq!(Command::parse("add", ""), Ok(Command::Adjust(5)));
        assert_eq!(Command::parse("stop", ""), Ok(Command::Stop));
        assert_eq!(Command::parse("status", ""), Ok(Command::Status));
        assert_eq!(
            Command::parse("action", "poweroff"),
            Ok(Command::Action(SleepEndAction::Poweroff))
        );
        assert!(Command::parse("start", "").is_err());
        assert!(Command::parse("action", "reboot").is_err());
        assert!(Command::parse("explode", "").is_err());
    }

    #[test]
    fn status_wording() {
        assert_eq!(status_line(None, SleepEndAction::Suspend), "off");
        assert_eq!(
            status_line(Some(600), SleepEndAction::Suspend),
            "10:00 left, then pause + suspend"
        );
        assert_eq!(
            status_line(Some(5), SleepEndAction::Nothing),
            "00:05 left, then pause"
        );
    }
}
