//! For tests only: a fake program to run.

use std::io::{self, Write as _};
use std::path::Path;
use std::process::{Command, Stdio};

/// Write the shell script `script` to `path` and make it executable.
///
/// A child process writes it. If the test did, another test thread could fork
/// while the file is open; that child keeps it open for writing until it execs,
/// and running the script meanwhile fails with ETXTBSY ("Text file busy").
pub fn write(path: &Path, script: &str) -> io::Result<()> {
    let mut child = Command::new("/bin/sh")
        .args(["-c", "cat >\"$1\" && chmod 755 \"$1\"", "sh"])
        .arg(path)
        .stdin(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(script.as_bytes())?;
    }
    if child.wait()?.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("can't write {}", path.display())))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_runs_while_other_threads_fork() {
        let dir = tempfile::tempdir().unwrap();
        std::thread::scope(|scope| {
            for thread in 0..8 {
                let dir = dir.path();
                scope.spawn(move || {
                    for i in 0..20 {
                        let path = dir.join(format!("{thread}-{i}"));
                        super::write(&path, "#!/bin/sh\necho hi\n").unwrap();
                        let out = std::process::Command::new(&path).output().unwrap();
                        assert_eq!(out.stdout, b"hi\n");
                    }
                });
            }
        });
    }
}
