//! What is heard of a recording: a short tone when it begins and ends, and the
//! speakers held silent meanwhile, so that what they play is not written down
//! along with the user.

use std::f64::consts::TAU;
use std::fs;
use std::io::Write;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::Duration;

const RATE: u32 = 48_000;
/// For the tone at the start to be over before the speakers go silent.
const TONE: Duration = Duration::from_millis(220);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    Start,
    Stop,
}

/// Two soft notes, upwards at the start and downwards at the end, as samples.
fn notes(cue: Cue) -> Vec<u8> {
    let (first, second) = match cue {
        Cue::Start => (587.3, 880.0),
        Cue::Stop => (880.0, 587.3),
    };
    let length = f64::from(RATE) * 0.09;
    [first, second]
        .into_iter()
        .flat_map(|pitch| {
            (0..length as u32).flat_map(move |n| {
                let n = f64::from(n);
                // In and out again without a click.
                let swell = (n / length * TAU / 2.0).sin();
                let wave = (TAU * pitch * n / f64::from(RATE)).sin();
                ((wave * swell * 0.16 * f64::from(i16::MAX)) as i16).to_le_bytes()
            })
        })
        .collect()
}

fn play(cue: Cue) {
    let player = Command::new("pacat")
        .args(["--playback", "--raw", "--format=s16le", "--channels=1"])
        .arg(format!("--rate={RATE}"))
        .args(["--latency-msec=30", "--client-name=mdikte"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    match player {
        Ok(mut player) => {
            if let Some(mut stdin) = player.stdin.take() {
                let _ = stdin.write_all(&notes(cue));
            }
            let _ = player.wait();
        }
        Err(why) => eprintln!("mdikte: no tone: {why}"),
    }
}

fn pactl(arguments: &[&str]) -> Option<String> {
    let output = Command::new("pactl")
        .env("LC_ALL", "C")
        .args(arguments)
        .stdin(Stdio::null())
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

enum Order {
    Play(Cue),
    Silence,
    GiveBack,
}

/// One thread does all of it in the order it was asked for: a command takes a
/// tenth of a second, which the microphone must not wait for, and the speakers
/// must not come back before they went.
pub struct Speakers {
    orders: Sender<Order>,
    thread: thread::JoinHandle<()>,
}

impl Speakers {
    /// `dir` is where it is written down which output is silenced, so that
    /// one left behind by a crash comes back at the next start.
    pub fn new(dir: &Path) -> Speakers {
        // Nothing may have been written there yet.
        if let Err(why) = fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)
        {
            eprintln!("mdikte: {}: {why}", dir.display());
        }
        let note = dir.join("silenced");
        let (orders, todo) = mpsc::channel();
        let thread = thread::spawn(move || {
            give_back(&note);
            for order in todo {
                match order {
                    Order::Play(cue) => play(cue),
                    Order::Silence => silence(&note),
                    Order::GiveBack => give_back(&note),
                }
            }
        });
        Speakers { orders, thread }
    }

    /// Wait until everything asked for is done, before the program ends.
    pub fn finish(self) {
        drop(self.orders);
        let _ = self.thread.join();
    }

    pub fn start(&self, cues: bool, mute: bool) {
        if cues {
            let _ = self.orders.send(Order::Play(Cue::Start));
        }
        if mute {
            let _ = self.orders.send(Order::Silence);
        }
    }

    /// The speakers come back whatever the settings say by now.
    pub fn stop(&self, cues: bool) {
        let _ = self.orders.send(Order::GiveBack);
        if cues {
            let _ = self.orders.send(Order::Play(Cue::Stop));
        }
    }
}

/// Mute the output in use. One that the user had muted already is left alone,
/// and stays muted afterwards.
fn silence(note: &Path) {
    let Some(sink) = pactl(&["get-default-sink"]).filter(|sink| !sink.is_empty()) else {
        return;
    };
    let muted = pactl(&["get-sink-mute", &sink]);
    if note.exists() || muted.as_deref() != Some("Mute: no") {
        return;
    }
    // Written first: between the two a crash leaves a note too many and not a
    // silent machine.
    if fs::write(note, &sink).is_ok() && pactl(&["set-sink-mute", &sink, "1"]).is_none() {
        let _ = fs::remove_file(note);
    }
}

fn give_back(note: &Path) {
    let Ok(sink) = fs::read_to_string(note) else {
        return;
    };
    for _ in 0..3 {
        if pactl(&["set-sink-mute", &sink, "0"]).is_some() {
            break;
        }
        thread::sleep(TONE);
    }
    // An output that is gone by now (a headset) is not waited for.
    let _ = fs::remove_file(note);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_is_short_soft_and_begins_and_ends_in_silence() {
        let samples: Vec<i16> = notes(Cue::Start)
            .chunks_exact(2)
            .map(|s| i16::from_le_bytes([s[0], s[1]]))
            .collect();
        let length = samples.len() as f64 / f64::from(RATE);
        assert!(length < TONE.as_secs_f64(), "{length}");
        assert!(
            samples
                .iter()
                .all(|s| s.unsigned_abs() < i16::MAX as u16 / 5)
        );
        assert!(samples[0].abs() < 50 && samples[samples.len() - 1].abs() < 50);
    }
}
