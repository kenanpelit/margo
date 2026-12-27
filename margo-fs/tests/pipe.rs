//! `pipe::run` in a process of its own. No test harness: that prints to the
//! same stdout, and would be the one to fail.

use margo_fs::pipe;
use margo_fs::test_program::into_closed_pipe;
use std::io::Write as _;
use std::process::Command;

const ROLE: &str = "MARGO_FS_PIPE_TEST";

/// Says so on stderr when it is dropped.
struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        eprint!("cleaned up");
    }
}

fn play(role: &str) {
    match role {
        "print" => {
            let _guard = Guard;
            println!("one line");
        }
        "panic" => panic!("a real fault"),
        "other pipe" => {
            let (reader, mut writer) = std::io::pipe().unwrap();
            drop(reader);
            writer.write_all(b"x").unwrap();
        }
        _ => {}
    }
}

fn child(role: &str) -> (Option<i32>, String) {
    let mut cmd = Command::new(std::env::current_exe().unwrap());
    into_closed_pipe(cmd.env(ROLE, role)).unwrap()
}

fn main() {
    if let Ok(role) = std::env::var(ROLE) {
        return pipe::run(|| play(&role));
    }

    // The reader has left: no report, and destructors still run.
    assert_eq!(
        child("print"),
        (Some(pipe::EXIT_CODE), "cleaned up".to_string())
    );
    // Nothing to print, nothing wrong.
    assert_eq!(child("silent"), (Some(0), String::new()));
    // Real faults keep their report, also a broken pipe that is not the output.
    for (role, report) in [("panic", "a real fault"), ("other pipe", "Broken pipe")] {
        let (code, stderr) = child(role);
        assert_eq!(code, Some(101), "{role}");
        assert!(stderr.contains(report), "{role}: {stderr}");
    }
}
