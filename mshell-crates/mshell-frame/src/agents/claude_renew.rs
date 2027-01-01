//! Keeping Claude Code's sign-in usable for the usage requests.
//!
//! The access token in `.credentials.json` lives for eight hours and only
//! Claude Code renews it, when it runs. After a night, or a day without
//! Claude Code, the card said that the sign-in had expired although the
//! login itself was good for weeks. mshell never spends the refresh token
//! itself: each one works once, so a second client using it signs Claude
//! Code out. It has Claude Code do it instead: `claude -p /usage` is
//! answered without a model turn and renews the token on the way.

use super::limits::LimitsError;
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

/// It takes one to three seconds. A kill between the server's answer and
/// the write of the new token would sign the user out, so this is generous.
const TIMEOUT: Duration = Duration::from_secs(30);

/// Wait after the first failed renewal (offline right after a resume, say),
/// doubling up to [`RETRY_MAX_MS`].
const RETRY_MS: i64 = 5 * 60_000;
const RETRY_MAX_MS: i64 = 60 * 60_000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Failures {
    count: u32,
    last: i64,
}

impl Failures {
    fn due(self, now: i64) -> bool {
        let wait = (RETRY_MS << self.count.saturating_sub(1).min(4)).min(RETRY_MAX_MS);
        self.count == 0 || now - self.last >= wait
    }
}

/// Failed renewals by config dir.
static FAILED: LazyLock<Mutex<HashMap<PathBuf, Failures>>> = LazyLock::new(Mutex::default);

/// Run `fetch`; when the access token of the account in `dir` has run out,
/// have Claude Code renew it and run `fetch` once more. `force` (the refresh
/// button) skips the wait after failed renewals.
pub(super) fn with_renewal<T>(
    dir: &Path,
    now: i64,
    force: bool,
    fetch: impl Fn() -> Result<T, LimitsError>,
) -> Result<T, LimitsError> {
    let claude = || super::sessions::claude_binary().map(PathBuf::from);
    with_renewal_by(claude, dir, now, force, fetch)
}

fn with_renewal_by<T>(
    claude: impl FnOnce() -> Option<PathBuf>,
    dir: &Path,
    now: i64,
    force: bool,
    fetch: impl Fn() -> Result<T, LimitsError>,
) -> Result<T, LimitsError> {
    let first = fetch();
    if !matches!(first, Err(LimitsError::Expired)) {
        return first;
    }
    let failed = FAILED
        .lock()
        .map(|f| f.get(dir).copied().unwrap_or_default())
        .unwrap_or_default();
    if !force && !failed.due(now) {
        return first;
    }
    let Some(claude) = claude() else {
        return first;
    };
    if let Err(e) = renew(&claude, dir) {
        tracing::debug!(error = %e, "claude did not renew its sign-in");
    }
    let second = fetch();
    if let Ok(mut f) = FAILED.lock() {
        if matches!(second, Err(LimitsError::Expired)) {
            let count = failed.count.saturating_add(1);
            f.insert(dir.to_path_buf(), Failures { count, last: now });
        } else {
            f.remove(dir);
        }
    }
    second
}

/// Run `claude -p /usage` for the account in `dir`. Blocking, like the
/// usage requests it goes with.
fn renew(claude: &Path, dir: &Path) -> io::Result<()> {
    let home = margo_fs::xdg::home();
    let mut cmd = Command::new(claude);
    cmd.args(["-p", "/usage", "--no-session-persistence"])
        // None of the user's hooks, plugins and MCP servers.
        .args(["--strict-mcp-config", "--setting-sources", ""])
        // These go before the saved sign-in, which would then stay as it is.
        .env_remove("ANTHROPIC_API_KEY")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env_remove("CLAUDE_CODE_OAUTH_TOKEN")
        .env("DISABLE_AUTOUPDATER", "1")
        // A background poll must not open a browser.
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env("BROWSER", "true")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Set for the default dir too, it would move `~/.claude.json` into it.
    if home.as_ref().is_some_and(|h| dir == h.join(".claude")) {
        cmd.env_remove("CLAUDE_CONFIG_DIR");
    } else {
        cmd.env("CLAUDE_CONFIG_DIR", dir);
    }
    if let Some(home) = home {
        cmd.current_dir(home);
    }
    let mut child = cmd.spawn()?;
    let start = Instant::now();
    loop {
        match child.try_wait()? {
            Some(status) if status.success() => return Ok(()),
            Some(status) => return Err(io::Error::other(status.to_string())),
            None if start.elapsed() < TIMEOUT => std::thread::sleep(Duration::from_millis(100)),
            None => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(io::ErrorKind::TimedOut.into());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::limits::read_claude_credentials;
    use super::*;

    const NOW: i64 = 1_800_000_000_000;

    fn credentials(expires_at: i64) -> String {
        format!(r#"{{"claudeAiOauth":{{"accessToken":"t","expiresAt":{expires_at}}}}}"#)
    }

    /// An account whose token has run out, and a `claude` that writes
    /// `after` as its credentials and logs how it was called.
    struct Fixture {
        dir: tempfile::TempDir,
    }

    impl Fixture {
        fn new(after: Option<String>) -> Self {
            let dir = tempfile::tempdir().unwrap();
            std::fs::write(dir.path().join(".credentials.json"), credentials(NOW - 1)).unwrap();
            let write = after.map_or(String::new(), |a| {
                format!("printf '%s' '{a}' > \"$CLAUDE_CONFIG_DIR/.credentials.json\"\n")
            });
            margo_fs::test_program::write(
                &dir.path().join("claude"),
                &format!("#!/bin/sh\necho \"$*\" >> \"$CLAUDE_CONFIG_DIR/calls\"\n{write}"),
            )
            .unwrap();
            Self { dir }
        }

        fn fetch(&self, now: i64, force: bool) -> Result<(), LimitsError> {
            let dir = self.dir.path();
            with_renewal_by(
                || Some(dir.join("claude")),
                dir,
                now,
                force,
                || read_claude_credentials(dir, now).map(drop),
            )
        }

        fn calls(&self) -> Vec<String> {
            std::fs::read_to_string(self.dir.path().join("calls"))
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect()
        }
    }

    #[test]
    fn a_token_that_ran_out_is_renewed_by_claude_code() {
        let f = Fixture::new(Some(credentials(NOW + 8 * 3_600_000)));
        assert_eq!(f.fetch(NOW, false), Ok(()));
        assert_eq!(f.fetch(NOW + 60_000, false), Ok(()));
        let calls = f.calls();
        assert_eq!(calls.len(), 1, "a good token needs no claude: {calls:?}");
        assert!(calls[0].starts_with("-p /usage "), "{calls:?}");
    }

    #[test]
    fn failed_renewals_get_rarer_until_the_refresh_button() {
        let f = Fixture::new(None);
        for (minute, calls) in [(0, 1), (4, 1), (5, 2), (14, 2), (15, 3)] {
            assert_eq!(
                f.fetch(NOW + minute * 60_000, false),
                Err(LimitsError::Expired)
            );
            assert_eq!(f.calls().len(), calls, "after {minute} min");
        }
        assert_eq!(f.fetch(NOW + 16 * 60_000, true), Err(LimitsError::Expired));
        assert_eq!(f.calls().len(), 4);
    }

    #[test]
    fn the_wait_ends_at_an_hour() {
        let f = |count| Failures { count, last: NOW };
        assert!(f(0).due(NOW));
        for count in [5, 6, 40, u32::MAX] {
            assert!(!f(count).due(NOW + RETRY_MAX_MS - 1), "{count}");
            assert!(f(count).due(NOW + RETRY_MAX_MS), "{count}");
        }
    }

    #[test]
    fn a_refused_login_is_not_tried_again() {
        // What Claude Code 2.1.358 leaves behind when the server refuses the
        // refresh token.
        let f = Fixture::new(Some(credentials(0)));
        for minute in [0, 60] {
            assert_eq!(
                f.fetch(NOW + minute * 60_000, false),
                Err(LimitsError::NotSignedIn)
            );
        }
        assert_eq!(f.calls().len(), 1);
    }

    #[test]
    fn without_claude_the_error_stays() {
        let r = with_renewal_by(
            || None,
            Path::new("/nonexistent"),
            NOW,
            true,
            || Err::<(), _>(LimitsError::Expired),
        );
        assert_eq!(r, Err(LimitsError::Expired));
    }

    #[test]
    fn other_errors_start_nothing() {
        let r = with_renewal_by(
            || panic!("looked for claude"),
            Path::new("/nonexistent"),
            NOW,
            true,
            || Err::<(), _>(LimitsError::Http(500)),
        );
        assert_eq!(r, Err(LimitsError::Http(500)));
    }
}
