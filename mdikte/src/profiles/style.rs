//! The style preferences, what each tells the cleanup, and reading them off
//! text the user wrote.

use crate::text::word_set;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::LazyLock;

/// One value a preference can take: key, value, and the prompt line in English
/// and Turkish. Each line says what to do to the shape of the text; none may add
/// or remove anything that was said. In the order they are offered.
const PREFERENCES: &[(&str, &str, &str, &str)] = &[
    (
        "formality",
        "casual",
        "Write in a relaxed, conversational register, the way a message to a colleague reads.",
        "Rahat, konuşur gibi bir dil kullan; bir iş arkadaşına yazılmış bir mesaj gibi okunsun.",
    ),
    (
        "formality",
        "neutral",
        "Write in a plain, neutral register: neither chatty nor stiff.",
        "Sade ve nötr bir dil kullan; ne laubali ne de resmi.",
    ),
    (
        "formality",
        "formal",
        "Write in a formal register, the way a professional email reads. Keep every word of content; change only the register.",
        "Resmi bir dil kullan; profesyonel bir e-posta gibi okunsun. İçerikten tek kelime eksiltme, yalnızca üslubu değiştir.",
    ),
    (
        "sentences",
        "short",
        "Prefer short sentences: split a long one where it divides naturally.",
        "Kısa cümleleri tercih et; uzun bir cümleyi doğal olarak bölündüğü yerden böl.",
    ),
    (
        "sentences",
        "long",
        "Let sentences run longer: join short ones where they belong together.",
        "Cümleler daha uzun olabilir; birbirine ait kısa cümleleri birleştir.",
    ),
    (
        "punctuation",
        "minimal",
        "Keep punctuation light: full stops and commas, and no exclamation marks, semicolons or dashes.",
        "Noktalamayı hafif tut: nokta ve virgül; ünlem, noktalı virgül ya da tire kullanma.",
    ),
    (
        "punctuation",
        "expressive",
        "Keep the exclamation marks and question marks that carry the speaker's tone.",
        "Konuşmacının tonunu taşıyan ünlem ve soru işaretlerini koru.",
    ),
    (
        "brevity",
        "concise",
        "Where two phrasings say the same thing, take the shorter one. Nothing that was said may go.",
        "Aynı şeyi söyleyen iki ifade varsa kısasını seç. Söylenen hiçbir şey gitmesin.",
    ),
    (
        "brevity",
        "complete",
        "Keep the speaker's full phrasing; tighten nothing beyond removing the filler.",
        "Konuşmacının ifadesini olduğu gibi koru; dolgu sözcükleri dışında hiçbir şeyi kısaltma.",
    ),
];

const KEYS: [&str; 4] = ["formality", "sentences", "punctuation", "brevity"];

pub fn allows(key: &str, value: &str) -> bool {
    PREFERENCES
        .iter()
        .any(|(k, v, ..)| *k == key && *v == value)
}

/// The preferences of a profile; an empty one is no preference.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Style {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub formality: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub sentences: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub punctuation: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub brevity: String,
}

impl Style {
    fn field(&mut self, key: &str) -> Option<&mut String> {
        match key {
            "formality" => Some(&mut self.formality),
            "sentences" => Some(&mut self.sentences),
            "punctuation" => Some(&mut self.punctuation),
            "brevity" => Some(&mut self.brevity),
            _ => None,
        }
    }

    pub fn get(&self, key: &str) -> &str {
        match key {
            "formality" => &self.formality,
            "sentences" => &self.sentences,
            "punctuation" => &self.punctuation,
            "brevity" => &self.brevity,
            _ => "",
        }
    }

    pub fn set(&mut self, key: &str, value: &str) {
        if let Some(field) = self.field(key) {
            *field = value.to_string();
        }
    }

    /// Only the values a preference can take.
    pub(super) fn sanitize(&mut self) {
        for key in KEYS {
            if !allows(key, self.get(key)) {
                self.set(key, "");
            }
        }
    }

    /// Take over every preference `over` has.
    pub(super) fn overlay(&mut self, over: &Style) {
        for key in KEYS {
            if !over.get(key).is_empty() {
                self.set(key, over.get(key));
            }
        }
    }

    pub(super) fn lines(&self, turkish: bool) -> Vec<&str> {
        PREFERENCES
            .iter()
            .filter(|(key, value, ..)| self.get(key) == *value)
            .map(|(_, _, english, own)| if turkish { *own } else { *english })
            .collect()
    }
}

static INFORMAL: LazyLock<HashSet<&str>> =
    LazyLock::new(|| word_set(include_str!("../../words/informal.txt")));
static FORMAL: LazyLock<HashSet<&str>> =
    LazyLock::new(|| word_set(include_str!("../../words/formal.txt")));

const CONTRACTIONS: &[&str] = &[
    "n't", "'m", "'re", "'ll", "'ve", "’m", "’re", "’ll", "’ve", "n’t",
];
/// Turkish addresses a reader formally with the second person plural.
const FORMAL_ENDINGS: &[&str] = &[
    "siniz", "sınız", "sunuz", "sünüz", "inizi", "ınızı", "iniz", "ınız",
];

/// Below this many sentences an example says too little to learn from.
const MIN_SENTENCES: usize = 3;

/// The sentences of a text, those of two words or more: cut at the space after
/// a full stop and its like, and at line breaks.
fn sentences(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut start, mut at) = (0, 0);
    let mut previous = '\0';
    while let Some(c) = text[at..].chars().next() {
        let rest = if c.is_whitespace() && matches!(previous, '.' | '!' | '?' | '…') {
            text[at..].trim_start()
        } else if c == '\n' {
            text[at..].trim_start_matches('\n')
        } else {
            previous = c;
            at += c.len_utf8();
            continue;
        };
        out.push(&text[start..at]);
        at = text.len() - rest.len();
        start = at;
        previous = '\0';
    }
    out.push(&text[start..]);
    out.retain(|s| s.split_whitespace().nth(1).is_some());
    out
}

/// Preferences read off text the user pasted in on purpose. Nothing is guessed
/// where the text gives no clear sign.
///
/// `corrections` are (what mdikte wrote, what the user made of it). The second
/// half of each counts as an example; the difference between the two is the one
/// place brevity can be read from.
pub fn learn_style(examples: &[String], corrections: &[(String, String)]) -> Style {
    let mut learned = Style::default();
    let texts: Vec<&str> = examples
        .iter()
        .chain(corrections.iter().map(|(_, after)| after))
        .map(String::as_str)
        .filter(|text| !text.trim().is_empty())
        .collect();
    let sentences: Vec<&str> = texts.iter().flat_map(|text| sentences(text)).collect();
    if sentences.len() >= MIN_SENTENCES {
        let count = sentences.len() as f64;
        let length: usize = sentences.iter().map(|s| s.split_whitespace().count()).sum();
        let average = length as f64 / count;
        if average <= 12.0 {
            learned.set("sentences", "short");
        } else if average >= 22.0 {
            learned.set("sentences", "long");
        }

        let joined = texts.join("\n");
        let ellipses = joined.matches('…').count();
        let loud = joined.matches('!').count() + ellipses + joined.matches("...").count();
        let marks = joined.matches([';', ':', '(', ')', '!', '-']).count() + ellipses;
        if loud as f64 / count >= 0.2 {
            learned.set("punctuation", "expressive");
        } else if marks == 0 {
            learned.set("punctuation", "minimal");
        }

        let lower = joined.to_lowercase();
        let (mut informal, mut formal) = (0, 0);
        for word in lower
            .split(|c: char| !(crate::text::is_alnum(c) || matches!(c, '_' | '\'' | '’')))
            .filter(|word| !word.is_empty())
        {
            let ends = |endings: &[&str]| endings.iter().any(|e| word.ends_with(e));
            informal += i32::from(INFORMAL.contains(word)) + i32::from(ends(CONTRACTIONS));
            formal += i32::from(FORMAL.contains(word))
                + i32::from(word.chars().count() > 6 && ends(FORMAL_ENDINGS));
        }
        let score = f64::from(formal - informal) / count;
        if score >= 0.3 {
            learned.set("formality", "formal");
        } else if score <= -0.3 {
            learned.set("formality", "casual");
        }
    }

    let pairs = || {
        corrections
            .iter()
            .filter(|(b, a)| !b.is_empty() && !a.is_empty())
    };
    let before: usize = pairs().map(|(b, _)| b.split_whitespace().count()).sum();
    let after: usize = pairs().map(|(_, a)| a.split_whitespace().count()).sum();
    if before > 0 {
        let (before, after) = (before as f64, after as f64);
        if after <= before * 0.8 {
            learned.set("brevity", "concise");
        } else if after >= before * 1.1 {
            learned.set("brevity", "complete");
        }
    }
    learned
}
