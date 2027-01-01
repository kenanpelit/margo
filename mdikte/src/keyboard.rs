//! Keys pressed for the user, through `zwp_virtual_keyboard_v1`.
//!
//! The keyboard brings a keymap of its own that has exactly the characters to
//! be typed, so the user's layout does not matter: on a Turkish F keyboard the
//! place of a US "v" is a "c".

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::File;
use std::io::Write as _;
use std::os::fd::AsFd;
use std::thread;
use std::time::{Duration, Instant};

use rustix::fs::{MemfdFlags, memfd_create};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry, wl_seat::WlSeat};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1 as Manager,
    zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1 as Keyboard,
};

/// Between two changes of a key. Programs that handle a key at a time drop
/// some of a burst.
const PAUSE: Duration = Duration::from_millis(2);

/// For a program on XWayland to read the keymap. It hears of it beside the key
/// presses, and takes the first ones for keys of the user's own layout.
const X11_READS: Duration = Duration::from_millis(150);

const KEYMAP_IS_XKB_V1: u32 = 1;
/// evdev's numbers start eight below xkb's.
const XKB_OFFSET: u32 = 8;
const KEY_SPACE: u32 = 57;
const KEY_V: u32 = 47;
const KEY_INSERT: u32 = 110;

/// The places characters are put on. Some programs look at the place of a key
/// as well as at its symbol, so these are the ones that have a character on
/// every keyboard, and only after them the ones nobody gives a meaning to.
/// Never Escape, Enter, Tab or a modifier.
fn places() -> impl Iterator<Item = u32> {
    let letters = (16..=25).chain(30..=38).chain(44..=50);
    let signs = (2..=13).chain([26, 27, 39, 40, 41, 43, 51, 52, 53, 86]);
    letters.chain(signs).chain(195..=240)
}

/// Modifiers as the keyboard protocol sends them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Mods(u32);

impl Mods {
    pub const SHIFT: Mods = Mods(1);
    pub const CTRL: Mods = Mods(1 << 2);
    pub const ALT: Mods = Mods(1 << 3);
    pub const SUPER: Mods = Mods(1 << 6);
}

/// A combination that pastes, as the settings write it: "ctrl+shift+v".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chord {
    mods: Mods,
    place: u32,
    symbol: &'static str,
}

impl Chord {
    pub fn parse(text: &str) -> Result<Chord, String> {
        let mut chord = Chord {
            mods: Mods::default(),
            place: 0,
            symbol: "",
        };
        for part in text.split('+').map(|part| part.trim().to_lowercase()) {
            let modifier = match part.as_str() {
                "ctrl" | "control" => Mods::CTRL,
                "shift" => Mods::SHIFT,
                "alt" => Mods::ALT,
                "super" | "meta" => Mods::SUPER,
                "v" => {
                    (chord.place, chord.symbol) = (KEY_V, "v");
                    continue;
                }
                "insert" => {
                    (chord.place, chord.symbol) = (KEY_INSERT, "Insert");
                    continue;
                }
                _ => return Err(format!("unknown key in the paste shortcut: {part}")),
            };
            chord.mods.0 |= modifier.0;
        }
        if chord.place == 0 {
            return Err(format!("no key in the paste shortcut: {text}"));
        }
        Ok(chord)
    }
}

/// A keymap with one symbol on each place.
fn keymap(keys: &[(u32, String)]) -> String {
    let (mut codes, mut symbols) = (String::new(), String::new());
    for (place, symbol) in keys {
        let code = place + XKB_OFFSET;
        let _ = writeln!(codes, "<K{code}> = {code};");
        let _ = writeln!(symbols, "key <K{code}> {{[ {symbol} ]}};");
    }
    format!(
        "xkb_keymap {{\n\
         xkb_keycodes \"mdikte\" {{\nminimum = 8;\nmaximum = 255;\n{codes}}};\n\
         xkb_types \"mdikte\" {{ include \"complete\" }};\n\
         xkb_compatibility \"mdikte\" {{ include \"complete\" }};\n\
         xkb_symbols \"mdikte\" {{\n{symbols}}};\n\
         }};\n"
    )
}

/// A text as runs that each fit one keymap: its keys, and the places to press.
fn runs(text: &str) -> Vec<(Vec<(u32, String)>, Vec<u32>)> {
    let mut out = Vec::new();
    let mut free = places();
    let mut at: BTreeMap<char, u32> = BTreeMap::new();
    let mut pressed = Vec::new();
    let close = |at: &mut BTreeMap<char, u32>, pressed: &mut Vec<u32>| {
        let mut keys: Vec<(u32, String)> = std::mem::take(at)
            .into_iter()
            .map(|(c, place)| (place, format!("U{:04X}", u32::from(c))))
            .collect();
        keys.sort_unstable();
        (keys, std::mem::take(pressed))
    };
    for c in text.chars() {
        let place = match at.get(&c) {
            Some(place) => *place,
            None => {
                let next = if c == ' ' {
                    Some(KEY_SPACE)
                } else {
                    free.next()
                };
                let place = next.or_else(|| {
                    out.push(close(&mut at, &mut pressed));
                    free = places();
                    free.next()
                });
                let place = place.unwrap_or(KEY_SPACE);
                at.insert(c, place);
                place
            }
        };
        pressed.push(place);
    }
    if !pressed.is_empty() {
        out.push(close(&mut at, &mut pressed));
    }
    out
}

/// Nothing is heard from the compositor that matters here.
struct Quiet;

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Quiet {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
delegate_noop!(Quiet: ignore WlSeat);
delegate_noop!(Quiet: Manager);
delegate_noop!(Quiet: Keyboard);

struct Typist {
    queue: EventQueue<Quiet>,
    keyboard: Keyboard,
    began: Instant,
    x11: bool,
}

impl Typist {
    fn new(x11: bool) -> Result<Typist, String> {
        let failed = |why: &dyn std::fmt::Display| format!("no virtual keyboard: {why}");
        let connection = Connection::connect_to_env().map_err(|why| failed(&why))?;
        let (globals, queue) =
            registry_queue_init::<Quiet>(&connection).map_err(|why| failed(&why))?;
        let handle = queue.handle();
        let seat: WlSeat = globals
            .bind(&handle, 1..=7, ())
            .map_err(|why| failed(&why))?;
        let manager: Manager = globals
            .bind(&handle, 1..=1, ())
            .map_err(|why| failed(&why))?;
        let keyboard = manager.create_virtual_keyboard(&seat, &handle, ());
        Ok(Typist {
            queue,
            keyboard,
            began: Instant::now(),
            x11,
        })
    }

    fn use_keymap(&mut self, keys: &[(u32, String)]) -> Result<(), String> {
        let mut text = keymap(keys).into_bytes();
        text.push(0);
        let file = memfd_create("mdikte-keymap", MemfdFlags::CLOEXEC)
            .map_err(std::io::Error::from)
            .and_then(|fd| {
                let mut file = File::from(fd);
                file.write_all(&text)?;
                Ok(file)
            })
            .map_err(|why| format!("could not hand over a keymap: {why}"))?;
        self.keyboard
            .keymap(KEYMAP_IS_XKB_V1, file.as_fd(), text.len() as u32);
        if self.x11 {
            // The window gets a keymap with the first event that needs it.
            self.keyboard.modifiers(0, 0, 0, 0);
            self.settle()?;
            thread::sleep(X11_READS);
        }
        self.settle()
    }

    /// Wait until the compositor has seen everything so far. It says here when
    /// it did not like something.
    fn settle(&mut self) -> Result<(), String> {
        self.queue
            .roundtrip(&mut Quiet)
            .map(drop)
            .map_err(|why| format!("the compositor refused the key press: {why}"))
    }

    fn press(&mut self, place: u32) -> Result<(), String> {
        for down in [1, 0] {
            let time = self.began.elapsed().as_millis() as u32;
            self.keyboard.key(time, place, down);
            self.settle()?;
            thread::sleep(PAUSE);
        }
        Ok(())
    }
}

impl Drop for Typist {
    fn drop(&mut self) {
        self.keyboard.destroy();
        let _ = self.settle();
    }
}

/// Type `text` into the window that has the keyboard. Not for one of XWayland's:
/// some programs there go by the place of a key, whatever the keymap says.
pub fn type_text(text: &str) -> Result<(), String> {
    let mut typist = Typist::new(false)?;
    for (keys, pressed) in runs(text) {
        typist.use_keymap(&keys)?;
        for place in pressed {
            typist.press(place)?;
        }
    }
    Ok(())
}

/// Press `chord`; `x11` when the window in front is one of XWayland's.
pub fn press(chord: Chord, x11: bool) -> Result<(), String> {
    let mut typist = Typist::new(x11)?;
    typist.use_keymap(&[(chord.place, chord.symbol.to_string())])?;
    typist.keyboard.modifiers(chord.mods.0, 0, 0, 0);
    let pressed = typist.press(chord.place);
    typist.keyboard.modifiers(0, 0, 0, 0);
    pressed.and_then(|()| typist.settle())
}

#[cfg(test)]
mod tests {
    use super::*;
    use xkbcommon::xkb;

    /// What the text comes out as in a program that reads our keymaps.
    fn typed(text: &str) -> String {
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        let mut out = String::new();
        for (keys, pressed) in runs(text) {
            let map = xkb::Keymap::new_from_string(
                &context,
                keymap(&keys),
                xkb::KEYMAP_FORMAT_TEXT_V1,
                xkb::KEYMAP_COMPILE_NO_FLAGS,
            )
            .expect("a keymap xkbcommon takes");
            let state = xkb::State::new(&map);
            for place in pressed {
                out += &state.key_get_utf8((place + XKB_OFFSET).into());
            }
        }
        out
    }

    #[test]
    fn every_character_comes_out_as_itself() {
        for text in [
            "Işık ılık süt içti; ağaç, göl & şu “tırnak” — 100 € … 🙂",
            "ABC abc 0123456789 !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~",
            "Привет, 世界",
        ] {
            assert_eq!(typed(text), text);
        }
    }

    #[test]
    fn a_text_with_more_characters_than_a_keyboard_has_keys() {
        let text: String = (0x4E00..0x4F00).filter_map(char::from_u32).collect();
        assert!(runs(&text).len() > 1);
        assert_eq!(typed(&text), text);
    }

    #[test]
    fn no_character_sits_on_a_key_that_does_something() {
        const DOES: [u32; 10] = [1, 14, 15, 28, 29, 42, 54, 56, 57, 58];
        let places: Vec<u32> = places().collect();
        assert!(places.iter().all(|place| !DOES.contains(place)));
        let mut once = places.clone();
        once.sort_unstable();
        once.dedup();
        assert_eq!(once.len(), places.len());
    }

    #[test]
    fn a_paste_shortcut_is_read() {
        let chord = Chord::parse("Ctrl + Shift+V").unwrap();
        assert_eq!((chord.mods.0, chord.place), (5, KEY_V));
        assert_eq!(Chord::parse("shift+insert").unwrap().symbol, "Insert");
        assert!(Chord::parse("ctrl").is_err());
        assert!(Chord::parse("ctrl+q").is_err());
    }
}
