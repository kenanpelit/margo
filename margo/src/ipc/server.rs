//! Socket server: accept connections, frame requests, dispatch them.

use crate::state::MargoState;
use calloop::generic::Generic;
use calloop::{Interest, LoopHandle, Mode, PostAction, RegistrationToken};
use margo_config::Arg;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};

/// Cap on a single connection's pending outbound bytes. A `watch`
/// subscriber that falls this far behind (its kernel send buffer is full
/// *and* we've queued this much on top) is cut loose rather than letting
/// margo's memory grow without bound — it reconnects and re-syncs from a
/// fresh snapshot. 4 MiB is hundreds of state frames.
const IPC_OUT_CAP: usize = 4 * 1024 * 1024;

/// Cap on a single connection's pending *inbound* bytes. Requests are a
/// `\n`-terminated line protocol; a well-formed request is a few hundred
/// bytes at most. A client that streams bytes without ever sending a
/// newline would grow the inbound buffer without bound — the mirror image
/// of the outbound `IPC_OUT_CAP` gap. 1 MiB is far above any legitimate
/// request; a connection whose un-framed buffer passes it is dropped.
const IPC_IN_CAP: usize = 1024 * 1024;

/// Cap on total simultaneous IPC connections. Every real client (mctl,
/// mshellctl, mshell-margo-client, an admin script) closes promptly, so
/// legitimate use never comes close — this only stops the same local
/// user's own runaway/malicious process from opening connections in a
/// loop and never sending data, which would otherwise grow
/// `ipc.conns` plus one calloop registration per connection without
/// bound (the accept-side mirror of `watch`'s existing
/// `MAX_WATCHES_TOTAL`).
const MAX_IPC_CONNECTIONS: usize = 256;

/// Cap on requests handled per readable wakeup of one connection. A client
/// that writes thousands of requests at once would otherwise keep margo in
/// one callback (no input, no frames) until every one was answered. The
/// rest are continued from an idle callback on the next loop turn.
pub const MAX_LINES_PER_WAKEUP: usize = 64;

/// Result of trying to drain a connection's outbound buffer.
#[derive(Debug, PartialEq, Eq)]
pub enum DrainState {
    /// Everything queued was written.
    Drained,
    /// The socket's send buffer is full; some bytes remain queued.
    Blocked,
    /// The peer closed or the write errored — drop the connection.
    Closed,
}

/// IPC socket server state on `MargoState` (`state.ipc`): the live
/// connections and the `watch` subscriptions fanned out over them.
#[derive(Default)]
pub struct IpcServer {
    /// Active IPC socket connections, keyed by a monotonic token.
    pub conns: std::collections::HashMap<u32, IpcConn>,
    /// Next IPC connection token.
    pub next_token: u32,
    /// `watch`-mode IPC subscriptions, fanned out on each dirty flush.
    pub watches: crate::ipc::watch::WatchRegistry,
    /// Keys that are down and watched (`watch hold-key`).
    pub held: Vec<crate::ipc::hold_key::Held>,
    /// When the last `watch` fan-out ran (the push rate cap).
    pub last_push: Option<std::time::Instant>,
    /// A timer will run the rate-capped flush held back by `last_push`.
    pub push_timer_armed: bool,
}

/// Per-connection framing state.
pub struct IpcConn {
    pub stream: UnixStream,
    /// Inbound byte buffer; complete `\n`-terminated lines are popped off.
    pub buf: Vec<u8>,
    /// Outbound byte buffer for frames the socket couldn't take yet
    /// (slow reader). Drained opportunistically + via a WRITE source.
    pub out_buf: Vec<u8>,
    /// calloop token of the WRITE-interest source, present only while
    /// `out_buf` is non-empty (armed on a blocked write, removed once
    /// drained). Keeps level-triggered WRITE from spinning when idle.
    pub write_token: Option<RegistrationToken>,
    /// True once this connection issued a `watch` (stays open, receives
    /// pushed frames).
    pub watching: bool,
    /// An idle callback is queued to work off this connection's request
    /// backlog (see [`MAX_LINES_PER_WAKEUP`]).
    pub resume_scheduled: bool,
}

/// Pop the next complete `\n`-terminated line off `buf` (draining the
/// consumed bytes), trimmed of surrounding whitespace (incl. a trailing
/// `\r`). Returns `None` when no full line is buffered yet, leaving the
/// partial bytes in place for the next read.
pub fn pop_line(buf: &mut Vec<u8>) -> Option<String> {
    let pos = buf.iter().position(|&b| b == b'\n')?;
    let raw: Vec<u8> = buf.drain(..=pos).collect();
    Some(
        String::from_utf8_lossy(&raw[..raw.len() - 1])
            .trim()
            .to_string(),
    )
}

/// Write as much of `buf` as a non-blocking socket will accept, draining
/// the written prefix in place. Never blocks.
pub fn drain_to(mut stream: &UnixStream, buf: &mut Vec<u8>) -> DrainState {
    while !buf.is_empty() {
        match stream.write(buf) {
            Ok(0) => return DrainState::Closed,
            Ok(n) => {
                buf.drain(..n);
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => return DrainState::Blocked,
            Err(_) => return DrainState::Closed,
        }
    }
    DrainState::Drained
}

/// How one turn of the accept loop ended.
#[derive(Debug)]
pub enum AcceptOutcome {
    /// The backlog is empty (`WouldBlock`); wait for the next readable.
    Drained,
    /// Accepting can't make progress right now (out of file descriptors —
    /// `EMFILE` / `ENFILE` — or kernel memory, or an unexpected listener
    /// error): the pending connection stays queued, so the level-triggered
    /// source would fire again at once and spin a core. Pause it.
    Backoff(std::io::Error),
}

/// How long the accept source stays paused after [`AcceptOutcome::Backoff`].
const ACCEPT_BACKOFF: std::time::Duration = std::time::Duration::from_millis(100);

/// Accept every queued connection, handing each to `on_stream`. A
/// connection that died in the backlog (`ECONNABORTED`, `EPROTO`) or a
/// signal (`EINTR`) is skipped; any other error stops the turn as
/// [`AcceptOutcome::Backoff`].
pub fn accept_pending<T>(
    mut accept: impl FnMut() -> std::io::Result<T>,
    mut on_stream: impl FnMut(T),
) -> AcceptOutcome {
    loop {
        match accept() {
            Ok(stream) => on_stream(stream),
            Err(e) if e.kind() == ErrorKind::WouldBlock => return AcceptOutcome::Drained,
            Err(e)
                if matches!(
                    e.kind(),
                    ErrorKind::Interrupted | ErrorKind::ConnectionAborted
                ) || e.raw_os_error() == Some(libc::EPROTO) => {}
            Err(e) => return AcceptOutcome::Backoff(e),
        }
    }
}

/// Bind the socket and register the accept source on the loop. Best-effort:
/// a bind failure is logged but never fatal.
pub fn insert_ipc_source(handle: &LoopHandle<'static, MargoState>) {
    let path = super::socket_path();
    let listener = match bind_listener(&path) {
        Ok(l) => l,
        Err(e) => {
            tracing::error!(?path, error = %e, "ipc: bind failed");
            return;
        }
    };
    if let Err(e) = listener.set_nonblocking(true) {
        tracing::warn!(error = %e, "ipc: set_nonblocking");
    }
    let source = Generic::new(listener, Interest::READ, Mode::Level);
    // Our own token, for the backoff timer to re-enable the source.
    let token: std::rc::Rc<std::cell::Cell<Option<RegistrationToken>>> = Default::default();
    let timer_token = std::rc::Rc::clone(&token);
    let loop_handle = handle.clone();
    // Logged once per out-of-fds episode, not on every retry.
    let mut backing_off = false;
    let res = handle.insert_source(source, move |_, listener, state: &mut MargoState| {
        let outcome = accept_pending(
            || listener.accept().map(|(stream, _)| stream),
            |stream| state.ipc_accept(stream),
        );
        let AcceptOutcome::Backoff(e) = outcome else {
            if std::mem::take(&mut backing_off) {
                tracing::info!("ipc: accepting connections again");
            }
            return Ok(PostAction::Continue);
        };
        if !std::mem::replace(&mut backing_off, true) {
            tracing::warn!(
                error = %e,
                "ipc: accept failing, pausing the listener (retry every {ACCEPT_BACKOFF:?})"
            );
        }
        let Some(token) = timer_token.get() else {
            return Ok(PostAction::Continue);
        };
        let reenable = loop_handle.clone();
        let timer = calloop::timer::Timer::from_duration(ACCEPT_BACKOFF);
        if let Err(e) = loop_handle.insert_source(timer, move |_, _, _| {
            if let Err(e) = reenable.enable(&token) {
                tracing::error!(error = %e, "ipc: re-enable accept source");
            }
            calloop::timer::TimeoutAction::Drop
        }) {
            // No timer, no way back from Disable: keep the source live.
            tracing::error!(error = %e, "ipc: insert accept backoff timer");
            return Ok(PostAction::Continue);
        }
        Ok(PostAction::Disable)
    });
    match res {
        Ok(t) => {
            token.set(Some(t));
            tracing::info!(?path, "ipc: listening");
        }
        Err(e) => tracing::error!(error = %e, "ipc: insert accept source"),
    }
}

/// Bind the IPC listener at `path`, owner-only.
///
/// `dispatch spawn` runs arbitrary shell commands, so the socket must not
/// be reachable by other local users. A missing parent directory is
/// created 0700 (an existing one is left alone: `MARGO_SOCKET` may point
/// into a shared directory). The socket is bound under umask 077, so it
/// is 0600 from the moment it exists rather than world-connectable until
/// a later chmod.
///
/// A stale socket file (nobody accepting) is replaced. A *live* one —
/// another margo session — is never removed: that would cut every client
/// of the running session off its compositor. `export_socket_env` already
/// steers this margo to a free path in that case; this is the last guard.
pub fn bind_listener(path: &std::path::Path) -> std::io::Result<UnixListener> {
    if let Some(dir) = path.parent()
        && !dir.as_os_str().is_empty()
        && !dir.exists()
    {
        use std::os::unix::fs::DirBuilderExt;
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
    }
    if super::socket_is_live(path) {
        return Err(std::io::Error::new(
            ErrorKind::AddrInUse,
            "another margo is serving this socket",
        ));
    }
    let _ = std::fs::remove_file(path);
    // SAFETY: umask() has no preconditions and cannot fail. It is
    // process-wide; the window is one bind() call at startup, and a
    // tighter mask in that window only makes other files more private.
    let old_mask = unsafe { libc::umask(0o077) };
    let res = UnixListener::bind(path);
    // SAFETY: as above, restoring the previous mask.
    unsafe { libc::umask(old_mask) };
    let listener = res?;
    {
        // Defence in depth on top of the umask.
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(listener)
}

/// Actions whose trailing tokens are one free-text payload — a shell
/// command line, a rhai script/path — that must survive the line
/// protocol's whitespace split intact (`spawn kitty -e htop`). Every
/// other action takes positional slots, exactly like a config bind's
/// comma-separated fields.
const FREE_TEXT_TAIL_ACTIONS: &[&str] = &[
    "spawn",
    "run_script",
    "run-script",
    "rhai-eval",
    // Theme names can contain spaces ("Rosé Pine Moon") — the whole
    // tail is the one name.
    "theme",
    "set_theme",
    // `global_shortcuts_bind`'s own arg is `<session> <id>:<TRIG>,…` —
    // ONE string that its handler re-splits itself (global_shortcuts.rs).
    // Without this, the "everything else" branch below split it into
    // `arg.v`/`arg.v2` instead, but the dispatch table only forwards
    // `arg.v` (the session) to the handler — the shortcut list was
    // silently dropped, so `dispatch global_shortcuts_bind <session>
    // <entries>` (what margo-portal actually sends) always registered
    // an empty shortcut set and the portal's GlobalShortcuts backend
    // never fired anything.
    "global_shortcuts_bind",
    // `wallpaper_* <outputs> [key=value…] <path>`: parsed by
    // `wallpaper::runtime`, the path may contain spaces.
    "wallpaper_set",
    "wallpaper_update",
    "wallpaper_clear",
];

/// Map dispatch args onto margo's `Arg`, keyed off the action so the
/// same command from a `bind =` line and from `mctl dispatch` builds
/// the same `Arg`:
///
/// * **Numeric-first** (`view 4`, `settagset 256 1`, `twilight_preview
///   4000 80`): slots 1-3 parse as numbers (`i` / `i2` / `f`), slots
///   4-5 are strings (`v` / `v2`) — the dwl-ipc slot layout.
/// * **Free-text tail** ([`FREE_TEXT_TAIL_ACTIONS`]): the whole
///   remainder is rejoined into `v`.
/// * **Everything else** (`dpms off eDP-1`, `mru_next workspace appid`,
///   `set_proportion 0.5`): one token per positional string slot
///   (`v` / `v2`); a leading decimal also lands in `f`. Before this,
///   the non-numeric branch rejoined *every* token into `v`, so
///   `dpms off eDP-1` became `v = "off eDP-1"` — the mode unmatched
///   (silent toggle) and the output lost.
///
/// A tag switch's `no_animation` flag (`view 4 no_animation`,
/// `viewtoleft --no-animation`) is stripped first and sets
/// [`Arg::skip_animation`], the same way the `bind` parser does.
pub fn args_to_dispatch_arg(action: &str, args: &[String]) -> Arg {
    let mut args = args.to_vec();
    let skip_animation = margo_config::actions::take_skip_animation_flag(action, &mut args);
    Arg {
        skip_animation,
        ..slot_dispatch_args(action, &args)
    }
}

fn slot_dispatch_args(action: &str, args: &[String]) -> Arg {
    let mut arg = Arg::default();

    if args.first().is_some_and(|s| s.parse::<i64>().is_ok()) {
        if let Some(a) = args.first().and_then(|s| parse_saturating_i32(s)) {
            arg.i = a;
        }
        if let Some(a) = args.get(1).and_then(|s| parse_saturating_i32(s)) {
            arg.i2 = a;
        }
        if let Some(a) = args.get(2).and_then(|s| parse_finite_f32(s)) {
            arg.f = a;
        }
        if let Some(s) = args.get(3) {
            arg.v = Some(s.clone());
        }
        if let Some(s) = args.get(4) {
            arg.v2 = Some(s.clone());
        }
        return arg;
    }

    if args.is_empty() {
        return arg;
    }

    if FREE_TEXT_TAIL_ACTIONS.contains(&action) {
        arg.v = Some(args.join(" "));
        return arg;
    }

    arg.v = args.first().cloned();
    arg.v2 = args.get(1).cloned();
    if let Some(x) = args.first().and_then(|s| parse_finite_f32(s)) {
        arg.f = x;
    }
    arg
}

/// An integer argument, saturated into i32 instead of dropped or wrapped:
/// every handler bounds its own range, but must never see a wrapped sign.
fn parse_saturating_i32(s: &str) -> Option<i32> {
    let v = s.parse::<i64>().ok()?;
    Some(v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32)
}

/// A float argument, or `None` for NaN / ±inf (`"nan".parse::<f32>()` is
/// Ok, and NaN passes straight through `f32::clamp` into the layouts).
fn parse_finite_f32(s: &str) -> Option<f32> {
    s.parse::<f32>().ok().filter(|f| f.is_finite())
}

impl MargoState {
    /// Register a freshly-accepted connection: stash it under a new
    /// token and add a calloop READ source that drains complete lines.
    pub fn ipc_accept(&mut self, stream: UnixStream) {
        if self.ipc.conns.len() >= MAX_IPC_CONNECTIONS {
            tracing::warn!(
                limit = MAX_IPC_CONNECTIONS,
                "ipc: too many simultaneous connections, refusing new one"
            );
            // Dropping `stream` closes it — the client sees a clean
            // disconnect rather than a wedged/silent accept.
            return;
        }
        if let Err(e) = stream.set_nonblocking(true) {
            tracing::warn!(error = %e, "ipc: client set_nonblocking");
        }
        let token = self.ipc.next_token;
        self.ipc.next_token = self.ipc.next_token.wrapping_add(1);
        let read_fd = match stream.try_clone() {
            Ok(fd) => fd,
            Err(e) => {
                tracing::warn!(error = %e, "ipc: clone fd");
                return;
            }
        };
        self.ipc.conns.insert(
            token,
            IpcConn {
                stream,
                buf: Vec::new(),
                out_buf: Vec::new(),
                write_token: None,
                watching: false,
                resume_scheduled: false,
            },
        );
        let source = Generic::new(read_fd, Interest::READ, Mode::Level);
        let res = self
            .loop_handle
            .insert_source(source, move |_, fd, state: &mut MargoState| {
                // calloop hands a `&mut NoIoDrop<UnixStream>` (Deref only,
                // no DerefMut). `UnixStream` implements `Read for
                // &UnixStream`, so read through the shared reference.
                Ok(state.ipc_readable(token, fd))
            });
        if let Err(e) = res {
            tracing::warn!(error = %e, "ipc: insert client source");
            self.ipc_drop_conn(token);
        }
    }

    /// Drain readable bytes for one connection, handling each complete
    /// `\n`-terminated request line.
    #[cfg(test)]
    pub fn ipc_readable_for_test(&mut self, token: u32) -> PostAction {
        let Some(fd) = self
            .ipc
            .conns
            .get(&token)
            .and_then(|c| c.stream.try_clone().ok())
        else {
            return PostAction::Remove;
        };
        self.ipc_readable(token, &fd)
    }

    /// Drain readable bytes for one connection, handling each complete
    /// `\n`-terminated request line.
    fn ipc_readable(&mut self, token: u32, fd: &UnixStream) -> PostAction {
        match self.ipc.conns.get(&token) {
            // Dropped elsewhere (`ipc_drop_conn` shut the socket down, which
            // is what woke us): retire this source.
            None => return PostAction::Remove,
            // A backlog from an earlier wakeup is still being worked off by
            // the idle continuation. Don't read more until it's done; the
            // kernel buffer pushes back on the client meanwhile.
            Some(c) if c.resume_scheduled => return PostAction::Continue,
            Some(_) => {}
        }
        let mut budget = MAX_LINES_PER_WAKEUP;
        let mut chunk = [0u8; 4096];
        // `impl Read for &UnixStream` — read through a shared ref.
        let mut reader: &UnixStream = fd;
        loop {
            match reader.read(&mut chunk) {
                Ok(0) => {
                    self.ipc_drop_conn(token);
                    return PostAction::Remove;
                }
                Ok(n) => {
                    if let Some(c) = self.ipc.conns.get_mut(&token) {
                        c.buf.extend_from_slice(&chunk[..n]);
                        // Guard against an un-framed flood: `ipc_process_lines`
                        // below drains complete lines (and reading stops while
                        // a backlog of them is queued), so `buf` only grows
                        // past the cap when the client streams without a
                        // newline — drop it instead of growing without bound.
                        if c.buf.len() > IPC_IN_CAP {
                            tracing::warn!(
                                token,
                                len = c.buf.len(),
                                "ipc: inbound buffer over cap; dropping connection"
                            );
                            self.ipc_drop_conn(token);
                            return PostAction::Remove;
                        }
                    }
                    if self.ipc_process_lines(token, &mut budget) {
                        self.ipc_schedule_resume(token);
                        return PostAction::Continue;
                    }
                    if budget == 0 {
                        // Level-triggered: any unread data wakes us again.
                        return PostAction::Continue;
                    }
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => return PostAction::Continue,
                Err(_) => {
                    self.ipc_drop_conn(token);
                    return PostAction::Remove;
                }
            }
        }
    }

    /// Handle complete request lines from `token`'s buffer until `budget`
    /// runs out. Returns `true` when complete lines are still queued.
    fn ipc_process_lines(&mut self, token: u32, budget: &mut usize) -> bool {
        loop {
            let line = {
                let Some(c) = self.ipc.conns.get_mut(&token) else {
                    return false;
                };
                if *budget == 0 {
                    return c.buf.contains(&b'\n');
                }
                match pop_line(&mut c.buf) {
                    Some(l) => l,
                    None => return false,
                }
            };
            if line.is_empty() {
                continue;
            }
            *budget -= 1;
            self.ipc_handle_request(token, &line);
        }
    }

    /// Continue a connection's request backlog on the next loop turn.
    fn ipc_schedule_resume(&mut self, token: u32) {
        let Some(c) = self.ipc.conns.get_mut(&token) else {
            return;
        };
        if c.resume_scheduled {
            return;
        }
        c.resume_scheduled = true;
        self.loop_handle.insert_idle(move |state: &mut MargoState| {
            let Some(c) = state.ipc.conns.get_mut(&token) else {
                return;
            };
            c.resume_scheduled = false;
            let mut budget = MAX_LINES_PER_WAKEUP;
            if state.ipc_process_lines(token, &mut budget) {
                state.ipc_schedule_resume(token);
            }
        });
    }

    fn ipc_handle_request(&mut self, token: u32, line: &str) {
        use super::protocol::{Verb, parse_request};
        let req = match parse_request(line) {
            Ok(r) => r,
            Err(e) => return self.ipc_send(token, &serde_json::json!({ "error": e })),
        };
        match req.verb {
            Verb::Get => {
                let payload = self.ipc_topic(&req.head, &req.args);
                self.ipc_send(token, &payload);
            }
            Verb::Dispatch => {
                let arg = args_to_dispatch_arg(&req.head, &req.args);
                let reply = match crate::dispatch::dispatch_action(self, &req.head, &arg) {
                    crate::dispatch::DispatchOutcome::Handled => {
                        serde_json::json!({ "ok": true })
                    }
                    crate::dispatch::DispatchOutcome::Unknown => serde_json::json!({
                        "ok": false,
                        "error": format!("unknown action: {}", req.head),
                    }),
                    crate::dispatch::DispatchOutcome::Failed(error) => {
                        serde_json::json!({ "ok": false, "error": error })
                    }
                };
                self.ipc_send(token, &reply);
            }
            Verb::Watch => {
                // Reject unknown topics up front: registered, they would
                // push an error frame on every state change.
                if !super::topics::is_known_topic(&req.head) {
                    let err = format!("unknown topic: {}", req.head);
                    return self.ipc_send(token, &serde_json::json!({ "error": err }));
                }
                if let Some(c) = self.ipc.conns.get_mut(&token) {
                    c.watching = true;
                }
                self.ipc
                    .watches
                    .add(token, req.head.clone(), req.args.clone());
                let payload = self.ipc_topic(&req.head, &req.args);
                self.ipc_send(token, &payload);
            }
        }
    }

    /// Queue a single JSON frame (newline-terminated) for a connection
    /// and try to flush it immediately. Never blocks the event loop: a
    /// frame the socket can't take right now stays buffered and is
    /// retried via a WRITE source. A connection whose backlog exceeds
    /// [`IPC_OUT_CAP`] is dropped (slow consumer → reconnect + re-sync).
    pub fn ipc_send(&mut self, token: u32, value: &serde_json::Value) {
        let mut line = value.to_string();
        line.push('\n');
        self.ipc_send_line(token, &line);
    }

    /// Queue an already-serialized, newline-terminated frame. Lets the
    /// `watch` fan-out serialize one byte-identical `state` document once
    /// and reuse it across every subscriber instead of re-`to_string`-ing
    /// per connection. Same backpressure/slow-consumer policy as
    /// [`Self::ipc_send`].
    pub fn ipc_send_line(&mut self, token: u32, line: &str) {
        let over_cap = {
            let Some(c) = self.ipc.conns.get_mut(&token) else {
                return;
            };
            if c.out_buf.len().saturating_add(line.len()) > IPC_OUT_CAP {
                true
            } else {
                c.out_buf.extend_from_slice(line.as_bytes());
                false
            }
        };
        if over_cap {
            tracing::warn!(
                token,
                "ipc: outbound backlog over cap, dropping slow client"
            );
            self.ipc_drop_conn(token);
            return;
        }
        self.ipc_flush_out(token);
    }

    /// Drain a connection's outbound buffer as far as the socket allows,
    /// then (dis)arm the WRITE source to match what's left. Called from
    /// the request/push path (never from inside the WRITE source — see
    /// [`Self::ipc_flush_out_from_write_source`]).
    fn ipc_flush_out(&mut self, token: u32) {
        let state = {
            let Some(c) = self.ipc.conns.get_mut(&token) else {
                return;
            };
            drain_to(&c.stream, &mut c.out_buf)
        };
        match state {
            DrainState::Closed => self.ipc_drop_conn(token),
            DrainState::Drained => self.ipc_disarm_write(token),
            DrainState::Blocked => self.ipc_arm_write(token),
        }
    }

    /// Flush variant invoked *by* the connection's WRITE source. Returns
    /// the `PostAction` for that source so calloop removes it on drain —
    /// we must not `remove()` it from under ourselves here.
    fn ipc_flush_out_from_write_source(&mut self, token: u32) -> PostAction {
        let state = match self.ipc.conns.get_mut(&token) {
            Some(c) => drain_to(&c.stream, &mut c.out_buf),
            None => return PostAction::Remove,
        };
        match state {
            DrainState::Blocked => PostAction::Continue,
            DrainState::Drained => {
                if let Some(c) = self.ipc.conns.get_mut(&token) {
                    c.write_token = None;
                }
                PostAction::Remove
            }
            DrainState::Closed => {
                // Forget the token first so `ipc_drop_conn` doesn't try to
                // remove this still-running source; calloop removes it via
                // the returned `Remove`.
                if let Some(c) = self.ipc.conns.get_mut(&token) {
                    c.write_token = None;
                }
                self.ipc_drop_conn(token);
                PostAction::Remove
            }
        }
    }

    /// Register a level-triggered WRITE source for a backed-up connection
    /// (idempotent). Uses a cloned fd so it coexists with the READ source
    /// in the same epoll instance.
    fn ipc_arm_write(&mut self, token: u32) {
        let already = self
            .ipc
            .conns
            .get(&token)
            .map(|c| c.write_token.is_some())
            .unwrap_or(true);
        if already {
            return;
        }
        let fd = match self
            .ipc
            .conns
            .get(&token)
            .and_then(|c| c.stream.try_clone().ok())
        {
            Some(fd) => fd,
            None => {
                self.ipc_drop_conn(token);
                return;
            }
        };
        let source = Generic::new(fd, Interest::WRITE, Mode::Level);
        let res = self
            .loop_handle
            .insert_source(source, move |_, _fd, state: &mut MargoState| {
                Ok(state.ipc_flush_out_from_write_source(token))
            });
        match res {
            Ok(rtoken) => {
                if let Some(c) = self.ipc.conns.get_mut(&token) {
                    c.write_token = Some(rtoken);
                }
            }
            Err(e) => {
                tracing::warn!(error = %e, "ipc: arm write source");
                self.ipc_drop_conn(token);
            }
        }
    }

    /// Remove a connection's WRITE source once its backlog has drained.
    fn ipc_disarm_write(&mut self, token: u32) {
        let rt = self
            .ipc
            .conns
            .get_mut(&token)
            .and_then(|c| c.write_token.take());
        if let Some(rt) = rt {
            self.loop_handle.remove(rt);
        }
    }

    /// Forget a connection and close it. The READ source holds its own
    /// clone of the fd and can't be removed from inside its own callback
    /// (most drops happen there), so the socket is shut down instead: the
    /// peer sees EOF right away (a slow watcher cut loose reconnects and
    /// re-syncs), and the READ source wakes, finds the entry gone and
    /// retires itself, closing the last fd.
    pub fn ipc_drop_conn(&mut self, token: u32) {
        if let Some(c) = self.ipc.conns.remove(&token) {
            let _ = c.stream.shutdown(std::net::Shutdown::Both);
            if let Some(rt) = c.write_token {
                self.loop_handle.remove(rt);
            }
        }
        self.ipc.watches.remove_conn(token);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AcceptOutcome, DrainState, accept_pending, args_to_dispatch_arg, drain_to, pop_line,
    };
    use std::io::Read;
    use std::os::unix::net::UnixStream;

    fn args(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|s| s.to_string()).collect()
    }

    // ── accept loop ────────────────────────────────────────

    /// Feed `accept_pending` a scripted sequence of accept() results.
    fn run_accepts(script: Vec<std::io::Result<u32>>) -> (AcceptOutcome, Vec<u32>, usize) {
        let mut script = script.into_iter();
        let mut calls = 0;
        let mut got = Vec::new();
        let outcome = accept_pending(
            || {
                calls += 1;
                script
                    .next()
                    .unwrap_or_else(|| Err(std::io::ErrorKind::WouldBlock.into()))
            },
            |s| got.push(s),
        );
        (outcome, got, calls)
    }

    fn os_err(code: i32) -> std::io::Result<u32> {
        Err(std::io::Error::from_raw_os_error(code))
    }

    #[test]
    fn accept_drains_the_backlog_until_would_block() {
        let (outcome, got, _) = run_accepts(vec![Ok(1), Ok(2)]);
        assert!(matches!(outcome, AcceptOutcome::Drained));
        assert_eq!(got, vec![1, 2]);
    }

    #[test]
    fn accept_out_of_fds_backs_off_instead_of_spinning() {
        // With the fd table full the connection stays in the backlog and a
        // level-triggered source fires again immediately: the loop must
        // report it so the source is paused, not just `break`.
        for code in [libc::EMFILE, libc::ENFILE, libc::ENOBUFS, libc::ENOMEM] {
            let (outcome, got, _) = run_accepts(vec![Ok(1), os_err(code), Ok(2)]);
            assert!(matches!(outcome, AcceptOutcome::Backoff(_)), "errno {code}");
            assert_eq!(got, vec![1], "errno {code}");
        }
    }

    #[test]
    fn accept_skips_a_connection_that_died_in_the_backlog() {
        // ECONNABORTED / EINTR are about one connection (or a signal), not
        // the listener: keep accepting the rest.
        let (outcome, got, calls) =
            run_accepts(vec![os_err(libc::ECONNABORTED), os_err(libc::EINTR), Ok(7)]);
        assert!(matches!(outcome, AcceptOutcome::Drained));
        assert_eq!(got, vec![7]);
        assert_eq!(calls, 4);
    }

    // ── framing: pop_line ──────────────────────────────────

    #[test]
    fn pop_line_none_until_newline() {
        let mut buf = b"get sta".to_vec();
        assert_eq!(pop_line(&mut buf), None);
        // Partial bytes stay buffered for the next read.
        assert_eq!(buf, b"get sta");
        buf.extend_from_slice(b"te\n");
        assert_eq!(pop_line(&mut buf).as_deref(), Some("get state"));
        assert!(buf.is_empty());
    }

    #[test]
    fn pop_line_drains_multiple_lines_in_order() {
        let mut buf = b"get state\ndispatch view 4\n".to_vec();
        assert_eq!(pop_line(&mut buf).as_deref(), Some("get state"));
        assert_eq!(pop_line(&mut buf).as_deref(), Some("dispatch view 4"));
        assert_eq!(pop_line(&mut buf), None);
    }

    #[test]
    fn pop_line_trims_crlf_and_whitespace() {
        let mut buf = b"  watch state  \r\n".to_vec();
        assert_eq!(pop_line(&mut buf).as_deref(), Some("watch state"));
    }

    #[test]
    fn pop_line_keeps_partial_after_complete() {
        let mut buf = b"get state\ndispatch vi".to_vec();
        assert_eq!(pop_line(&mut buf).as_deref(), Some("get state"));
        assert_eq!(pop_line(&mut buf), None);
        assert_eq!(buf, b"dispatch vi");
    }

    // ── outbound: drain_to ─────────────────────────────────

    #[test]
    fn drain_to_writes_everything_when_socket_has_room() {
        let (a, mut b) = UnixStream::pair().unwrap();
        a.set_nonblocking(true).unwrap();
        let mut buf = b"hello\n".to_vec();
        assert_eq!(drain_to(&a, &mut buf), DrainState::Drained);
        assert!(buf.is_empty());
        let mut got = [0u8; 6];
        b.read_exact(&mut got).unwrap();
        assert_eq!(&got, b"hello\n");
    }

    #[test]
    fn drain_to_blocks_and_keeps_remainder_when_buffer_full() {
        // Nobody reads `b`; a big payload overruns the kernel send buffer.
        let (a, _b) = UnixStream::pair().unwrap();
        a.set_nonblocking(true).unwrap();
        let mut buf = vec![b'x'; 16 * 1024 * 1024];
        let before = buf.len();
        let state = drain_to(&a, &mut buf);
        assert_eq!(state, DrainState::Blocked);
        // Some bytes left the buffer, but not all — back-pressure, no spin.
        assert!(!buf.is_empty(), "should retain the unsent tail");
        assert!(
            buf.len() < before,
            "should have drained the writable prefix"
        );
    }

    #[test]
    fn drain_to_reports_closed_when_peer_is_gone() {
        let (a, b) = UnixStream::pair().unwrap();
        a.set_nonblocking(true).unwrap();
        drop(b);
        // Rust ignores SIGPIPE process-wide, so the write surfaces as an
        // error rather than killing the test.
        let mut buf = vec![b'x'; 16 * 1024 * 1024];
        assert_eq!(drain_to(&a, &mut buf), DrainState::Closed);
    }

    #[test]
    fn numeric_first_maps_positional_slots() {
        // `dispatch settagset 256 1`
        let a = args_to_dispatch_arg("settagset", &args(&["256", "1"]));
        assert_eq!(a.i, 256);
        assert_eq!(a.i2, 1);
        assert_eq!(a.f, 0.0);
        assert!(a.v.is_none());
    }

    #[test]
    fn numeric_first_parses_float_third_slot() {
        let a = args_to_dispatch_arg("twilight_preview", &args(&["1", "2", "0.5"]));
        assert_eq!(a.i, 1);
        assert_eq!(a.i2, 2);
        assert_eq!(a.f, 0.5);
    }

    #[test]
    fn non_finite_floats_are_rejected() {
        // `"nan".parse::<f32>()` is Ok; NaN survives f32::clamp and
        // reached the layouts through setmfact.
        for bad in ["nan", "NaN", "inf", "-inf", "infinity"] {
            let a = args_to_dispatch_arg("setmfact", &args(&[bad]));
            assert_eq!(a.f, 0.0, "{bad}");
            let a = args_to_dispatch_arg("twilight_preview", &args(&["1", "2", bad]));
            assert_eq!(a.f, 0.0, "{bad}");
        }
    }

    #[test]
    fn integers_beyond_i32_saturate() {
        let a = args_to_dispatch_arg("movewin", &args(&["99999999999", "-99999999999"]));
        assert_eq!((a.i, a.i2), (i32::MAX, i32::MIN));
    }

    #[test]
    fn single_numeric_arg() {
        // `dispatch view 4`
        let a = args_to_dispatch_arg("view", &args(&["4"]));
        assert_eq!(a.i, 4);
        assert!(a.v.is_none());
    }

    #[test]
    fn skip_animation_flag_is_stripped_for_tag_switches() {
        // `dispatch view 4 no_animation`: still tag 3, flag set, and the
        // token never lands in a slot.
        let a = args_to_dispatch_arg("view", &args(&["4", "no_animation"]));
        assert_eq!((a.i, a.i2, a.v.as_deref()), (4, 0, None));
        assert!(a.skip_animation);
        // `mctl dispatch viewtoleft --no-animation` (clap forwards it).
        let a = args_to_dispatch_arg("viewtoleft", &args(&["--no-animation"]));
        assert!(a.skip_animation && a.v.is_none() && a.f == 0.0);
        let a = args_to_dispatch_arg("view_insert", &args(&["next", "skip-animation"]));
        assert!(a.skip_animation);
        assert_eq!((a.v.as_deref(), a.v2.as_deref()), (Some("next"), None));
        // Backwards compatible: no flag → unchanged.
        let a = args_to_dispatch_arg("view", &args(&["4"]));
        assert!(!a.skip_animation);
        // Other actions keep the token as data.
        let a = args_to_dispatch_arg("spawn", &args(&["no_animation"]));
        assert!(!a.skip_animation);
        assert_eq!(a.v.as_deref(), Some("no_animation"));
    }

    #[test]
    fn string_payload_single_word() {
        // `dispatch theme default`
        let a = args_to_dispatch_arg("theme", &args(&["default"]));
        assert_eq!(a.v.as_deref(), Some("default"));
        assert_eq!(a.i, 0);
    }

    #[test]
    fn spawn_rejoins_the_whole_command_line() {
        // `dispatch spawn kitty -e htop` — regression: must not drop
        // everything past the first token.
        let a = args_to_dispatch_arg("spawn", &args(&["kitty", "-e", "htop"]));
        assert_eq!(a.v.as_deref(), Some("kitty -e htop"));
        assert_eq!(a.i, 0);
        assert_eq!(a.i2, 0);
    }

    #[test]
    fn global_shortcuts_bind_rejoins_session_and_entries() {
        // Regression: `global_shortcuts_bind`'s handler expects ONE
        // string ("<session> <id>:<trig>,…") that it re-splits itself —
        // without FREE_TEXT_TAIL_ACTIONS this landed in separate v/v2
        // slots and the dispatch table only forwards v, silently
        // dropping every registered shortcut (margo-portal's
        // GlobalShortcuts backend never fired).
        let a = args_to_dispatch_arg(
            "global_shortcuts_bind",
            &args(&["/session/1", "record:CTRL+SHIFT+r"]),
        );
        assert_eq!(a.v.as_deref(), Some("/session/1 record:CTRL+SHIFT+r"));
        assert!(a.v2.is_none());
    }

    #[test]
    fn non_free_text_action_splits_positional_string_slots() {
        // `dispatch dpms off eDP-1` — regression: the mode and the
        // target output land in separate slots, not one joined string.
        let a = args_to_dispatch_arg("dpms", &args(&["off", "eDP-1"]));
        assert_eq!(a.v.as_deref(), Some("off"));
        assert_eq!(a.v2.as_deref(), Some("eDP-1"));

        // `dispatch mru_next workspace appid`
        let m = args_to_dispatch_arg("mru_next", &args(&["workspace", "appid"]));
        assert_eq!(m.v.as_deref(), Some("workspace"));
        assert_eq!(m.v2.as_deref(), Some("appid"));
    }

    #[test]
    fn leading_decimal_lands_in_f() {
        // `dispatch set_proportion 0.5` — not an integer, so it isn't
        // numeric-first; still needs to reach `arg.f`.
        let a = args_to_dispatch_arg("set_proportion", &args(&["0.5"]));
        assert_eq!(a.f, 0.5);
        assert_eq!(a.v.as_deref(), Some("0.5"));
    }

    #[test]
    fn no_args_is_default() {
        // `dispatch reload`
        let a = args_to_dispatch_arg("reload", &[]);
        assert_eq!(a.i, 0);
        assert!(a.v.is_none());
    }

    #[test]
    fn reload_force_reaches_the_reload_gate() {
        // `mctl reload --force` sends `dispatch reload_config force`.
        let a = args_to_dispatch_arg("reload_config", &args(&["force"]));
        assert!(margo_config::diagnostics::reload_force_requested(
            a.v.as_deref()
        ));
    }

    #[test]
    fn positional_string_slots_for_numeric_action() {
        // numeric-first action that also carries string slots 4/5
        let a = args_to_dispatch_arg("some_action", &args(&["1", "2", "3", "slot4", "slot5"]));
        assert_eq!(a.i, 1);
        assert_eq!(a.v.as_deref(), Some("slot4"));
        assert_eq!(a.v2.as_deref(), Some("slot5"));
    }
}
