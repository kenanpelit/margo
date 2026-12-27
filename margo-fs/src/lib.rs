//! std-only file helpers shared by margo's tools and mshell.
//!
//! * [`atomic_write`] — symlink-preserving, fsynced tmp + rename.
//! * [`path`] — `$PATH` lookup ("is this tool installed?") without `which`.
//! * [`pipe`] — end quietly when the reader of the output has left.
//! * [`side_file`] — load/save for small side files that never replaces a
//!   file that does not parse.
//! * [`xdg`] — XDG base dirs, one rule for margo and mshell.

pub mod atomic_write;
pub mod path;
pub mod pipe;
pub mod side_file;
#[doc(hidden)]
pub mod test_program;
pub mod xdg;
