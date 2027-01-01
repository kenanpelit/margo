//! Getting a finished text to where the user is writing.

use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use serde_json::Value;

use crate::config::{Deliver, Text};
use crate::keyboard::{self, Chord};
use crate::program::{self, Stop};

/// Typed a key at a time, a longer text takes visibly long to arrive.
const TYPE_LIMIT: usize = 600;
/// For the window in front to take the text before the clipboard changes back.
const TAKEN: Duration = Duration::from_millis(350);

/// The window a text goes to, as far as margo says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Front {
    /// The program, for choosing a profile.
    pub program: String,
    /// Only used to find the site in a browser's tab, and never kept.
    pub title: String,
    /// One of XWayland's windows.
    pub x11: bool,
}

const TERMINALS: &[&str] = &[
    "alacritty",
    "blackbox",
    "contour",
    "cosmic-term",
    "foot",
    "footclient",
    "ghostty",
    "gnome-terminal",
    "gnome-terminal-server",
    "kgx",
    "kitty",
    "konsole",
    "lxterminal",
    "mate-terminal",
    "ptyxis",
    "qterminal",
    "rio",
    "st",
    "terminator",
    "tilix",
    "urxvt",
    "wezterm",
    "wezterm-gui",
    "xfce4-terminal",
    "xterm",
    "yakuake",
];

impl Front {
    pub fn is_terminal(&self) -> bool {
        TERMINALS.contains(&self.program.as_str())
    }

    fn from_reply(reply: &Value, process: impl Fn(u64) -> Option<String>) -> Option<Front> {
        let window = reply.get("focused")?.as_object()?;
        let text = |key: &str| window.get(key).and_then(Value::as_str).unwrap_or("");
        // A terminal goes by its program, whatever its window calls itself.
        let program = window
            .get("pid")
            .and_then(Value::as_u64)
            .and_then(process)
            .filter(|name| TERMINALS.contains(&name.as_str()))
            .unwrap_or_else(|| text("app_id").to_string());
        Some(Front {
            program,
            title: text("title").to_string(),
            x11: window.get("xwayland").and_then(Value::as_bool) == Some(true),
        })
    }
}

fn process_name(pid: u64) -> Option<String> {
    let path = std::fs::read_link(format!("/proc/{pid}/exe")).ok()?;
    let name = path.file_name()?.to_str()?;
    // What /proc says of a program that was upgraded while it ran.
    Some(name.strip_suffix(" (deleted)").unwrap_or(name).to_string())
}

/// The window in front, or None when there is none or margo does not answer.
pub fn front() -> Option<Front> {
    let reply = mctl::ipc_client::request_once("get focused").ok()?;
    Front::from_reply(&reply, process_name)
}

/// What became of a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Delivered {
    Typed,
    Pasted,
    Copied,
    /// It is on the clipboard, but could not be put into the window.
    OnlyCopied(String),
}

/// Whether `text` goes in as key strokes, which leaves the clipboard alone.
/// Never with a line break or a tab in it: typed, those are the keys that send
/// a message, run a command and move to the next field. Nor with an emoji:
/// Chromium cuts a key to 16 bits and writes another character.
fn should_type(how: Deliver, text: &str) -> bool {
    let fits = match how {
        Deliver::Auto => text.chars().count() <= TYPE_LIMIT,
        Deliver::Type => true,
        Deliver::Paste | Deliver::Copy => false,
    };
    fits && !text.contains(|c: char| {
        c.is_control() || c > '\u{ffff}' || matches!(c, '\u{2028}' | '\u{2029}')
    })
}

/// Put `text` into the window in front, the way the settings say. A failure
/// means that it is not even on the clipboard.
pub fn deliver(text: &str, settings: &Text) -> Result<Delivered, String> {
    // Copying, pasting and putting the clipboard back are one thing: two texts
    // that finish together would otherwise paste each other.
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);

    let wanted = settings.deliver != Deliver::Copy;
    let text = if wanted && settings.append_space && !text.ends_with(char::is_whitespace) {
        format!("{text} ")
    } else {
        text.to_string()
    };
    let front = if wanted { front() } else { None };
    let x11 = front.as_ref().is_some_and(|front| front.x11);
    if !x11 && should_type(settings.deliver, &text) {
        match keyboard::type_text(&text) {
            Ok(()) => return Ok(Delivered::Typed),
            Err(why) => eprintln!("mdikte: {why}"),
        }
    }
    let before = (wanted && settings.restore_clipboard)
        .then(Clipping::take)
        .flatten();
    copy(text.as_bytes(), None)?;
    if !wanted {
        return Ok(Delivered::Copied);
    }
    let shortcut = match settings.paste_shortcut.trim() {
        "" | "auto" if front.as_ref().is_some_and(Front::is_terminal) => "ctrl+shift+v",
        "" | "auto" => "ctrl+v",
        own => own,
    };
    if let Err(why) = Chord::parse(shortcut).and_then(|chord| keyboard::press(chord, x11)) {
        // The old clipboard is not put back: the user pastes this by hand now.
        return Ok(Delivered::OnlyCopied(why));
    }
    if let Some(before) = before {
        thread::sleep(TAKEN);
        let _ = copy(&before.data, Some(&before.kind));
    }
    Ok(Delivered::Pasted)
}

/// What was on the clipboard, in one of the kinds it was offered in.
struct Clipping {
    kind: String,
    data: Vec<u8>,
}

/// The kind worth keeping of the ones a clipboard offers: a picture rather
/// than its address, and text in the encoding everybody reads.
fn best_kind(offered: &str) -> Option<&str> {
    let kinds: Vec<&str> = offered.lines().map(str::trim).collect();
    let find = |wanted: fn(&str) -> bool| kinds.iter().copied().find(|kind| wanted(kind));
    find(|kind| kind == "image/png")
        .or_else(|| find(|kind| kind.starts_with("image/")))
        .or_else(|| find(|kind| kind == "text/uri-list"))
        .or_else(|| find(|kind| kind == "text/plain;charset=utf-8"))
        .or_else(|| find(|kind| kind.starts_with("text/plain")))
        .or_else(|| find(|kind| kind.contains('/')))
}

impl Clipping {
    fn take() -> Option<Clipping> {
        let ask = |arguments: &[&str]| {
            let mut command = Command::new("wl-paste");
            command.args(arguments);
            program::run_bytes(&mut command, b"", Duration::from_secs(5), &Stop::default()).ok()
        };
        let offered = ask(&["--list-types"])?;
        let kind = best_kind(std::str::from_utf8(&offered).ok()?)?.to_string();
        let data = ask(&["--no-newline", "--type", &kind])?;
        Some(Clipping { kind, data })
    }
}

fn copy(data: &[u8], kind: Option<&str>) -> Result<(), String> {
    let failed = |why: std::io::Error| match why.kind() {
        std::io::ErrorKind::NotFound => "wl-copy not found. Install wl-clipboard.".to_string(),
        _ => format!("could not copy: {why}"),
    };
    let mut command = Command::new("wl-copy");
    if let Some(kind) = kind {
        command.args(["--type", kind]);
    }
    // It stays behind to hand the text out, so there is no output to wait for.
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(failed)?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(data).map_err(failed)?;
    }
    match child.wait().map_err(failed)? {
        status if status.success() => Ok(()),
        status => Err(format!("could not copy: wl-copy ended with {status}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_terminal_goes_by_its_program() {
        let reply = json!({"focused": {"app_id": "notes", "title": "x", "pid": 7}});
        let front = Front::from_reply(&reply, |_| Some("kitty".into())).unwrap();
        assert_eq!(front.program, "kitty");
        assert!(front.is_terminal());
        let front = Front::from_reply(&reply, |_| Some("electron".into())).unwrap();
        assert_eq!(front.program, "notes");
        assert!(!front.x11);
        let reply = json!({"focused": {"app_id": "old", "xwayland": true}});
        assert!(Front::from_reply(&reply, |_| None).unwrap().x11);
        assert!(!front.is_terminal());
        assert_eq!(Front::from_reply(&json!({"focused": null}), |_| None), None);
    }

    #[test]
    fn what_would_press_enter_is_not_typed() {
        assert!(should_type(Deliver::Auto, "Merhaba dünya."));
        for text in ["a\nb", "a\tb", "a\u{2028}b", "a\u{1b}[31m"] {
            assert!(!should_type(Deliver::Type, text), "{text:?}");
        }
        assert!(should_type(Deliver::Auto, "“ığüşöç” — 100 €"));
        assert!(!should_type(Deliver::Auto, "Tamam 🙂"));
        let long = "a".repeat(TYPE_LIMIT + 1);
        assert!(!should_type(Deliver::Auto, &long));
        assert!(should_type(Deliver::Type, &long));
        assert!(!should_type(Deliver::Paste, "a"));
    }

    #[test]
    fn a_picture_is_kept_as_a_picture() {
        assert_eq!(
            best_kind("text/html\nimage/png\ntext/plain"),
            Some("image/png")
        );
        assert_eq!(
            best_kind("UTF8_STRING\ntext/plain\ntext/plain;charset=utf-8\n"),
            Some("text/plain;charset=utf-8")
        );
        assert_eq!(best_kind(""), None);
    }
}
