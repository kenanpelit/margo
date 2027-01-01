//! Spoken commands: "new line" said as a sentence of its own becomes one.
//!
//! Whisper writes the punctuation by itself, so a full stop or a comma needs no
//! command, and in Turkish "nokta" is an everyday word. What it cannot hear is
//! the shape of a text. A command counts only where the recogniser put it
//! between two marks, as it does with a phrase spoken after a pause; inside a
//! sentence the same words are just words.

use regex::Regex;
use std::sync::LazyLock;

/// What a command does to the text written so far.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Insert(&'static str),
    /// Take the last sentence back.
    Undo,
}

struct Command {
    phrase: &'static str,
    action: Action,
    turkish: bool,
}

const fn command(phrase: &'static str, action: Action, turkish: bool) -> Command {
    Command {
        phrase,
        action,
        turkish,
    }
}

const LINE: Action = Action::Insert("\n");
const PARAGRAPH: Action = Action::Insert("\n\n");

/// Longest first, so that "yeni satıra geç" is not taken for "yeni satır".
/// Not "delete this" or "bunu sil": that is what one tells an assistant.
const COMMANDS: &[Command] = &[
    command("yeni satıra geç", LINE, true),
    command("son cümleyi sil", Action::Undo, true),
    command("alt satıra geç", LINE, true),
    command("yeni paragraf", PARAGRAPH, true),
    command("new paragraph", PARAGRAPH, false),
    command("scratch that", Action::Undo, false),
    command("yeni satır", LINE, true),
    command("alt satır", LINE, true),
    command("new line", LINE, false),
    command("newline", LINE, false),
];

static LAST_SENTENCE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"[^.!?…\n]*[.!?…,;:]*[^\S\n]*\z").ok());

fn is_mark(c: char) -> bool {
    matches!(c, '.' | ',' | ';' | ':' | '!' | '?' | '…')
}

fn is_inline_space(c: char) -> bool {
    c.is_whitespace() && c != '\n'
}

/// Bytes at the start of `text` whose characters all pass `test`.
fn leading(text: &str, test: impl Fn(char) -> bool) -> usize {
    text.len() - text.trim_start_matches(test).len()
}

/// One letter for every way of writing it: the recogniser mixes the four i's.
fn fold(c: char) -> char {
    match c {
        'I' | 'İ' | 'ı' => 'i',
        _ => c.to_lowercase().next().unwrap_or(c),
    }
}

fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The command `phrase` spells, by Turkish and then by plain lower case. A
/// spelling that is right in neither ("new lıne") is no command.
fn lookup(phrase: &str) -> Option<&'static Command> {
    let turkish = words(&phrase.replace('İ', "i").replace('I', "ı").to_lowercase());
    let plain = words(&phrase.to_lowercase());
    [turkish, plain]
        .iter()
        .find_map(|name| COMMANDS.iter().find(|c| c.phrase == name))
}

/// The length of `phrase` at the start of `text`, any space between its words.
fn phrase_length(text: &str, phrase: &str) -> Option<usize> {
    let mut at = 0;
    for (n, word) in phrase.split(' ').enumerate() {
        if n > 0 {
            let gap = leading(&text[at..], char::is_whitespace);
            if gap == 0 {
                return None;
            }
            at += gap;
        }
        for wanted in word.chars() {
            let c = text[at..].chars().next()?;
            if fold(c) != fold(wanted) {
                return None;
            }
            at += c.len_utf8();
        }
    }
    Some(at)
}

/// A phrase at the start of `text` with its closing mark: (the phrase as
/// written, where the text goes on).
fn phrase_at(text: &str) -> Option<(&str, usize)> {
    let start = leading(text, is_inline_space);
    for command in COMMANDS {
        let Some(length) = phrase_length(&text[start..], command.phrase) else {
            continue;
        };
        let phrase = &text[start..start + length];
        let mut end = start + length;
        end += leading(&text[end..], is_inline_space);
        let marks = leading(&text[end..], is_mark);
        if marks > 0 {
            end += marks;
            end += leading(&text[end..], char::is_whitespace);
            return Some((phrase, end));
        }
        if matches!(&text[end..], "" | "\n") {
            return Some((phrase, end));
        }
    }
    None
}

/// The first phrase from `from` on: (where it starts, the phrase, its end).
fn find(text: &str, from: usize) -> Option<(usize, &str, usize)> {
    let mut before = text[..from].chars().next_back();
    for (offset, c) in text[from..]
        .char_indices()
        .chain(std::iter::once((text.len() - from, '\0')))
    {
        if before.is_none_or(|b| is_mark(b) || b == '\n') {
            let start = from + offset;
            if let Some((phrase, length)) = phrase_at(&text[start..]) {
                return Some((start, phrase, start + length));
            }
        }
        before = Some(c);
    }
    None
}

fn capital(text: &str, turkish: bool) -> String {
    let mut chars = text.chars();
    match chars.next() {
        None => String::new(),
        Some('i') if turkish => format!("İ{}", chars.as_str()),
        Some(first) => first.to_uppercase().chain(chars).collect(),
    }
}

/// `text` with the commands in it carried out.
pub fn apply(text: &str) -> String {
    let mut text = text.to_string();
    let mut out = String::new();
    let mut at = 0;
    loop {
        let Some((start, phrase, end)) = find(&text, at) else {
            out.push_str(&text[at..]);
            return out;
        };
        let Some(command) = lookup(phrase) else {
            out.push_str(&text[at..end]);
            at = end;
            continue;
        };
        out.push_str(&text[at..start]);
        match command.action {
            Action::Insert(shape) => {
                out.truncate(out.trim_end_matches([' ', '\t']).len());
                out.push_str(shape);
                text = capital(&text[end..], command.turkish);
            }
            Action::Undo => {
                if let Some(last) = LAST_SENTENCE.as_ref().and_then(|re| re.find(&out)) {
                    out.truncate(last.start());
                }
                if !out.is_empty() && !out.ends_with('\n') {
                    out.truncate(out.trim_end().len());
                    out.push(' ');
                }
                text = text[end..].to_string();
            }
        }
        at = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_between_two_marks_is_carried_out() {
        assert_eq!(
            apply("Merhaba. Yeni satır. nasılsın?"),
            "Merhaba.\nNasılsın?"
        );
        assert_eq!(apply("One. New paragraph. two"), "One.\n\nTwo");
        assert_eq!(apply("Bir. İki. Son cümleyi sil."), "Bir. ");
    }

    #[test]
    fn the_same_words_inside_a_sentence_stay() {
        let text = "Buraya yeni satır eklemek lazım.";
        assert_eq!(apply(text), text);
    }

    #[test]
    fn the_sentence_after_a_turkish_command_opens_with_a_turkish_capital() {
        assert_eq!(apply("Yeni satır. istanbul"), "\nİstanbul");
        assert_eq!(apply("New line. it works"), "\nIt works");
    }
}
