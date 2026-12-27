//! Run something on the main thread.
//!
//! The effects that paint the shell read the stores on the main thread, and a
//! store is read with `try_read`: while another thread holds it for a write,
//! `.get()` panics ("already been disposed") and that effect is gone for the
//! session, and a write that meets a reader is dropped without a word. So the
//! config and style stores are only written, and compared, on the main thread;
//! a watcher thread sends its work here.

/// Run `f` on the thread that owns the default main context, soon. Without a
/// running main loop (a test) it runs right here.
pub fn run<F: FnOnce() + Send + 'static>(f: F) {
    glib::MainContext::default().invoke(f);
}
