//! Taking over from Dikte: its settings, dictionary and history. What is there
//! stays as it is, so that Dikte goes on working beside this.

use std::fs;
use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDateTime};
use serde_json::Value;

use crate::config::Config;
use crate::dictionary::{Dictionary, parse};
use crate::store::{Row, Store};

/// Where Dikte keeps its things.
#[derive(Debug, Clone)]
pub struct Dikte {
    pub config: PathBuf,
    pub data: PathBuf,
}

impl Default for Dikte {
    fn default() -> Self {
        Dikte {
            config: margo_fs::xdg::config_home().join("dikte"),
            data: margo_fs::xdg::data_home().join("dikte"),
        }
    }
}

fn history(text: &str) -> Vec<Row> {
    text.lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        // Commands to an assistant are another kind of thing, and what had
        // failed has its recording over there.
        .filter(|old| old["mode"].as_str().unwrap_or("").is_empty() && old["failed"] != true)
        .filter_map(|old| {
            let text = |key: &str| old[key].as_str().unwrap_or("").to_string();
            let spoken = NaiveDateTime::parse_from_str(&text("ts"), "%Y-%m-%d %H:%M:%S").ok()?;
            let at = spoken.and_local_timezone(Local).earliest()?;
            Some(Row {
                at: u64::try_from(at.timestamp_millis()).ok()?,
                seconds: old["duration"].as_f64().unwrap_or(0.0),
                elapsed: old["elapsed"].as_f64().unwrap_or(0.0),
                heard_by: match text("model") {
                    // A file is a model on this machine, and so whisper.cpp's.
                    model if model.ends_with(".bin") => format!("whisper/{model}"),
                    model => model,
                },
                edited_by: text("cleanup_model"),
                language: text("speech_language"),
                raw: text("raw"),
                text: text("text"),
                warning: text("cleanup_error"),
                profile: text("profile"),
                profile_id: text("profile_id"),
                program: text("program"),
                translate_to: text("translate_to"),
                ..Row::default()
            })
        })
        .collect()
}

/// Take everything over, unless there are settings of our own already. What
/// was taken, in words, or None when there was nothing to do.
pub fn take_over(from: &Dikte, config: &Path, store: &Store) -> Result<Option<String>, String> {
    if config.exists() {
        return Ok(None);
    }
    let Ok(text) = fs::read_to_string(from.config.join("config.json")) else {
        return Ok(None);
    };
    let old: Value = serde_json::from_str(&text)
        .map_err(|why| format!("Dikte's settings cannot be read: {why}"))?;

    let mut terms = 0;
    if store.dictionary() == Dictionary::default() {
        // Without a file of its own the dictionary is the text of the setting.
        let stored = fs::read_to_string(from.config.join("dictionary.json"))
            .ok()
            .and_then(|text| serde_json::from_str::<Dictionary>(&text).ok());
        let dictionary = stored.unwrap_or_else(|| Dictionary {
            entries: parse(old["transcribe_prompt"].as_str().unwrap_or("")),
            ..Dictionary::default()
        });
        terms = dictionary.entries.len();
        store
            .change_dictionary(|ours| {
                *ours = dictionary;
                terms > 0
            })
            .map_err(|why| format!("the dictionary cannot be written: {why}"))?;
    }

    let mut rows = 0;
    if store.history().is_empty() {
        let found =
            history(&fs::read_to_string(from.data.join("history.jsonl")).unwrap_or_default());
        rows = store
            .take_over(found)
            .map_err(|why| format!("the history cannot be written: {why}"))?;
    }

    // Last, because it is what says that all of this is done.
    Config::from_dikte(&old).save(config)?;
    Ok(Some(format!(
        "took over Dikte's settings, {terms} dictionary entries and {rows} dictations"
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROWS: &str = r#"{"ts": "2027-01-01 23:20:13", "duration": 1.4, "elapsed": 1.2, "model": "m.bin", "mode": "", "raw": "bir", "text": "Bir."}
{"ts": "2027-01-01 23:20:13", "mode": "", "raw": "iki", "text": "İki."}
{"ts": "2027-01-01 23:21:00", "mode": "ask", "question": "q", "text": "an answer"}
{"ts": "2027-01-01 23:22:00", "mode": "", "failed": true, "text": ""}
not json
"#;

    fn scene() -> (tempfile::TempDir, Dikte, PathBuf, Store) {
        let dir = tempfile::tempdir().unwrap();
        let from = Dikte {
            config: dir.path().join("config"),
            data: dir.path().join("data"),
        };
        fs::create_dir_all(&from.config).unwrap();
        fs::create_dir_all(&from.data).unwrap();
        let config = dir.path().join("margo/mdikte.toml");
        let store = Store::new(&dir.path().join("ours"));
        (dir, from, config, store)
    }

    #[test]
    fn dikte_s_things_are_taken_once_and_left_alone() {
        let (_dir, from, config, store) = scene();
        let settings = r#"{"language": "tr", "transcribe_prompt": "margo, Slurm"}"#;
        fs::write(from.config.join("config.json"), settings).unwrap();
        fs::write(from.data.join("history.jsonl"), ROWS).unwrap();

        let said = take_over(&from, &config, &store).unwrap().unwrap();
        assert!(
            said.contains("2 dictionary entries and 2 dictations"),
            "{said}"
        );
        assert_eq!(Config::load(&config).unwrap().language, "tr");
        assert_eq!(store.dictionary().hint(0), "margo, Slurm");
        let rows = store.history();
        let texts: Vec<&str> = rows.iter().map(|row| row.text.as_str()).collect();
        assert_eq!(texts, ["Bir.", "İki."]);
        assert!(rows[0].at < rows[1].at, "two of one second are two rows");

        assert_eq!(take_over(&from, &config, &store), Ok(None));
        let after = fs::read_to_string(from.config.join("config.json")).unwrap();
        assert_eq!(after, settings);
    }

    #[test]
    fn nothing_is_made_of_nothing() {
        let (_dir, from, config, store) = scene();
        assert_eq!(take_over(&from, &config, &store), Ok(None));
        assert!(!config.exists());
        fs::write(from.config.join("config.json"), "{").unwrap();
        assert!(take_over(&from, &config, &store).is_err());
        assert!(!config.exists());
    }
}
