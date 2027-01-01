//! A meeting: what you say and what comes out of the speakers, recorded apart,
//! written down on one timeline, and made into minutes.
//!
//! The two sides never share a channel, so who spoke needs no guessing. Both go
//! to the disk as they arrive: a crash costs a second and not the meeting.
//! Every step is kept too, so that a failure of the last one does not cost the
//! first.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use chrono::Local;
use serde::{Deserialize, Serialize};

use crate::config::{Config, Meetings};
use crate::files::{self, Ears, Line, clock};
use crate::http::Error;
use crate::program::Stop;
use crate::prompts::{self, Cleanup};
use crate::record::{self, CHUNK_SECONDS, RATE, Sound};
use crate::store::{Store, write_private};
use crate::{difflib, vad};

const SECOND: usize = RATE * 2;
const CHUNK: usize = 2048;
/// The speakers are heard by the microphone as well. What you seem to say is an
/// echo when it lies over what they say by this much and reads like it.
const ECHO_OVERLAP: f64 = 0.5;
const ECHO_LIKENESS: f64 = 0.72;
/// A pause this long inside what one person says begins a new line.
const TURN_GAP: f64 = 8.0;
/// A silence this long is not sent along.
const PART_GAP: f64 = 4.0;
/// What the document has in front of the transcript, where it is found again.
const MARK: &str = "<!-- mdikte:transcript -->";
const SIDES: [&str; 2] = ["mine", "theirs"];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Step {
    /// There are recordings.
    #[default]
    Recorded,
    /// There is a transcript, and no minutes yet.
    Transcribed,
    Done,
}

/// One meeting, as it is listed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Meeting {
    /// `20270102-141500`, which its files are called by.
    pub id: String,
    pub title: String,
    pub seconds: f64,
    pub step: Step,
    pub error: String,
    pub minutes_by: String,
}

impl Meeting {
    /// `2027-01-02 14:15`
    pub fn when(&self) -> String {
        let part = |from: usize, to: usize| self.id.get(from..to).unwrap_or("");
        format!(
            "{}-{}-{} {}:{}",
            part(0, 4),
            part(4, 6),
            part(6, 8),
            part(9, 11),
            part(11, 13)
        )
    }
}

/// The meetings on this machine, in a directory of their own.
pub struct Shelf {
    dir: PathBuf,
}

impl Shelf {
    pub fn new(data: &Path) -> Shelf {
        Shelf {
            dir: data.join("meetings"),
        }
    }

    /// An id from a request names one of our own files and nothing else.
    fn is_id(id: &str) -> bool {
        id.len() == 15 && id.bytes().all(|b| b.is_ascii_digit() || b == b'-')
    }

    fn index(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.json"))
    }

    pub fn document(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.md"))
    }

    fn sound(&self, id: &str, side: &str) -> PathBuf {
        self.dir.join(format!("{id}.{side}.pcm"))
    }

    /// All of them, the newest first.
    pub fn list(&self) -> Vec<Meeting> {
        let mut meetings: Vec<Meeting> = fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| entry.path().extension().is_some_and(|e| e == "json"))
            .filter_map(|entry| fs::read_to_string(entry.path()).ok())
            .filter_map(|text| serde_json::from_str(&text).ok())
            .collect();
        meetings.sort_by(|a, b| b.id.cmp(&a.id));
        meetings
    }

    pub fn find(&self, which: &str) -> Option<Meeting> {
        match which {
            "last" => self.list().into_iter().next(),
            id if Self::is_id(id) => {
                let text = fs::read_to_string(self.index(id)).ok()?;
                serde_json::from_str(&text).ok()
            }
            _ => None,
        }
    }

    pub fn save(&self, meeting: &Meeting) -> io::Result<()> {
        let text = serde_json::to_vec_pretty(meeting)?;
        write_private(&self.index(&meeting.id), &text)
    }

    pub fn remove(&self, id: &str) -> io::Result<()> {
        if !Self::is_id(id) {
            return Err(io::ErrorKind::NotFound.into());
        }
        self.drop_sound(id);
        let _ = fs::remove_file(self.document(id));
        let _ = fs::remove_file(self.dir.join(format!("{id}.wav")));
        fs::remove_file(self.index(id))
    }

    fn drop_sound(&self, id: &str) {
        for side in SIDES {
            let _ = fs::remove_file(self.sound(id, side));
        }
    }

    /// Recordings that were under way when the service ended are listed like
    /// any other, to be written down by hand.
    pub fn recover(&self) -> usize {
        let mut found = 0;
        for entry in fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some(id) = name.strip_suffix(".mine.pcm").filter(|id| Self::is_id(id)) else {
                continue;
            };
            if self.index(id).exists() {
                continue;
            }
            let bytes = entry.metadata().map_or(0, |meta| meta.len());
            let meeting = Meeting {
                id: id.to_string(),
                seconds: bytes as f64 / SECOND as f64,
                error: "The recording was cut short.".into(),
                ..Meeting::default()
            };
            found += usize::from(self.save(&meeting).is_ok());
        }
        found
    }
}

// --- recording --------------------------------------------------------------

/// One side: kept on the wall clock, so that the two stay together however
/// often a headset comes and goes.
struct Side {
    heard: Arc<Mutex<f64>>,
    bytes: Arc<AtomicU64>,
    thread: JoinHandle<Result<(), String>>,
}

pub struct Recorder {
    pub id: String,
    sides: Vec<Side>,
    stop: Arc<AtomicBool>,
}

impl Recorder {
    pub fn start(shelf: &Shelf, settings: &Meetings, microphone: &str) -> Result<Recorder, String> {
        let output = match settings.output.as_str() {
            "" => "@DEFAULT_MONITOR@".to_string(),
            output => format!("{output}.monitor"),
        };
        let own = match settings.source.as_str() {
            "" => microphone,
            own => own,
        };
        Self::capture(shelf, |side| {
            let device = if side == "mine" { own } else { &output };
            let mut command = vec!["parec".to_string()];
            command
                .extend(["--record", "--raw", "--channels=1", "--format=s16le"].map(String::from));
            command.push(format!("--rate={RATE}"));
            command.push("--latency-msec=64".into());
            command.push("--client-name=mdikte meeting".into());
            if !device.is_empty() {
                command.push(format!("--device={device}"));
            }
            command
        })
    }

    fn capture(shelf: &Shelf, command: impl Fn(&str) -> Vec<String>) -> Result<Recorder, String> {
        let id = Local::now().format("%Y%m%d-%H%M%S").to_string();
        // Makes the directory, readable by the user alone.
        write_private(&shelf.dir.join(".keep"), b"").map_err(|why| why.to_string())?;
        let stop = Arc::new(AtomicBool::new(false));
        let began = Instant::now();
        let mut sides = Vec::new();
        for side in SIDES {
            let path = shelf.sound(&id, side);
            let file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&path)
                .map_err(|why| format!("{}: {why}", path.display()))?;
            let heard = Arc::new(Mutex::new(0.0));
            let bytes = Arc::new(AtomicU64::new(0));
            let (level, count, over) = (heard.clone(), bytes.clone(), stop.clone());
            let command = command(side);
            sides.push(Side {
                heard,
                bytes,
                thread: thread::spawn(move || keep(&command, file, began, &level, &count, &over)),
            });
        }
        Ok(Recorder { id, sides, stop })
    }

    /// The loudest since the last time, yours and theirs.
    pub fn levels(&self) -> [f64; 2] {
        let mut levels = [0.0; 2];
        for (level, side) in levels.iter_mut().zip(&self.sides) {
            *level =
                std::mem::take(&mut *side.heard.lock().unwrap_or_else(PoisonError::into_inner));
        }
        levels
    }

    pub fn seconds(&self) -> f64 {
        let bytes = |side: &Side| side.bytes.load(Ordering::Relaxed);
        self.sides.iter().map(bytes).max().unwrap_or(0) as f64 / SECOND as f64
    }

    /// End it and list it.
    pub fn stop(self, shelf: &Shelf) -> Result<Meeting, String> {
        let seconds = self.seconds();
        self.stop.store(true, Ordering::Relaxed);
        let mut whys = Vec::new();
        for side in self.sides {
            if let Ok(Err(why)) = side.thread.join() {
                whys.push(why);
            }
        }
        if seconds < 1.0 {
            shelf.drop_sound(&self.id);
            return Err(whys
                .into_iter()
                .next()
                .unwrap_or_else(|| "nothing was recorded".into()));
        }
        let meeting = Meeting {
            id: self.id,
            seconds,
            error: whys.join(" "),
            ..Meeting::default()
        };
        shelf.save(&meeting).map_err(|why| why.to_string())?;
        Ok(meeting)
    }

    /// End it and keep nothing.
    pub fn cancel(self, shelf: &Shelf) {
        self.stop.store(true, Ordering::Relaxed);
        for side in self.sides {
            let _ = side.thread.join();
        }
        shelf.drop_sound(&self.id);
    }
}

/// Write what `command` records until told to stop. One that ends by itself is
/// started again, and what was missed meanwhile becomes silence.
fn keep(
    command: &[String],
    mut file: File,
    began: Instant,
    level: &Mutex<f64>,
    count: &AtomicU64,
    stop: &AtomicBool,
) -> Result<(), String> {
    let (program, arguments) = command.split_first().ok_or("no recorder")?;
    let mut written = 0usize;
    let mut tries = 0;
    let mut heard_any = false;
    let mut why = String::new();
    while !stop.load(Ordering::Relaxed) && tries < 20 {
        tries += 1;
        let child = Command::new(program)
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let mut child = match child {
            Ok(child) => child,
            Err(failed) => return Err(format!("{program}: {failed}")),
        };
        let (send, chunks) = std::sync::mpsc::channel::<Vec<u8>>();
        if let Some(mut pipe) = child.stdout.take() {
            thread::spawn(move || {
                let mut chunk = vec![0; CHUNK];
                while pipe.read_exact(&mut chunk).is_ok() && send.send(chunk.clone()).is_ok() {}
            });
        }
        while !stop.load(Ordering::Relaxed) {
            let chunk = match chunks.recv_timeout(Duration::from_millis(200)) {
                Ok(chunk) => chunk,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            };
            heard_any = true;
            tries = 0;
            let due = (began.elapsed().as_secs_f64() * RATE as f64) as usize * 2;
            let missing = due.saturating_sub(written + chunk.len());
            let result = if missing > SECOND {
                written += missing;
                io::copy(&mut io::repeat(0).take(missing as u64), &mut file).map(drop)
            } else {
                Ok(())
            }
            .and_then(|()| file.write_all(&chunk));
            if let Err(failed) = result {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("The recording could not be written: {failed}"));
            }
            written += chunk.len();
            count.store(written as u64, Ordering::Relaxed);
            let (peak, _) = record::levels(&chunk);
            let mut level = level.lock().unwrap_or_else(PoisonError::into_inner);
            *level = level.max(peak);
        }
        let _ = child.kill();
        let ended = child.wait();
        if !stop.load(Ordering::Relaxed) {
            why = ended.map_or_else(|failed| failed.to_string(), |status| status.to_string());
            thread::sleep(Duration::from_millis(500));
        }
    }
    if heard_any || stop.load(Ordering::Relaxed) {
        Ok(())
    } else {
        Err(format!("{program} does not record: {why}"))
    }
}

// --- from the recording to the minutes ----------------------------------------

/// What writes the minutes.
pub trait Secretary: Ears {
    fn minutes(&self, transcript: &str, rules: &str, stop: &Stop) -> Result<String, Error>;
    /// Its name, for the list.
    fn name(&self) -> String;
}

/// Take a meeting on from where it stopped. What went wrong is in the row that
/// comes back, which is stored already.
pub fn write_down(
    mut meeting: Meeting,
    shelf: &Shelf,
    config: &Config,
    store: &Store,
    secretary: &dyn Secretary,
    stop: &Stop,
    say: &dyn Fn(&str),
) -> Result<Meeting, Error> {
    let settings = &config.meetings;
    let result = (|| {
        let kept = fs::read_to_string(shelf.document(&meeting.id)).unwrap_or_default();
        let mut transcript = match meeting.step {
            Step::Recorded => "",
            _ => transcript_in(&kept),
        }
        .to_string();
        if transcript.is_empty() {
            transcript = listen(&meeting.id, shelf, config, store, secretary, stop, say)?;
            if settings.edit {
                transcript = put_right(&transcript, config, store, secretary, stop, say)?;
            }
            write(shelf, &meeting, "", &transcript)?;
            meeting.step = Step::Transcribed;
            let _ = shelf.save(&meeting);
        }
        say("Writing the minutes…");
        let rules = rules(settings, config.language == "tr");
        let minutes = secretary.minutes(&transcript, &rules, stop)?;
        let (title, minutes) = split_title(&minutes);
        meeting.title = title.to_string();
        meeting.minutes_by = secretary.name();
        write(shelf, &meeting, minutes, &transcript)?;
        meeting.step = Step::Done;
        Ok(())
    })();
    let result: Result<(), Error> = result;
    meeting.error = match &result {
        Ok(()) => String::new(),
        Err(why) if why.stopped => "Stopped.".into(),
        Err(why) => why.message.clone(),
    };
    if result.is_ok() {
        if settings.keep_audio {
            keep_wav(shelf, &meeting.id);
        }
        shelf.drop_sound(&meeting.id);
    }
    let _ = shelf.save(&meeting);
    result.map(|()| meeting)
}

fn write(shelf: &Shelf, meeting: &Meeting, minutes: &str, transcript: &str) -> Result<(), Error> {
    let text = document(meeting, minutes, transcript);
    write_private(&shelf.document(&meeting.id), text.as_bytes())
        .map_err(|why| Error::new(format!("The minutes could not be written: {why}")))
}

fn names(settings: &Meetings, turkish: bool) -> [String; 2] {
    let own = |name: &str, english: &str, in_turkish: &str| match name.trim() {
        "" if turkish => in_turkish.to_string(),
        "" => english.to_string(),
        name => name.to_string(),
    };
    [
        own(&settings.my_name, "Me", "Ben"),
        own(&settings.their_name, "Other side", "Karşı taraf"),
    ]
}

/// Everybody who was named, once.
fn people(settings: &Meetings) -> Vec<String> {
    let mut people: Vec<String> = Vec::new();
    for name in [settings.my_name.as_str(), settings.their_name.as_str()]
        .into_iter()
        .chain(settings.participants.iter().map(String::as_str))
        .map(str::trim)
    {
        let known = people
            .iter()
            .any(|p| p.to_lowercase() == name.to_lowercase());
        if !name.is_empty() && !known {
            people.push(name.to_string());
        }
    }
    people
}

fn rules(settings: &Meetings, turkish: bool) -> String {
    let mut rules = prompts::own_or(&settings.prompt, "meeting", turkish);
    let people = people(settings);
    if !people.is_empty() {
        rules += &prompts::text("participants-rule", turkish)
            .replace("{participants}", &people.join("\n"));
    }
    rules
}

fn listen(
    id: &str,
    shelf: &Shelf,
    config: &Config,
    store: &Store,
    ears: &dyn Ears,
    stop: &Stop,
    say: &dyn Fn(&str),
) -> Result<String, Error> {
    let people = people(&config.meetings).join(", ");
    let hint = [people.clone(), store.dictionary().hint(people.len() + 2)]
        .iter()
        .filter(|part| !part.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    let mut sides = [Vec::new(), Vec::new()];
    for (n, side) in SIDES.iter().enumerate() {
        let path = shelf.sound(id, side);
        let pcm =
            fs::read(&path).map_err(|why| Error::new(format!("The recording is gone: {why}")))?;
        let who = if n == 0 { "you" } else { "the others" };
        for (from, to) in spoken_parts(&pcm, config) {
            let part = Sound {
                pcm: pcm[from..to].to_vec(),
                levels: Vec::new(),
            };
            let offset = from as f64 / SECOND as f64;
            let say = |stage: &str| say(&stage.replace("Transcribing", &format!("Hearing {who}")));
            let (lines, failed) = files::lines_of(&part, &hint, ears, stop, &say);
            if let Some(why) = failed {
                return Err(why);
            }
            sides[n].extend(lines.into_iter().map(|line| Line {
                start: line.start + offset,
                end: line.end + offset,
                ..line
            }));
        }
    }
    let [mine, theirs] = sides;
    if mine.is_empty() && theirs.is_empty() {
        return Err(Error::new("Nobody speaks in this recording."));
    }
    let names = names(&config.meetings, config.language == "tr");
    Ok(render(&turns(mine, theirs), &names))
}

/// The stretches of a recording in which somebody speaks, in bytes. Silence is
/// not sent: it costs time, whisper makes up words for it, and it takes the
/// first sentence after it for the beginning of the silence.
fn spoken_parts(pcm: &[u8], config: &Config) -> Vec<(usize, usize)> {
    let settings = &config.recording;
    let levels: Vec<f64> = pcm
        .chunks(CHUNK)
        .map(|chunk| record::levels(chunk).1)
        .collect();
    let stats = vad::analyse(&levels, CHUNK_SECONDS, settings.speech_margin_db);
    let speech = (stats.noise_db + settings.speech_margin_db).max(settings.silence_db);
    let chunks = |seconds: f64| (seconds / CHUNK_SECONDS) as usize;
    let gap = chunks(PART_GAP);
    // (first, last, how many of them are speech)
    let mut parts: Vec<(usize, usize, usize)> = Vec::new();
    for (n, _) in levels
        .iter()
        .enumerate()
        .filter(|(_, level)| vad::to_db(**level) >= speech)
    {
        match parts.last_mut() {
            Some((_, last, spoken)) if n - *last <= gap => {
                *last = n;
                *spoken += 1;
            }
            _ => parts.push((n, n, 1)),
        }
    }
    let margin = chunks(0.3);
    parts
        .into_iter()
        .filter(|(.., spoken)| *spoken as f64 * CHUNK_SECONDS >= settings.min_voiced_seconds)
        .map(|(first, last, _)| {
            (
                first.saturating_sub(margin) * CHUNK,
                pcm.len().min((last + 1 + margin) * CHUNK),
            )
        })
        .collect()
}

fn put_right(
    transcript: &str,
    config: &Config,
    store: &Store,
    ears: &dyn Ears,
    stop: &Stop,
    say: &dyn Fn(&str),
) -> Result<String, Error> {
    let rules = Cleanup {
        custom: &config.editing.prompt,
        glossary: &store.dictionary().glossary(),
        turkish: config.language == "tr",
        timestamps: true,
        speakers: true,
        ..Cleanup::default()
    }
    .prompt();
    match files::edit(transcript, true, &rules, ears, stop, say) {
        Err(why) if !why.stopped => {
            // The minutes can be written from what was heard as well.
            eprintln!("mdikte: the transcript was not put right: {why}");
            Ok(transcript.to_string())
        }
        done => done,
    }
}

/// (start, side, text)
type Turn = (f64, usize, String);

/// One timeline: what is an echo dropped, and what one side says in a row
/// joined.
fn turns(mine: Vec<Line>, theirs: Vec<Line>) -> Vec<Turn> {
    let mut all: Vec<(Line, usize)> = mine
        .into_iter()
        .filter(|line| !is_echo(line, &theirs))
        .map(|line| (line, 0))
        .collect();
    all.extend(theirs.iter().cloned().map(|line| (line, 1)));
    all.sort_by(|(a, _), (b, _)| a.start.total_cmp(&b.start));
    let mut turns: Vec<Turn> = Vec::new();
    let mut ended = 0.0;
    for (line, side) in all {
        match turns.last_mut() {
            Some((_, last, text)) if *last == side && line.start - ended <= TURN_GAP => {
                text.push(' ');
                text.push_str(&line.text);
                ended = line.end.max(ended);
            }
            _ => {
                ended = line.end;
                turns.push((line.start, side, line.text));
            }
        }
    }
    turns
}

fn is_echo(line: &Line, theirs: &[Line]) -> bool {
    let plain = |text: &str| -> String {
        text.to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric() || c.is_whitespace())
            .collect()
    };
    let mine = plain(&line.text);
    if mine.trim().is_empty() {
        return true;
    }
    let length = (line.end - line.start).max(0.01);
    theirs.iter().any(|their| {
        let shared = line.end.min(their.end) - line.start.max(their.start);
        shared / length >= ECHO_OVERLAP
            && difflib::ratio(&mine, &plain(&their.text)) >= ECHO_LIKENESS
    })
}

fn render(turns: &[Turn], names: &[String; 2]) -> String {
    let lines: Vec<String> = turns
        .iter()
        .map(|(start, side, text)| format!("[{}] {}: {}", clock(*start), names[*side], text.trim()))
        .collect();
    lines.join("\n")
}

fn split_title(minutes: &str) -> (&str, &str) {
    let minutes = minutes.trim();
    let (head, rest) = minutes.split_once('\n').unwrap_or((minutes, ""));
    match head.strip_prefix('#') {
        Some(title) => (title.trim_start_matches('#').trim(), rest.trim()),
        None => ("", minutes),
    }
}

fn document(meeting: &Meeting, minutes: &str, transcript: &str) -> String {
    let title = match meeting.title.as_str() {
        "" => "Meeting",
        title => title,
    };
    let length = match meeting.seconds as u64 / 60 {
        minutes @ 0..60 => format!("{minutes} min"),
        minutes => format!("{} h {} min", minutes / 60, minutes % 60),
    };
    let minutes = match minutes.trim() {
        "" => String::new(),
        minutes => format!("{minutes}\n\n---\n\n"),
    };
    format!(
        "# {title}\n\n*{} · {length}*\n\n{minutes}{MARK}\n## Transcript\n\n{}\n",
        meeting.when(),
        transcript.trim()
    )
}

fn transcript_in(document: &str) -> &str {
    let after = document.split_once(MARK).map_or("", |(_, after)| after);
    after
        .trim()
        .strip_prefix("## Transcript")
        .unwrap_or(after)
        .trim()
}

/// Both sides in one file, yours on the left.
fn keep_wav(shelf: &Shelf, id: &str) {
    let read = |side: &str| fs::read(shelf.sound(id, side)).unwrap_or_default();
    let (left, right) = (read("mine"), read("theirs"));
    let mut both = Vec::with_capacity(left.len().max(right.len()) * 2);
    let sample = |side: &[u8], at: usize| match side.get(at..at + 2) {
        Some(sample) => [sample[0], sample[1]],
        None => [0, 0],
    };
    for at in (0..left.len().max(right.len())).step_by(2) {
        both.extend(sample(&left, at));
        both.extend(sample(&right, at));
    }
    let path = shelf.dir.join(format!("{id}.wav"));
    if let Err(why) = write_private(&path, &record::wav(&both, 2)) {
        eprintln!("mdikte: the recording was not kept: {why}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(start: f64, end: f64, text: &str) -> Line {
        Line {
            start,
            end,
            text: text.into(),
            ..Line::default()
        }
    }

    #[test]
    fn the_speakers_heard_by_the_microphone_are_not_you() {
        let theirs = vec![
            line(0.0, 3.0, "Merhaba, nasılsınız?"),
            line(9.0, 10.0, "Peki."),
        ];
        let mine = vec![
            line(0.2, 3.1, "merhaba nasılsınız"),
            line(4.0, 5.0, "İyiyim."),
            line(6.0, 7.0, "Ya siz?"),
        ];
        let names = ["Ben".to_string(), "Ali".to_string()];
        assert_eq!(
            render(&turns(mine, theirs), &names),
            "[00:00] Ali: Merhaba, nasılsınız?\n[00:04] Ben: İyiyim. Ya siz?\n[00:09] Ali: Peki."
        );
    }

    #[test]
    fn only_what_is_spoken_is_sent_and_from_where_it_begins() {
        let quiet = |seconds: usize| vec![0u8; seconds * SECOND];
        // Words with pauses between them.
        let words = |seconds: usize| -> Vec<u8> {
            (0..seconds * SECOND / CHUNK)
                .flat_map(|n| [if n % 5 == 0 { 0 } else { 0x20 }; CHUNK])
                .collect()
        };
        let click = [vec![0x20; CHUNK], quiet(5)].concat();
        let pcm = [
            quiet(12),
            words(6),
            quiet(2),
            words(3),
            quiet(9),
            click,
            words(2),
        ]
        .concat();
        let seconds: Vec<(f64, f64)> = spoken_parts(&pcm, &Config::default())
            .iter()
            .map(|(from, to)| (*from as f64 / SECOND as f64, *to as f64 / SECOND as f64))
            .collect();
        assert_eq!(seconds.len(), 2, "{seconds:?}");
        assert!((11.5..12.1).contains(&seconds[0].0), "{seconds:?}");
        assert!((22.9..23.5).contains(&seconds[0].1), "{seconds:?}");
        assert!((36.5..37.3).contains(&seconds[1].0), "{seconds:?}");
        assert!(spoken_parts(&quiet(30), &Config::default()).is_empty());
    }

    #[test]
    fn a_transcript_is_found_again_in_its_document() {
        let meeting = Meeting {
            id: "20270102-141500".into(),
            title: "Depo".into(),
            seconds: 3900.0,
            ..Meeting::default()
        };
        let text = document(&meeting, "## Summary\nx", "[00:00] Ben: a\n[00:03] Ali: b");
        assert!(text.starts_with("# Depo\n\n*2027-01-02 14:15 · 1 h 5 min*\n"));
        assert_eq!(transcript_in(&text), "[00:00] Ben: a\n[00:03] Ali: b");
        assert_eq!(transcript_in("something else"), "");
    }

    #[test]
    fn the_minutes_begin_with_their_title() {
        assert_eq!(split_title("# Depo\n\nx\ny"), ("Depo", "x\ny"));
        assert_eq!(split_title("x\ny"), ("", "x\ny"));
    }

    #[test]
    fn an_id_from_outside_cannot_name_another_file() {
        let dir = tempfile::tempdir().unwrap();
        let shelf = Shelf::new(dir.path());
        for id in ["../../etc/passw", "20270102-14150", "", "last/../x-12345"] {
            assert!(shelf.find(id).is_none());
            assert!(shelf.remove(id).is_err());
        }
    }

    /// Hears one line in everything that is not silent.
    struct Deaf {
        fail_minutes: bool,
    }

    impl Ears for Deaf {
        fn lines(&self, sound: &Sound, _: &str, _: &Stop) -> Result<Vec<Line>, Error> {
            Ok(vec![line(0.0, sound.seconds(), "Merhaba.")])
        }
        fn words(&self, _: &Sound, _: &str, _: &Stop) -> Result<String, Error> {
            Ok(String::new())
        }
        fn gives_times(&self) -> bool {
            true
        }
        fn edit(&self, text: &str, _: &str, _: &Stop) -> Result<String, Error> {
            Ok(text.to_string())
        }
    }

    impl Secretary for Deaf {
        fn minutes(&self, transcript: &str, _: &str, _: &Stop) -> Result<String, Error> {
            if self.fail_minutes {
                return Err(Error::new("offline"));
            }
            Ok(format!("# Selam\n{transcript}"))
        }
        fn name(&self) -> String {
            "test".into()
        }
    }

    #[test]
    fn a_recording_becomes_minutes_and_a_failure_costs_only_the_last_step() {
        let dir = tempfile::tempdir().unwrap();
        let (shelf, store) = (Shelf::new(dir.path()), Store::new(dir.path()));
        // Mine: loud and quiet in turn; theirs: nothing at all.
        let recorder = Recorder::capture(&shelf, |side| {
            let script = if side == "mine" {
                "for i in 1 2 3 4 5 6 7 8; do head -c 2048 /dev/zero; \
                 head -c 6144 /dev/urandom; sleep 0.1; done; exec sleep 9"
            } else {
                "exec sleep 9"
            };
            ["sh", "-c", script].map(String::from).into()
        })
        .unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        while recorder.seconds() < 2.0 && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        assert!(recorder.levels()[0] > 0.5);
        let meeting = recorder.stop(&shelf).unwrap();
        assert!((2.0..3.0).contains(&meeting.seconds), "{}", meeting.seconds);

        let config = Config::default();
        let run = |meeting: Meeting, fail_minutes: bool| {
            write_down(
                meeting,
                &shelf,
                &config,
                &store,
                &Deaf { fail_minutes },
                &Stop::default(),
                &|_| {},
            )
        };
        assert!(run(meeting, true).is_err());
        let failed = shelf.find("last").unwrap();
        assert_eq!(
            (failed.step, failed.error.as_str()),
            (Step::Transcribed, "offline")
        );
        // The recording is not needed any more, and the transcript is there.
        shelf.drop_sound(&failed.id);
        let done = run(failed, false).unwrap();
        assert_eq!((done.step, done.title.as_str()), (Step::Done, "Selam"));
        let text = fs::read_to_string(shelf.document(&done.id)).unwrap();
        assert!(text.contains("[00:00] Me: Merhaba."), "{text}");
        shelf.remove(&done.id).unwrap();
        assert!(shelf.list().is_empty());
    }

    #[test]
    fn a_recorder_that_comes_back_leaves_a_gap_and_not_a_shift() {
        let dir = tempfile::tempdir().unwrap();
        let shelf = Shelf::new(dir.path());
        // Every start hands over a little and ends.
        let recorder = Recorder::capture(&shelf, |_| {
            ["sh", "-c", "sleep 1.2; head -c 2048 /dev/urandom"]
                .map(String::from)
                .into()
        })
        .unwrap();
        thread::sleep(Duration::from_millis(3600));
        let meeting = recorder.stop(&shelf).unwrap();
        assert!((2.4..3.8).contains(&meeting.seconds), "{}", meeting.seconds);
    }

    #[test]
    fn a_meeting_cut_short_by_a_crash_is_listed() {
        let dir = tempfile::tempdir().unwrap();
        let shelf = Shelf::new(dir.path());
        fs::create_dir_all(&shelf.dir).unwrap();
        fs::write(shelf.sound("20270102-141500", "mine"), vec![0; SECOND * 2]).unwrap();
        assert_eq!(shelf.recover(), 1);
        assert_eq!(shelf.recover(), 0);
        assert_eq!(shelf.find("last").unwrap().seconds, 2.0);
    }
}
