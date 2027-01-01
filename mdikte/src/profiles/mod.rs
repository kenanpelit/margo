//! Writing profiles: how a dictation should read, and in which language.
//!
//! A profile is a handful of style preferences (formality, sentence length,
//! punctuation, brevity, and a line of the user's own) and, optionally, a
//! language to translate into. There is always a Default profile, and any
//! number of named ones, which can list the programs and sites they are for.
//!
//! The choice made for a recording is a snapshot ([`Choice`]), taken when the
//! recording starts, so that a dictation queued behind another keeps the
//! profile it was spoken under. Only dictation is touched: files, subtitles,
//! meetings and the assistant have prompts of their own.

mod style;
pub mod titles;

pub use style::{Style, learn_style};

use crate::text::{casefold, head, squeeze};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;

/// What a translation can be asked for: code, English name, Turkish name.
pub const LANGUAGES: &[(&str, &str, &str)] = &[
    ("en", "English", "İngilizce"),
    ("tr", "Turkish", "Türkçe"),
    ("de", "German", "Almanca"),
    ("fr", "French", "Fransızca"),
    ("es", "Spanish", "İspanyolca"),
    ("it", "Italian", "İtalyanca"),
    ("pt", "Portuguese", "Portekizce"),
    ("nl", "Dutch", "Felemenkçe"),
    ("pl", "Polish", "Lehçe"),
    ("ru", "Russian", "Rusça"),
    ("uk", "Ukrainian", "Ukraynaca"),
    ("ar", "Arabic", "Arapça"),
    ("ja", "Japanese", "Japonca"),
    ("ko", "Korean", "Korece"),
    ("zh", "Chinese", "Çince"),
];

pub fn language_name(code: &str, turkish: bool) -> &str {
    LANGUAGES.iter().find(|(c, ..)| *c == code).map_or(
        code,
        |(_, english, own)| if turkish { own } else { english },
    )
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    /// Stays when the profile is renamed; empty for the Default one.
    pub id: String,
    pub name: String,
    /// Programs it is for, by application id or the short name.
    pub apps: Vec<String>,
    /// Sites it is for, as words in a browser tab's title.
    pub sites: Vec<String>,
    pub style: Style,
    /// Read off examples; used while learning is on.
    pub learned: Style,
    pub instruction: String,
    pub translate_to: String,
}

/// A program name in the form profiles are matched on.
pub fn program_key(name: &str) -> String {
    let name = name.trim().to_lowercase();
    name.strip_suffix(".exe")
        .map_or(name.clone(), str::to_string)
}

impl Profile {
    /// Made safe to use, whatever it was stored as.
    fn cleaned(mut self) -> Profile {
        self.name = head(self.name.trim(), 60).to_string();
        self.instruction = head(self.instruction.trim(), 2000).to_string();
        self.style.sanitize();
        self.learned.sanitize();
        if !LANGUAGES
            .iter()
            .any(|(code, ..)| *code == self.translate_to)
        {
            self.translate_to.clear();
        }
        let mut seen = HashSet::new();
        self.apps = self
            .apps
            .iter()
            .map(|app| program_key(app))
            .filter(|app| !app.is_empty() && seen.insert(app.clone()))
            .collect();
        seen.clear();
        self.sites = self
            .sites
            .iter()
            .map(|site| head(&squeeze(site), 60).to_string())
            .filter(|site| !site.is_empty() && seen.insert(crate::text::fold(site)))
            .take(50)
            .collect();
        let valid = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
        if self.id.len() > 32 || !self.id.chars().all(valid) {
            self.id.clear();
        }
        self
    }

    fn matches_program(&self, keys: &[&str]) -> bool {
        self.apps.iter().any(|app| keys.contains(&app.as_str()))
    }
}

/// The profiles and the switches around them, as they are stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profiles {
    /// Apply the style preferences.
    pub style: bool,
    /// Pick the profile by the program in front.
    pub by_app: bool,
    /// Translate where a profile asks for it.
    pub translation: bool,
    /// Use the preferences learned from examples.
    pub learning: bool,
    /// A named profile for everything, or empty.
    pub everywhere: String,
    pub default: Profile,
    pub named: Vec<Profile>,
}

impl Default for Profiles {
    fn default() -> Self {
        Profiles {
            style: true,
            by_app: true,
            translation: true,
            learning: false,
            everywhere: String::new(),
            default: Profile::default(),
            named: Vec::new(),
        }
    }
}

/// The dictation lengths the indicator offers, and the brevity each stands for.
pub const LENGTHS: &[(&str, &str)] = &[("short", "concise"), ("normal", ""), ("long", "complete")];

/// One recording's profile, decided when it started.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Choice {
    /// Empty for the Default profile.
    pub name: String,
    pub id: String,
    /// What was found in front, empty when nothing could be.
    pub program: String,
    /// Whether the program was asked for at all.
    pub looked: bool,
    /// The keyword that matched the tab's title. The title itself is not kept.
    pub site: String,
    pub style: Style,
    pub instruction: String,
    pub translate_to: String,
    /// Whether there is more than one profile to tell apart, and so a name worth
    /// showing.
    pub shown: bool,
    /// Picked on the indicator: a key of [`LENGTHS`], or empty.
    pub length: String,
    /// Picked on the indicator; `Some("")` takes the profile's away.
    pub formality: Option<String>,
}

impl Profiles {
    fn default_profile(&self) -> Profile {
        let mut profile = self.default.clone().cleaned();
        profile.name.clear();
        profile.id.clear();
        profile
    }

    /// The named profiles, each with a name of its own; nameless or repeated
    /// ones are dropped rather than guessed at.
    pub fn named(&self) -> Vec<Profile> {
        let mut seen = HashSet::new();
        self.named
            .iter()
            .map(|profile| profile.clone().cleaned())
            .filter(|p| !p.name.is_empty() && seen.insert(casefold(&p.name)))
            .map(|mut profile| {
                if profile.id.is_empty() {
                    // Typed in by hand: named after itself until the settings
                    // page gives it a real one.
                    let digest = Sha256::digest(casefold(&profile.name).as_bytes());
                    profile.id = digest[..6]
                        .iter()
                        .fold(String::from("n"), |id, byte| format!("{id}{byte:02x}"));
                }
                profile
            })
            .collect()
    }

    fn by_name(&self, name: &str) -> Option<Profile> {
        let wanted = casefold(name);
        (!wanted.is_empty())
            .then(|| {
                self.named()
                    .into_iter()
                    .find(|p| casefold(&p.name) == wanted)
            })
            .flatten()
    }

    /// Whether starting a recording should look at the program in front: not
    /// when it would decide nothing.
    pub fn wants_program(&self) -> bool {
        self.by_app
            && self.by_name(&self.everywhere).is_none()
            && self
                .named()
                .iter()
                .any(|p| !p.apps.is_empty() || !p.sites.is_empty())
    }

    fn for_program(&self, program: &str) -> Option<Profile> {
        let key = program_key(program);
        if key.is_empty() {
            return None;
        }
        let mut keys = vec![key.as_str()];
        // An application id, org.kde.konsole, answers to its short name too.
        // Only one of three parts or more, so that libreoffice.calc does not
        // answer to "calc" and python3.12 not to "12".
        let parts: Vec<&str> = key.split('.').collect();
        if !key.contains(' ') && parts.len() >= 3 && parts.iter().all(|p| !p.is_empty()) {
            keys.extend(parts.last());
        }
        self.named().into_iter().find(|p| p.matches_program(&keys))
    }

    /// The profile whose site is in the site part of a tab's title, and the
    /// keyword that said so. Of two that match, the one for the segment the
    /// site was most likely taken from wins.
    fn for_site(&self, title: &str) -> Option<(Profile, String)> {
        let named = self.named();
        titles::site_segments(title).iter().find_map(|segment| {
            named.iter().find_map(|profile| {
                let site = profile
                    .sites
                    .iter()
                    .find(|site| titles::site_in(site, segment))?;
                Some((profile.clone(), site.clone()))
            })
        })
    }

    fn snapshot(&self, profile: Option<Profile>, program: &str, looked: bool) -> Choice {
        let profile = profile.unwrap_or_else(|| self.default_profile());
        let mut choice = Choice {
            program: program_key(program),
            looked,
            shown: !self.named().is_empty(),
            ..Choice::default()
        };
        if self.style {
            // Explicit choices over learned ones.
            if self.learning {
                choice.style = profile.learned;
            }
            choice.style.overlay(&profile.style);
            choice.instruction = profile.instruction;
        }
        if self.translation {
            choice.translate_to = profile.translate_to;
        }
        choice.name = profile.name;
        choice.id = profile.id;
        choice
    }

    /// The choice for a recording started with `program` in front. `looked`
    /// says whether it was asked for, or skipped as not needed. A site in the
    /// browser tab's `title` wins, then the program, then Default.
    pub fn choose(&self, program: &str, looked: bool, title: &str) -> Choice {
        let mut site = String::new();
        let mut chosen = self.by_name(&self.everywhere);
        if chosen.is_none() && self.by_app {
            if !title.is_empty()
                && titles::is_browser(program)
                && let Some((profile, keyword)) = self.for_site(title)
            {
                chosen = Some(profile);
                site = keyword;
            }
            chosen = chosen.or_else(|| self.for_program(program));
        }
        let mut choice = self.snapshot(chosen, program, looked);
        choice.site = site;
        choice
    }

    /// The choice for a retry: the profile it was first spoken under, by id so
    /// that a rename does not lose it, and the program it was spoken into.
    pub fn again(&self, name: &str, id: &str, program: Option<&str>) -> Choice {
        let profile = (!id.is_empty())
            .then(|| self.named().into_iter().find(|p| p.id == id))
            .flatten()
            .or_else(|| self.by_name(name));
        self.snapshot(profile, program.unwrap_or(""), program.is_some())
    }

    /// Write what was picked on the indicator into the profile it was picked
    /// for, so that its next dictation starts from it. False when that changes
    /// nothing, or the profile has been removed since.
    pub fn keep(&mut self, choice: &Choice) -> bool {
        let picks = choice.picks();
        let before = self.clone();
        let learning = self.learning;
        if choice.id.is_empty() {
            self.default = self.default_profile();
            self.default.put(&picks, learning);
        } else {
            self.named = self.named();
            if let Some(profile) = self.named.iter_mut().find(|p| p.id == choice.id) {
                profile.put(&picks, learning);
            }
        }
        let changed =
            self.default_profile() != before.default_profile() || self.named() != before.named();
        if !changed {
            *self = before;
        }
        changed
    }
}

impl Profile {
    /// Set preferences, an empty one taking it away. While learning is on the
    /// learned one goes with it, as it would otherwise come back in its place.
    fn put(&mut self, picks: &[(&str, &str)], learning: bool) {
        for (key, value) in picks {
            self.style.set(key, value);
            if value.is_empty() && learning {
                self.learned.set(key, "");
            }
        }
    }
}

impl Choice {
    /// With the length picked for this dictation, which replaces the profile's
    /// brevity and leaves every other preference alone.
    pub fn with_length(mut self, length: &str) -> Choice {
        if let Some((_, brevity)) = LENGTHS.iter().find(|(key, _)| *key == length) {
            self.style.set("brevity", brevity);
            self.length = length.to_string();
        }
        self
    }

    /// The same for the formality, where "" takes the profile's away.
    pub fn with_formality(mut self, formality: &str) -> Choice {
        if formality.is_empty() || style::allows("formality", formality) {
            self.style.set("formality", formality);
            self.formality = Some(formality.to_string());
        }
        self
    }

    /// The length this dictation comes out at. Without `tidying` (cleanup off,
    /// only a translation) the profile's style is not applied.
    pub fn length_shown(&self, tidying: bool) -> &str {
        if !self.length.is_empty() {
            return &self.length;
        }
        let brevity = if tidying {
            self.style.get("brevity")
        } else {
            ""
        };
        LENGTHS
            .iter()
            .find(|(_, value)| *value == brevity)
            .map_or("normal", |(key, _)| key)
    }

    pub fn formality_shown(&self, tidying: bool) -> &str {
        match &self.formality {
            Some(picked) => picked,
            None if tidying => self.style.get("formality"),
            None => "",
        }
    }

    /// What was picked on the indicator, as the preferences it stands for.
    fn picks(&self) -> Vec<(&str, &str)> {
        let brevity = LENGTHS
            .iter()
            .find(|(key, _)| *key == self.length)
            .map(|(_, brevity)| ("brevity", *brevity));
        let formality = self.formality.as_deref().map(|f| ("formality", f));
        brevity.into_iter().chain(formality).collect()
    }

    /// Nothing left of the style but what was picked: what a translation with
    /// cleanup off is told.
    pub fn picked_only(&self) -> Choice {
        let mut choice = self.clone();
        choice.instruction.clear();
        choice.style = Style::default();
        for (key, value) in self.picks() {
            choice.style.set(key, value);
        }
        choice
    }

    /// What the cleanup is told about the style, or "" when it asks for nothing.
    pub fn style_section(&self, turkish: bool) -> String {
        let mut lines = self.style.lines(turkish);
        if !self.instruction.is_empty() {
            lines.push(&self.instruction);
        }
        if lines.is_empty() {
            return String::new();
        }
        let list: Vec<String> = lines.iter().map(|line| format!("- {line}")).collect();
        crate::prompts::text("style-rule", turkish).replace("{lines}", &list.join("\n"))
    }

    /// `overrides` when the prompt above may still hold a rule to keep the
    /// language, as one of the user's own can.
    pub fn translation_section(&self, turkish: bool, overrides: bool) -> String {
        if self.translate_to.is_empty() {
            return String::new();
        }
        let sentence = if overrides {
            crate::prompts::text("translation-overrides", turkish)
        } else {
            ""
        };
        crate::prompts::text("translation-rule", turkish)
            .replace("{overrides}", sentence)
            .replace("{language}", language_name(&self.translate_to, turkish))
    }
}
