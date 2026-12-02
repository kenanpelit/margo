//! Antigravity (Google's agent IDE and its `agy` CLI) plan limits.
//!
//! `agy -p /quota --output-format json` answers the CLI's own `/quota`
//! (alias `/usage`) command without starting a model turn (0 tokens), so
//! reading it costs no quota. The reply groups models that share a limit
//! ("Gemini Models", "Claude and GPT models"), each with a 5-hour and a
//! weekly bucket given as the *remaining* fraction and the reset time.
//! The same command is what the ai-usagebar CLI runs for its Antigravity
//! provider. mshell never touches agy's sign-in: when it is signed out the
//! command says so and the card shows it.

use super::limits::{
    DAY_MS, HOUR_MS, LimitWindow, LimitsError, PlanUsage, Provider, Severity, WindowKind,
    parse_iso_ms,
};
use mshell_config::schema::config::AgentsAntigravityGroups;
use serde_json::Value;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// `agy` answers in a few seconds; the usage poll waits on it like on an
/// HTTP call, so it gets the same bound.
const TIMEOUT: Duration = Duration::from_secs(15);

/// What agy prints when its saved sign-in is unusable: it then waits for
/// an interactive OAuth login, which a background poll must never sit
/// through.
const AUTH_PROMPT: &[&str] = &["authentication required", "visit the url to log in"];

pub(crate) const PLAN: &str = "Google Antigravity";

/// `agy` on PATH, else the installer's `~/.local/bin/agy` (mshell runs
/// under systemd and may not see the login shell's PATH).
pub(crate) fn agy_binary() -> Option<PathBuf> {
    margo_fs::path::find_in_path("agy").or_else(|| {
        let p = margo_fs::xdg::home()?.join(".local/bin/agy");
        p.is_file().then_some(p)
    })
}

/// Run `agy … /quota` and parse it. Blocking (the usage poll runs it on a
/// blocking thread).
pub(crate) fn fetch(agy: &std::path::Path, now_ms: i64) -> Result<PlanUsage, LimitsError> {
    let body = run(agy)?;
    parse_quota(&body, now_ms)
}

fn run(agy: &std::path::Path) -> Result<String, LimitsError> {
    let mut child = Command::new(agy)
        .args(["-p", "/quota", "--output-format", "json"])
        // No display and a no-op browser: a sign-in flow must not pop a
        // browser window from a background poll.
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env("BROWSER", "true")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| LimitsError::Command(format!("could not start agy ({})", e.kind())))?;
    // Drain both pipes on threads so a chatty child never blocks on a full
    // pipe while we wait for it; flag a sign-in prompt as soon as it shows.
    let auth = Arc::new(AtomicBool::new(false));
    let drain = |pipe: Option<Box<dyn Read + Send>>| {
        let auth = Arc::clone(&auth);
        std::thread::spawn(move || {
            let mut all = String::new();
            let Some(mut p) = pipe else { return all };
            let mut buf = [0u8; 4096];
            while let Ok(n) = p.read(&mut buf) {
                if n == 0 {
                    break;
                }
                all.push_str(&String::from_utf8_lossy(&buf[..n]));
                if is_auth_prompt(&all) {
                    auth.store(true, Ordering::SeqCst);
                }
            }
            all
        })
    };
    let out = drain(
        child
            .stdout
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    );
    let err = drain(
        child
            .stderr
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    );
    let start = Instant::now();
    let status = loop {
        if auth.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(LimitsError::NotSignedIn);
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() < TIMEOUT => {
                std::thread::sleep(Duration::from_millis(100));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(LimitsError::Command(format!(
                    "agy did not answer in {}s",
                    TIMEOUT.as_secs()
                )));
            }
            Err(e) => return Err(LimitsError::Command(format!("agy: {}", e.kind()))),
        }
    };
    let stdout = out.join().unwrap_or_default();
    let stderr = err.join().unwrap_or_default();
    if is_auth_prompt(&stdout) || is_auth_prompt(&stderr) {
        return Err(LimitsError::NotSignedIn);
    }
    // A failed command may still print its JSON status object: let the
    // parser report what it says.
    if stdout.trim_start().starts_with('{') {
        return Ok(stdout);
    }
    let reason = first_line(&stderr)
        .or_else(|| first_line(&stdout))
        .unwrap_or_else(|| format!("exit status {}", status.code().unwrap_or(-1)));
    Err(classify_failure(&reason))
}

fn is_auth_prompt(output: &str) -> bool {
    let l = output.to_ascii_lowercase();
    AUTH_PROMPT.iter().any(|k| l.contains(k))
}

fn first_line(s: &str) -> Option<String> {
    s.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(|l| l.chars().take(160).collect())
}

/// A sign-in problem reads as not signed in; anything else is shown as
/// agy said it.
fn classify_failure(reason: &str) -> LimitsError {
    let l = reason.to_ascii_lowercase();
    if [
        "not logged in",
        "not signed in",
        "log in",
        "login",
        "sign in",
        "unauthenticated",
    ]
    .iter()
    .any(|k| l.contains(k))
    {
        LimitsError::NotSignedIn
    } else {
        LimitsError::Command(reason.to_string())
    }
}

/// `"Gemini Models"` → `"Gemini"`, `"Claude and GPT models"` → `"Claude & GPT"`.
fn group_label(name: &str) -> String {
    let name = name.trim();
    let base = name
        .len()
        .checked_sub(" models".len())
        .filter(|&i| name.is_char_boundary(i) && name[i..].eq_ignore_ascii_case(" models"))
        .map_or(name, |i| &name[..i]);
    let base = base.replace(" and ", " & ");
    if base.is_empty() {
        "Models".into()
    } else {
        base
    }
}

/// One bucket: `window` is `"5h"` / `"weekly"` (others classified by the
/// bucket name), `remaining_fraction` 0–1, `reset_time` RFC 3339 (the
/// epoch for a group never used, i.e. no running window).
fn bucket_window(group: &str, b: &Value) -> Option<LimitWindow> {
    let remaining = b.get("remaining_fraction").and_then(Value::as_f64)?;
    let window = b.get("window").and_then(Value::as_str).unwrap_or("");
    let name = b.get("name").and_then(Value::as_str).unwrap_or("");
    let lower = format!("{window} {name}").to_ascii_lowercase();
    let (kind, span, period_ms) = if window == "5h" || lower.contains("five hour") {
        (WindowKind::Session, "5-hour".to_string(), 5 * HOUR_MS)
    } else if window == "weekly" || lower.contains("weekly") {
        (WindowKind::Weekly, "Weekly".to_string(), 7 * DAY_MS)
    } else if window == "daily" || lower.contains("daily") {
        (WindowKind::Other, "Daily".to_string(), DAY_MS)
    } else {
        let span = name
            .trim()
            .trim_end_matches(" Remaining")
            .trim_end_matches(" Limit");
        (
            WindowKind::Other,
            if span.is_empty() {
                "Limit".into()
            } else {
                span.to_string()
            },
            7 * DAY_MS,
        )
    };
    let resets_at = b
        .get("reset_time")
        .and_then(Value::as_str)
        .and_then(parse_iso_ms)
        .filter(|t| *t > 0);
    Some(LimitWindow {
        kind,
        label: format!("{group} · {span}"),
        percent: ((1.0 - remaining.clamp(0.0, 1.0)) * 100.0 * 10.0).round() / 10.0,
        resets_at,
        period_ms,
        severity: Severity::Normal,
    })
}

/// Keep only the windows of the groups `filter` asks for. A window's
/// label starts with its group ("Gemini · Weekly", "Claude & GPT · 5-hour").
pub(crate) fn filter_groups(usage: &mut PlanUsage, filter: AgentsAntigravityGroups) {
    let third_party = |label: &str| {
        let group = label.split(" · ").next().unwrap_or(label);
        group.contains("Claude") || group.contains("GPT")
    };
    match filter {
        AgentsAntigravityGroups::All => {}
        AgentsAntigravityGroups::Gemini => usage.windows.retain(|w| !third_party(&w.label)),
        AgentsAntigravityGroups::ClaudeGpt => usage.windows.retain(|w| third_party(&w.label)),
    }
}

/// Parse the `--output-format json` reply of `agy -p /quota`.
pub(crate) fn parse_quota(body: &str, _now_ms: i64) -> Result<PlanUsage, LimitsError> {
    let v: Value = serde_json::from_str(body).map_err(|e| LimitsError::Parse(e.to_string()))?;
    let status = v.get("status").and_then(Value::as_str).unwrap_or("");
    if !status.is_empty() && !status.eq_ignore_ascii_case("success") {
        let reason = v
            .get("error")
            .and_then(|e| {
                e.as_str()
                    .or_else(|| e.get("message").and_then(Value::as_str))
            })
            .or_else(|| v.get("response").and_then(Value::as_str))
            .and_then(first_line)
            .unwrap_or_else(|| format!("agy /quota: {status}"));
        return Err(classify_failure(&reason));
    }
    let mut windows = Vec::new();
    let groups = v
        .pointer("/command/data/groups")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    for g in groups {
        let label = group_label(g.get("name").and_then(Value::as_str).unwrap_or(""));
        let buckets = g
            .get("buckets")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or_default();
        windows.extend(buckets.iter().filter_map(|b| bucket_window(&label, b)));
    }
    if windows.is_empty() {
        return Err(LimitsError::Parse("no quota buckets in agy's reply".into()));
    }
    Ok(PlanUsage {
        provider: Provider::Antigravity,
        plan: PLAN.into(),
        windows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Real `agy -p /quota --output-format json` reply captured on this
    /// machine (agy 1.5.21, 2026-12-01): the Gemini group in use, the
    /// Claude/GPT group never used (epoch reset).
    const SAMPLE: &str = r#"{"conversation_id":"","status":"SUCCESS","response":"Gemini Models\tWeekly Limit Remaining\t96%\t2026-12-08T07:05:30Z\nGemini Models\tFive Hour Limit Remaining\t100%\t2026-12-02T03:01:50Z\nClaude and GPT models\tWeekly Limit Remaining\t100%\t1970-01-01T00:00:00Z\nClaude and GPT models\tFive Hour Limit Remaining\t100%\t1970-01-01T00:00:00Z\n","duration_seconds":0,"num_turns":0,"usage":{"input_tokens":0,"output_tokens":0,"thinking_tokens":0,"cache_read_tokens":0,"total_tokens":0},"command":{"name":"usage","data":{"description":"Within each group, models share a weekly limit and a 5-hour limit.","groups":[{"name":"Gemini Models","description":"Models within this group: Gemini 4 Neon, Gemini 4 Carbon, Gemini 4 Hydrogen","buckets":[{"id":"gemini-weekly","name":"Weekly Limit Remaining","description":"You have used some of your weekly limit, it will fully refresh in 6 days, 9 hours.","window":"weekly","remaining_fraction":0.9555758237838745,"reset_time":"2026-12-08T07:05:30Z"},{"id":"gemini-5h","name":"Five Hour Limit Remaining","window":"5h","remaining_fraction":1,"reset_time":"2026-12-02T03:01:50Z"}]},{"name":"Claude and GPT models","description":"Models within this group: Claude Opus 5.5, Claude Sonnet 5.5","buckets":[{"id":"3p-weekly","name":"Weekly Limit Remaining","window":"weekly","remaining_fraction":1,"reset_time":"1970-01-01T00:00:00Z"},{"id":"3p-5h","name":"Five Hour Limit Remaining","window":"5h","remaining_fraction":1,"reset_time":"1970-01-01T00:00:00Z"}]}]}}}"#;

    #[test]
    fn quota_groups_become_session_and_weekly_windows() {
        let u = parse_quota(SAMPLE, 0).unwrap();
        assert_eq!((u.provider, u.plan.as_str()), (Provider::Antigravity, PLAN));
        let got: Vec<_> = u
            .windows
            .iter()
            .map(|w| (w.kind, w.label.as_str(), w.percent))
            .collect();
        assert_eq!(
            got,
            [
                (WindowKind::Weekly, "Gemini · Weekly", 4.4),
                (WindowKind::Session, "Gemini · 5-hour", 0.0),
                (WindowKind::Weekly, "Claude & GPT · Weekly", 0.0),
                (WindowKind::Session, "Claude & GPT · 5-hour", 0.0),
            ]
        );
        assert_eq!(u.windows[0].resets_at, parse_iso_ms("2026-12-08T07:05:30Z"));
        assert_eq!(u.windows[0].period_ms, 7 * DAY_MS);
        assert_eq!(u.windows[1].period_ms, 5 * HOUR_MS);
        // A group never used has no running window: no reset, not 1970.
        assert_eq!(u.windows[2].resets_at, None);
        assert_eq!(u.windows[3].resets_at, None);
    }

    #[test]
    fn unknown_buckets_and_missing_fields() {
        let body = r#"{"status":"SUCCESS","command":{"data":{"groups":[{"name":"Flash",
            "buckets":[{"name":"Daily Limit Remaining","remaining_fraction":0.25,"reset_time":"2030-01-01T00:00:00Z"},
                       {"name":"Weekly Limit Remaining","window":"weekly"},
                       {"name":"Monthly Limit Remaining","remaining_fraction":1.5}]}]}}}"#;
        let u = parse_quota(body, 0).unwrap();
        let got: Vec<_> = u
            .windows
            .iter()
            .map(|w| (w.kind, w.label.as_str(), w.percent))
            .collect();
        // No fraction → skipped, never read as 0 %; out-of-range clamps.
        assert_eq!(
            got,
            [
                (WindowKind::Other, "Flash · Daily", 75.0),
                (WindowKind::Other, "Flash · Monthly", 0.0),
            ]
        );
    }

    #[test]
    fn failures_are_errors_not_empty_readings() {
        assert!(matches!(
            parse_quota(
                r#"{"status":"SUCCESS","command":{"data":{"groups":[]}}}"#,
                0
            ),
            Err(LimitsError::Parse(_))
        ));
        assert!(matches!(
            parse_quota("not json", 0),
            Err(LimitsError::Parse(_))
        ));
        assert_eq!(
            parse_quota(r#"{"status":"ERROR","error":"You are not logged in."}"#, 0).unwrap_err(),
            LimitsError::NotSignedIn
        );
        assert_eq!(
            parse_quota(
                r#"{"status":"ERROR","error":{"message":"no local server found"}}"#,
                0
            )
            .unwrap_err(),
            LimitsError::Command("no local server found".into())
        );
    }

    #[test]
    fn the_group_filter_keeps_the_chosen_groups() {
        let all = parse_quota(SAMPLE, 0).unwrap();
        let labels = |g| {
            let mut u = all.clone();
            filter_groups(&mut u, g);
            u.windows.into_iter().map(|w| w.label).collect::<Vec<_>>()
        };
        assert_eq!(labels(AgentsAntigravityGroups::All).len(), 4);
        assert_eq!(
            labels(AgentsAntigravityGroups::Gemini),
            ["Gemini · Weekly", "Gemini · 5-hour"]
        );
        assert_eq!(
            labels(AgentsAntigravityGroups::ClaudeGpt),
            ["Claude & GPT · Weekly", "Claude & GPT · 5-hour"]
        );
    }

    #[test]
    fn group_labels() {
        assert_eq!(group_label("Gemini Models"), "Gemini");
        assert_eq!(group_label("Claude and GPT models"), "Claude & GPT");
        assert_eq!(group_label("Flash"), "Flash");
        assert_eq!(group_label("  Pro Models "), "Pro");
        assert_eq!(group_label(""), "Models");
    }

    /// `run` on a fake agy written by the test. Another test thread may fork
    /// while the script's write fd is still open; its child holds that fd
    /// until it execs, and executing the script meanwhile fails with
    /// ETXTBSY ("executable file busy", seen on CI). Retry that, briefly.
    fn run_fake(fake: &std::path::Path) -> Result<String, LimitsError> {
        for _ in 0..50 {
            match run(fake) {
                Err(LimitsError::Command(m)) if m.contains("busy") => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                other => return other,
            }
        }
        run(fake)
    }

    #[test]
    fn a_missing_binary_is_a_command_error() {
        let e = run(std::path::Path::new("/nonexistent/agy")).unwrap_err();
        assert!(matches!(e, LimitsError::Command(_)), "{e:?}");
    }

    #[test]
    fn a_non_json_failure_reports_its_first_line() {
        let dir = tempfile::tempdir().unwrap();
        let fake = dir.path().join("agy");
        std::fs::write(
            &fake,
            "#!/bin/sh\necho 'boom: no local server found' >&2\nexit 3\n",
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(
            run_fake(&fake).unwrap_err(),
            LimitsError::Command("boom: no local server found".into())
        );
        std::fs::write(&fake, "#!/bin/sh\necho 'Please log in first' >&2\nexit 1\n").unwrap();
        assert_eq!(run_fake(&fake).unwrap_err(), LimitsError::NotSignedIn);
    }

    #[test]
    fn a_sign_in_prompt_is_cut_short() {
        // agy with an unusable sign-in prints a login URL and waits for a
        // code; the poll must stop it at once, not after the timeout.
        let dir = tempfile::tempdir().unwrap();
        let fake = dir.path().join("agy");
        std::fs::write(
            &fake,
            "#!/bin/sh\necho 'Authentication required. Please visit the URL to log in:'\nexec sleep 60\n",
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        let start = Instant::now();
        assert_eq!(run_fake(&fake).unwrap_err(), LimitsError::NotSignedIn);
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "{:?}",
            start.elapsed()
        );
    }
}
