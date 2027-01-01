//! Learning names, and the misheard words the cleanup keeps putting right, from
//! finished dictations.

use super::{Dictionary, Entry, PAIR, Source};
use crate::difflib;
use crate::text::{Word, casefold, fold, is_alnum, word_set, words};
use std::collections::HashSet;
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;

/// How many separate dictations a term has to survive before it is learned. One
/// sighting is a coincidence, and a misheard word repeats less often than a
/// real name does.
const LEARN_AFTER: u32 = 3;
/// Candidates still being counted. Past this the ones not seen for longest are
/// forgotten, whatever their count.
const PENDING_LIMIT: usize = 200;
/// Words on either side of a correction, at most.
const CORRECTION_WORDS: usize = 4;
/// How alike the two sides must sound. A misheard name sounds like itself; a
/// rewrite of the sentence does not.
const CORRECTION_LIKENESS: f64 = 0.6;
/// How alike a short word and the longer one it starts must be to still count.
const CORRECTION_SAME: f64 = 0.9;

type Words = LazyLock<HashSet<&'static str>>;

/// Words written with a capital in the middle of a sentence without being
/// anybody's name: the pronoun, days, months, languages and nationalities.
static COMMON: Words = LazyLock::new(|| word_set(include_str!("../../words/common.txt")));
/// The most frequent words of English and Turkish. A correction whose heard
/// side is nothing but these is the cleanup putting a name where an ordinary
/// word was said: learned, every "cloud" would be pushed towards "Claude".
static EVERYDAY: Words = LazyLock::new(|| word_set(include_str!("../../words/everyday.txt")));
/// What the cleanup drops as filler, which the alignment would otherwise take
/// into the heard side of a correction ("uh klod kod").
static FILLERS: Words = LazyLock::new(|| word_set(include_str!("../../words/fillers.txt")));
/// Words German uses in nearly every sentence and English and Turkish do not:
/// how a dictation is told to be German when nobody said which language it was.
static GERMAN: Words = LazyLock::new(|| word_set(include_str!("../../words/german.txt")));
/// Those of them that are everyday words in Turkish or English too.
static GERMAN_SHARED: Words =
    LazyLock::new(|| word_set(include_str!("../../words/german-shared.txt")));

/// What can stand before the first word of a sentence, a line or a list item.
fn ends_sentence(c: char) -> bool {
    matches!(
        c,
        '.' | '!'
            | '?'
            | ':'
            | ';'
            | '\n'
            | '"'
            | '“'
            | '”'
            | '‘'
            | '«'
            | '»'
            | '('
            | '-'
            | '*'
            | '•'
    )
}

/// Never part of a word, so that words joined and wrapped with it can be
/// searched for a whole run of words at once.
const SEPARATOR: &str = "\0";

fn joined<S: AsRef<str>>(words: &[S]) -> String {
    let mut out = String::from(SEPARATOR);
    for word in words {
        out.push_str(word.as_ref());
        out.push_str(SEPARATOR);
    }
    out
}

fn folded_words(text: &str) -> Vec<String> {
    words(text).iter().map(|w| fold(w.text)).collect()
}

pub(super) fn joined_words(text: &str) -> String {
    joined(&folded_words(text))
}

/// Whether the word at `start` follows a number standing on its own, spaces
/// apart ("9 am", "9:30 am"), and not a word ending in one ("MP3").
fn after_number(text: &str, start: usize) -> bool {
    let before = text[..start].trim_end_matches(' ');
    if !before.ends_with(char::is_numeric) {
        return false;
    }
    !before
        .trim_end_matches(|c: char| c.is_numeric() || c == ':' || c == '.')
        .ends_with(char::is_alphabetic)
}

/// Whether the dictation was in a language that capitalises every noun, where a
/// capital says nothing: by its code when there is one, else by its words.
///
/// Missing German costs more than seeing it where it is not: a noun taken for a
/// name is learned after three dictations, while a dictation wrongly read as
/// German only teaches nothing. So German is a word with ß or ä, one of
/// German's own everyday words, or two of those it shares. A Turkish dictation,
/// told by Turkish letters in two words or in a fifth of them, needs two of
/// German's own words instead.
pub fn capitalises_nouns(language: &str, text: &str) -> bool {
    let code = language.to_lowercase();
    if !matches!(code.as_str(), "" | "auto") {
        return matches!(crate::text::head(&code, 2), "de" | "lb");
    }
    // Composed first, so that an ä typed as two characters is still one.
    let text: String = text.nfc().collect();
    let found: Vec<Word> = words(&text)
        .into_iter()
        .filter(|w| !text[..w.start].ends_with(['\'', '\u{2019}']))
        .collect();
    if found
        .iter()
        .any(|w| w.text.contains('ß') || casefold(w.text).contains('ä'))
    {
        return true;
    }
    let (mut own, mut shared, mut turkish) = (0, 0, 0);
    for word in &found {
        let folded = casefold(word.text);
        let is_shared = GERMAN_SHARED.contains(folded.as_str());
        own += usize::from(GERMAN.contains(folded.as_str()) && !is_shared);
        // Straight after a number it is a time ("9 am"), not German.
        shared += usize::from(is_shared && !after_number(&text, word.start));
        turkish += usize::from(word.text.contains(['ı', 'İ', 'ş', 'Ş', 'ğ', 'Ğ']));
    }
    if turkish >= 2 || turkish * 5 > found.len() {
        own >= 2
    } else {
        own >= 1 || shared >= 2
    }
}

/// Title case or camel case, with at least one lower case letter: a name. An
/// acronym in capitals is left alone; those are mostly common words.
fn is_titled(word: &str) -> bool {
    let mut chars = word.chars();
    word.chars().count() >= 3
        && chars.next().is_some_and(char::is_uppercase)
        && chars.any(char::is_lowercase)
}

/// A digit or a dot in it ("GPT-4o", "Node.js"): a term whatever its case.
fn is_technical(word: &str) -> bool {
    word.contains(|c: char| c.is_numeric() || c == '.')
}

fn is_namey(word: &str) -> bool {
    is_titled(word) || is_technical(word)
}

/// Runs of title-case words, each with whether it began a sentence. Such a run
/// is kept whole, "Claude Code is great" is not the name "Code"; but its first
/// word may only be capitalised for starting the sentence ("Bunu Yusuf'un"), so
/// the rest is offered too, as a start as well.
pub fn runs(text: &str) -> Vec<(String, bool)> {
    let mut found: Vec<(String, bool)> = Vec::new();
    let mut run: Vec<&str> = Vec::new();
    let mut run_starts = false;
    let mut previous_end = 0;
    let close = |run: &mut Vec<&str>, starts: bool, found: &mut Vec<(String, bool)>| {
        if !run.is_empty() {
            found.push((run.join(" "), starts));
            if starts && run.len() > 1 {
                found.push((run[1..].join(" "), true));
            }
            run.clear();
        }
    };
    for word in words(text) {
        let gap = &text[previous_end..word.start];
        let starts = match gap.trim_end_matches([' ', '\t']).chars().next_back() {
            Some(last) => ends_sentence(last),
            None => previous_end == 0,
        };
        previous_end = word.end;
        if !is_titled(word.text) || COMMON.contains(fold(word.text).as_str()) {
            close(&mut run, run_starts, &mut found);
            continue;
        }
        // Only words side by side on one line, in one sentence, are one name.
        if !gap.trim().is_empty() || gap.contains('\n') || starts {
            close(&mut run, run_starts, &mut found);
        }
        if run.is_empty() {
            run_starts = starts;
        }
        run.push(word.text);
    }
    close(&mut run, run_starts, &mut found);
    found
}

/// Folded, without accents or anything but letters and digits.
fn plain(text: &str) -> String {
    fold(text).nfkd().filter(|&c| is_alnum(c)).collect()
}

/// A rough sound of some words, so that "Klod Kod" and "Claude Code" meet: the
/// spellings English and Turkish write the same sound with, doubled letters
/// single, and a silent final e gone.
fn sound(words: &[&str]) -> String {
    const SOUNDS: &[(&str, &str)] = &[
        ("ph", "f"),
        ("ck", "k"),
        ("c", "k"),
        ("q", "k"),
        ("x", "ks"),
        ("w", "v"),
        ("y", "i"),
        ("au", "o"),
        ("ou", "u"),
        ("ee", "i"),
        ("oo", "u"),
    ];
    let mut out = String::new();
    for word in words {
        let mut word = plain(word);
        for (written, said) in SOUNDS {
            word = word.replace(written, said);
        }
        let mut letters: Vec<char> = word.chars().collect();
        letters.dedup();
        if letters.len() > 3 && letters.last() == Some(&'e') {
            letters.pop();
        }
        out.extend(letters);
    }
    out
}

/// (heard, spelling) pairs: runs of up to four words the cleanup swapped for a
/// name or a term that sounds like them.
///
/// A swap is widened to the whole name it is part of, so "cloud code" made
/// "Claude Code" is that pair and not "cloud" for "Claude". Not a correction:
/// words only added or only dropped, a change of case, punctuation, accents or
/// a Turkish suffix, a word that was only moved, a heard side made only of
/// everyday words, and one that is the start of a longer word.
pub fn corrections(raw: &str, text: &str) -> Vec<(String, String)> {
    let heard = words(raw);
    let written = words(text);
    let heard_keys: Vec<String> = heard.iter().map(|w| fold(w.text)).collect();
    let written_keys: Vec<String> = written.iter().map(|w| fold(w.text)).collect();
    let heard_joined = joined(&heard_keys);
    // Two cleaned words side by side on one line, in one sentence.
    let together = |left: usize, right: usize| {
        let gap = &text[written[left].end..written[right].start];
        gap.trim().is_empty() && !gap.contains('\n')
    };
    // A word whose capital may only be the sentence's.
    let begins = |index: usize| {
        text[..written[index].start]
            .trim_end_matches([' ', '\t'])
            .chars()
            .next_back()
            .is_none_or(ends_sentence)
    };

    let mut found = Vec::new();
    let mut seen = HashSet::new();
    for swap in difflib::replaced(&heard_keys, &written_keys) {
        let ((mut i1, mut i2), (mut j1, mut j2)) = (swap.a, swap.b);
        // The rest of the name, where the transcriber got it right.
        while i1 > 0
            && j1 > 0
            && is_namey(written[j1 - 1].text)
            && !begins(j1 - 1)
            && heard_keys[i1 - 1] == written_keys[j1 - 1]
            && together(j1 - 1, j1)
        {
            (i1, j1) = (i1 - 1, j1 - 1);
        }
        while i2 < heard.len()
            && j2 < written.len()
            && is_namey(written[j2].text)
            && heard_keys[i2] == written_keys[j2]
            && together(j2 - 1, j2)
        {
            (i2, j2) = (i2 + 1, j2 + 1);
        }
        while i1 < i2 && FILLERS.contains(heard_keys[i1].as_str()) {
            i1 += 1;
        }
        while i1 < i2 && FILLERS.contains(heard_keys[i2 - 1].as_str()) {
            i2 -= 1;
        }
        let limits = 1..=CORRECTION_WORDS;
        if !limits.contains(&(i2 - i1)) || !limits.contains(&(j2 - j1)) {
            continue;
        }
        // The widening stopped at a capitalised word that starts the sentence:
        // the name may run on into it, so what is left is part of a name, and a
        // part is not learned. An everyday word there is not part of it.
        if j1 > 0
            && is_namey(written[j1 - 1].text)
            && together(j1 - 1, j1)
            && !EVERYDAY.contains(written_keys[j1 - 1].as_str())
        {
            continue;
        }
        let before: Vec<&str> = heard[i1..i2].iter().map(|w| w.text).collect();
        let after: Vec<&str> = written[j1..j2].iter().map(|w| w.text).collect();
        let (before_keys, after_keys) = (&heard_keys[i1..i2], &written_keys[j1..j2]);
        // A capital that only starts the sentence makes nothing a name.
        if begins(j1) && !after[1..].iter().any(|w| is_titled(w)) && !is_technical(after[0]) {
            continue;
        }
        if !after.iter().any(|w| is_namey(w))
            || after_keys.iter().any(|w| COMMON.contains(w.as_str()))
            || before_keys.iter().all(|w| EVERYDAY.contains(w.as_str()))
        {
            continue;
        }
        // The name was heard right, and only the words around it were rewritten
        // ("on github" made "We use GitHub").
        let names_heard = after
            .iter()
            .zip(after_keys)
            .filter(|(word, _)| is_namey(word))
            .all(|(_, key)| before_keys.contains(key));
        // Or it was said somewhere else, and the cleanup moved it.
        if names_heard || heard_joined.contains(&joined(after_keys)) {
            continue;
        }
        let (plain_before, plain_after) = (plain(&before.join(" ")), plain(&after.join(" ")));
        if plain_before == plain_after {
            continue;
        }
        let likeness = difflib::ratio(&plain_before, &plain_after)
            .max(difflib::ratio(&sound(&before), &sound(&after)));
        if likeness < CORRECTION_LIKENESS {
            continue;
        }
        let (a, b) = (plain_before.chars().count(), plain_after.chars().count());
        let (shorter, longer) = if b < a {
            (&plain_after, &plain_before)
        } else {
            (&plain_before, &plain_after)
        };
        // A suffix taken off or put on, or a short word grown into a longer
        // one, unless the two are as good as the same.
        if longer.starts_with(shorter.as_str())
            && (a.abs_diff(b) <= 4 || likeness < CORRECTION_SAME)
        {
            continue;
        }
        let pair = (before.join(" "), after.join(" "));
        if seen.insert((fold(&pair.0), fold(&pair.1))) {
            found.push(pair);
        }
    }
    found
}

impl Dictionary {
    /// Count the names in one finished dictation and learn the ones that have
    /// now been seen often enough. None when the dictation taught nothing, and
    /// the dictionary need not be written; else the entries added.
    ///
    /// Only a term that both the transcriber heard and the cleanup kept counts,
    /// once per dictation. A run at the start of a sentence counts only once
    /// the same run has been seen in the middle of one.
    pub fn learn(&mut self, raw: &str, text: &str, language: &str) -> Option<Vec<Entry>> {
        if capitalises_nouns(language, raw) {
            return None;
        }
        let heard: HashSet<String> = folded_words(raw).into_iter().collect();
        let found: Vec<(String, bool)> = runs(text)
            .into_iter()
            .filter(|(term, _)| term.split(' ').all(|w| heard.contains(&fold(w))))
            .collect();

        let mut known: HashSet<String> = self.rejected.iter().cloned().collect();
        for entry in &self.entries {
            known.insert(fold(&entry.term));
            known.insert(fold(entry.hint()));
        }
        // A spelling that is only part of a longer listed name is that name
        // heard in part, not a term of its own.
        let longer: Vec<String> = self
            .entries
            .iter()
            .map(|e| folded_words(e.hint()))
            .filter(|words| words.len() > 1)
            .map(|words| joined(&words))
            .collect();

        let middle: HashSet<&str> = found
            .iter()
            .filter(|(_, starts)| !starts)
            .map(|(term, _)| term.as_str())
            .collect();
        let mut terms: Vec<(String, &str)> = Vec::new();
        for (term, starts) in &found {
            let key = fold(term);
            if *starts && !middle.contains(term.as_str()) && !self.pending.contains_key(&key) {
                continue;
            }
            if !terms.iter().any(|(k, _)| *k == key) {
                terms.push((key, term));
            }
        }
        terms.retain(|(key, _)| !known.contains(key));
        let fixed: Vec<(String, String)> = corrections(raw, text)
            .into_iter()
            .filter(|(before, after)| {
                let after_words = joined_words(after);
                !known.contains(&fold(before))
                    && !known.contains(&fold(after))
                    && !longer.iter().any(|name| name.contains(&after_words))
            })
            .collect();
        if terms.is_empty() && fixed.is_empty() {
            return None;
        }

        self.clock += 1;
        let mut added = Vec::new();
        for (before, after) in &fixed {
            let (heard, spelling) = (fold(before), fold(after));
            if self.count(format!("{heard}{PAIR}{spelling}")) {
                added.extend(Entry::new(before, after, Source::Auto, 0));
                known.extend([heard, spelling]);
            }
        }
        for (key, term) in terms {
            if !known.contains(&key) && self.count(key.clone()) {
                added.extend(Entry::new(term, "", Source::Auto, 0));
                known.insert(key);
            }
        }
        self.entries.extend(added.iter().cloned());
        if self.pending.len() > PENDING_LIMIT {
            let mut seen: Vec<u64> = self.pending.values().map(|(_, at)| *at).collect();
            seen.sort_unstable_by(|a, b| b.cmp(a));
            let oldest = seen[PENDING_LIMIT - 1];
            self.pending.retain(|_, (_, at)| *at >= oldest);
        }
        Some(added)
    }

    /// One more sighting; true when it was the last one needed.
    fn count(&mut self, key: String) -> bool {
        let seen = self.pending.get(&key).map_or(0, |(count, _)| *count) + 1;
        if seen >= LEARN_AFTER {
            self.pending.remove(&key);
            return true;
        }
        self.pending.insert(key, (seen, self.clock));
        false
    }
}
