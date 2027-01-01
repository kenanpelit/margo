//! Breaking a long subtitle line into balanced lines.
//!
//! A cue that runs past about 42 characters (the Netflix and BBC style guides)
//! is hard to read in one line, so it is split into as few lines as fit, each
//! about as long as the others. Two-line splits prefer a break after
//! punctuation. Only spaces are break points, so text written without them
//! (Chinese, Japanese, Thai) stays one line.

use regex::Regex;
use std::sync::LazyLock;

pub const MAX_LINE_CHARS: usize = 42;

/// Formatting tags: HTML-style tags that start with a letter (so "a < b" is
/// text) and ASS override blocks such as {\an8}.
const TAG: &str = r"</?[A-Za-z][^<>]*>|\{\\[^}]*\}";

struct Patterns {
    /// What takes no room on screen: tags, direction marks, combining marks.
    invisible: Regex,
    /// Words split on ordinary whitespace only: a no-break space stays inside
    /// a word, and a tag with spaces inside stays one word.
    words: Regex,
    after_punctuation: Regex,
    abbreviation: Regex,
}

static PATTERNS: LazyLock<Option<Patterns>> = LazyLock::new(|| {
    Some(Patterns {
        invisible: Regex::new(&format!(
            r"{TAG}|[\u{{200e}}\u{{200f}}\u{{202a}}-\u{{202e}}]|\p{{M}}"
        ))
        .ok()?,
        words: Regex::new(&format!(r"(?:{TAG}|[^ \t\r\n])+")).ok()?,
        after_punctuation: Regex::new(r#"[,.;:!?\u{60c}\u{61b}\u{61f}]["'\u{201d}\u{bb})]*$"#)
            .ok()?,
        abbreviation: Regex::new(r"(?i)(?:^|\s)(?:Mr|Mrs|Ms|Dr|Prof|St|Jr|Sr|vs|etc|Nr)\.$")
            .ok()?,
    })
});

impl Patterns {
    /// Length as shown on screen.
    fn visible(&self, text: &str) -> usize {
        self.invisible.replace_all(text, "").chars().count()
    }

    fn breaks_well(&self, line: &str) -> bool {
        self.after_punctuation.is_match(line) && !self.abbreviation.is_match(line)
    }
}

/// A line of only digits reads as a block number when the SRT is loaded again.
fn is_number_line(line: &str) -> bool {
    !line.is_empty() && line.bytes().all(|b| b.is_ascii_digit())
}

/// Fill lines up to `width`, the fewest anything can manage.
fn greedy(p: &Patterns, words: &[String], width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in words {
        if current.is_empty() {
            current.clone_from(word);
            continue;
        }
        let candidate = format!("{current} {word}");
        if p.visible(&candidate) > width {
            lines.push(std::mem::replace(&mut current, word.clone()));
        } else {
            current = candidate;
        }
    }
    lines.push(current);
    lines
}

fn two_lines(p: &Patterns, words: &[String], max: usize) -> Option<Vec<String>> {
    let mut best: Option<(i64, Vec<String>)> = None;
    for i in 1..words.len() {
        let (top, bottom) = (words[..i].join(" "), words[i..].join(" "));
        let (a, b) = (p.visible(&top), p.visible(&bottom));
        if a.max(b) > max || is_number_line(&top) || is_number_line(&bottom) {
            continue;
        }
        let score = a.abs_diff(b) as i64 - if p.breaks_well(&top) { 8 } else { 0 };
        if best.as_ref().is_none_or(|(least, _)| score < *least) {
            best = Some((score, vec![top, bottom]));
        }
    }
    best.map(|(_, lines)| lines)
}

/// The narrowest width at which greedy filling needs only `count` lines.
fn balanced(
    p: &Patterns,
    words: &[String],
    total: usize,
    count: usize,
    max: usize,
) -> Option<Vec<String>> {
    (total.div_ceil(count)..=max)
        .map(|width| greedy(p, words, width))
        .find(|lines| lines.len() <= count && !lines.iter().any(|l| is_number_line(l)))
}

/// One line as a list of lines, each at most `max` where a word allows.
fn split_line(p: &Patterns, text: &str, max: usize) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for token in p.words.find_iter(text).map(|m| m.as_str()) {
        // A dash standing alone sticks to the word before it, so no line
        // starts with one and looks like a new speaker.
        match words.last_mut() {
            Some(last) if matches!(token, "-" | "\u{2013}" | "\u{2014}") => {
                last.push(' ');
                last.push_str(token);
            }
            _ => words.push(token.to_string()),
        }
    }
    let whole = words.join(" ");
    let total = p.visible(&whole);
    if total <= max || words.len() < 2 {
        return vec![whole];
    }
    // More lines than greedy filling needs cannot help. Without that cap a
    // digit word too long for any line would send the search through every
    // count up to the number of words.
    let fallback = greedy(p, &words, max);
    for count in total.div_ceil(max)..=fallback.len() {
        let lines = if count == 2 {
            two_lines(p, &words, max)
        } else {
            balanced(p, &words, total, count, max)
        };
        if let Some(lines) = lines {
            return lines;
        }
    }
    fallback
}

/// A cue's text with its long lines broken; short text comes back as it is.
/// Lines that already fit are kept. Otherwise they are joined and split again,
/// so a cue never ends up with one long line and one stub.
pub fn wrap(text: &str, max: usize) -> String {
    let Some(p) = PATTERNS.as_ref() else {
        return text.to_string();
    };
    if max == 0 || text.split('\n').all(|line| p.visible(line) <= max) {
        return text.to_string();
    }
    split_line(p, &text.replace('\n', " "), max).join("\n")
}
