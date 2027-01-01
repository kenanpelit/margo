//! Deciding whether a recording actually contains speech.
//!
//! Absolute thresholds don't travel between machines: one laptop's built-in
//! microphone sits at -70 dBFS when the room is quiet, another clips the same
//! room at -35. So the main test is relative: speech has to rise clearly above
//! this recording's own noise floor, and has to last long enough to be a word.
//!
//! The transcription models are the reason this matters: fed near-silence they
//! don't return an empty string, they invent one ("Thanks for watching",
//! "Altyazı M.K."), which is what the phrase list catches as a second line of
//! defence.

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// Stock phrases the models produce when handed silence. Kept deliberately
/// narrow: only sentences nobody dictates on purpose in a two-second clip.
/// Whisper does invent "you" and "bye" too, but people dictate both as whole
/// answers, so a single word never belongs here.
const HALLUCINATIONS: &[&str] = &[
    "altyazi mk",
    "altyazi m k",
    "altyazi",
    "altyazilar",
    "abone olmayi unutmayin",
    "izlediginiz icin tesekkurler",
    "izlediginiz icin tesekkur ederim",
    "izlediginiz icin tesekkur ederiz",
    "kanalima abone olmayi unutmayin",
    "altyazi mk altyazi mk",
    "thanks for watching",
    "thank you for watching",
    "please subscribe",
    "subscribe to my channel",
    "mbc masr",
    "sous titres realises par la communaute damara org",
    "amara org community",
    "sous titrage st 501",
];

/// Every word a Turkish subtitle credit is built from. Whisper strings these
/// together in new orders, so a short clip made only of them, with the M.K.
/// signature in it, is a credit line nobody dictated, whatever the order.
const CREDIT_WORDS: &[&str] = &["ceviri", "ve", "altyazi", "altyazilar", "mk", "m", "k"];

/// With its loud end here or above, a recording is well past ordinary room
/// tone. Its floor is then either loud noise or, when nobody paused, the speech
/// itself, and a voice may never rise the whole margin above it.
/// [`LOUD_MARGIN_DB`] is enough there: a steady fan moves by a dB or two.
const LOUD_DB: f64 = -25.0;
const LOUD_MARGIN_DB: f64 = 4.0;

/// The levels of one recording.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stats {
    pub noise_db: f64,
    pub speech_db: f64,
    pub dynamic_db: f64,
    pub voiced_seconds: f64,
}

/// When a recording counts as speech.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    /// Below this it is never speech.
    pub silence_db: f64,
    /// How far speech must rise above the noise floor.
    pub margin_db: f64,
    pub min_voiced_seconds: f64,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            silence_db: -55.0,
            margin_db: 10.0,
            min_voiced_seconds: 0.3,
        }
    }
}

pub fn to_db(level: f64) -> f64 {
    if level > 0.0 {
        20.0 * level.log10()
    } else {
        -120.0
    }
}

fn percentile(sorted: &[f64], fraction: f64) -> f64 {
    let index = (sorted.len() as f64 * fraction) as usize;
    sorted
        .get(index.min(sorted.len().saturating_sub(1)))
        .copied()
        .unwrap_or(0.0)
}

/// How far above its own floor this recording's speech has to rise. Scaled, so
/// that a margin set higher still asks for more, and never wider than a margin
/// set lower.
fn margin(speech_db: f64, margin_db: f64) -> f64 {
    if speech_db < LOUD_DB {
        margin_db
    } else {
        margin_db.min(LOUD_MARGIN_DB.max(margin_db * 0.4))
    }
}

/// Turn the level of each chunk into the numbers the decision needs.
pub fn analyse(levels: &[f64], chunk_seconds: f64, margin_db: f64) -> Stats {
    if levels.is_empty() {
        return Stats {
            noise_db: -120.0,
            speech_db: -120.0,
            dynamic_db: 0.0,
            voiced_seconds: 0.0,
        };
    }
    let mut sorted = levels.to_vec();
    sorted.sort_by(f64::total_cmp);
    let noise_db = to_db(percentile(&sorted, 0.10));
    let speech_db = to_db(percentile(&sorted, 0.90));
    // Anything this far above the recording's own floor counts as voice.
    let gate_db = noise_db + margin(speech_db, margin_db);
    let voiced = levels.iter().filter(|&&v| to_db(v) >= gate_db).count();
    Stats {
        noise_db,
        speech_db,
        dynamic_db: speech_db - noise_db,
        voiced_seconds: voiced as f64 * chunk_seconds,
    }
}

/// Whether the recording holds no speech worth sending on. Any one of these is
/// enough: its loud end is below the absolute floor, nothing rose far enough
/// for long enough, or the level never moved, as with hiss, hum or a fan.
pub fn is_silent(stats: &Stats, limits: &Limits) -> bool {
    if stats.speech_db < limits.silence_db || stats.voiced_seconds < limits.min_voiced_seconds {
        return true;
    }
    // Only distrust flat dynamics near the floor; a loud, evenly spoken
    // sentence legitimately has a narrow range.
    let margin_db = margin(stats.speech_db, limits.margin_db);
    stats.speech_db < limits.silence_db + 12.0 && stats.dynamic_db < margin_db * 0.6
}

fn is_subtitle_credit(words: &[&str]) -> bool {
    words.iter().all(|w| CREDIT_WORDS.contains(w))
        && words.iter().any(|w| matches!(*w, "altyazi" | "altyazilar"))
        && (words.contains(&"mk") || words.join(" ").contains("m k"))
}

fn normalise(text: &str) -> String {
    let plain: String = text
        .to_lowercase()
        .nfkd()
        .filter(|&c| !is_combining_mark(c))
        .map(|c| if c == 'ı' { 'i' } else { c })
        .filter(|&c| c.is_alphanumeric() || c == '_' || c.is_whitespace())
        .collect();
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A stock phrase returned for a clip this short is almost certainly invented.
const MAX_INVENTED_SECONDS: f64 = 6.0;

pub fn looks_invented(text: &str, seconds: f64) -> bool {
    if seconds > MAX_INVENTED_SECONDS {
        return false;
    }
    let normalised = normalise(text);
    if normalised.is_empty() || HALLUCINATIONS.contains(&normalised.as_str()) {
        return true;
    }
    let words: Vec<&str> = normalised.split(' ').collect();
    // "Altyazı M.K. Altyazı M.K. Altyazı M.K.": the same stock line repeated.
    is_subtitle_credit(&words)
        || HALLUCINATIONS.iter().any(|phrase| {
            let parts: Vec<&str> = phrase.split(' ').collect();
            parts.len() >= 2
                && words.len().is_multiple_of(parts.len())
                && words.chunks(parts.len()).all(|chunk| chunk == parts)
        })
}

/// Whether somebody spoke and has been quiet for the last `seconds`.
pub fn fell_silent(levels: &[f64], chunk_seconds: f64, seconds: f64, limits: &Limits) -> bool {
    let quiet = (seconds / chunk_seconds).ceil() as usize;
    let Some(before) = levels.len().checked_sub(quiet).filter(|n| *n > 0) else {
        return false;
    };
    let stats = analyse(levels, chunk_seconds, limits.margin_db);
    let speech = (stats.noise_db + limits.margin_db).max(limits.silence_db);
    !is_silent(
        &analyse(&levels[..before], chunk_seconds, limits.margin_db),
        limits,
    ) && levels[before..].iter().all(|level| to_db(*level) < speech)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pause_is_not_the_end_and_a_quiet_start_is_none_either() {
        let limits = Limits::default();
        let over = |levels: &[f64]| fell_silent(levels, 0.064, 2.0, &limits);
        let spoken: Vec<f64> = (0..50)
            .map(|n| if n % 5 == 0 { 0.002 } else { 0.1 })
            .collect();
        let with = |quiet: usize| [spoken.clone(), vec![0.002; quiet]].concat();
        assert!(!over(&with(20)));
        assert!(over(&with(32)));
        assert!(!over(&[0.002; 200]));
        assert!(!over(&[]));
    }
}
