//! What the language models are told. The texts are Dikte's, in English and
//! Turkish, and live in `prompts/`.

use crate::profiles::{Choice, language_name};

macro_rules! prompts {
    ($($name:literal),* $(,)?) => {
        &[$((
            $name,
            include_str!(concat!("../prompts/", $name, ".en.txt")),
            include_str!(concat!("../prompts/", $name, ".tr.txt")),
        )),*]
    };
}

const PROMPTS: &[(&str, &str, &str)] = prompts![
    "assistant",
    "cleanup",
    "file",
    "glossary-rule",
    "keep-language",
    "meeting",
    "participants-rule",
    "speaker-rule",
    "style-rule",
    "timestamp-rule",
    "translate-only",
    "translation-overrides",
    "translation-rule",
];

/// For a question about selected text, in English only.
pub const SELECTION: &str = include_str!("../prompts/selection.txt");

pub fn text(name: &str, turkish: bool) -> &'static str {
    PROMPTS
        .iter()
        .find(|(n, ..)| *n == name)
        .map_or("", |(_, english, own)| if turkish { own } else { english })
}

/// The user's own instruction, or the built-in one while that is empty.
pub fn own_or(custom: &str, name: &str, turkish: bool) -> String {
    match custom.trim() {
        "" => text(name, turkish).to_string(),
        custom => custom.to_string(),
    }
}

/// What a transcript is cleaned up for.
#[derive(Debug, Clone, Copy, Default)]
pub struct Cleanup<'a> {
    /// The user's own instruction for this kind of text, or empty. It replaces
    /// the built-in base and nothing else: the glossary, the style and the
    /// translation still follow it.
    pub custom: &'a str,
    pub glossary: &'a str,
    /// The prompts exist in Turkish and English; everything but Turkish gets
    /// the English one, which does not care what language the text is in.
    pub turkish: bool,
    /// Lines of a file, which become subtitles.
    pub subtitles: bool,
    /// Translate a dictation without tidying it: cleanup is switched off.
    pub translate_only: bool,
    /// The profile of a dictation. Files and meetings have none.
    pub choice: Option<&'a Choice>,
    pub timestamps: bool,
    pub speakers: bool,
}

impl Cleanup<'_> {
    pub fn prompt(&self) -> String {
        let turkish = self.turkish;
        let choice = self.choice.filter(|_| !self.subtitles);
        let target = choice.map_or("", |c| c.translate_to.as_str());
        let translate_only = self.translate_only && !target.is_empty();

        let mut prompt = if translate_only {
            text("translate-only", turkish).replace("{language}", language_name(target, turkish))
        } else {
            let base = if self.subtitles { "file" } else { "cleanup" };
            own_or(self.custom, base, turkish)
        };
        // Only the built-in prompt is known to hold the rule to keep the
        // language, so only there can it be taken out.
        let built_in = !target.is_empty() && !translate_only && self.custom.trim().is_empty();
        if built_in {
            prompt = prompt.replace(text("keep-language", turkish), "");
        }
        let glossary = self.glossary.trim();
        if !glossary.is_empty() {
            prompt += &text("glossary-rule", turkish).replace("{glossary}", glossary);
        }
        if let Some(choice) = choice {
            if translate_only {
                // No rewrite for the profile's style to shape, but what was
                // picked for this dictation still counts.
                prompt += &choice.picked_only().style_section(turkish);
            } else {
                prompt += &choice.style_section(turkish);
                prompt += &choice.translation_section(turkish, !built_in);
            }
        }
        if self.timestamps {
            prompt += text("timestamp-rule", turkish);
        }
        if self.speakers {
            prompt += text("speaker-rule", turkish);
        }
        prompt
    }
}
