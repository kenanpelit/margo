//! `mctl actions | head`: a reader that leaves early is not an error.

use margo_fs::test_program::into_closed_pipe;
use std::process::Command;

#[test]
fn a_reader_that_leaves_ends_it_quietly() {
    let quiet = (Some(margo_fs::pipe::EXIT_CODE), String::new());
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config.conf");
    std::fs::write(&config, "windowrule = isfloating:1,appid:^mpv$\n").unwrap();
    let config = config.to_str().unwrap();
    for args in [
        &["actions"][..],
        &["actions", "--names"][..],
        &["completions", "zsh"][..],
        &["rules", "--config", config, "--appid", "mpv"][..],
    ] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_mctl"));
        assert_eq!(into_closed_pipe(cmd.args(args)).unwrap(), quiet, "{args:?}");
    }
}
