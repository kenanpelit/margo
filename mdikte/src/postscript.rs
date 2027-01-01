//! A program of the user's that gets every dictation before it is delivered.
//!
//! The text goes in on stdin and what comes out on stdout takes its place. A
//! script that fails, or says nothing, costs the change and never the
//! dictation.

use std::io::{Read, Write};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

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
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // A group of its own, so that what it started goes with it.
        .process_group(0);
    // Dikte's names too, for a script written for it.
    for prefix in ["MDIKTE", "DIKTE"] {
        command.env(format!("{prefix}_LANGUAGE"), language);
        command.env(format!("{prefix}_PROGRAM"), app);
    }
    let mut child = command
        .spawn()
        .map_err(|e| format!("Could not run {path}: {e}"))?;

    let input = text.as_bytes().to_vec();
    let stdin = child.stdin.take();
    // Threads, because a script may answer before it has read everything. One
    // that reads nothing breaks the pipe, which is its good right.
    std::thread::spawn(move || stdin.map(|mut pipe| pipe.write_all(&input)));
    let out = read_all(child.stdout.take());
    let err = read_all(child.stderr.take());

    let Some(status) = wait(&mut child, timeout).map_err(|e| format!("{path} failed: {e}"))? else {
        return Err(format!(
            "{path} did not answer within {} s.",
            timeout.as_secs()
        ));
    };
    let text_of = |reader: std::thread::JoinHandle<Vec<u8>>| {
        String::from_utf8_lossy(&reader.join().unwrap_or_default()).into_owned()
    };
    let (result, said) = (text_of(out), text_of(err));
    if !status.success() {
        let why = match said.trim() {
            "" => status.to_string(),
            said => said.to_string(),
        };
        return Err(format!("{path} failed: {why}"));
    }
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

fn read_all<R: Read + Send + 'static>(pipe: Option<R>) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut all = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut all);
        }
        all
    })
}

/// How the child ended, or None when it was still running at `timeout` and was
/// killed with everything it started.
fn wait(child: &mut Child, timeout: Duration) -> std::io::Result<Option<std::process::ExitStatus>> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        if Instant::now() >= deadline {
            if let Ok(pid) = i32::try_from(child.id()) {
                let group = nix::unistd::Pid::from_raw(pid);
                let _ = nix::sys::signal::killpg(group, nix::sys::signal::Signal::SIGKILL);
            }
            let _ = child.wait();
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
