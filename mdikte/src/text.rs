//! Comparing and cutting up text the way Dikte's rules expect it.

use std::collections::HashSet;
use unicode_normalization::char::is_combining_mark;

/// A pattern written in the source, compiled once; clippy checks that it is a
/// valid one.
macro_rules! regex {
    ($pattern:expr) => {{
        static RE: std::sync::LazyLock<Option<regex::Regex>> =
            std::sync::LazyLock::new(|| regex::Regex::new($pattern).ok());
        RE.as_ref()
    }};
}
pub(crate) use regex;

/// Without regard to case: unlike lower case, `ß` meets `ss`.
pub fn casefold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.to_lowercase().chars() {
        match c {
            'ß' => out.push_str("ss"),
            'ς' => out.push('σ'),
            'ſ' => out.push('s'),
            c => out.push(c),
        }
    }
    out
}

/// Without regard to case, and with every Turkish i the same letter: "Işık"
/// meets "IŞIK" and "ılık" meets "Ilık", which people typing in a hurry and
/// transcribers alike mix up. How the dictionary tells that two terms are the
/// same one, and what site matching compares.
pub fn fold(text: &str) -> String {
    casefold(text).replace("i\u{307}", "i").replace('ı', "i")
}

/// A letter or a digit, and no accent written as a character of its own.
pub fn is_alnum(c: char) -> bool {
    c.is_alphanumeric() && !is_combining_mark(c)
}

fn is_word_char(c: char) -> bool {
    c == '_' || is_alnum(c)
}

/// One space between the words, none around them.
pub fn squeeze(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The first `limit` characters.
pub fn head(text: &str, limit: usize) -> &str {
    text.char_indices()
        .nth(limit)
        .map_or(text, |(end, _)| &text[..end])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Word<'a> {
    pub start: usize,
    pub end: usize,
    pub text: &'a str,
}

/// The words of a text: a letter, then letters, digits and underscores, with a
/// hyphen or a dot inside ("GPT-4o", "Node.js"). A Turkish suffix after an
/// apostrophe is a word of its own.
pub fn words(text: &str) -> Vec<Word<'_>> {
    let run = |from: usize| {
        from + text[from..]
            .find(|c| !is_word_char(c))
            .unwrap_or(text.len() - from)
    };
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        if !is_alnum(c) || c.is_numeric() {
            at += c.len_utf8();
            continue;
        }
        let start = at;
        at = run(at);
        while text[at..].starts_with(['-', '.']) && run(at + 1) > at + 1 {
            at = run(at + 1);
        }
        out.push(Word {
            start,
            end: at,
            text: &text[start..at],
        });
    }
    out
}

/// A word list of `words/`, one entry a line.
pub fn word_set(list: &'static str) -> HashSet<&'static str> {
    list.lines().collect()
}

/// Without the control characters that are commands to a terminal or turn the
/// reading direction. Line breaks and tabs stay.
pub fn harmless(text: &str) -> String {
    let turns = |c: char| matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    text.chars()
        .filter(|&c| matches!(c, '\n' | '\t') || !(c.is_control() || turns(c)))
        .collect()
}

/// Text safe to type into any window: one line, and none of the control
/// characters that are commands to a terminal or turn the reading direction.
pub fn one_line(text: &str) -> String {
    let is_break = |c: char| matches!(c, '\t'..='\r' | '\u{85}' | '\u{2028}' | '\u{2029}');
    let turns = |c: char| matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    let lines: Vec<&str> = text.split(is_break).map(str::trim).collect();
    let mut out = String::with_capacity(text.len());
    for line in lines.iter().filter(|line| !line.is_empty()) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.extend(line.chars().filter(|&c| !c.is_control() && !turns(c)));
    }
    out.trim().to_string()
}
