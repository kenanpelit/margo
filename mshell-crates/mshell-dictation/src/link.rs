//! The line to the dictation service. One for the whole shell: the indicator,
//! the pill and the menu all hear the same.

use std::io::{BufRead, BufReader};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use mdikte::service::{self, Paths, Status};
use serde::Deserialize;
use tokio::sync::broadcast;

/// Between two attempts to reach a service that is not running.
const AGAIN: Duration = Duration::from_secs(3);
/// Levels come sixteen times a second; who falls this far behind loses some.
const WAITING: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Done,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub enum Heard {
    /// None when the service is not running.
    Status(Option<Box<Status>>),
    Level {
        level: f64,
        seconds: f64,
    },
    /// Yours and theirs, in a meeting.
    Levels {
        levels: [f64; 2],
        seconds: f64,
    },
    /// To a question about selected text.
    Answer(Answer),
    /// A dictation has ended, or could not begin.
    Notice {
        kind: Outcome,
        text: String,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Answer {
    pub text: String,
    /// Meant to take the place of the selection.
    pub replaces: bool,
    pub warning: String,
}

/// A line of the service's, as it is written.
#[derive(Deserialize)]
#[serde(untagged)]
enum Frame {
    Status { status: Box<Status> },
    Level { level: f64, seconds: f64 },
    Levels { levels: [f64; 2], seconds: f64 },
    Answer { answer: Answer },
    Notice { notice: Notice },
}

#[derive(Deserialize)]
struct Notice {
    kind: Outcome,
    text: String,
}

struct Link {
    heard: broadcast::Sender<Heard>,
    status: Mutex<Option<Box<Status>>>,
}

static LINK: LazyLock<Link> = LazyLock::new(|| {
    thread::spawn(listen);
    Link {
        heard: broadcast::channel(WAITING).0,
        status: Mutex::new(None),
    }
});

impl Link {
    fn status(&self) -> MutexGuard<'_, Option<Box<Status>>> {
        self.status.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn tell(&self, heard: Heard) {
        if let Heard::Status(status) = &heard {
            *self.status() = status.clone();
        }
        // Nobody listening is no failure.
        let _ = self.heard.send(heard);
    }
}

fn listen() {
    let socket = Paths::default().socket;
    loop {
        if let Ok(stream) = service::connect(&socket, "watch") {
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                if let Some(heard) = read(&line) {
                    LINK.tell(heard);
                }
            }
            LINK.tell(Heard::Status(None));
        }
        thread::sleep(AGAIN);
    }
}

fn read(line: &str) -> Option<Heard> {
    Some(match serde_json::from_str(line).ok()? {
        Frame::Status { status } => Heard::Status(Some(status)),
        Frame::Level { level, seconds } => Heard::Level { level, seconds },
        Frame::Levels { levels, seconds } => Heard::Levels { levels, seconds },
        Frame::Answer { answer } => Heard::Answer(answer),
        Frame::Notice { notice } => Heard::Notice {
            kind: notice.kind,
            text: notice.text,
        },
    })
}

/// Everything that happens from now on.
pub fn subscribe() -> broadcast::Receiver<Heard> {
    LINK.heard.subscribe()
}

/// What the service said last, or None when it is not running.
pub fn status() -> Option<Box<Status>> {
    LINK.status().clone()
}

/// Have the service read its settings again, if it is running.
pub fn reload() {
    thread::spawn(|| {
        let _ = service::ask(&Paths::default().socket, "reload");
    });
}

/// Ask the service for something ("toggle", "length short"). What it cannot do
/// is told like an outcome, so that a click is never without an answer.
pub fn request(line: impl Into<String>) {
    let line = line.into();
    thread::spawn(move || {
        let why = match service::ask(&Paths::default().socket, &line) {
            Ok(answer) if answer["ok"] == true => return,
            Ok(answer) => answer["error"].as_str().unwrap_or("it did not work").into(),
            Err(why) => why,
        };
        LINK.tell(Heard::Notice {
            kind: Outcome::Error,
            text: why,
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_service_s_lines_are_understood() {
        let status = serde_json::to_value(Status::default()).unwrap();
        let line = serde_json::json!({ "status": status }).to_string();
        assert!(matches!(read(&line), Some(Heard::Status(Some(_)))));
        assert!(matches!(
            read(r#"{"level":0.5,"seconds":1.2}"#),
            Some(Heard::Level { seconds, .. }) if seconds == 1.2
        ));
        assert!(matches!(
            read(r#"{"notice":{"kind":"warning","text":"x"}}"#),
            Some(Heard::Notice {
                kind: Outcome::Warning,
                ..
            })
        ));
        assert!(read(r#"{"something":"new"}"#).is_none());
    }
}
