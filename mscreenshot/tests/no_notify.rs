//! `--no-notify`: a capture that worked stays silent, a failed one doesn't.

use std::{
    path::Path,
    process::Command,
    time::{Duration, Instant},
};

use margo_fs::test_program;

/// Run `mscreenshot <args>` with a `grim` and a `notify-send` of our own;
/// returns what was announced within a moment.
fn announced(grim: &str, args: &[&str]) -> String {
    let dir = tempfile::tempdir().expect("tempdir");
    let at = |name: &str| dir.path().join(name);
    let log = at("announced");
    std::fs::create_dir(at("bin")).expect("bin dir");
    test_program::write(&at("bin/grim"), grim).expect("fake tool");
    let notify = format!("#!/bin/sh\nprintf '%s;' \"$*\" >>'{}'\n", log.display());
    test_program::write(&at("bin/notify-send"), &notify).expect("fake tool");
    let path = format!("{}:/usr/bin:/bin", at("bin").display());
    let status = Command::new(env!("CARGO_BIN_EXE_mscreenshot"))
        .args(args)
        .env("PATH", path)
        .env("HOME", dir.path())
        .env("SCREENSHOT_SAVE_DIR", at("shots"))
        .env("XDG_RUNTIME_DIR", dir.path())
        .status()
        .expect("run mscreenshot");
    let worked = grim.contains("exit 0");
    assert_eq!(status.success(), worked, "{args:?}");
    let saved = std::fs::read_dir(at("shots")).map_or(0, |d| d.count());
    assert_eq!(saved, usize::from(worked), "{args:?}");
    wait_for(&log)
}

/// The notification comes from a process of its own.
fn wait_for(log: &Path) -> String {
    let end = Instant::now() + Duration::from_millis(1500);
    loop {
        let text = std::fs::read_to_string(log).unwrap_or_default();
        if text.ends_with(';') || Instant::now() > end {
            return text;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

const WORKS: &str = "#!/bin/sh\nfor f; do :; done\nprintf png >\"$f\"\nexit 0\n";
const FAILS: &str = "#!/bin/sh\nexit 1\n";

#[test]
fn a_saved_capture_is_announced_unless_told_not_to() {
    let args = ["sf", "--output", "DP-1"];
    assert!(announced(WORKS, &args).contains("saved"));
    let quiet = [&args[..], &["--no-notify"]].concat();
    assert_eq!(announced(WORKS, &quiet), "");
}

#[test]
fn a_failed_capture_is_announced_all_the_same() {
    let args = ["--no-notify", "sf", "--output", "DP-1"];
    assert!(announced(FAILS, &args).contains("Screenshot failed"));
}
