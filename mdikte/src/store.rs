//! What mdikte remembers, in `~/.local/share/margo/mdikte/`: finished
//! dictations, the dictionary, and recordings that are worth keeping. Readable
//! by the user alone.

use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::dictionary::Dictionary;
use crate::record::Sound;

/// One dictation.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Row {
    /// When it was finished, in milliseconds since 1970. No two share one.
    pub at: u64,
    /// How long it was spoken, and how long it then took.
    pub seconds: f64,
    pub elapsed: f64,
    /// Who wrote it down, and who put it right.
    pub heard_by: String,
    pub edited_by: String,
    pub language: String,
    /// What was heard, and what was made of it.
    pub raw: String,
    pub text: String,
    pub warning: String,
    /// Why there is no text; empty when there is.
    pub error: String,
    /// The recording's file name, while there is one.
    pub audio: String,
    pub profile: String,
    pub profile_id: String,
    pub program: String,
    pub length: String,
    pub formality: Option<String>,
    pub translate_to: String,
    /// What was said for: empty for a dictation, "command" for the assistant,
    /// "question" for one about a selection.
    pub purpose: String,
}

pub struct Store {
    dir: PathBuf,
    /// Held over every reading and writing back, so that a dictation that
    /// finishes meanwhile is not written over.
    files: Mutex<()>,
}

pub fn default_dir() -> PathBuf {
    margo_fs::xdg::data_home().join("margo").join("mdikte")
}

impl Store {
    pub fn new(dir: &Path) -> Store {
        Store {
            dir: dir.to_path_buf(),
            files: Mutex::new(()),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn files(&self) -> MutexGuard<'_, ()> {
        self.files.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn history_file(&self) -> PathBuf {
        self.dir.join("history.jsonl")
    }

    fn rows(&self) -> Vec<Row> {
        let text = fs::read_to_string(self.history_file()).unwrap_or_default();
        text.lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect()
    }

    fn write_rows(&self, rows: &[Row]) -> io::Result<()> {
        let mut text = String::new();
        for row in rows {
            text += &serde_json::to_string(row)?;
            text.push('\n');
        }
        write_private(&self.history_file(), text.as_bytes())
    }

    /// Every dictation, the newest last.
    pub fn history(&self) -> Vec<Row> {
        let _files = self.files();
        self.rows()
    }

    /// Add a dictation and drop the oldest past `limit`, 0 for no limit. The
    /// row as it was stored, with its time.
    pub fn add(&self, mut row: Row, limit: u32) -> io::Result<Row> {
        let _files = self.files();
        let mut rows = self.rows();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis() as u64);
        row.at = now.max(rows.last().map_or(0, |last| last.at + 1));
        rows.push(row.clone());
        let excess = match limit {
            0 => 0,
            limit => rows.len().saturating_sub(limit as usize),
        };
        let gone: Vec<Row> = rows.drain(..excess).collect();
        self.write_rows(&rows)?;
        self.drop_audio(&gone);
        Ok(row)
    }

    /// Dictations made somewhere else, with the times they have. How many.
    pub fn take_over(&self, mut rows: Vec<Row>) -> io::Result<usize> {
        let _files = self.files();
        rows.extend(self.rows());
        rows.sort_by_key(|row| row.at);
        for n in 1..rows.len() {
            rows[n].at = rows[n].at.max(rows[n - 1].at + 1);
        }
        self.write_rows(&rows)?;
        Ok(rows.len())
    }

    /// Put `row` where the one of the same time is. False when that has been
    /// deleted meanwhile.
    pub fn replace(&self, row: &Row) -> io::Result<bool> {
        let _files = self.files();
        let mut rows = self.rows();
        let Some(old) = rows.iter_mut().find(|old| old.at == row.at) else {
            return Ok(false);
        };
        let old = std::mem::replace(old, row.clone());
        self.write_rows(&rows)?;
        if old.audio != row.audio {
            self.drop_audio(&[old]);
        }
        Ok(true)
    }

    /// Delete dictations, their recordings, and the names counted in them.
    pub fn remove(&self, times: &[u64]) -> io::Result<usize> {
        let _files = self.files();
        let (gone, kept): (Vec<Row>, Vec<Row>) =
            self.rows().into_iter().partition(|r| times.contains(&r.at));
        if gone.is_empty() {
            return Ok(0);
        }
        self.write_rows(&kept)?;
        self.drop_audio(&gone);
        let texts: Vec<String> = gone
            .iter()
            .flat_map(|row| [row.raw.clone(), row.text.clone()])
            .collect();
        let mut dictionary = self.read_dictionary();
        dictionary.forget_pending((!kept.is_empty()).then_some(texts.as_slice()));
        self.write_dictionary(&dictionary)?;
        Ok(gone.len())
    }

    fn dictionary_file(&self) -> PathBuf {
        self.dir.join("dictionary.json")
    }

    fn read_dictionary(&self) -> Dictionary {
        margo_fs::side_file::load(&self.dictionary_file(), |text| serde_json::from_str(text))
            .or_default()
    }

    fn write_dictionary(&self, dictionary: &Dictionary) -> io::Result<()> {
        let text = serde_json::to_vec_pretty(dictionary)?;
        write_private(&self.dictionary_file(), &text)
    }

    pub fn dictionary(&self) -> Dictionary {
        let _files = self.files();
        self.read_dictionary()
    }

    /// Change the dictionary; it is written when `change` says that it did.
    pub fn change_dictionary(
        &self,
        change: impl FnOnce(&mut Dictionary) -> bool,
    ) -> io::Result<()> {
        let _files = self.files();
        let mut dictionary = self.read_dictionary();
        if change(&mut dictionary) {
            self.write_dictionary(&dictionary)?;
        }
        Ok(())
    }

    fn recordings(&self) -> PathBuf {
        self.dir.join("recordings")
    }

    /// Keep a recording; the name to find it by.
    pub fn keep(&self, sound: &Sound) -> io::Result<String> {
        let _files = self.files();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis());
        let name = (0..)
            .map(|n| format!("{}.wav", now + n))
            .find(|name| !self.recordings().join(name).exists())
            .unwrap_or_default();
        write_private(&self.recordings().join(&name), &sound.wav())?;
        Ok(name)
    }

    /// The recording of a dictation. It has no levels: it was found to hold
    /// speech when it was made.
    pub fn sound(&self, row: &Row) -> io::Result<Sound> {
        let path = self.audio(row).ok_or(io::ErrorKind::NotFound)?;
        let wav = fs::read(path)?;
        let pcm = wav.get(44..).ok_or(io::ErrorKind::InvalidData)?.to_vec();
        Ok(Sound {
            pcm,
            levels: Vec::new(),
        })
    }

    /// Where a row's recording is. A row edited by hand cannot point anywhere
    /// but into our own directory.
    fn audio(&self, row: &Row) -> Option<PathBuf> {
        let plain = |c: char| c.is_ascii_digit();
        let stem = row.audio.strip_suffix(".wav")?;
        (!stem.is_empty() && stem.chars().all(plain)).then(|| self.recordings().join(&row.audio))
    }

    fn drop_audio(&self, rows: &[Row]) {
        for path in rows.iter().filter_map(|row| self.audio(row)) {
            let _ = fs::remove_file(path);
        }
    }
}

/// Replace a file in one go, so that a crash leaves the old or the new one.
pub(crate) fn write_private(path: &Path, contents: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
    }
    let new = margo_fs::atomic_write::tmp_sibling(path);
    let written = (|| {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&new)?;
        file.write_all(contents)?;
        file.sync_all()?;
        fs::rename(&new, path)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&new);
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn row(text: &str) -> Row {
        Row {
            raw: text.into(),
            text: text.into(),
            ..Row::default()
        }
    }

    fn texts(store: &Store) -> Vec<String> {
        store.history().into_iter().map(|row| row.text).collect()
    }

    #[test]
    fn dictations_come_back_in_order_and_the_oldest_go() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(&dir.path().join("new"));
        let times: Vec<u64> = ["a", "b\nc", "d"]
            .iter()
            .map(|text| store.add(row(text), 2).unwrap().at)
            .collect();
        assert!(times.is_sorted_by(|a, b| a < b));
        assert_eq!(texts(&store), ["b\nc", "d"]);
        let file = store.history_file();
        let mode = fs::metadata(file).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn a_retry_takes_the_place_of_the_failure_and_its_recording_goes() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        let sound = Sound {
            pcm: vec![1, 2, 3, 4],
            levels: Vec::new(),
        };
        let failed = Row {
            audio: store.keep(&sound).unwrap(),
            error: "offline".into(),
            ..Row::default()
        };
        let failed = store.add(failed, 0).unwrap();
        store.add(row("later"), 0).unwrap();
        assert_eq!(store.sound(&failed).unwrap(), sound);
        let done = Row {
            at: failed.at,
            ..row("now")
        };
        assert!(store.replace(&done).unwrap());
        assert_eq!(texts(&store), ["now", "later"]);
        assert!(store.sound(&failed).is_err());
        store.remove(&[failed.at]).unwrap();
        assert!(!store.replace(&done).unwrap());
    }

    #[test]
    fn a_row_cannot_point_outside_the_recordings() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        let victim = dir.path().join("victim.wav");
        fs::write(&victim, "x").unwrap();
        for audio in ["../victim.wav", "victim.wav", ".wav", ""] {
            let bad = Row {
                audio: audio.into(),
                ..Row::default()
            };
            let bad = store.add(bad, 0).unwrap();
            store.remove(&[bad.at]).unwrap();
        }
        assert!(victim.exists());
    }

    #[test]
    fn deleting_a_dictation_forgets_the_names_counted_in_it() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        store
            .change_dictionary(|d| {
                d.pending.insert("ayşe".into(), (1, 1));
                d.pending.insert("slurm".into(), (1, 1));
                true
            })
            .unwrap();
        let gone = store.add(row("dün Ayşe geldi"), 0).unwrap();
        store.add(row("başka"), 0).unwrap();
        assert_eq!(store.remove(&[gone.at]).unwrap(), 1);
        let left: Vec<String> = store.dictionary().pending.into_keys().collect();
        assert_eq!(left, ["slurm"]);
    }
}
