//! A model served on this machine: whisper.cpp for hearing, llama.cpp for
//! editing. Each stays the program it is and runs as a server on a port of its
//! own, because reading the model in is the slow part: a server pays for it
//! once, a run per dictation would pay every time.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};
use std::thread;
use std::time::{Duration, Instant};

use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;

/// The path whisper-server is told to answer on, the one of OpenAI's API.
pub const HEARING_PATH: &str = "/v1/audio/transcriptions";

/// A large model read from a cold disk takes its time.
const STARTUP: Duration = Duration::from_secs(180);
/// A server that lost its port to somebody else ends at once; one that cannot
/// read its model takes longer.
const EARLY: Duration = Duration::from_secs(5);

/// One of the two servers.
pub struct Server {
    inner: Arc<Inner>,
}

struct Inner {
    /// Names its files: "whisper" or "llama".
    name: &'static str,
    /// Answers once the model is read in. whisper-server has none, and opens
    /// its port only then.
    health: Option<&'static str>,
    dir: PathBuf,
    /// How often an idle model is looked at.
    tick: Duration,
    /// Held while a server starts or stops, which can take a minute. `state`
    /// is never held for long, so that the state can be asked for meanwhile.
    starting: Mutex<()>,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    running: Option<Running>,
    /// Requests under way.
    busy: usize,
    used: Option<Instant>,
    idle_after: Option<Duration>,
}

struct Running {
    child: Child,
    port: u16,
    command: Vec<String>,
}

/// The use of a running server for one request. While there is one, the model
/// is not unloaded.
pub struct Lease {
    inner: Arc<Inner>,
    pub url: String,
}

impl Drop for Lease {
    fn drop(&mut self) {
        let mut state = self.inner.state();
        state.busy = state.busy.saturating_sub(1);
        state.used = Some(Instant::now());
    }
}

impl Server {
    /// Keeps its log and the number of its process in `dir`.
    pub fn new(name: &'static str, health: Option<&'static str>, dir: &Path) -> Server {
        Self::with_tick(name, health, dir, Duration::from_secs(5))
    }

    fn with_tick(
        name: &'static str,
        health: Option<&'static str>,
        dir: &Path,
        tick: Duration,
    ) -> Server {
        Server {
            inner: Arc::new(Inner {
                name,
                health,
                dir: dir.to_path_buf(),
                tick,
                starting: Mutex::default(),
                state: Mutex::default(),
            }),
        }
    }

    /// Give the memory back after this long without a request; None keeps the
    /// model for good.
    pub fn unload_after(&self, idle: Option<Duration>) {
        self.inner.state().idle_after = idle;
    }

    pub fn running(&self) -> bool {
        self.inner.state().alive()
    }

    /// The server that runs `command`, started if it is not up. One that runs
    /// another command, an older choice of model or device, is replaced.
    pub fn lease(&self, command: &[String]) -> Result<Lease, String> {
        if let Some(lease) = self.inner.current(command) {
            return Ok(lease);
        }
        let _starting = lock(&self.inner.starting);
        // Somebody may have started it while this one waited its turn.
        if let Some(lease) = self.inner.current(command) {
            return Ok(lease);
        }
        self.inner.stop();
        let running = self.inner.launch(command)?;
        let pid = running.child.id();
        self.inner.state().running = Some(running);
        let inner = self.inner.clone();
        thread::spawn(move || inner.watch(pid));
        self.inner
            .current(command)
            .ok_or_else(|| self.inner.complaint("ended at once"))
    }

    /// Stop it, unless it is in the middle of something. True when nothing is
    /// loaded any more.
    pub fn unload(&self) -> bool {
        let _starting = match self.inner.starting.try_lock() {
            Ok(guard) => guard,
            Err(TryLockError::Poisoned(guard)) => guard.into_inner(),
            Err(TryLockError::WouldBlock) => return false,
        };
        if self.inner.state().busy > 0 {
            return false;
        }
        self.inner.stop();
        true
    }

    pub fn stop(&self) {
        let _starting = lock(&self.inner.starting);
        self.inner.stop();
    }

    /// End a server left behind by an mdikte that was killed. True when there
    /// was one.
    pub fn sweep(&self) -> bool {
        let path = self.inner.pid_file();
        let Ok(text) = fs::read_to_string(&path) else {
            return false;
        };
        let _ = fs::remove_file(&path);
        let mut lines = text.lines();
        let pid = lines.next().and_then(|line| line.parse::<i32>().ok());
        let (Some(pid), Some(model)) = (pid, lines.next()) else {
            return false;
        };
        // Numbers are handed out again: only the process that still has our
        // model on its command line is ours.
        let ours = fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|command| {
            command
                .split(|&byte| byte == 0)
                .any(|argument| argument == model.as_bytes())
        });
        ours && kill(Pid::from_raw(pid), Signal::SIGTERM).is_ok()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop();
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl State {
    fn alive(&mut self) -> bool {
        self.running
            .as_mut()
            .is_some_and(|running| matches!(running.child.try_wait(), Ok(None)))
    }
}

impl Inner {
    fn state(&self) -> MutexGuard<'_, State> {
        lock(&self.state)
    }

    fn log(&self) -> PathBuf {
        self.dir.join(format!("{}-server.log", self.name))
    }

    fn pid_file(&self) -> PathBuf {
        self.dir.join(format!("{}-server.pid", self.name))
    }

    fn current(self: &Arc<Self>, command: &[String]) -> Option<Lease> {
        let mut state = self.state();
        if !state.alive() {
            return None;
        }
        let running = state.running.as_ref().filter(|r| r.command == command)?;
        let url = format!("http://127.0.0.1:{}", running.port);
        state.busy += 1;
        state.used = Some(Instant::now());
        Some(Lease {
            inner: self.clone(),
            url,
        })
    }

    fn launch(&self, command: &[String]) -> Result<Running, String> {
        let (program, arguments) = command.split_first().ok_or("nothing to run")?;
        let failed = |why: io::Error| format!("could not start {}: {why}", self.name);
        fs::create_dir_all(&self.dir).map_err(failed)?;
        let mut tries = 0;
        loop {
            tries += 1;
            let port = free_port().map_err(failed)?;
            let log = File::create(self.log()).map_err(failed)?;
            let mut child = Command::new(program)
                .args(arguments)
                .args(["--host", "127.0.0.1", "--port", &port.to_string()])
                .stdin(Stdio::null())
                .stdout(log.try_clone().map_err(failed)?)
                .stderr(log)
                .spawn()
                .map_err(failed)?;
            // Before it is ready, so that one killed while it loads is found.
            self.remember(child.id(), command);
            let began = Instant::now();
            if self.ready(&mut child, port) {
                return Ok(Running {
                    child,
                    port,
                    command: command.to_vec(),
                });
            }
            let ended_early = began.elapsed() < EARLY && matches!(child.try_wait(), Ok(Some(_)));
            end(&mut child);
            let _ = fs::remove_file(self.pid_file());
            // Another program may have taken the port in between. That is the
            // one failure a second try can mend.
            if !ended_early || tries == 3 {
                return Err(self.complaint("did not start"));
            }
        }
    }

    /// Wait until the model is read in; false when it ended or took too long.
    fn ready(&self, child: &mut Child, port: u16) -> bool {
        let deadline = Instant::now() + STARTUP;
        let mut open = false;
        while Instant::now() < deadline {
            if !matches!(child.try_wait(), Ok(None)) {
                return false;
            }
            if open {
                // The port was open a moment ago and ours is still alive, so it
                // is not somebody else's: then ours would have ended.
                return true;
            }
            match self.health {
                Some(path) if healthy(port, path) => return true,
                Some(_) => {}
                None => open = connect(port).is_ok(),
            }
            thread::sleep(Duration::from_millis(50));
        }
        false
    }

    fn remember(&self, pid: u32, command: &[String]) {
        let model = command
            .iter()
            .position(|argument| argument == "-m")
            .and_then(|at| command.get(at + 1));
        if let Some(model) = model {
            let _ = fs::write(self.pid_file(), format!("{pid}\n{model}\n"));
        }
    }

    /// What happened, with the last thing the server printed.
    fn complaint(&self, what: &str) -> String {
        let log = fs::read(self.log()).unwrap_or_default();
        let log = String::from_utf8_lossy(&log);
        match log.lines().map(str::trim).rfind(|line| !line.is_empty()) {
            Some(line) => format!("{}-server {what}: {line}", self.name),
            None => format!("{}-server {what}", self.name),
        }
    }

    /// For a thread that holds `starting`.
    fn stop(&self) {
        let running = self.state().running.take();
        if let Some(mut running) = running {
            end(&mut running.child);
            let _ = fs::remove_file(self.pid_file());
        }
    }

    /// Unload the model once nobody has asked for a while. One thread for each
    /// start, which leaves when its own process is gone.
    fn watch(&self, pid: u32) {
        loop {
            thread::sleep(self.tick);
            match self.idle(pid) {
                None => return,
                Some(false) => {}
                Some(true) => {
                    let _starting = lock(&self.starting);
                    // Once more: a request may have come while this waited.
                    if self.idle(pid) == Some(true) {
                        self.stop();
                        return;
                    }
                }
            }
        }
    }

    /// Whether the process has gone unused long enough, or None when it is not
    /// the one running any more.
    fn idle(&self, pid: u32) -> Option<bool> {
        let state = self.state();
        state.running.as_ref().filter(|r| r.child.id() == pid)?;
        Some(
            state.busy == 0
                && state
                    .idle_after
                    .zip(state.used)
                    .is_some_and(|(limit, used)| used.elapsed() >= limit),
        )
    }
}

/// End it kindly, and then not.
fn end(child: &mut Child) {
    if matches!(child.try_wait(), Ok(Some(_))) {
        return;
    }
    let _ = kill(Pid::from_raw(child.id() as i32), Signal::SIGTERM);
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if matches!(child.try_wait(), Ok(Some(_))) {
            return;
        }
        thread::sleep(Duration::from_millis(10));
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn free_port() -> io::Result<u16> {
    Ok(TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?
        .local_addr()?
        .port())
}

fn connect(port: u16) -> io::Result<TcpStream> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    TcpStream::connect_timeout(&address, Duration::from_millis(500))
}

/// Whether the server says that its model is in memory: 503 until then.
fn healthy(port: u16, path: &str) -> bool {
    let ask = || -> io::Result<bool> {
        let mut stream = connect(port)?;
        stream.set_read_timeout(Some(Duration::from_secs(2)))?;
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
        )?;
        let mut head = [0; 12];
        stream.read_exact(&mut head)?;
        Ok(head.ends_with(b" 200"))
    };
    ask().unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays the server when [`fake`] starts this test program again; passes
    /// at once in an ordinary run.
    #[test]
    fn plays_the_server() {
        let Ok(port) = std::env::var("MDIKTE_FAKE_PORT") else {
            return;
        };
        let listener = TcpListener::bind(format!("127.0.0.1:{port}")).unwrap();
        let began = Instant::now();
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let _ = stream.read(&mut [0; 512]);
            let loaded = began.elapsed() > Duration::from_millis(300);
            let status = if loaded { 200 } else { 503 };
            let _ = write!(stream, "HTTP/1.1 {status} x\r\nContent-Length: 0\r\n\r\n");
        }
    }

    /// A server's command line, with `model` for its model.
    fn fake(dir: &Path, model: &str) -> Vec<String> {
        let path = dir.join("fake-server");
        let script = format!(
            "#!/bin/sh\nwhile [ \"$1\" != --port ]; do shift; done\n\
             MDIKTE_FAKE_PORT=$2 exec {} --exact local::tests::plays_the_server\n",
            std::env::current_exe().unwrap().display()
        );
        if !path.exists() {
            margo_fs::test_program::write(&path, &script).unwrap();
        }
        vec![path.display().to_string(), "-m".into(), model.into()]
    }

    fn pid(server: &Server) -> u32 {
        let state = server.inner.state();
        state.running.as_ref().unwrap().child.id()
    }

    #[test]
    fn one_server_answers_every_request_until_the_choice_changes() {
        let dir = tempfile::tempdir().unwrap();
        let server = Server::new("whisper", None, dir.path());
        let (small, large) = (fake(dir.path(), "small"), fake(dir.path(), "large"));
        let url = server.lease(&small).unwrap().url.clone();
        let first = pid(&server);
        assert_eq!(server.lease(&small).unwrap().url, url);
        assert_eq!(pid(&server), first);
        drop(server.lease(&large).unwrap());
        assert_ne!(pid(&server), first);
        assert!(kill(Pid::from_raw(first as i32), None).is_err());
    }

    #[test]
    fn a_server_with_a_health_page_is_waited_for() {
        let dir = tempfile::tempdir().unwrap();
        let server = Server::new("llama", Some("/health"), dir.path());
        let began = Instant::now();
        let _lease = server.lease(&fake(dir.path(), "m")).unwrap();
        assert!(began.elapsed() >= Duration::from_millis(300));
    }

    #[test]
    fn a_server_that_dies_is_started_again() {
        let dir = tempfile::tempdir().unwrap();
        let server = Server::new("whisper", None, dir.path());
        let command = fake(dir.path(), "m");
        drop(server.lease(&command).unwrap());
        let first = pid(&server);
        kill(Pid::from_raw(first as i32), Signal::SIGKILL).unwrap();
        while server.running() {
            thread::sleep(Duration::from_millis(5));
        }
        drop(server.lease(&command).unwrap());
        assert_ne!(pid(&server), first);
    }

    #[test]
    fn one_that_cannot_start_says_why() {
        let dir = tempfile::tempdir().unwrap();
        let server = Server::new("whisper", None, dir.path());
        let command = ["sh", "-c", "echo 'bad model'; exit 1"].map(String::from);
        let why = server.lease(&command).err().unwrap();
        assert!(why.ends_with("bad model"), "{why}");
        assert!(!server.running());
    }

    #[test]
    fn the_memory_is_given_back_when_idle_but_not_during_a_request() {
        let dir = tempfile::tempdir().unwrap();
        let tick = Duration::from_millis(20);
        let server = Server::with_tick("whisper", None, dir.path(), tick);
        server.unload_after(Some(Duration::from_millis(100)));
        let lease = server.lease(&fake(dir.path(), "m")).unwrap();
        assert!(!server.unload());
        thread::sleep(Duration::from_millis(400));
        assert!(server.running());
        drop(lease);
        let deadline = Instant::now() + Duration::from_secs(10);
        while server.running() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        assert!(!server.running());
    }

    #[test]
    fn a_server_left_behind_is_ended_and_nothing_else_is() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("whisper-server.pid");
        let server = Server::new("whisper", None, dir.path());
        let mut left = Command::new("sleep").arg("60").spawn().unwrap();
        // For a moment after the start its command line is still ours, and then
        // empty.
        let command_line = format!("/proc/{}/cmdline", left.id());
        let deadline = Instant::now() + Duration::from_secs(10);
        while !fs::read(&command_line).unwrap().ends_with(b"\x0060\0") {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(1));
        }
        fs::write(&file, format!("{}\n/models/x.bin\n", left.id())).unwrap();
        assert!(!server.sweep());
        assert!(matches!(left.try_wait(), Ok(None)));
        fs::write(&file, format!("{}\n60\n", left.id())).unwrap();
        assert!(server.sweep());
        assert!(!left.wait().unwrap().success());
        assert!(!file.exists());
    }
}
