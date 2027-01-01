//! Sound from the microphone, and how loud it is while it arrives.
//!
//! The capturing is done by the sound server's own recorder, which writes raw
//! samples to a pipe. A recording is kept in memory and never touches a disk
//! unless the user asked to keep the audio.

use std::io::{BufRead, BufReader, Read};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use margo_fs::path::on_path;
use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;

/// What whisper listens at.
pub const RATE: usize = 16_000;
const SAMPLE_BYTES: usize = 2;
const CHUNK_FRAMES: usize = 1024;
const CHUNK_BYTES: usize = CHUNK_FRAMES * SAMPLE_BYTES;
/// How much time one level stands for.
pub const CHUNK_SECONDS: f64 = CHUNK_FRAMES as f64 / RATE as f64;
/// Less than this is a stray key press and not speech.
const MIN_FRAMES: usize = RATE / 4;

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// The peak of the newest chunk, 0 to 1. The first one says that the
    /// microphone is open.
    Level(f64),
    /// The longest a recording may be was reached; what was said is waiting for
    /// [`Recording::stop`].
    Full,
    /// The recorder ended by itself. `captured` when there is sound worth
    /// keeping all the same.
    Died { captured: bool, reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Neither `parec` nor `pw-record` is here.
    NoRecorder,
    Start(String),
    TooShort,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NoRecorder => f.write_str("parec or pw-record not found"),
            Error::Start(why) => write!(f, "could not start recording: {why}"),
            Error::TooShort => f.write_str("recording too short, speak for at least 0.3 s"),
        }
    }
}

impl std::error::Error for Error {}

/// What was recorded: samples of 16 bits, one channel, at [`RATE`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sound {
    pub pcm: Vec<u8>,
    /// The loudness of each chunk, for the silence check.
    pub levels: Vec<f64>,
}

impl Sound {
    pub fn seconds(&self) -> f64 {
        (self.pcm.len() / SAMPLE_BYTES) as f64 / RATE as f64
    }

    pub fn wav(&self) -> Vec<u8> {
        wav(&self.pcm, 1)
    }
}

/// What a service takes in one request is 20 MB at the least, and sound grows
/// by a third on the way. This many seconds stay well below it.
const PIECE_SECONDS: usize = 420;
/// Where a longer recording may be cut: at the quietest spot of this much.
const CUT_SECONDS: usize = 15;

impl Sound {
    /// In parts that fit one request, cut where nobody speaks.
    pub fn quiet_pieces(&self) -> Vec<Sound> {
        const SECOND: usize = RATE * 2;
        const STEP: usize = SECOND / 10;
        let mut rest = self.pcm.as_slice();
        let mut parts = Vec::new();
        while rest.len() > PIECE_SECONDS * SECOND {
            let end = PIECE_SECONDS * SECOND;
            let loudness = |at: &usize| -> u64 {
                rest[*at..*at + STEP]
                    .chunks_exact(2)
                    .map(|s| u64::from(i16::from_le_bytes([s[0], s[1]]).unsigned_abs()))
                    .sum()
            };
            let cut = (end - CUT_SECONDS * SECOND..end)
                .step_by(STEP)
                .min_by_key(loudness)
                .unwrap_or(end);
            let (part, after) = rest.split_at(cut + STEP / 4 * 2);
            parts.push(part);
            rest = after;
        }
        parts.push(rest);
        parts
            .into_iter()
            .map(|pcm| Sound {
                pcm: pcm.to_vec(),
                levels: Vec::new(),
            })
            .collect()
    }
}

/// Samples of 16 bits at [`RATE`] as a WAV file.
pub fn wav(pcm: &[u8], channels: u16) -> Vec<u8> {
    let frame = channels * SAMPLE_BYTES as u16;
    let mut out = Vec::with_capacity(44 + pcm.len());
    out.extend(b"RIFF");
    out.extend((36 + pcm.len() as u32).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(channels.to_le_bytes());
    out.extend((RATE as u32).to_le_bytes());
    out.extend((RATE as u32 * u32::from(frame)).to_le_bytes());
    out.extend(frame.to_le_bytes());
    out.extend((SAMPLE_BYTES as u16 * 8).to_le_bytes());
    out.extend(b"data");
    out.extend((pcm.len() as u32).to_le_bytes());
    out.extend(pcm);
    out
}

/// (peak, loudness) from 0 to 1. The peak moves the indicator's bars, the
/// loudness is what the silence check goes by.
pub fn levels(chunk: &[u8]) -> (f64, f64) {
    let (samples, _) = chunk.as_chunks::<SAMPLE_BYTES>();
    if samples.is_empty() {
        return (0.0, 0.0);
    }
    let (mut peak, mut power) = (0, 0.0);
    for sample in samples {
        let sample = i16::from_le_bytes(*sample);
        peak = peak.max(sample.unsigned_abs());
        power += f64::from(sample) * f64::from(sample);
    }
    let rms = (power / samples.len() as f64).sqrt();
    (f64::from(peak) / 32768.0, rms / 32768.0)
}

/// The command that writes the samples of `target`, a source's name or empty
/// for the default one. parec first: it is told to hand over a chunk at a time,
/// where it would hold two seconds back otherwise.
fn command(target: &str) -> Option<Vec<String>> {
    let mut argv: Vec<String> = if on_path("parec") {
        let latency = format!("--latency-msec={}", (CHUNK_SECONDS * 1000.0) as u32);
        [
            "parec",
            "--record",
            "--raw",
            "--channels=1",
            "--format=s16le",
        ]
        .map(String::from)
        .into_iter()
        .chain([latency])
        .collect()
    } else if on_path("pw-record") {
        ["pw-record", "--raw", "--channels=1", "--format=s16"]
            .map(String::from)
            .into()
    } else {
        return None;
    };
    argv.push(format!("--rate={RATE}"));
    let parec = argv[0] == "parec";
    if !target.is_empty() {
        let option = if parec { "device" } else { "target" };
        argv.push(format!("--{option}={target}"));
    }
    if !parec {
        argv.push("-".into());
    }
    Some(argv)
}

#[derive(Default)]
struct Shared {
    sound: Mutex<Sound>,
    paused: AtomicBool,
    /// We are ending it, so its end is no news.
    stopping: AtomicBool,
}

impl Shared {
    fn sound(&self) -> MutexGuard<'_, Sound> {
        self.sound.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A recording under way. Dropping it closes the microphone and forgets what
/// was said.
pub struct Recording {
    recorder: Child,
    shared: Arc<Shared>,
    /// Hears from the reading thread once the last sample is in.
    done: Receiver<()>,
}

impl Recording {
    pub fn start(target: &str, max_seconds: u32, events: Sender<Event>) -> Result<Self, Error> {
        let argv = command(target).ok_or(Error::NoRecorder)?;
        Self::run(&argv, max_seconds, events)
    }

    fn run(argv: &[String], max_seconds: u32, events: Sender<Event>) -> Result<Self, Error> {
        let (program, arguments) = argv.split_first().ok_or(Error::NoRecorder)?;
        let mut recorder = Command::new(program)
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|why| Error::Start(why.to_string()))?;
        let shared = Arc::new(Shared::default());
        let (finished, done) = mpsc::channel();
        if let (Some(stdout), Some(stderr)) = (recorder.stdout.take(), recorder.stderr.take()) {
            // Read all along, or a recorder that keeps complaining would block
            // on a full pipe.
            let (said, last_words) = mpsc::channel();
            thread::spawn(move || {
                let lines = BufReader::new(stderr).lines().map_while(Result::ok);
                let _ = said.send(lines.filter(|line| !line.trim().is_empty()).last());
            });
            let shared = shared.clone();
            let max_bytes = max_seconds as usize * RATE * SAMPLE_BYTES;
            thread::spawn(move || {
                read(stdout, &shared, max_bytes, &events, &last_words);
                let _ = finished.send(());
            });
        }
        Ok(Recording {
            recorder,
            shared,
            done,
        })
    }

    /// Stop taking sound in without letting go of the microphone: another
    /// program could take it in the meantime, and the recording would be lost.
    pub fn pause(&self, on: bool) {
        self.shared.paused.store(on, Ordering::Relaxed);
    }

    pub fn paused(&self) -> bool {
        self.shared.paused.load(Ordering::Relaxed)
    }

    /// How much has been recorded, pauses left out.
    pub fn seconds(&self) -> f64 {
        self.shared.sound().seconds()
    }

    pub fn stop(mut self) -> Result<Sound, Error> {
        self.end();
        // What is still in the pipe belongs to the recording.
        let _ = self.done.recv_timeout(Duration::from_secs(2));
        let mut sound = std::mem::take(&mut *self.shared.sound());
        sound
            .pcm
            .truncate(sound.pcm.len() / SAMPLE_BYTES * SAMPLE_BYTES);
        if sound.pcm.len() < MIN_FRAMES * SAMPLE_BYTES {
            return Err(Error::TooShort);
        }
        Ok(sound)
    }

    fn end(&mut self) {
        self.shared.stopping.store(true, Ordering::Relaxed);
        if matches!(self.recorder.try_wait(), Ok(Some(_))) {
            return;
        }
        let _ = kill(Pid::from_raw(self.recorder.id() as i32), Signal::SIGINT);
        let deadline = Instant::now() + Duration::from_millis(1500);
        while Instant::now() < deadline {
            if matches!(self.recorder.try_wait(), Ok(Some(_))) {
                return;
            }
            thread::sleep(Duration::from_millis(5));
        }
        let _ = self.recorder.kill();
        let _ = self.recorder.wait();
    }
}

impl Drop for Recording {
    fn drop(&mut self) {
        self.end();
    }
}

fn read(
    mut stdout: impl Read,
    shared: &Shared,
    max_bytes: usize,
    events: &Sender<Event>,
    last_words: &Receiver<Option<String>>,
) {
    let mut chunk = Vec::with_capacity(CHUNK_BYTES);
    loop {
        chunk.clear();
        // A pipe hands over whatever it has; a level is worth a whole chunk.
        let read = stdout
            .by_ref()
            .take(CHUNK_BYTES as u64)
            .read_to_end(&mut chunk);
        if read.is_err() || chunk.is_empty() {
            break;
        }
        if shared.paused.load(Ordering::Relaxed) {
            continue; // read all the same, or the recorder would block
        }
        let (peak, loudness) = levels(&chunk);
        let full = {
            let mut sound = shared.sound();
            sound.pcm.extend_from_slice(&chunk);
            sound.levels.push(loudness);
            sound.pcm.len() >= max_bytes
        };
        let _ = events.send(Event::Level(peak));
        if full {
            shared.stopping.store(true, Ordering::Relaxed);
            let _ = events.send(Event::Full);
            return;
        }
    }
    if !shared.stopping.load(Ordering::Relaxed) {
        let reason = last_words.recv_timeout(Duration::from_millis(500));
        let _ = events.send(Event::Died {
            captured: !shared.sound().pcm.is_empty(),
            reason: reason.ok().flatten().unwrap_or_default(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A recording through a shell script instead of the microphone. What has
    /// to hear the signal is `exec`ed.
    fn record(script: &str, max_seconds: u32) -> (Recording, Receiver<Event>) {
        let (events, heard) = mpsc::channel();
        let argv = ["sh", "-c", script].map(String::from);
        (Recording::run(&argv, max_seconds, events).unwrap(), heard)
    }

    fn next_other_than_level(heard: &Receiver<Event>) -> Event {
        loop {
            match heard.recv_timeout(Duration::from_secs(10)).unwrap() {
                Event::Level(_) => {}
                other => return other,
            }
        }
    }

    #[test]
    fn a_recording_keeps_every_sample_and_a_level_for_each_chunk() {
        let (recording, heard) = record("head -c 32768 /dev/zero; exec sleep 9", 60);
        for _ in 0..16 {
            let event = heard.recv_timeout(Duration::from_secs(10)).unwrap();
            assert_eq!(event, Event::Level(0.0));
        }
        let sound = recording.stop().unwrap();
        assert_eq!((sound.pcm.len(), sound.levels.len()), (32768, 16));
        assert_eq!(sound.seconds(), 1.024);
    }

    #[test]
    fn a_stray_key_press_is_no_recording() {
        let (recording, _heard) = record("exec sleep 9", 60);
        assert_eq!(recording.stop(), Err(Error::TooShort));
    }

    #[test]
    fn the_longest_recording_ends_by_itself_and_is_kept() {
        let (recording, heard) = record("exec cat /dev/zero", 1);
        assert_eq!(next_other_than_level(&heard), Event::Full);
        let seconds = recording.stop().unwrap().seconds();
        assert!((1.0..1.1).contains(&seconds), "{seconds}");
    }

    #[test]
    fn a_recorder_that_fails_says_why() {
        let (_recording, heard) = record("echo 'no such device' >&2; exit 1", 60);
        let died = Event::Died {
            captured: false,
            reason: "no such device".into(),
        };
        assert_eq!(next_other_than_level(&heard), died);
    }

    #[test]
    fn a_microphone_that_goes_away_leaves_what_was_said() {
        let (recording, heard) = record("head -c 32768 /dev/zero", 60);
        assert!(matches!(
            next_other_than_level(&heard),
            Event::Died { captured: true, .. }
        ));
        assert_eq!(recording.stop().unwrap().pcm.len(), 32768);
    }

    #[test]
    fn nothing_said_during_a_pause_is_kept() {
        let (recording, heard) = record("sleep 0.3; head -c 32768 /dev/zero", 60);
        recording.pause(true);
        assert!(matches!(
            next_other_than_level(&heard),
            Event::Died {
                captured: false,
                ..
            }
        ));
        assert_eq!(recording.stop(), Err(Error::TooShort));
    }

    #[test]
    fn giving_up_closes_the_microphone() {
        let (recording, _heard) = record("exec cat /dev/zero", 60);
        let pid = Pid::from_raw(recording.recorder.id() as i32);
        assert!(kill(pid, None).is_ok());
        drop(recording);
        assert!(kill(pid, None).is_err());
    }

    #[test]
    fn levels_are_the_loudest_sample_and_the_average() {
        let chunk: Vec<u8> = [16384i16, -16384]
            .iter()
            .flat_map(|s| s.to_le_bytes())
            .collect();
        assert_eq!(levels(&chunk), (0.5, 0.5));
        assert_eq!(levels(&i16::MIN.to_le_bytes()), (1.0, 1.0));
        assert_eq!(levels(&[7]), (0.0, 0.0));
    }

    #[test]
    fn a_long_recording_is_cut_where_it_is_quiet() {
        let second = RATE * 2;
        let mut pcm = [0x00, 0x20].repeat(RATE * (PIECE_SECONDS + 60));
        let quiet = (PIECE_SECONDS - 8) * second;
        pcm[quiet..quiet + second / 5].fill(0);
        let whole = Sound {
            pcm,
            levels: Vec::new(),
        };
        let parts = whole.quiet_pieces();
        assert_eq!(parts.len(), 2);
        let cut = parts[0].pcm.len();
        assert!((quiet..quiet + second / 5).contains(&cut));
        assert!(cut.is_multiple_of(2));
        assert_eq!(cut + parts[1].pcm.len(), whole.pcm.len());
    }

    #[test]
    fn a_wav_says_what_is_in_it() {
        let wav = wav(&[1, 0, 2, 0], 2);
        assert_eq!(wav.len(), 48);
        assert_eq!(wav[22..24], 2u16.to_le_bytes());
        assert_eq!(wav[24..28], 16_000u32.to_le_bytes());
        assert_eq!(wav[28..32], 64_000u32.to_le_bytes());
        assert_eq!(wav[40..], [4, 0, 0, 0, 1, 0, 2, 0]);
    }
}
