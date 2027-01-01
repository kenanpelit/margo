//! The pure parts answer what Dikte answers. The files are written by
//! `tests/parity/generate.py`, which runs Dikte's own functions.

use mdikte::dictionary::{Dictionary, learn};
use mdikte::profiles::{self, Profiles, titles};
use mdikte::prompts::{self, Cleanup};
use mdikte::{spoken, srtwrap, text, vad};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn cases(name: &str) -> Vec<(Value, Value)> {
    let path = format!("{}/tests/parity/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let rows: Vec<(Value, Value)> = serde_json::from_str(&text).unwrap();
    assert!(!rows.is_empty(), "{path} is empty");
    rows
}

/// Every difference at once, the first few spelled out.
fn report(name: &str, total: usize, wrong: Vec<String>) {
    let shown = wrong.iter().take(8).cloned().collect::<Vec<_>>().join("\n");
    assert!(
        wrong.is_empty(),
        "{name}: {} of {total} differ\n{shown}",
        wrong.len()
    );
}

fn same_text(name: &str, ours: impl Fn(&str) -> String) {
    let rows = cases(name);
    let wrong = rows
        .iter()
        .filter_map(|(input, want)| {
            let (input, want) = (input.as_str().unwrap(), want.as_str().unwrap());
            let got = ours(input);
            (got != want).then(|| format!("{input:?}\n  want {want:?}\n  got  {got:?}"))
        })
        .collect();
    report(name, rows.len(), wrong);
}

#[test]
fn spoken_commands() {
    same_text("spoken", spoken::apply);
}

#[test]
fn subtitle_lines() {
    same_text("srtwrap", |text| {
        srtwrap::wrap(text, srtwrap::MAX_LINE_CHARS)
    });
}

#[test]
fn levels_of_a_recording() {
    let rows = cases("levels");
    let mut wrong = Vec::new();
    for (input, want) in &rows {
        let levels: Vec<f64> = serde_json::from_value(input["levels"].clone()).unwrap();
        let margin_db = input["margin"].as_f64().unwrap();
        let stats = vad::analyse(&levels, 0.064, margin_db);
        let limits = vad::Limits {
            margin_db,
            ..vad::Limits::default()
        };
        let near = |key: &str, got: f64| (want[key].as_f64().unwrap() - got).abs() < 1e-9;
        let same = near("noise_db", stats.noise_db)
            && near("speech_db", stats.speech_db)
            && near("dynamic_db", stats.dynamic_db)
            && near("voiced_seconds", stats.voiced_seconds)
            && want["silent"].as_bool() == Some(vad::is_silent(&stats, &limits));
        if !same {
            wrong.push(format!("want {want}\n  got  {stats:?}"));
        }
    }
    report("levels", rows.len(), wrong);
}

#[test]
fn stock_phrases() {
    let rows = cases("phrases");
    let wrong = rows
        .iter()
        .filter_map(|(input, want)| {
            let (text, seconds) = (input[0].as_str().unwrap(), input[1].as_f64().unwrap());
            let got = vad::looks_invented(text, seconds);
            (Some(got) != want.as_bool()).then(|| format!("{input}: want {want}, got {got}"))
        })
        .collect();
    report("phrases", rows.len(), wrong);
}

/// Compare whole JSON answers.
fn same_json(name: &str, ours: impl Fn(&Value) -> Value) {
    let rows = cases(name);
    let wrong = rows
        .iter()
        .filter_map(|(input, want)| {
            let got = ours(input);
            (got != *want).then(|| format!("{input}\n  want {want}\n  got  {got}"))
        })
        .collect();
    report(name, rows.len(), wrong);
}

#[test]
fn names_and_corrections() {
    same_json("names", |input| {
        let (raw, text) = (input[0].as_str().unwrap(), input[1].as_str().unwrap());
        json!({
            "runs": learn::runs(text),
            "corrections": learn::corrections(raw, text),
            "german": learn::capitalises_nouns("", raw),
            "fold": text::fold(raw),
        })
    });
}

#[test]
fn learning_over_several_dictations() {
    same_json("learning", |said| {
        let mut dictionary = Dictionary::default();
        for pair in said.as_array().unwrap() {
            dictionary.learn(pair[0].as_str().unwrap(), pair[1].as_str().unwrap(), "");
        }
        let entries: Vec<_> = dictionary
            .entries
            .iter()
            .map(|e| json!([e.term, e.spelling]))
            .collect();
        let pending: serde_json::Map<String, Value> = dictionary
            .pending
            .iter()
            .map(|(term, (count, _))| (term.clone(), json!(count)))
            .collect();
        json!({
            "entries": entries,
            "pending": pending,
            "hint": dictionary.hint(0),
            "glossary": dictionary.glossary(),
        })
    });
}

#[test]
fn tab_titles() {
    same_json("titles", |input| {
        let title = input.as_str().unwrap();
        json!({
            "segments": titles::site_segments(title),
            "site": titles::propose_site(title),
            "mail": titles::site_in("gmail", title),
            "home": titles::site_in("ana sayfa", title),
        })
    });
}

#[test]
fn styles_read_off_examples() {
    same_json("styles", |input| {
        let (examples, fixes): (Vec<String>, Vec<(String, String)>) =
            serde_json::from_value(input.clone()).unwrap();
        serde_json::to_value(profiles::learn_style(&examples, &fixes)).unwrap()
    });
}

#[test]
fn cleanup_prompts() {
    same_json("prompts", |ask| {
        let profiles: Profiles = serde_json::from_value(ask["profiles"].clone()).unwrap();
        let text = |key: &str| ask[key].as_str().unwrap();
        let flag = |key: &str| ask[key].as_bool().unwrap();
        let mut choice = profiles
            .choose(text("program"), true, text("title"))
            .with_length(text("length"));
        if let Some(formality) = ask["formality"].as_str() {
            choice = choice.with_formality(formality);
        }
        let prompt = Cleanup {
            custom: if flag("subtitles") {
                ""
            } else {
                text("custom")
            },
            glossary: text("glossary"),
            turkish: flag("turkish"),
            subtitles: flag("subtitles"),
            translate_only: !flag("cleanup"),
            choice: Some(&choice),
            timestamps: flag("timestamps"),
            speakers: flag("speakers"),
        }
        .prompt();
        json!({
            "name": choice.name,
            "site": choice.site,
            "program": choice.program,
            "length": choice.length_shown(flag("cleanup")),
            "formality": choice.formality_shown(flag("cleanup")),
            "wants_program": profiles.wants_program(),
            "prompt": format!("{:x}", Sha256::digest(prompt)),
        })
    });
}

#[test]
fn questions_to_an_editing_model() {
    same_json("turns", |input| {
        let flag = |at: usize| input[at].as_bool().unwrap();
        let hint = if flag(2) {
            prompts::dictation_hint(flag(1))
        } else {
            String::new()
        };
        let turns = prompts::turns("say only yes", "KURAL", input[0].as_str().unwrap(), &hint);
        let read = turns.read(input[3].as_str().unwrap());
        json!([turns.system, turns.user, turns.marked, read])
    });
}

#[test]
fn text_made_safe_to_type() {
    same_json("lines", |input| {
        json!(text::one_line(input.as_str().unwrap()))
    });
}
