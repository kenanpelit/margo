//! `mvpn status | head`: a reader that leaves early is not an error.

use margo_fs::test_program::into_closed_pipe;
use std::process::Command;

#[test]
fn a_reader_that_leaves_ends_it_quietly() {
    let quiet = (Some(margo_fs::pipe::EXIT_CODE), String::new());
    // No `mullvad` on this PATH: the status is that there is none.
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_mvpn"));
    cmd.arg("status").env("PATH", "/nonexistent");
    assert_eq!(into_closed_pipe(&mut cmd).unwrap(), quiet);
}
