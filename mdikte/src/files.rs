//! What is said in an audio or video file, as a text or as subtitles.
//!
//! ffmpeg reads whatever it is given. The sound is heard in pieces: a service
//! takes no more in one request, and it shows how far it has come. Pieces with
//! times overlap, and what was heard twice is dropped again.

use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;
use std::time::Duration;

use margo_fs::path::on_path;
use regex::Regex;

use crate::config::Config;
use crate::http::Error;
use crate::program::{self, Failure, Stop};
use crate::prompts::Cleanup;
use crate::record::{RATE, Sound};
use crate::srtwrap;
use crate::store::Store;
use crate::text::harmless;

/// How many seconds are heard at a time, and how far back the next piece
/// starts.
#[derive(Debug, Clone, Copy)]
struct Size(usize, usize);
/// One of whisper's windows back, so that a sentence the cut fell into is heard
/// whole by one of the two.
const TIMES: Size = Size(600, 30);
/// Telling speakers apart takes several times as long, and needs more of what
/// both pieces have to know them again.
const SPEAKERS: Size = Size(300, 60);
/// As much text as is put right in one question.
const BLOCK_CHARS: usize = 12_000;
/// How long a subtitle stays when nothing says when it ends.
const SHORTEST: f64 = 1.5;
/// A film of some hours takes ffmpeg a minute.
const READ_TIMEOUT: Duration = Duration::from_secs(1800);

/// Something said, with its times in seconds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Line {
    pub start: f64,
    pub end: f64,
    pub text: String,
    /// The speaker, counted from 0, when they are told apart.
    pub who: Option<usize>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Wanted {
    /// A `[mm:ss]` in front of every line.
    pub times: bool,
    /// Have the text put right.
    pub edit: bool,
    /// Who says it, in front of every line.
    pub speakers: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Written {
    pub text: String,
    /// Empty without times.
    pub lines: Vec<Line>,
    /// Why it stops before the end, or was not put right.
    pub warning: String,
}

/// What hears and edits.
pub trait Ears {
    /// With times; an engine that gives none is not asked.
    fn lines(&self, sound: &Sound, hint: &str, stop: &Stop) -> Result<Vec<Line>, Error>;
    /// Without times; nothing when nobody speaks.
    fn words(&self, sound: &Sound, hint: &str, stop: &Stop) -> Result<String, Error>;
    /// Whether what is chosen gives times.
    fn gives_times(&self) -> bool;
    /// With times, and a label for who speaks that holds for this answer.
    fn voices(&self, _: &Sound, _: &str, _: &Stop) -> Result<Vec<(Line, String)>, Error> {
        Err(Error::new(
            "The engine that listens cannot tell speakers apart.",
        ))
    }
    fn tells_speakers(&self) -> bool {
        false
    }
    fn edit(&self, text: &str, rules: &str, stop: &Stop) -> Result<String, Error>;
}

/// The sound of `path`, in one channel at our rate.
pub fn read(path: &Path, stop: &Stop) -> Result<Sound, Error> {
    if !on_path("ffmpeg") {
        return Err(Error::new("ffmpeg not found. Install it to read files."));
    }
    let mut command = Command::new("ffmpeg");
    command
        .args(["-nostdin", "-v", "error", "-i"])
        .arg(path)
        .args(["-vn", "-ac", "1", "-ar", &RATE.to_string()])
        .args(["-f", "s16le", "-"]);
    let pcm =
        program::run_bytes(&mut command, b"", READ_TIMEOUT, stop).map_err(|why| match why {
            Failure::Stopped => Error::stopped(),
            Failure::TimedOut(_) => Error::new("ffmpeg did not come to an end."),
            Failure::Start(why) | Failure::Failed(why) => {
                Error::new(format!("The file cannot be read: {why}"))
            }
        })?;
    if pcm.len() < RATE / 2 {
        return Err(Error::new("There is no sound in this file."));
    }
    Ok(Sound {
        pcm,
        levels: Vec::new(),
    })
}

/// Everything said in `sound`. What was heard before a failure is not thrown
/// away: it comes back with the reason.
pub fn transcribe(
    sound: &Sound,
    wanted: Wanted,
    config: &Config,
    store: &Store,
    ears: &dyn Ears,
    stop: &Stop,
    say: &dyn Fn(&str),
) -> Result<Written, Error> {
    let dictionary = store.dictionary();
    let hint = dictionary.hint(0);
    let mut written = Written::default();
    if wanted.times && !ears.gives_times() {
        return Err(Error::new(
            "The engine that listens gives no times. Choose Whisper for subtitles.",
        ));
    }
    if wanted.speakers && !ears.tells_speakers() {
        return Err(Error::new(
            "The engine that listens cannot tell speakers apart. OpenAI can, and some models \
             on OpenRouter, like elevenlabs/scribe-v2.",
        ));
    }
    let heard = if wanted.speakers {
        let (mut lines, failed) = pieces_of(sound, SPEAKERS, stop, say, &mut |piece, before| {
            let heard = ears.voices(piece, &hint, stop)?;
            Ok(link(before, heard))
        });
        let name = if config.language == "tr" {
            "Konuşmacı"
        } else {
            "Speaker"
        };
        written.text = if wanted.times {
            for line in &mut lines {
                line.text = format!("{name} {}: {}", line.who.unwrap_or(0) + 1, line.text);
            }
            stamped(&lines)
        } else {
            turns(&lines, name)
        };
        if wanted.times {
            written.lines = lines;
        }
        failed
    } else if wanted.times {
        let (lines, failed) = lines_of(sound, &hint, ears, stop, say);
        written.text = stamped(&lines);
        written.lines = lines;
        failed
    } else {
        let pieces = sound.quiet_pieces();
        let mut texts = Vec::new();
        let mut failed = None;
        for (n, piece) in pieces.iter().enumerate() {
            say(&progress("Transcribing", n, pieces.len()));
            match ears.words(piece, &hint, stop) {
                Ok(text) => texts.push(text),
                Err(why) => {
                    failed = Some(why);
                    break;
                }
            }
        }
        texts.retain(|text| !text.trim().is_empty());
        written.text = texts.join(" ");
        failed
    };
    if let Some(why) = heard {
        if why.stopped || written.text.trim().is_empty() {
            return Err(why);
        }
        written.warning = format!("{why} The text stops there.");
    }
    if written.text.trim().is_empty() {
        return Err(Error::new("Nobody speaks in this file."));
    }

    if wanted.edit {
        let rules = Cleanup {
            custom: &config.files.prompt,
            glossary: &dictionary.glossary(),
            turkish: config.language == "tr",
            subtitles: true,
            timestamps: wanted.times,
            speakers: wanted.speakers,
            ..Cleanup::default()
        }
        .prompt();
        match edit(
            &written.text,
            wanted.times || wanted.speakers,
            &rules,
            ears,
            stop,
            say,
        ) {
            Ok(text) => written.text = text,
            Err(why) if why.stopped => return Err(why),
            Err(why) => {
                let why = format!("It was not put right: {why}");
                written.warning = format!("{} {why}", written.warning).trim().into();
            }
        }
    }
    Ok(written)
}

/// What is said in `sound`, piece by piece, and what stopped it if anything
/// did.
pub fn lines_of(
    sound: &Sound,
    hint: &str,
    ears: &dyn Ears,
    stop: &Stop,
    say: &dyn Fn(&str),
) -> (Vec<Line>, Option<Error>) {
    pieces_of(sound, TIMES, stop, say, &mut |piece, _| {
        ears.lines(piece, hint, stop)
    })
}

/// `hear` is given each piece, and what was said so far on the piece's own
/// clock.
fn pieces_of(
    sound: &Sound,
    size: Size,
    stop: &Stop,
    say: &dyn Fn(&str),
    hear: &mut dyn FnMut(&Sound, &[Line]) -> Result<Vec<Line>, Error>,
) -> (Vec<Line>, Option<Error>) {
    let pieces = overlapping(sound.pcm.len(), size);
    let mut lines: Vec<Line> = Vec::new();
    for (n, (from, to)) in pieces.iter().enumerate() {
        if stop.stopped() {
            return (lines, Some(Error::stopped()));
        }
        say(&progress("Transcribing", n, pieces.len()));
        let piece = Sound {
            pcm: sound.pcm[*from..*to].to_vec(),
            levels: Vec::new(),
        };
        let offset = (*from / 2) as f64 / RATE as f64;
        let moved = |lines: &[Line], by: f64| -> Vec<Line> {
            let mut lines = lines.to_vec();
            for line in &mut lines {
                line.start += by;
                line.end += by;
            }
            lines
        };
        match hear(&piece, &moved(&lines, -offset)) {
            Ok(heard) => lines = stitch(lines, moved(&heard, offset)),
            Err(why) => return (lines, Some(why)),
        }
    }
    (lines, None)
}

/// Give the voices of a piece the numbers they have had so far. A model counts
/// them anew in every answer, but where two pieces overlap both heard the same
/// people at the same moments: who shares the most time there is the same. One
/// who was silent there is the only known voice left over, or somebody new.
fn link(before: &[Line], heard: Vec<(Line, String)>) -> Vec<Line> {
    let known = before.iter().filter_map(|line| line.who).max();
    let mut count = known.map_or(0, |last| last + 1);
    let mut shared: BTreeMap<(&str, usize), f64> = BTreeMap::new();
    for (line, label) in &heard {
        for old in before {
            let both = line.end.min(old.end) - line.start.max(old.start);
            if let Some(who) = old.who.filter(|_| both > 0.0) {
                *shared.entry((label, who)).or_default() += both;
            }
        }
    }
    let mut pairs: Vec<((&str, usize), f64)> = shared.into_iter().collect();
    pairs.sort_by(|(_, a), (_, b)| b.total_cmp(a));
    let mut numbers: BTreeMap<&str, usize> = BTreeMap::new();
    for ((label, who), _) in pairs {
        if !numbers.contains_key(label) && !numbers.values().any(|taken| *taken == who) {
            numbers.insert(label, who);
        }
    }
    for (_, label) in &heard {
        if numbers.contains_key(label.as_str()) {
            continue;
        }
        let left: Vec<usize> = (0..count)
            .filter(|who| !numbers.values().any(|taken| taken == who))
            .collect();
        let who = match left.as_slice() {
            [only] => *only,
            _ => {
                count += 1;
                count - 1
            }
        };
        numbers.insert(label, who);
    }
    heard
        .iter()
        .map(|(line, label)| Line {
            who: numbers.get(label.as_str()).copied(),
            ..line.clone()
        })
        .collect()
}

/// A line for each time the voice changes.
fn turns(lines: &[Line], name: &str) -> String {
    let mut turns: Vec<(Option<usize>, String)> = Vec::new();
    for line in lines {
        match turns.last_mut() {
            // Text is put right a line at a time, so none may grow for ever.
            Some((who, text)) if *who == line.who && text.len() < BLOCK_CHARS / 4 => {
                text.push(' ');
                text.push_str(&line.text);
            }
            _ => turns.push((line.who, line.text.clone())),
        }
    }
    let turns: Vec<String> = turns
        .iter()
        .map(|(who, text)| format!("{name} {}: {text}", who.unwrap_or(0) + 1))
        .collect();
    turns.join("\n")
}

/// A long text put right block by block, none of them cut inside a line.
pub fn edit(
    text: &str,
    by_line: bool,
    rules: &str,
    ears: &dyn Ears,
    stop: &Stop,
    say: &dyn Fn(&str),
) -> Result<String, Error> {
    let blocks = blocks(text, by_line);
    let mut done = Vec::new();
    for (n, block) in blocks.iter().enumerate() {
        say(&progress("Cleaning up", n, blocks.len()));
        done.push(harmless(&ears.edit(block, rules, stop)?));
    }
    Ok(done.join(if by_line { "\n" } else { "\n\n" }))
}

fn progress(what: &str, n: usize, of: usize) -> String {
    match of {
        0 | 1 => format!("{what}…"),
        of => format!("{what} {}/{of}…", n + 1),
    }
}

/// Where the pieces begin and end, in bytes.
fn overlapping(length: usize, Size(seconds, overlap): Size) -> Vec<(usize, usize)> {
    const SECOND: usize = RATE * 2;
    let step = (seconds - overlap) * SECOND;
    let mut pieces = vec![(0, length.min(seconds * SECOND))];
    while let Some((from, to)) = pieces.last().copied().filter(|(_, to)| *to < length) {
        debug_assert!(to > from);
        pieces.push((from + step, length.min(from + step + seconds * SECOND)));
    }
    pieces
}

/// Add what a piece has to what came before it, less what was heard twice. The
/// sentence the cut fell into stands cut short at the end of the one and whole
/// in the other, so the one before gives way from where that one begins.
fn stitch(before: Vec<Line>, next: Vec<Line>) -> Vec<Line> {
    let Some(last) = before.last() else {
        return next;
    };
    let fresh: Vec<Line> = next.into_iter().filter(|l| l.end > last.start).collect();
    let Some(seam) = fresh.first().map(|line| line.start) else {
        return before;
    };
    let mut kept: Vec<Line> = before.iter().filter(|l| l.end <= seam).cloned().collect();
    if kept.is_empty() {
        kept = before[..before.len() - 1].to_vec();
    }
    kept.extend(fresh);
    kept
}

fn blocks(text: &str, by_line: bool) -> Vec<String> {
    let separator = if by_line { '\n' } else { ' ' };
    let mut blocks: Vec<String> = vec![String::new()];
    for part in text.split(separator) {
        let Some(block) = blocks.last_mut() else {
            break;
        };
        if block.is_empty() {
            block.push_str(part);
        } else if block.len() + part.len() < BLOCK_CHARS {
            block.push(separator);
            block.push_str(part);
        } else {
            blocks.push(part.to_string());
        }
    }
    blocks
}

/// `07:31`, or `1:07:31` from an hour on.
pub fn clock(seconds: f64) -> String {
    let all = seconds.max(0.0) as u64;
    let (hours, minutes, seconds) = (all / 3600, all / 60 % 60, all % 60);
    match hours {
        0 => format!("{minutes:02}:{seconds:02}"),
        hours => format!("{hours}:{minutes:02}:{seconds:02}"),
    }
}

fn stamped(lines: &[Line]) -> String {
    let lines: Vec<String> = lines
        .iter()
        .map(|line| format!("[{}] {}", clock(line.start), line.text))
        .collect();
    lines.join("\n")
}

fn srt_time(seconds: f64) -> String {
    let millis = (seconds.max(0.0) * 1000.0).round() as u64;
    let (seconds, millis) = (millis / 1000, millis % 1000);
    format!(
        "{:02}:{:02}:{:02},{millis:03}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

/// Subtitles. The text decides the words, so that what was put right counts,
/// and `lines` the times; they meet at the stamps. `wrap` breaks a long one
/// into lines of at most that many characters, 0 for none.
pub fn srt(text: &str, lines: &[Line], wrap: usize) -> String {
    static STAMP: LazyLock<Option<Regex>> =
        LazyLock::new(|| Regex::new(r"^\[(?:(\d+):)?(\d{1,2}):(\d{2})\]\s*").ok());
    let mut cues: Vec<Line> = Vec::new();
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let found = STAMP.as_ref().and_then(|stamp| stamp.captures(line));
        let Some(found) = found else {
            // A line that was broken belongs to the one above it.
            if let Some(cue) = cues.last_mut() {
                cue.text.push(' ');
                cue.text.push_str(line);
            }
            continue;
        };
        let part = |n: usize| found.get(n).and_then(|m| m.as_str().parse::<u32>().ok());
        let seconds =
            part(1).unwrap_or(0) * 3600 + part(2).unwrap_or(0) * 60 + part(3).unwrap_or(0);
        let body = line[found.get(0).map_or(0, |m| m.end())..].trim();
        if !body.is_empty() {
            cues.push(Line {
                start: f64::from(seconds),
                text: body.to_string(),
                ..Line::default()
            });
        }
    }

    // Several can begin in one second; they are handed out in their order, and
    // the last one stays for whatever else has this stamp.
    let mut used = vec![false; lines.len()];
    for cue in &mut cues {
        let second = cue.start as u64;
        let same: Vec<usize> = (0..lines.len())
            .filter(|n| lines[*n].start as u64 == second)
            .collect();
        let pick = same.iter().find(|n| !used[**n]).or(same.last());
        if let Some(&n) = pick {
            used[n] = true;
            (cue.start, cue.end) = (lines[n].start, lines[n].end);
        }
    }
    for n in 0..cues.len() {
        let next = cues.get(n + 1).map_or(0.0, |cue| cue.start);
        let cue = &mut cues[n];
        if next > cue.start {
            cue.end = if cue.end > cue.start {
                cue.end.min(next)
            } else {
                next
            };
        } else if cue.end <= cue.start {
            cue.end = cue.start + SHORTEST;
        }
    }

    cues.iter()
        .enumerate()
        .map(|(n, cue)| {
            let text = match wrap {
                0 => cue.text.clone(),
                max => srtwrap::wrap(&cue.text, max),
            };
            let (start, end) = (srt_time(cue.start), srt_time(cue.end));
            let gap = if n == 0 { "" } else { "\n" };
            format!("{gap}{}\n{start} --> {end}\n{text}\n", n + 1)
        })
        .collect()
}

/// Write the text next to `source`, and the subtitles too when there are any,
/// without touching a file that is there. The files written.
pub fn save(source: &Path, written: &Written, wrap: usize) -> Result<Vec<PathBuf>, String> {
    let mut parts = vec![("txt", written.text.clone() + "\n")];
    if !written.lines.is_empty() {
        parts.push(("srt", srt(&written.text, &written.lines, wrap)));
    }
    let stem = source.with_extension("");
    let named = |n: usize, suffix: &str| {
        let mut name = stem.clone().into_os_string();
        if n > 1 {
            name.push(format!(" ({n})"));
        }
        name.push(format!(".{suffix}"));
        PathBuf::from(name)
    };
    let free = (1..1000)
        .find(|n| {
            parts
                .iter()
                .all(|(suffix, _)| named(*n, suffix).symlink_metadata().is_err())
        })
        .ok_or("there are too many transcripts of this file")?;
    let mut files = Vec::new();
    for (suffix, body) in parts {
        let path = named(free, suffix);
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .and_then(|mut file| file.write_all(body.as_bytes()))
            .map_err(|why| format!("{}: {why}", path.display()))?;
        files.push(path);
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn line(start: f64, end: f64, text: &str) -> Line {
        Line {
            start,
            end,
            text: text.into(),
            ..Line::default()
        }
    }

    /// Hears "n" in the nth piece it is given and fails from `fail` on.
    struct Counting {
        times: bool,
        fail: usize,
        heard: RefCell<usize>,
    }

    impl Ears for Counting {
        fn lines(&self, sound: &Sound, _: &str, _: &Stop) -> Result<Vec<Line>, Error> {
            let n = *self.heard.borrow();
            *self.heard.borrow_mut() += 1;
            if n >= self.fail {
                return Err(Error::new("offline"));
            }
            Ok(vec![line(0.0, sound.seconds(), &n.to_string())])
        }
        fn words(&self, sound: &Sound, hint: &str, stop: &Stop) -> Result<String, Error> {
            self.lines(sound, hint, stop)
                .map(|lines| lines[0].text.clone())
        }
        fn gives_times(&self) -> bool {
            self.times
        }
        fn edit(&self, text: &str, _: &str, _: &Stop) -> Result<String, Error> {
            Ok(text.replace("eee ", ""))
        }
    }

    fn written(ears: &Counting, seconds: usize, wanted: Wanted) -> Result<Written, Error> {
        let dir = tempfile::tempdir().unwrap();
        let sound = Sound {
            pcm: vec![0; seconds * RATE * 2],
            levels: Vec::new(),
        };
        transcribe(
            &sound,
            wanted,
            &Config::default(),
            &Store::new(dir.path()),
            ears,
            &Stop::default(),
            &|_| {},
        )
    }

    #[test]
    fn a_long_file_is_heard_in_pieces_that_overlap() {
        let second = RATE * 2;
        assert_eq!(overlapping(5 * second, TIMES), [(0, 5 * second)]);
        let pieces = overlapping(1000 * second, TIMES);
        assert_eq!(pieces, [(0, 600 * second), (570 * second, 1000 * second)]);
    }

    #[test]
    fn what_was_heard_before_a_failure_is_kept() {
        let ears = |fail| Counting {
            times: true,
            fail,
            heard: RefCell::default(),
        };
        let times = Wanted {
            times: true,
            edit: false,
            ..Wanted::default()
        };
        let part = written(&ears(1), 1000, times).unwrap();
        assert_eq!(part.text, "[00:00] 0");
        assert!(part.warning.contains("offline"));
        assert!(written(&ears(0), 1000, times).is_err());
        let whole = written(&ears(9), 1000, times).unwrap();
        assert_eq!((whole.lines.len(), whole.warning.as_str()), (1, ""));
    }

    #[test]
    fn an_engine_without_times_writes_no_subtitles() {
        let ears = Counting {
            times: false,
            fail: 9,
            heard: RefCell::default(),
        };
        let times = Wanted {
            times: true,
            edit: false,
            ..Wanted::default()
        };
        assert!(written(&ears, 1, times).is_err());
        assert_eq!(written(&ears, 1, Wanted::default()).unwrap().text, "0");
    }

    #[test]
    fn a_sentence_heard_twice_is_written_once() {
        let before = vec![line(0.0, 4.0, "a"), line(570.0, 600.0, "b cut")];
        let next = vec![line(569.0, 569.5, "late a"), line(571.0, 606.0, "b whole")];
        let texts: Vec<String> = stitch(before, next).into_iter().map(|l| l.text).collect();
        assert_eq!(texts, ["a", "b whole"]);
    }

    #[test]
    fn subtitles_take_the_words_of_the_text_and_the_times_of_the_lines() {
        let lines = [
            line(1.25, 2.5, "x"),
            line(1.75, 9.0, "y"),
            line(3661.0, 3662.0, "z"),
        ];
        let text = "[00:01] Bir\n[00:01] iki\nüç\n\n[1:01:01] dört\n[1:01:05] beş";
        assert_eq!(
            srt(text, &lines, 0),
            "1\n00:00:01,250 --> 00:00:01,750\nBir\n\n\
             2\n00:00:01,750 --> 00:00:09,000\niki üç\n\n\
             3\n01:01:01,000 --> 01:01:02,000\ndört\n\n\
             4\n01:01:05,000 --> 01:01:06,500\nbeş\n"
        );
    }

    #[test]
    fn a_long_text_is_cut_between_lines() {
        let text = vec!["x".repeat(5000); 5].join("\n");
        let blocks = blocks(&text, true);
        assert_eq!(blocks.len(), 3);
        assert_eq!(blocks.join("\n"), text);
    }

    #[test]
    fn a_transcript_never_takes_the_place_of_another_file() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("ders.1.mp4");
        std::fs::write(dir.path().join("ders.1.srt"), "mine").unwrap();
        let text = Written {
            text: "[00:00] a".into(),
            lines: vec![line(0.0, 1.0, "a")],
            warning: String::new(),
        };
        let files = save(&source, &text, 42).unwrap();
        let names: Vec<_> = files
            .iter()
            .map(|f| f.file_name().unwrap().to_str().unwrap())
            .collect();
        assert_eq!(names, ["ders.1 (2).txt", "ders.1 (2).srt"]);
        let old = std::fs::read_to_string(dir.path().join("ders.1.srt"));
        assert_eq!(old.unwrap(), "mine");
    }

    #[test]
    fn a_voice_keeps_its_number_from_one_piece_to_the_next() {
        let said = |start: f64, end: f64, who: &str| (line(start, end, "x"), who.to_string());
        let first = link(&[], vec![said(0.0, 5.0, "b"), said(5.0, 9.0, "a")]);
        let numbers = |lines: &[Line]| lines.iter().map(|l| l.who.unwrap()).collect::<Vec<_>>();
        assert_eq!(numbers(&first), [0, 1]);
        // Counted anew, in the other order, and with somebody more.
        let next = vec![
            said(5.0, 9.0, "0"),
            said(9.0, 12.0, "1"),
            said(12.0, 13.0, "2"),
        ];
        assert_eq!(numbers(&link(&first, next)), [1, 0, 2]);
    }

    #[test]
    fn a_turn_is_a_line() {
        let who = |who: usize, text: &str| Line {
            who: Some(who),
            ..line(0.0, 1.0, text)
        };
        let lines = [who(0, "a"), who(0, "b"), who(1, "c")];
        assert_eq!(turns(&lines, "Speaker"), "Speaker 1: a b\nSpeaker 2: c");
    }

    #[test]
    fn what_ffmpeg_cannot_read_is_said() {
        if !on_path("ffmpeg") {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.mp3");
        std::fs::write(&path, "no sound").unwrap();
        let why = read(&path, &Stop::default()).unwrap_err();
        assert!(why.message.starts_with("The file cannot be read"), "{why}");
    }
}
