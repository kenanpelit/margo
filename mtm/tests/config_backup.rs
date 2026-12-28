//! `mtm config backup` / `restore` with a `~/.config/tmux` that is a link, as
//! dotfiles managers make it.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn mtm(home: &Path, args: &[&str], answer: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mtm"))
        .args(args)
        .env("HOME", home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    // Backup asks nothing and may be gone already.
    let _ = stdin.write_all(answer.as_bytes());
    drop(stdin);
    child.wait_with_output().unwrap()
}

fn backups(home: &Path) -> usize {
    let is_backup = |name: &str| name.starts_with("tmux_backup_");
    fs::read_dir(home)
        .unwrap()
        .flatten()
        .filter(|e| is_backup(&e.file_name().to_string_lossy()))
        .count()
}

#[test]
fn a_linked_config_comes_back_through_the_link() {
    let dir = tempfile::tempdir().unwrap();
    let (home, dotfiles) = (dir.path().join("home"), dir.path().join("dotfiles"));
    fs::create_dir_all(home.join(".config")).unwrap();
    fs::create_dir_all(dotfiles.join("plugins/anka/target")).unwrap();
    fs::write(dotfiles.join("tmux.conf"), "set -g mouse on\n").unwrap();
    fs::write(dotfiles.join("plugins/anka/target/big"), "build").unwrap();
    std::os::unix::fs::symlink(&dotfiles, home.join(".config/tmux")).unwrap();

    let made = mtm(&home, &["config", "backup"], "");
    assert!(made.status.success(), "{made:?}");
    assert_eq!(backups(&home), 1);

    fs::write(dotfiles.join("tmux.conf"), "broken").unwrap();
    fs::remove_dir_all(dotfiles.join("plugins")).unwrap();
    let restored = mtm(&home, &["config", "restore"], "y\n");
    assert!(restored.status.success(), "{restored:?}");

    let conf = fs::read_to_string(dotfiles.join("tmux.conf")).unwrap();
    assert_eq!(conf, "set -g mouse on\n");
    assert!(home.join(".config/tmux").is_symlink());
    assert!(dotfiles.join("plugins/anka").is_dir());
    assert!(!dotfiles.join("plugins/anka/target").exists());
}

#[test]
fn without_a_config_there_is_no_empty_backup() {
    let home = tempfile::tempdir().unwrap();
    let made = mtm(home.path(), &["config", "backup"], "");
    assert!(!made.status.success());
    assert_eq!(backups(home.path()), 0);
}
