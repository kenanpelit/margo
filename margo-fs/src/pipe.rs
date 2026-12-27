//! What a command-line tool does when the reader of its output has left.
//!
//! In `mctl outputs | head -1`, `head` closes the pipe once it has its line.
//! Rust ignores SIGPIPE, so the next `println!` panics: a stray report on the
//! terminal and exit code 101. Restoring SIGPIPE would also kill the tool when
//! a socket or a child process it writes to goes away, which it must handle
//! itself, so only the panic of the print macros is dealt with here.

use std::any::Any;
use std::panic::{self, AssertUnwindSafe};

/// Exit code of a tool whose reader left: 128 + SIGPIPE, as `ls | head` has it.
pub const EXIT_CODE: i32 = 141;

/// Run `main`. If printing fails because stdout or stderr has no reader any
/// more, unwind as before (destructors run) but end with [`EXIT_CODE`] and
/// without a panic report. Every other panic stays what it was.
///
/// Print with `print!`/`println!`: an error of `writeln!(stdout, …)` is
/// returned to the caller and does not come by here.
pub fn run<T>(main: impl FnOnce() -> T) -> T {
    let report = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        if !is_closed_pipe(info.payload()) {
            report(info);
        }
    }));
    match panic::catch_unwind(AssertUnwindSafe(main)) {
        Ok(value) => value,
        Err(payload) if is_closed_pipe(&*payload) => std::process::exit(EXIT_CODE),
        Err(payload) => panic::resume_unwind(payload),
    }
}

/// Is this the panic of `println!`/`eprintln!` on a closed pipe? They have no
/// type for it, only the text; tests/pipe.rs notices when std changes it.
fn is_closed_pipe(payload: &(dyn Any + Send)) -> bool {
    payload.downcast_ref::<String>().is_some_and(|message| {
        message.starts_with("failed printing to std") && message.ends_with("(os error 32)")
    })
}
