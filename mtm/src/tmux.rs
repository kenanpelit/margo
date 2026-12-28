//! Shared `tmux` subprocess helpers — the Rust equivalent of `tm.sh`'s
//! `tmux_cmd`/`has_session_exact`/`attach_or_switch`/`validate_session_name`
//! family.

use anyhow::{Context, Result, bail};
use std::process::{Command, Stdio};

/// True if `tmux` resolves on `$PATH`.
pub fn installed() -> bool {
    Command::new("tmux")
        .arg("-V")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// True if we're already running inside a tmux client.
pub fn is_in_tmux() -> bool {
    std::env::var_os("TMUX").is_some()
}

/// Run a `tmux` subcommand, returning its captured stdout on success.
pub fn run(args: &[&str]) -> Result<String> {
    let out = Command::new("tmux")
        .args(args)
        .output()
        .with_context(|| format!("spawn tmux {args:?}"))?;
    if !out.status.success() {
        bail!(
            "tmux {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Run a `tmux` subcommand for its exit status only (stdout/stderr
/// discarded) — used for probes like `has-session` where a non-zero exit
/// is an expected, silent "no".
pub fn ok(args: &[&str]) -> bool {
    Command::new("tmux")
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Run a `tmux` subcommand attached to the real terminal (interactive:
/// `attach-session`, `switch-client`, …) — inherits stdio so the tmux
/// client actually takes over the screen.
pub fn run_interactive(args: &[&str]) -> Result<bool> {
    let status = Command::new("tmux")
        .args(args)
        .status()
        .with_context(|| format!("spawn tmux {args:?}"))?;
    Ok(status.success())
}

/// `-t` value for an exact-match session target — `=name` tells tmux to
/// treat the whole string as a literal session name instead of parsing it
/// for `session:window.pane` component separators. Real session names
/// (the user's own: "Margo Kod 󰣇", "SSH Hub 󰢹", spaces and Nerd Font
/// icons included) are otherwise ambiguous against that separator syntax
/// — `=`-anchoring every `-t <session>` we pass sidesteps it entirely,
/// so `validate_session_name` below only needs to guard against things
/// that break tmux regardless of target parsing (empty / too long /
/// control characters), not reject ordinary printable characters.
pub fn target(name: &str) -> String {
    format!("={name}")
}

/// Exact-match session lookup (`tmux has-session -t "=<name>"`).
pub fn has_session_exact(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    ok(&["has-session", "-t", &target(name)])
}

/// The id (`$3`) of the session called exactly `name`. An id needs no
/// quoting and never reads as a window or pane.
pub fn session_id(name: &str) -> Result<String> {
    let listed = run(&["list-sessions", "-F", "#{session_id} #{session_name}"])?;
    match find_session_id(&listed, name) {
        Some(id) => Ok(id.to_string()),
        None => bail!("session '{name}' not found"),
    }
}

fn find_session_id<'a>(listed: &'a str, name: &str) -> Option<&'a str> {
    listed
        .lines()
        .filter_map(|line| line.split_once(' '))
        .find(|(_, listed_name)| *listed_name == name)
        .map(|(id, _)| id)
}

/// The id of the session this process runs in. A pane asks tmux, because it
/// may have moved to another session since; a key binding's `run-shell` has no
/// pane, only the `socket,pid,session` that tmux puts into `$TMUX`.
pub fn current_session_id() -> Result<String> {
    if let Ok(pane) = std::env::var("TMUX_PANE")
        && let Ok(id) = run(&["display-message", "-p", "-t", &pane, "#{session_id}"])
        && !id.trim().is_empty()
    {
        return Ok(id.trim().to_string());
    }
    match std::env::var("TMUX")
        .ok()
        .as_deref()
        .and_then(id_in_tmux_var)
    {
        Some(id) => Ok(id),
        None => bail!("not inside a tmux session, name the one you mean"),
    }
}

fn id_in_tmux_var(value: &str) -> Option<String> {
    let id: u32 = value.rsplit(',').next()?.parse().ok()?;
    Some(format!("${id}"))
}

/// Session name rule: non-empty, ≤ 50 chars, no control characters (they'd
/// corrupt tmux's line-based status/option output). Everything else —
/// spaces, Unicode, `.`/`:` — is fine once callers target it via
/// [`target`]'s `=name` exact-match form.
pub fn validate_session_name(name: &str) -> Result<()> {
    if name.is_empty() {
        bail!("session name cannot be empty");
    }
    if name.chars().count() > 50 {
        bail!("session name too long (max 50 characters)");
    }
    if name.chars().any(|c| c.is_control()) {
        bail!("invalid session name: '{name}' — control characters are not allowed");
    }
    Ok(())
}

/// A session name derived from the current directory: the git worktree's
/// top-level directory name if we're inside one, else the plain cwd's
/// basename.
pub fn session_name_from_cwd() -> String {
    let cwd = std::env::current_dir().unwrap_or_default();
    if let Ok(out) = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
        && out.status.success()
    {
        let top = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if let Some(name) = std::path::Path::new(&top).file_name() {
            return name.to_string_lossy().into_owned();
        }
    }
    cwd.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "session".to_string())
}

/// Attach to `name` if outside tmux, or `switch-client` if already inside
/// one (attaching from inside a session just nests it) — `tm.sh`'s
/// `attach_or_switch`.
pub fn attach_or_switch(name: &str) -> Result<()> {
    if !has_session_exact(name) {
        bail!("session '{name}' not found");
    }
    let verb = if is_in_tmux() {
        "switch-client"
    } else {
        "attach-session"
    };
    if !run_interactive(&[verb, "-t", &target(name)])? {
        bail!("failed to {verb} to '{name}'");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_spaces_and_unicode_icons() {
        // Real session names from the field: spaces + Nerd Font glyphs.
        // These used to fail validation and kill the spawned terminal
        // instantly (the whole point of this test).
        assert!(validate_session_name("Margo Kod 󰣇").is_ok());
        assert!(validate_session_name("SSH Hub 󰢹").is_ok());
        assert!(validate_session_name("CMS Podman 󰗀").is_ok());
    }

    #[test]
    fn accepts_dots_and_colons() {
        assert!(validate_session_name("my.session").is_ok());
        assert!(validate_session_name("my:session").is_ok());
    }

    #[test]
    fn rejects_empty_and_too_long() {
        assert!(validate_session_name("").is_err());
        assert!(validate_session_name(&"a".repeat(51)).is_err());
        assert!(validate_session_name(&"a".repeat(50)).is_ok());
    }

    #[test]
    fn rejects_control_characters() {
        assert!(validate_session_name("bad\nname").is_err());
        assert!(validate_session_name("bad\tname").is_err());
    }

    #[test]
    fn finds_the_id_of_exactly_that_session() {
        let listed = "$0 KENP\n$3 KENP 2\n$12 SSH Hub 󰢹\n";
        assert_eq!(find_session_id(listed, "KENP"), Some("$0"));
        assert_eq!(find_session_id(listed, "KENP 2"), Some("$3"));
        assert_eq!(find_session_id(listed, "SSH Hub 󰢹"), Some("$12"));
        assert_eq!(find_session_id(listed, "SSH"), None);
    }

    #[test]
    fn reads_the_session_from_the_tmux_variable() {
        let id = |value| id_in_tmux_var(value);
        assert_eq!(id("/tmp/tmux-1000/default,4988,7").as_deref(), Some("$7"));
        assert_eq!(id("/tmp/tmux-1000/default,4988,-1"), None);
        assert_eq!(id(""), None);
    }

    #[test]
    fn target_anchors_with_equals() {
        assert_eq!(target("Margo Kod 󰣇"), "=Margo Kod 󰣇");
    }
}
