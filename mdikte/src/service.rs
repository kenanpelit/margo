//! The program that runs all along: it records, hands the recordings to the
//! engines one after another, and tells the shell what is going on.
//!
//! One thread owns the state, and everything that happens comes to it as a
//! message. The socket speaks lines: a request is a few words, the answer one
//! line of JSON. After `watch` the connection stays open and gets
//! `{"status":…}` whenever that changes, `{"level":…,"seconds":…}` while
//! somebody speaks, and `{"notice":…}` when a dictation has ended.

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::config::{Config, Deliver, Indicator};
use crate::deliver::{self, Delivered};
use crate::dictation::{self, Job, Outcome, Real};
use crate::engines::Engine;
use crate::holdkey::{HoldKey, Key, Signal};
use crate::holdwatch::{Heard, Watch, keysyms};
use crate::local::Server;
use crate::profiles::{Choice, LENGTHS};
use crate::program::Stop;
use crate::record::{self, Recording};
use crate::speakers::Speakers;
use crate::store::{Row, Store};
use crate::vad;

const REQUEST_LIMIT: u64 = 4096;
/// A second press this soon is the first one, delivered twice.
const BOUNCE: Duration = Duration::from_millis(400);

/// Where everything is.
#[derive(Debug, Clone)]
pub struct Paths {
    pub config: PathBuf,
    pub data: PathBuf,
    pub socket: PathBuf,
}

impl Default for Paths {
    fn default() -> Self {
        Paths {
            config: crate::config::path(),
            data: crate::store::default_dir(),
            socket: margo_fs::xdg::runtime_dir_or_tmp()
                .join("margo")
                .join("mdikte.sock"),
        }
    }
}

enum Message {
    Request(String, UnixStream),
    Keys(Heard),
    Sound(u64, record::Event),
    Stage(u64, String),
    Ended(u64, Outcome),
}

/// What the indicator offers while a dictation is recorded.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Choices {
    pub length: String,
    pub formality: String,
    /// The text goes through the built-in rules and not the user's own.
    pub built_in: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    #[default]
    Idle,
    Recording,
    /// Making texts.
    Busy,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Status {
    pub state: State,
    /// The microphone has not handed anything over yet.
    pub opening: bool,
    pub paused: bool,
    pub max_seconds: u32,
    /// What is being done, for the indicator, and what will be after that.
    pub stage: String,
    pub next_stage: String,
    pub language: String,
    pub choices: Option<Choices>,
    pub hearing: Engine,
    pub backup: Option<Engine>,
    pub editing: Option<Engine>,
    /// Whether margo reports the hold keys.
    pub keys: bool,
    /// Whether the model on this machine is in memory.
    pub loaded: bool,
    /// Where the indicator belongs.
    pub indicator: Indicator,
}

/// A recording under way.
struct Current {
    run: u64,
    recording: Recording,
    /// Other than the settings' one.
    language: String,
    choice: Choice,
    opening: bool,
    levels: Vec<f64>,
}

/// A recording on its way to becoming a text.
struct Work {
    run: u64,
    job: Job,
    config: Arc<Config>,
    stop: Stop,
}

struct Service {
    paths: Paths,
    inbox: Sender<Message>,
    config: Arc<Config>,
    /// When the settings that were read last had been written.
    read: Option<SystemTime>,
    store: Arc<Store>,
    whisper: Arc<Server>,
    llama: Arc<Server>,
    speakers: Speakers,
    work: Sender<Work>,
    runs: u64,
    current: Option<Current>,
    working: BTreeMap<u64, Stop>,
    stage: String,
    hold: HoldKey,
    began: Instant,
    keys: Option<Watch>,
    listening: bool,
    pressed: Option<Instant>,
    watchers: Vec<UnixStream>,
    shown: Option<Status>,
}

/// Run until asked to quit.
pub fn serve(paths: Paths) -> Result<(), String> {
    let listener = bind(&paths.socket)?;
    let (inbox, messages) = mpsc::channel();
    let door = inbox.clone();
    thread::spawn(move || accept(&listener, &door));
    let socket = paths.socket.clone();
    let mut service = Service::new(paths, inbox);
    loop {
        let message = match service.hold.due() {
            None => messages.recv().map_err(|why| why.to_string())?,
            Some(due) => {
                let wait = Duration::from_millis(due.saturating_sub(service.now()));
                match messages.recv_timeout(wait) {
                    Ok(message) => message,
                    Err(RecvTimeoutError::Disconnected) => break,
                    Err(RecvTimeoutError::Timeout) => {
                        let signal = service.hold.timeout(service.now());
                        service.act(signal);
                        service.publish();
                        continue;
                    }
                }
            }
        };
        if !service.handle(message) {
            break;
        }
        service.publish();
    }
    let _ = fs::remove_file(socket);
    service.leave();
    service.speakers.finish();
    Ok(())
}

fn bind(path: &Path) -> Result<UnixListener, String> {
    let failed = |why: std::io::Error| format!("{}: {why}", path.display());
    if let Some(dir) = path.parent() {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)
            .map_err(failed)?;
    }
    if UnixStream::connect(path).is_ok() {
        return Err("mdikte is running already".into());
    }
    let _ = fs::remove_file(path);
    let listener = UnixListener::bind(path).map_err(failed)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(failed)?;
    Ok(listener)
}

/// Take a request from everybody who comes. Each is read on a thread of its
/// own, so that one who says nothing holds nobody up.
fn accept(listener: &UnixListener, inbox: &Sender<Message>) {
    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            // Out of files, most likely: the same would come straight back.
            thread::sleep(Duration::from_millis(100));
            continue;
        };
        let inbox = inbox.clone();
        thread::spawn(move || {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            let _ = stream.set_write_timeout(Some(Duration::from_millis(200)));
            let mut line = String::new();
            let read = BufReader::new((&stream).take(REQUEST_LIMIT)).read_line(&mut line);
            if read.is_ok() && line.ends_with('\n') {
                let _ = inbox.send(Message::Request(line, stream));
            }
        });
    }
}

fn written(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|meta| meta.modified()).ok()
}

fn send(stream: &mut UnixStream, value: &Value) -> bool {
    stream.write_all(format!("{value}\n").as_bytes()).is_ok()
}

impl Service {
    fn new(paths: Paths, inbox: Sender<Message>) -> Service {
        let store = Arc::new(Store::new(&paths.data));
        let speakers = Speakers::new(&paths.data);
        let whisper = Arc::new(Server::new("whisper", None, &paths.data));
        let llama = Arc::new(Server::new("llama", Some("/health"), &paths.data));
        whisper.sweep();
        llama.sweep();
        let servers = (whisper.clone(), llama.clone());
        let work = worker(store.clone(), servers, inbox.clone());
        let mut service = Service {
            paths,
            inbox,
            config: Arc::default(),
            read: None,
            store,
            whisper,
            llama,
            speakers,
            work,
            runs: 0,
            current: None,
            working: BTreeMap::new(),
            stage: String::new(),
            hold: HoldKey::default(),
            began: Instant::now(),
            keys: None,
            listening: false,
            pressed: None,
            watchers: Vec::new(),
            shown: None,
        };
        let config = service.load().unwrap_or_else(|why| {
            eprintln!("mdikte: {why}");
            Config::default()
        });
        service.use_settings(config);
        service
    }

    fn now(&self) -> u64 {
        self.began.elapsed().as_millis() as u64
    }

    // --- settings ----------------------------------------------------------

    fn load(&mut self) -> Result<Config, String> {
        self.read = written(&self.paths.config);
        Config::load(&self.paths.config)
    }

    /// Read the settings again if they were written since. What cannot be read
    /// leaves the ones in use.
    fn refresh(&mut self) -> Result<(), String> {
        if written(&self.paths.config) == self.read {
            return Ok(());
        }
        let config = self.load()?;
        if config != *self.config {
            self.use_settings(config);
        }
        Ok(())
    }

    fn use_settings(&mut self, config: Config) {
        let minutes = u64::from(config.local.unload_minutes);
        let idle = (minutes > 0).then(|| Duration::from_secs(minutes * 60));
        self.whisper.unload_after(idle);
        self.llama.unload_after(idle);

        let (main, second) = (
            keysyms(&config.keys.hold),
            keysyms(&config.keys.second_hold),
        );
        let same = self
            .keys
            .as_ref()
            .map_or(main.is_empty() && second.is_empty(), |watch| {
                watch.main == main && watch.second == second
            });
        if !same {
            self.hold.reset();
            self.listening = false;
            let inbox = self.inbox.clone();
            self.keys = Watch::start(main, second, move |heard| {
                let _ = inbox.send(Message::Keys(heard));
            });
        }

        self.config = Arc::new(config);
        if self.config.hearing.engine == Engine::Whisper && self.config.local.preload {
            let (config, store) = (self.config.clone(), self.store.clone());
            let (whisper, llama) = (self.whisper.clone(), self.llama.clone());
            thread::spawn(move || {
                let real = Real {
                    config: &config,
                    whisper: &whisper,
                    llama: &llama,
                    store: &store,
                };
                if let Err(why) = real.preload() {
                    eprintln!("mdikte: {why}");
                }
            });
        }
    }

    // --- recording ---------------------------------------------------------

    fn start(&mut self, second: bool) -> Result<(), String> {
        if self.current.is_some() {
            return Ok(());
        }
        if let Err(why) = self.refresh() {
            self.notice("warning", &why);
        }
        self.runs += 1;
        let run = self.runs;
        let (events, heard) = mpsc::channel();
        let settings = &self.config.recording;
        let recording = Recording::start(&settings.source, settings.max_seconds, events)
            .map_err(|why| self.complain(&why.to_string()))?;
        let inbox = self.inbox.clone();
        thread::spawn(move || {
            for event in heard {
                if inbox.send(Message::Sound(run, event)).is_err() {
                    return;
                }
            }
        });
        // Only now: the first word must not wait for margo's answer.
        let profiles = &self.config.profiles;
        let choice = if profiles.wants_program() {
            let front = deliver::front().unwrap_or_default();
            profiles.choose(&front.program, true, &front.title)
        } else {
            profiles.choose("", false, "")
        };
        let language = if second {
            self.config.second_language.clone()
        } else {
            String::new()
        };
        self.current = Some(Current {
            run,
            recording,
            language,
            choice,
            opening: true,
            levels: Vec::new(),
        });
        let settings = &self.config.recording;
        self.speakers.start(settings.cues, settings.mute_output);
        Ok(())
    }

    /// The recording is over, whatever becomes of it.
    fn leave(&mut self) -> Option<Current> {
        let current = self.current.take()?;
        self.speakers.stop(self.config.recording.cues);
        Some(current)
    }

    fn stop(&mut self) -> Result<(), String> {
        let current = self.leave().ok_or("nothing is being recorded")?;
        match current.recording.stop() {
            Ok(sound) => self.hand_over(
                current.run,
                Job {
                    sound,
                    language: current.language,
                    choice: current.choice,
                    ..Job::default()
                },
            ),
            Err(why) => self.notice("warning", &why.to_string()),
        }
        Ok(())
    }

    /// Throw away what is being recorded, or else call off the newest text
    /// that is being made.
    fn cancel(&mut self) -> Result<(), String> {
        if self.leave().is_some() {
            return Ok(());
        }
        let (_, stop) = self
            .working
            .last_key_value()
            .ok_or("there is nothing to cancel")?;
        stop.stop();
        Ok(())
    }

    fn pause(&mut self) -> Result<(), String> {
        let current = self.current.as_ref().ok_or("nothing is being recorded")?;
        current.recording.pause(!current.recording.paused());
        Ok(())
    }

    fn hand_over(&mut self, run: u64, job: Job) {
        let stop = Stop::default();
        self.working.insert(run, stop.clone());
        if self.working.len() > 1 {
            self.stage = "Waiting for the one before it…".into();
        }
        let _ = self.work.send(Work {
            run,
            job,
            config: self.config.clone(),
            stop,
        });
    }

    /// Another try of a dictation in the history. It is copied and not typed:
    /// nobody knows what is in front by now.
    fn again(&mut self, which: &str) -> Result<(), String> {
        let rows = self.store.history();
        let row: Row = match which {
            "last" => rows.into_iter().rfind(|row| !row.audio.is_empty()),
            at => rows.into_iter().find(|row| row.at.to_string() == at),
        }
        .ok_or("there is no such dictation with a recording")?;
        let sound = self
            .store
            .sound(&row)
            .map_err(|why| format!("the recording cannot be read: {why}"))?;
        let mut choice = self
            .config
            .profiles
            .again(&row.profile, &row.profile_id, Some(&row.program))
            .with_length(&row.length);
        if let Some(formality) = &row.formality {
            choice = choice.with_formality(formality);
        }
        self.runs += 1;
        self.hand_over(
            self.runs,
            Job {
                sound,
                language: row.language.clone(),
                choice,
                deliver: Some(Deliver::Copy),
                again: Some(row),
            },
        );
        Ok(())
    }

    /// A click on the indicator. It counts for this dictation, and the profile
    /// it is made under starts from it the next time.
    fn pick(&mut self, what: &str, value: &str) -> Result<(), String> {
        let current = self.current.as_mut().ok_or("nothing is being recorded")?;
        let choice = current.choice.clone();
        let picked = match what {
            "length" if LENGTHS.iter().any(|(name, _)| *name == value) => choice.with_length(value),
            "formality" => {
                let value = if value == "none" { "" } else { value };
                let picked = choice.with_formality(value);
                if picked.formality.as_deref() != Some(value) {
                    return Err(format!("there is no formality {value}"));
                }
                picked
            }
            _ => return Err(format!("there is no {what} {value}")),
        };
        current.choice = picked.clone();
        // Where the style is not applied, it would change a preference that is
        // not in use.
        if !self.config.editing.enabled || !self.config.profiles.style {
            return Ok(());
        }
        self.refresh()?;
        let mut config = Config::clone(&self.config);
        if config.profiles.keep(&picked) {
            config.save(&self.paths.config)?;
            self.read = written(&self.paths.config);
            self.config = Arc::new(config);
        }
        Ok(())
    }

    fn act(&mut self, signal: Option<Signal>) {
        match signal {
            Some(Signal::Started(key)) => {
                let _ = self.start(key == Key::Second);
            }
            Some(Signal::Stopped(_)) => {
                let _ = self.stop();
            }
            // A character was typed with the key after all.
            Some(Signal::Dropped(_)) => drop(self.leave()),
            None => {}
        }
    }

    // --- what happens ------------------------------------------------------

    /// False when it is over.
    fn handle(&mut self, message: Message) -> bool {
        match message {
            Message::Request(line, stream) => return self.request(&line, stream),
            Message::Keys(Heard::Key(event)) => {
                let recording = self.current.is_some();
                let signal = self.hold.feed(event, self.now(), recording);
                self.act(signal);
            }
            Message::Keys(Heard::Listening) => self.listening = true,
            Message::Keys(Heard::Lost(why)) => {
                eprintln!("mdikte: {why}");
                self.listening = false;
                self.hold.reset();
            }
            Message::Sound(run, event) => self.sound(run, event),
            Message::Stage(run, stage) => {
                // The newest one is the one being waited for.
                if self
                    .working
                    .last_key_value()
                    .is_some_and(|(last, _)| *last == run)
                {
                    self.stage = stage;
                }
            }
            Message::Ended(run, outcome) => self.ended(run, outcome),
        }
        true
    }

    fn sound(&mut self, run: u64, event: record::Event) {
        let Some(current) = self.current.as_mut().filter(|c| c.run == run) else {
            return; // the last words of a recording that is over
        };
        match event {
            record::Event::Level(level) => {
                current.opening = false;
                current.levels.push(level);
                let seconds = (current.recording.seconds() * 10.0).round() / 10.0;
                self.tell(&json!({ "level": level, "seconds": seconds }));
                if self.fell_silent() {
                    let _ = self.stop();
                }
            }
            record::Event::Full => {
                let _ = self.stop();
            }
            record::Event::Died { captured, reason } => {
                let why = match reason.as_str() {
                    "" => "The microphone went away.".to_string(),
                    reason => format!("The microphone went away: {reason}"),
                };
                if captured {
                    let _ = self.stop();
                    self.notice("warning", &why);
                } else {
                    self.leave();
                    self.notice("error", &why);
                }
            }
        }
    }

    /// Whether a recording that nobody holds a key for has gone quiet for as
    /// long as the settings say.
    fn fell_silent(&self) -> bool {
        let settings = &self.config.recording;
        let seconds = settings.stop_after_silence;
        let Some(current) = self.current.as_ref().filter(|_| seconds > 0.0) else {
            return false;
        };
        // It looks at everything that was said, so not on every chunk.
        if self.hold.holding()
            || current.recording.paused()
            || !current.levels.len().is_multiple_of(4)
        {
            return false;
        }
        let limits = vad::Limits {
            silence_db: settings.silence_db,
            margin_db: settings.speech_margin_db,
            min_voiced_seconds: settings.min_voiced_seconds,
        };
        vad::fell_silent(&current.levels, record::CHUNK_SECONDS, seconds, &limits)
    }

    fn ended(&mut self, run: u64, outcome: Outcome) {
        self.working.remove(&run);
        if self.working.is_empty() {
            self.stage.clear();
        }
        match outcome {
            Outcome::Done { row, delivered } => {
                let (kind, text) = match (&delivered, row.warning.as_str()) {
                    (Delivered::OnlyCopied(_), _) => (
                        "warning",
                        "Copied: paste it yourself, the window did not take it.".to_string(),
                    ),
                    (_, "") => ("done", row.text.clone()),
                    (_, warning) => ("warning", warning.to_string()),
                };
                self.notice(kind, &text);
            }
            Outcome::Nothing(why) => self.notice("warning", &why),
            Outcome::Failed(why) => self.notice("error", &why),
            Outcome::Stopped => {}
        }
    }

    // --- the socket --------------------------------------------------------

    fn request(&mut self, line: &str, mut stream: UnixStream) -> bool {
        let words: Vec<&str> = line.split_whitespace().collect();
        let answer = match words.as_slice() {
            ["watch"] => {
                if send(&mut stream, &json!({ "status": self.status() })) {
                    self.watchers.push(stream);
                }
                return true;
            }
            ["quit"] => {
                send(&mut stream, &json!({ "ok": true }));
                return false;
            }
            ["status"] => {
                let seconds = self.current.as_ref().map_or(0.0, |c| c.recording.seconds());
                let mut answer = json!(self.status());
                answer["ok"] = true.into();
                answer["seconds"] = seconds.into();
                send(&mut stream, &answer);
                return true;
            }
            ["toggle"] => self.toggle(false),
            ["toggle", "second"] => self.toggle(true),
            ["start"] => self.start(false),
            ["start", "second"] => self.start(true),
            ["stop"] => self.stop(),
            ["cancel"] => self.cancel(),
            ["pause"] => self.pause(),
            ["retry", which] => self.again(which),
            ["reload"] => self.refresh(),
            ["unload"] => {
                let freed = [self.whisper.unload(), self.llama.unload()];
                if freed.contains(&true) {
                    Ok(())
                } else {
                    Err("no model is in memory, or it is being used".into())
                }
            }
            [what @ ("length" | "formality"), value] => self.pick(what, value),
            _ => Err(format!("unknown request: {}", line.trim())),
        };
        let answer = match answer {
            Ok(()) => json!({ "ok": true }),
            Err(why) => json!({ "ok": false, "error": why }),
        };
        send(&mut stream, &answer);
        true
    }

    fn toggle(&mut self, second: bool) -> Result<(), String> {
        let now = Instant::now();
        let before = self.pressed.replace(now);
        if before.is_some_and(|before| now.duration_since(before) < BOUNCE) {
            return Ok(());
        }
        match self.current {
            Some(_) => self.stop(),
            // A text still being made does not hold up the next recording.
            None => self.start(second),
        }
    }

    fn status(&self) -> Status {
        let config = &self.config;
        let current = self.current.as_ref();
        let tidying = config.editing.enabled;
        let choices = current
            .map(|current| &current.choice)
            .filter(|choice| {
                config.indicator.choices && (tidying || !choice.translate_to.is_empty())
            })
            .map(|choice| Choices {
                length: choice.length_shown(tidying).to_string(),
                formality: choice.formality_shown(tidying).to_string(),
                built_in: tidying && config.editing.prompt.trim().is_empty(),
            });
        let next_stage = current
            .map(|current| &current.choice)
            .filter(|choice| tidying || !choice.translate_to.is_empty())
            .map(dictation::editing_stage)
            .unwrap_or_default();
        let language = match current.map(|c| c.language.as_str()) {
            Some(own) if !own.is_empty() => own,
            _ => &config.language,
        };
        Status {
            state: match (current, self.working.is_empty()) {
                (Some(_), _) => State::Recording,
                (None, false) => State::Busy,
                (None, true) => State::Idle,
            },
            opening: current.is_some_and(|c| c.opening),
            paused: current.is_some_and(|c| c.recording.paused()),
            max_seconds: config.recording.max_seconds,
            stage: self.stage.clone(),
            next_stage,
            language: language.to_string(),
            choices,
            hearing: config.hearing.engine,
            backup: config.hearing.backup,
            editing: tidying.then_some(config.editing.engine),
            keys: self.listening,
            loaded: self.whisper.running(),
            indicator: config.indicator.clone(),
        }
    }

    /// Tell everybody what has changed, if anything has.
    fn publish(&mut self) {
        let status = self.status();
        if self.shown.as_ref() != Some(&status) {
            self.tell(&json!({ "status": status }));
            self.shown = Some(status);
        }
    }

    fn notice(&mut self, kind: &str, text: &str) {
        if kind != "done" {
            eprintln!("mdikte: {text}");
        }
        self.tell(&json!({ "notice": { "kind": kind, "text": text } }));
    }

    /// A failure to start, for whoever asked and for everybody who watches.
    fn complain(&mut self, why: &str) -> String {
        self.notice("error", why);
        why.to_string()
    }

    /// One who does not read is not waited for a second time.
    fn tell(&mut self, value: &Value) {
        self.watchers.retain_mut(|stream| send(stream, value));
    }
}

/// The thread that makes texts, one at a time and in order.
fn worker(
    store: Arc<Store>,
    (whisper, llama): (Arc<Server>, Arc<Server>),
    inbox: Sender<Message>,
) -> Sender<Work> {
    let (send, jobs) = mpsc::channel::<Work>();
    thread::spawn(move || {
        for work in jobs {
            let Work {
                run,
                job,
                config,
                stop,
            } = work;
            let outcome = catch_unwind(AssertUnwindSafe(|| {
                if stop.stopped() {
                    return Outcome::Stopped;
                }
                let real = Real {
                    config: &config,
                    whisper: &whisper,
                    llama: &llama,
                    store: &store,
                };
                let say = |stage: &str| {
                    let _ = inbox.send(Message::Stage(run, stage.to_string()));
                };
                dictation::run(&job, &config, &store, &real, &stop, &say)
            }));
            // The next dictation must not fail for this one.
            let outcome = outcome.unwrap_or_else(|_| {
                let why = "mdikte itself failed on this one.";
                if job.again.is_none() {
                    let row = Row {
                        seconds: job.sound.seconds(),
                        error: why.to_string(),
                        audio: store.keep(&job.sound).unwrap_or_default(),
                        ..Row::default()
                    };
                    let _ = store.add(row, config.history.limit);
                }
                Outcome::Failed(why.to_string())
            });
            if inbox.send(Message::Ended(run, outcome)).is_err() {
                return;
            }
        }
    });
    send
}

/// Send one request and read the answer.
pub fn ask(socket: &Path, request: &str) -> Result<Value, String> {
    let mut stream = connect(socket, request)?;
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|why| why.to_string())?;
    let mut answer = String::new();
    BufReader::new(&mut stream)
        .read_line(&mut answer)
        .map_err(|why| format!("mdikte does not answer: {why}"))?;
    serde_json::from_str(&answer).map_err(|_| "mdikte gave no answer".to_string())
}

/// Send `request` and keep the connection.
pub fn connect(socket: &Path, request: &str) -> Result<UnixStream, String> {
    let mut stream = UnixStream::connect(socket).map_err(|_| {
        "mdikte is not running. Start it with: systemctl --user start mdikte".to_string()
    })?;
    stream
        .write_all(format!("{request}\n").as_bytes())
        .map_err(|why| why.to_string())?;
    Ok(stream)
}
