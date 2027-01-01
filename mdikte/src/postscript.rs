//! A program of the user's that gets every dictation before it is delivered.
//!
//! The text goes in on stdin and what comes out on stdout takes its place. A
//! script that fails, or says nothing, costs the change and never the
//! dictation.

use crate::program::{self, Failure, Stop};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(10);

/// `path` as it was typed into the settings, `~` included.
fn program(path: &str) -> PathBuf {
    let path = path.trim();
    match (path.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => PathBuf::from(home).join(rest),
        _ => PathBuf::from(path),
    }
}

/// `text` as the script at `path` hands it back, or why it did not.
pub fn run(path: &str, text: &str, language: &str, app: &str) -> Result<String, String> {
    run_within(path, text, language, app, TIMEOUT)
}

fn run_within(
    path: &str,
    text: &str,
    language: &str,
    app: &str,
    timeout: Duration,
) -> Result<String, String> {
    let mut command = Command::new(program(path));
    // Dikte's names too, for a script written for it.
    for prefix in ["MDIKTE", "DIKTE"] {
        command.env(format!("{prefix}_LANGUAGE"), language);
        command.env(format!("{prefix}_PROGRAM"), app);
    }
    let result = program::run(&mut command, text.as_bytes(), timeout, &Stop::default()).map_err(
        |failure| match failure {
            Failure::Start(why) => format!("Could not run {path}: {why}"),
            Failure::TimedOut(limit) => {
                format!("{path} did not answer within {} s.", limit.as_secs())
            }
            Failure::Failed(why) => format!("{path} failed: {why}"),
            Failure::Stopped => format!("{path} was stopped."),
        },
    )?;
    let result = if text.ends_with('\n') {
        result.as_str()
    } else {
        result.trim_end_matches(['\r', '\n'])
    };
    if result.trim().is_empty() && !text.trim().is_empty() {
        return Err(format!("{path} printed nothing."));
    }
    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn script(body: &str) -> (tempfile::TempDir, String) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("post");
        margo_fs::test_program::write(&path, &format!("#!/bin/sh\n{body}\n")).unwrap();
        let name = path.to_str().unwrap().to_string();
        (dir, name)
    }

    #[test]
    fn what_it_prints_takes_the_place_of_the_text() {
        let (_dir, path) = script("tr a-z A-Z");
        assert_eq!(run(&path, "hello", "en", ""), Ok("HELLO".into()));
    }

    #[test]
    fn it_is_told_the_language_and_the_program() {
        let (_dir, path) = script(r#"echo "$MDIKTE_LANGUAGE $DIKTE_PROGRAM""#);
        assert_eq!(run(&path, "x", "tr", "kitty"), Ok("tr kitty".into()));
    }

    #[test]
    fn a_failure_says_what_the_script_said() {
        let (_dir, path) = script("echo no luck >&2; exit 3");
        assert!(run(&path, "x", "", "").unwrap_err().ends_with("no luck"));
        let (_dir, path) = script("true");
        assert!(run(&path, "x", "", "").unwrap_err().contains("nothing"));
        assert!(run("/no/such/script", "x", "", "").is_err());
    }

    #[test]
    fn one_that_hangs_is_ended_with_what_it_started() {
        let (_dir, path) = script("sleep 30 & sleep 30");
        let started = Instant::now();
        let result = run_within(&path, "x", "", "", Duration::from_millis(200));
        assert!(result.unwrap_err().contains("did not answer"));
        assert!(started.elapsed() < Duration::from_secs(5));
    }
}
