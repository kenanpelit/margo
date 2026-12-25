//! What margo's active keymode (`setkeymode`) binds, for the two places that
//! list it: the Keymode bar pill (`bars::bar_widgets::keymode`) and the
//! on-screen strip ([`crate::keymode_strip`]).
//!
//! The keys and their names come from the config itself, read the way the
//! keybind cheatsheet reads it (`#"description"` after the bind), so a new
//! mode needs no shell code. The pill also reports here which outputs it can
//! be seen on: the strip stands in where it can't (`KeymodeHints::Auto`).

use crate::keybinds::{Keybind, mode_binds};
use relm4::gtk::glib;
use std::sync::LazyLock;
use tokio::sync::watch;

/// One entry of the key list: the keys that do the same thing, and what.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Hint {
    /// The keycaps in reading order; modifiers the keys share come once, in
    /// front (`Shift ← →`).
    pub caps: Vec<String>,
    pub label: String,
    mods: Vec<&'static str>,
}

/// The key list of `mode`, in config order.
pub(crate) fn hints(mode: &str) -> Vec<Hint> {
    merge(mode_binds(mode))
}

/// Binds with the same description and modifiers share one entry
/// (`← →  width`).
fn merge(binds: Vec<Keybind>) -> Vec<Hint> {
    let mut out: Vec<Hint> = Vec::new();
    for bind in binds {
        let key = key_cap(&bind.key).to_string();
        match out
            .iter_mut()
            .find(|h| h.label == bind.desc && h.mods == bind.mods)
        {
            Some(hint) => hint.caps.push(key),
            None => out.push(Hint {
                caps: bind
                    .mods
                    .iter()
                    .map(|m| m.to_string())
                    .chain([key])
                    .collect(),
                label: bind.desc,
                mods: bind.mods,
            }),
        }
    }
    out
}

/// The key as printed on a cap: arrows and punctuation as their sign.
fn key_cap(key: &str) -> &str {
    match key.to_ascii_lowercase().as_str() {
        "left" => "←",
        "right" => "→",
        "up" => "↑",
        "down" => "↓",
        "comma" => ",",
        "period" => ".",
        "slash" => "/",
        "minus" => "−",
        "plus" => "+",
        "equal" => "=",
        _ => key,
    }
}

/// The list as one line of Pango markup, keys in bold — the bar pill.
pub(crate) fn markup(hints: &[Hint]) -> String {
    hints
        .iter()
        .map(|h| {
            format!(
                "<b>{}</b> {}",
                glib::markup_escape_text(&h.caps.join(" ")),
                glib::markup_escape_text(&h.label)
            )
        })
        .collect::<Vec<_>>()
        .join("   ")
}

/// The list as plain lines — the pill's tooltip.
pub(crate) fn plain_lines(hints: &[Hint]) -> String {
    hints
        .iter()
        .map(|h| format!("{}  {}", h.caps.join(" "), h.label))
        .collect::<Vec<_>>()
        .join("\n")
}

// ── Where the pill can be seen ───────────────────────────────────────────

/// The outputs with a Keymode pill that does its job, one entry per pill. A
/// pill in a hidden bar or a closed drawer, or one too narrow for the key
/// list, isn't listed.
static PILLS: LazyLock<watch::Sender<Vec<String>>> =
    LazyLock::new(|| watch::Sender::new(Vec::new()));

/// A pill on `output` became visible.
pub(crate) fn pill_shown(output: &str) {
    PILLS.send_modify(|pills| pills.push(output.to_string()));
}

/// A pill on `output` is no longer visible.
pub(crate) fn pill_hidden(output: &str) {
    PILLS.send_modify(|pills| {
        if let Some(i) = pills.iter().position(|p| p == output) {
            pills.swap_remove(i);
        }
    });
}

/// Whether a pill can be seen on `output` right now.
pub(crate) fn pill_on(output: &str) -> bool {
    PILLS.borrow().iter().any(|p| p == output)
}

/// Follow [`pill_shown`] / [`pill_hidden`].
pub(crate) fn watch_pills() -> watch::Receiver<Vec<String>> {
    PILLS.subscribe()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bind(mods: Vec<&'static str>, key: &str, desc: &str) -> Keybind {
        Keybind::for_test(mods, key, desc)
    }

    #[test]
    fn keys_with_one_description_share_an_entry() {
        let hints = merge(vec![
            bind(vec![], "Left", "width"),
            bind(vec![], "Right", "width"),
            bind(vec!["Shift"], "Left", "move"),
            bind(vec!["Shift"], "Right", "move"),
            bind(vec![], "comma", "back"),
            bind(vec![], "Esc", "exit"),
        ]);
        let view: Vec<(String, &str)> = hints
            .iter()
            .map(|h| (h.caps.join(" "), h.label.as_str()))
            .collect();
        assert_eq!(
            view,
            [
                ("← →".to_string(), "width"),
                ("Shift ← →".to_string(), "move"),
                (",".to_string(), "back"),
                ("Esc".to_string(), "exit"),
            ]
        );
    }

    #[test]
    fn markup_escapes_what_the_config_wrote() {
        let hints = merge(vec![bind(vec![], "P", "play & <pause>")]);
        assert_eq!(markup(&hints), "<b>P</b> play &amp; &lt;pause&gt;");
        assert_eq!(plain_lines(&hints), "P  play & <pause>");
    }

    #[test]
    fn a_pill_is_counted_per_output() {
        pill_shown("TEST-1");
        pill_shown("TEST-1");
        pill_hidden("TEST-1");
        assert!(pill_on("TEST-1"), "a second pill is still up");
        pill_hidden("TEST-1");
        assert!(!pill_on("TEST-1"));
        pill_hidden("TEST-1");
        assert!(!pill_on("TEST-1"));
    }
}
