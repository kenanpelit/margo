//! The personal dictionary: names and terms, one record each.
//!
//! It is handed to the transcription model as a hint and to the cleanup model
//! as a glossary. Entries mdikte learned by itself are marked, so that they can
//! be told apart from the ones the user typed.

pub mod learn;

use crate::text::{fold, squeeze};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

/// Learned words the user deleted, which are not learned again.
const REJECTED_LIMIT: usize = 500;
/// How much room the learned entries may take in the transcription hint, in
/// characters. Whisper reads at most 224 tokens of prompt and keeps the end of
/// a longer one; 600 characters stay inside that even for text that tokenises
/// badly. Typed entries are never trimmed. The glossary has no such limit.
const HINT_BUDGET: usize = 600;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    #[default]
    Manual,
    Auto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// The term, or what is heard instead of `spelling`.
    pub term: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub spelling: String,
    #[serde(default)]
    pub source: Source,
    /// Line breaks before it, so that the list reads as it was typed.
    #[serde(default)]
    pub breaks: u8,
}

impl Entry {
    /// A clean record, or None when there is no term to keep.
    pub fn new(term: &str, spelling: &str, source: Source, breaks: usize) -> Option<Entry> {
        let term = squeeze(&term.replace(',', " "));
        let mut spelling = squeeze(&spelling.replace(',', " "));
        if term.is_empty() {
            return None;
        }
        if spelling == term {
            spelling.clear();
        }
        Some(Entry {
            term,
            spelling,
            source,
            breaks: breaks.min(9) as u8,
        })
    }

    /// What the transcription model is told: the spelling to aim for.
    pub fn hint(&self) -> &str {
        if self.spelling.is_empty() {
            &self.term
        } else {
            &self.spelling
        }
    }

    /// What the cleanup model is told. An arrow, the way the cleanup prompt's
    /// own examples show a word before and after.
    fn gloss(&self) -> String {
        if self.spelling.is_empty() {
            self.term.clone()
        } else {
            format!("{} -> {}", self.term, self.spelling)
        }
    }
}

/// The entries of a list typed as free text, one per line or comma, where
/// `heard -> spelling` says how a misheard word is written.
pub fn parse(text: &str) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    let mut breaks = 0;
    for line in text.lines() {
        for piece in line.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            let (term, spelling) = piece.split_once("->").unwrap_or((piece, ""));
            let before = if out.is_empty() { 0 } else { breaks };
            if let Some(entry) = Entry::new(term, spelling, Source::Manual, before) {
                out.push(entry);
                breaks = 0;
            }
        }
        breaks += 1;
    }
    out
}

fn render(entries: &[Entry], show: impl Fn(&Entry) -> String) -> String {
    let mut out = String::new();
    for (n, entry) in entries.iter().enumerate() {
        match (n, entry.breaks) {
            (0, _) => {}
            (_, 0) => out.push_str(", "),
            (_, breaks) => out.extend(std::iter::repeat_n('\n', breaks.into())),
        }
        out.push_str(&show(entry));
    }
    out
}

/// A correction waits for its count as "heard -> spelling".
const PAIR: &str = " -> ";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dictionary {
    pub entries: Vec<Entry>,
    /// Names still being counted: how often, and when last.
    pub pending: BTreeMap<String, (u32, u64)>,
    pub rejected: Vec<String>,
    /// Dictations learned from so far.
    pub clock: u64,
}

impl Dictionary {
    /// The transcription hint: every typed entry, then as many of the learned
    /// ones as fit in what is left of the room. `reserve` is kept free for what
    /// the caller adds, the names of a meeting's participants.
    pub fn hint(&self, reserve: usize) -> String {
        let show = |e: &Entry| e.hint().to_string();
        let (learned, mut kept): (Vec<_>, Vec<_>) = self
            .entries
            .iter()
            .cloned()
            .partition(|e| e.source == Source::Auto);
        for mut entry in learned {
            entry.breaks = 0;
            kept.push(entry);
            if render(&kept, show).chars().count() + reserve > HINT_BUDGET {
                kept.pop();
                break;
            }
        }
        render(&kept, show)
    }

    pub fn glossary(&self) -> String {
        render(&self.entries, Entry::gloss)
    }

    /// Take over what a settings page holds. `loaded` is what the page was
    /// given when it opened: an entry that arrived since was learned meanwhile
    /// and stays, since nobody saw it and leaving it out is no deletion. A
    /// learned entry that was taken out is refused from then on.
    pub fn edit(&mut self, edited: Vec<Entry>, loaded: &[Entry]) {
        let terms =
            |list: &[Entry]| -> HashSet<String> { list.iter().map(|e| fold(&e.term)).collect() };
        let with_spellings = |list: &[Entry]| -> HashSet<String> {
            list.iter()
                .flat_map(|e| [fold(&e.term), fold(e.hint())])
                .collect()
        };
        let (seen, have) = (terms(loaded), with_spellings(&edited));
        let arrived = self.entries.drain(..).filter(|e| {
            let term = fold(&e.term);
            !seen.contains(&term) && !have.contains(&term) && !have.contains(&fold(e.hint()))
        });
        let mut merged = edited;
        merged.extend(arrived.collect::<Vec<_>>());

        let (kept, in_use) = (terms(&merged), with_spellings(&merged));
        for entry in loaded.iter().filter(|e| e.source == Source::Auto) {
            let term = fold(&entry.term);
            if kept.contains(&term) {
                continue;
            }
            // The spelling too, so that the same name heard another wrong way
            // does not bring it straight back.
            for refused in [term, fold(&entry.spelling)] {
                if !refused.is_empty()
                    && !self.rejected.contains(&refused)
                    && !in_use.contains(&refused)
                {
                    self.rejected.push(refused);
                }
            }
        }
        let excess = self.rejected.len().saturating_sub(REJECTED_LIMIT);
        self.rejected.drain(..excess);
        self.entries = merged;
    }

    /// Drop names still being counted. They are words out of dictations, kept
    /// only for learning, and go when learning or the history does: all of
    /// them, or the ones that occur in `texts`, the rows that were deleted.
    pub fn forget_pending(&mut self, texts: Option<&[String]>) {
        let Some(texts) = texts else {
            self.pending.clear();
            return;
        };
        let rows: Vec<String> = texts.iter().map(|t| learn::joined_words(t)).collect();
        self.pending.retain(|term, _| {
            !term.split(PAIR).any(|side| {
                let words = learn::joined_words(side);
                words.len() > 2 && rows.iter().any(|row| row.contains(&words))
            })
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn auto(term: &str, spelling: &str) -> Entry {
        Entry::new(term, spelling, Source::Auto, 0).unwrap()
    }

    #[test]
    fn a_typed_list_reads_back_as_it_was_typed() {
        let text = "Slurm, margo\n\nKubernetes\npull request";
        let dictionary = Dictionary {
            entries: parse(text),
            ..Dictionary::default()
        };
        assert_eq!(dictionary.hint(0), text);
    }

    #[test]
    fn a_misheard_word_is_a_hint_by_its_spelling_and_a_glossary_by_both() {
        let dictionary = Dictionary {
            entries: parse("klod kod -> Claude Code, margo"),
            ..Dictionary::default()
        };
        assert_eq!(dictionary.hint(0), "Claude Code, margo");
        assert_eq!(dictionary.glossary(), "klod kod -> Claude Code, margo");
    }

    #[test]
    fn learned_entries_only_fill_what_room_is_left() {
        let mut dictionary = Dictionary {
            entries: parse(&"uzun bir terim, ".repeat(36)),
            ..Dictionary::default()
        };
        let typed = dictionary.hint(0);
        dictionary.entries.push(auto("Ayşe", ""));
        dictionary.entries.push(auto(&"x".repeat(60), ""));
        assert_eq!(dictionary.hint(0), format!("{typed}, Ayşe"));
        assert_eq!(dictionary.hint(60), typed);
    }

    #[test]
    fn what_was_learned_while_the_page_was_open_stays() {
        let mut dictionary = Dictionary {
            entries: parse("margo"),
            ..Dictionary::default()
        };
        let loaded = dictionary.entries.clone();
        dictionary.entries.push(auto("Ayşe", ""));
        dictionary.edit(parse("margo, Slurm"), &loaded);
        let terms: Vec<&str> = dictionary.entries.iter().map(|e| e.term.as_str()).collect();
        assert_eq!(terms, ["margo", "Slurm", "Ayşe"]);
    }

    #[test]
    fn a_learned_entry_that_was_deleted_is_refused_with_its_spelling() {
        let mut dictionary = Dictionary {
            entries: vec![auto("klod kod", "Claude Code")],
            ..Dictionary::default()
        };
        let loaded = dictionary.entries.clone();
        dictionary.edit(Vec::new(), &loaded);
        assert!(dictionary.entries.is_empty());
        assert_eq!(dictionary.rejected, ["klod kod", "claude code"]);
    }

    #[test]
    fn deleting_a_dictation_forgets_the_names_counted_in_it() {
        let mut dictionary = Dictionary::default();
        for term in ["ayse", "klod kod -> claude code", "slurm"] {
            dictionary.pending.insert(term.into(), (1, 1));
        }
        dictionary.forget_pending(Some(&["Ayse ile Claude Code denedik".into()]));
        assert_eq!(dictionary.pending.keys().collect::<Vec<_>>(), ["slurm"]);
        dictionary.forget_pending(None);
        assert!(dictionary.pending.is_empty());
    }
}
