//! Running another program to its end: with input, a time limit, and a way to
//! call it off. Nothing it started outlives it.

use std::io::{Read, Write};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;

/// Calls off whatever was given a copy of it.
#[derive(Debug, Clone, Default)]
pub struct Stop(Arc<AtomicBool>);

impl Stop {
    pub fn stop(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn stopped(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// It could not be started.
    Start(String),
    TimedOut(Duration),
    Stopped,
    /// It ended badly: the last line it complained with, or its exit status.
    Failed(String),
}

/// What `command` prints, given `input` on stdin.
pub fn run(
    command: &mut Command,
    input: &[u8],
    timeout: Duration,
    stop: &Stop,
) -> Result<String, Failure> {
    run_bytes(command, input, timeout, stop)
        .map(|printed| String::from_utf8_lossy(&printed).into_owned())
}

/// [`run`] for a program that prints something other than text.
pub fn run_bytes(
    command: &mut Command,
    input: &[u8],
    timeout: Duration,
    stop: &Stop,
) -> Result<Vec<u8>, Failure> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // A group of its own, so that what it started goes with it.
        .process_group(0)
        .spawn()
        .map_err(|why| Failure::Start(why.to_string()))?;
    let input = input.to_vec();
    let stdin = child.stdin.take();
    // Threads, because a program may answer before it has read everything. One
    // that reads nothing breaks the pipe, which is its good right.
    std::thread::spawn(move || stdin.map(|mut pipe| pipe.write_all(&input)));
    let out = Printed::read(child.stdout.take());
    let err = Printed::read(child.stderr.take());

    let status = wait(&mut child, timeout, stop)?;
    let out = out.bytes();
    if status.success() {
        return Ok(out);
    }
    let err = err.bytes();
    let err = String::from_utf8_lossy(&err);
    let complaint = err.lines().map(str::trim).rfind(|line| !line.is_empty());
    Err(Failure::Failed(
        complaint.map_or_else(|| status.to_string(), str::to_string),
    ))
}

/// What is read from a pipe while the program runs.
struct Printed {
    bytes: Arc<Mutex<Vec<u8>>>,
    ended: Receiver<()>,
}

impl Printed {
    fn read(pipe: Option<impl Read + Send + 'static>) -> Printed {
        let bytes = Arc::new(Mutex::new(Vec::new()));
        let (end, ended) = mpsc::channel();
        let all = bytes.clone();
        std::thread::spawn(move || {
            let mut block = [0; 8192];
            if let Some(mut pipe) = pipe {
                while let Ok(read @ 1..) = pipe.read(&mut block) {
                    all.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .extend_from_slice(&block[..read]);
                }
            }
            let _ = end.send(());
        });
        Printed { bytes, ended }
    }

    /// Everything, once the program has ended. Something it left running may
    /// still hold the pipe; that is not waited for.
    fn bytes(self) -> Vec<u8> {
        let _ = self.ended.recv_timeout(Duration::from_millis(500));
        std::mem::take(&mut *self.bytes.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

fn wait(child: &mut Child, timeout: Duration, stop: &Stop) -> Result<ExitStatus, Failure> {
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {}
            Err(why) => return Err(Failure::Failed(why.to_string())),
        }
        let given_up = if stop.stopped() {
            Failure::Stopped
        } else if Instant::now() >= deadline {
            Failure::TimedOut(timeout)
        } else {
            std::thread::sleep(Duration::from_millis(5));
            continue;
        };
        if let Ok(group) = i32::try_from(child.id()) {
            let _ = killpg(Pid::from_raw(group), Signal::SIGKILL);
        }
        let _ = child.wait();
        return Err(given_up);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: Duration = Duration::from_secs(20);

    fn sh(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        command
    }

    #[test]
    fn input_goes_in_and_output_comes_out() {
        let big = "x".repeat(300_000);
        let out = run(&mut sh("cat"), big.as_bytes(), LONG, &Stop::default());
        assert_eq!(out, Ok(big));
    }

    #[test]
    fn a_failure_is_told_by_the_last_complaint_or_the_status() {
        let failed = |script| run(&mut sh(script), b"", LONG, &Stop::default());
        assert_eq!(
            failed("echo one >&2; echo two >&2; echo >&2; exit 3"),
            Err(Failure::Failed("two".into()))
        );
        assert_eq!(
            failed("exit 3"),
            Err(Failure::Failed("exit status: 3".into()))
        );
    }

    #[test]
    fn what_it_started_goes_with_it() {
        let dir = tempfile::tempdir().unwrap();
        let left = dir.path().join("left");
        let script = format!("(sleep 1; touch {}) & wait", left.display());
        let limit = Duration::from_millis(200);
        let out = run(&mut sh(&script), b"", limit, &Stop::default());
        assert_eq!(out, Err(Failure::TimedOut(limit)));
        std::thread::sleep(Duration::from_millis(1200));
        assert!(!left.exists());
    }

    #[test]
    fn it_can_be_called_off() {
        let stop = Stop::default();
        let other = stop.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            other.stop();
        });
        let began = Instant::now();
        assert_eq!(
            run(&mut sh("exec sleep 20"), b"", LONG, &stop),
            Err(Failure::Stopped)
        );
        assert!(began.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn a_helper_left_running_does_not_hold_up_the_answer() {
        let began = Instant::now();
        let out = run(&mut sh("echo done; sleep 5 &"), b"", LONG, &Stop::default());
        assert_eq!(out, Ok("done\n".into()));
        assert!(began.elapsed() < Duration::from_secs(3));
    }
}
