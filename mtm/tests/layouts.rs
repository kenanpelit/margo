//! `mtm session layout` against a tmux server of its own. Without tmux on the
//! machine there is nothing to test.

use std::path::Path;
use std::process::Command;

struct Server<'a>(&'a Path);

impl Server<'_> {
    fn command(&self, program: &str, args: &[&str]) -> Command {
        let mut cmd = Command::new(program);
        cmd.args(args)
            .env("HOME", self.0)
            .env("TMUX_TMPDIR", self.0)
            .env("SHELL", "/bin/sh")
            .env_remove("TMUX")
            .env_remove("TMUX_PANE");
        cmd
    }

    fn tmux(&self, args: &[&str]) -> String {
        let args = [&["-f", "/dev/null"], args].concat();
        let out = self.command("tmux", &args).output().unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    fn mtm(&self, args: &[&str]) -> bool {
        let mtm = env!("CARGO_BIN_EXE_mtm");
        self.command(mtm, args).status().unwrap().success()
    }
}

impl Drop for Server<'_> {
    fn drop(&mut self) {
        let _ = self.command("tmux", &["kill-server"]).output();
    }
}

#[test]
fn layouts_open_in_the_right_session_and_leave_the_name_to_tmux() {
    if !margo_fs::path::on_path("tmux") {
        eprintln!("skipped: no tmux here");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let server = Server(dir.path());
    let size = ["-x", "200", "-y", "60"];
    for name in ["Work", "Work 2 󰣇"] {
        server.tmux(&[&["new-session", "-d", "-s", name], &size[..]].concat());
    }
    let windows = |name: &str| {
        let format = "#{window_panes} #{automatic-rename}";
        server.tmux(&["list-windows", "-t", &format!("={name}"), "-F", format])
    };

    for number in ["1", "2", "3", "4", "5"] {
        assert!(server.mtm(&["session", "layout", "Work 2 󰣇", number]));
    }
    assert_eq!(windows("Work 2 󰣇"), "1 1\n1 1\n2 1\n3 1\n4 1\n5 1");
    assert_eq!(windows("Work"), "1 1");

    // From a key binding: no pane, only the session tmux names in $TMUX.
    let bound = format!("'{}' session layout 3", env!("CARGO_BIN_EXE_mtm"));
    server.tmux(&["run-shell", "-t", "=Work:", &bound]);
    assert_eq!(windows("Work"), "1 1\n3 1");

    assert!(!server.mtm(&["session", "layout", "Work", "6"]));
    assert!(!server.mtm(&["session", "layout", "Wor", "1"]));
    assert!(
        !server.mtm(&["session", "layout", "1"]),
        "no session around"
    );
    assert!(!server.mtm(&["session", "kill", "Wor"]));
    assert_eq!(server.tmux(&["list-sessions"]).lines().count(), 2);
}
