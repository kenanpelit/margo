//! Hearing from margo about the keys that are held to talk.

use std::io::{BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use serde_json::Value;

use crate::holdkey::{Event, Key};

/// Between two attempts to reach margo, and to ask one that is too old to know
/// the question.
const AGAIN: Duration = Duration::from_secs(2);
const TOO_OLD: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heard {
    /// margo is listening for the keys.
    Listening,
    Key(Event),
    /// It is not, or not any more: a key that is down will not come up.
    Lost(String),
}

/// The keysyms a key of the settings can have. Right Alt is another one on a
/// layout with AltGr.
pub fn keysyms(name: &str) -> Vec<String> {
    let names: &[&str] = match name.trim() {
        "" => &[],
        "RightAlt" | "AltGr" => &["Alt_R", "ISO_Level3_Shift"],
        "LeftAlt" => &["Alt_L"],
        "RightCtrl" => &["Control_R"],
        "LeftCtrl" => &["Control_L"],
        "RightShift" => &["Shift_R"],
        "LeftShift" => &["Shift_L"],
        "RightMeta" | "RightSuper" => &["Super_R"],
        "LeftMeta" | "LeftSuper" => &["Super_L"],
        "CapsLock" => &["Caps_Lock"],
        "ScrollLock" => &["Scroll_Lock"],
        own => &[own],
    };
    // A space would end the name in the request.
    names
        .iter()
        .filter(|name| !name.contains(|c: char| c.is_whitespace() || c.is_control()))
        .map(|name| name.to_string())
        .collect()
}

/// Listens until it is dropped.
pub struct Watch {
    pub main: Vec<String>,
    pub second: Vec<String>,
    link: Arc<Link>,
}

#[derive(Default)]
struct Link {
    over: AtomicBool,
    stream: Mutex<Option<UnixStream>>,
}

impl Link {
    fn stream(&self) -> MutexGuard<'_, Option<UnixStream>> {
        self.stream.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn over(&self) -> bool {
        self.over.load(Ordering::SeqCst)
    }

    fn rest(&self, time: Duration) {
        let mut left = time;
        let step = Duration::from_millis(100);
        while !self.over() && !left.is_zero() {
            thread::sleep(step);
            left = left.saturating_sub(step);
        }
    }
}

impl Watch {
    /// None when there is no key to listen for.
    pub fn start(
        main: Vec<String>,
        second: Vec<String>,
        tell: impl Fn(Heard) + Send + 'static,
    ) -> Option<Watch> {
        if main.is_empty() && second.is_empty() {
            return None;
        }
        let link = Arc::new(Link::default());
        let watch = Watch {
            main: main.clone(),
            second: second.clone(),
            link: link.clone(),
        };
        thread::spawn(move || {
            while !link.over() {
                let why = listen(&link, &main, &second, &tell);
                if link.over() {
                    return;
                }
                let rest = match &why {
                    Ended::TooOld(_) => TOO_OLD,
                    Ended::Gone(_) => AGAIN,
                };
                let (Ended::TooOld(why) | Ended::Gone(why)) = why;
                tell(Heard::Lost(why));
                link.rest(rest);
            }
        });
        Some(watch)
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.link.over.store(true, Ordering::SeqCst);
        if let Some(stream) = self.link.stream().take() {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }
}

enum Ended {
    Gone(String),
    TooOld(String),
}

fn listen(link: &Link, main: &[String], second: &[String], tell: &impl Fn(Heard)) -> Ended {
    let gone = |why: std::io::Error| Ended::Gone(format!("margo does not answer: {why}"));
    let mut stream = match mctl::ipc_client::connect() {
        Ok(stream) => stream,
        Err(why) => return gone(why),
    };
    match stream.try_clone() {
        Ok(copy) => *link.stream() = Some(copy),
        Err(why) => return gone(why),
    }
    // Dropped between the connection and now, it found nothing to shut down.
    if link.over() {
        return Ended::Gone(String::new());
    }
    let names = [main, second].concat().join(" ");
    if let Err(why) = stream.write_all(format!("watch hold-key {names}\n").as_bytes()) {
        return gone(why);
    }
    for line in BufReader::new(stream).lines() {
        let line = match line {
            Ok(line) => line,
            Err(why) => return gone(why),
        };
        let Ok(frame) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if let Some(why) = frame["error"].as_str() {
            return Ended::TooOld(format!("margo cannot report held keys: {why}"));
        }
        if let Some(heard) = read(&frame["hold_key"], main, second) {
            tell(heard);
        }
    }
    Ended::Gone("margo closed the connection".into())
}

fn read(frame: &Value, main: &[String], second: &[String]) -> Option<Heard> {
    if let Some(unknown) = frame["unknown"].as_array() {
        for name in unknown.iter().filter_map(Value::as_str) {
            eprintln!("mdikte: there is no key called {name}");
        }
        return Some(Heard::Listening);
    }
    let name = frame["key"].as_str()?;
    let has = |names: &[String]| names.iter().any(|n| n == name);
    let key = if has(main) {
        Key::Main
    } else if has(second) {
        Key::Second
    } else {
        return None;
    };
    Some(Heard::Key(match frame["state"].as_str()? {
        "down" => Event::Down(key),
        "up" => Event::Up(key),
        "typed" => Event::Typed,
        _ => return None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_key_goes_by_every_name_it_can_have() {
        assert_eq!(keysyms("RightAlt"), ["Alt_R", "ISO_Level3_Shift"]);
        assert_eq!(keysyms("F13"), ["F13"]);
        assert!(keysyms(" ").is_empty());
        assert!(keysyms("F13 F14\nget state").is_empty());
    }

    #[test]
    fn frames_say_which_of_the_two_keys_it_was() {
        let (main, second) = (keysyms("RightAlt"), keysyms("RightCtrl"));
        let heard =
            |key: &str, state: &str| read(&json!({"key": key, "state": state}), &main, &second);
        assert_eq!(
            heard("ISO_Level3_Shift", "down"),
            Some(Heard::Key(Event::Down(Key::Main)))
        );
        assert_eq!(
            heard("Control_R", "up"),
            Some(Heard::Key(Event::Up(Key::Second)))
        );
        assert_eq!(heard("Alt_R", "typed"), Some(Heard::Key(Event::Typed)));
        assert_eq!(heard("F1", "down"), None);
        let first = json!({"keys": ["Alt_R"], "unknown": []});
        assert_eq!(read(&first, &main, &second), Some(Heard::Listening));
    }
}
