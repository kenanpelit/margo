//! A recording written down by whatever answers on OpenAI's
//! `/audio/transcriptions`: whisper.cpp on this machine, or a service.

use std::time::Duration;

use serde_json::Value;

use crate::engines::{Engine, SPEAKERS, terms_taken};
use crate::files::Line;
use crate::http::{Call, Error, form};
use crate::local::HEARING_PATH;
use crate::program::Stop;
use crate::record::Sound;

/// Whisper always works through 30 seconds of sound, 1500 positions, however
/// short the recording is, and on a laptop's graphics chip that is most of the
/// wait. With 1024 of them, 20 seconds, it is done in about 60 % of the time
/// (large-v3-turbo-q5_0 on an Intel Arc). Not fewer: at 768 and below it starts
/// to repeat sentences, and between multiples of 256 to write nonsense.
const SHORT_CONTEXT: &str = "1024";
/// Leaves it the quiet after the last word that it needs.
const SHORT_SECONDS: f64 = 15.0;
/// Time is the only thing spent on a model on this machine.
const LOCAL_TIMEOUT: Duration = Duration::from_secs(3600);

pub const NOTHING: &str = "Nothing was heard in the recording.";

/// Who writes it down.
#[derive(Debug, Clone, Copy)]
pub enum Ear<'a> {
    /// whisper-server at this address, with less work for a short recording
    /// if `short`.
    Local { url: &'a str, short: bool },
    Service {
        engine: Engine,
        /// The address up to `/audio/transcriptions`.
        base_url: &'a str,
        key: &'a str,
        model: &'a str,
    },
}

/// The words in `sound`. `language` is a code, or empty to have it detected;
/// `hint` the names and terms to expect.
pub fn transcribe(
    ear: Ear,
    sound: &Sound,
    language: &str,
    hint: &str,
    stop: &Stop,
) -> Result<String, Error> {
    let answer = ask(ear, sound, "json", language, hint, stop)?;
    let text = answer.get("text").and_then(Value::as_str).unwrap_or("");
    let text = match ear {
        // A line for each segment, which ends wherever a token did, inside a
        // word as often as not. The spaces between words are in the segments.
        Ear::Local { .. } => text.replace('\n', ""),
        Ear::Service { .. } => text.to_string(),
    };
    match text.trim() {
        "" => Err(Error::new(NOTHING)),
        text => Ok(text.to_string()),
    }
}

/// [`transcribe`] with the time of everything that is said. Nothing at all is
/// no failure here: a film has its silent minutes.
pub fn lines(
    ear: Ear,
    sound: &Sound,
    language: &str,
    hint: &str,
    stop: &Stop,
) -> Result<Vec<Line>, Error> {
    let answer = ask(ear, sound, "verbose_json", language, hint, stop)?;
    let Some(segments) = answer.get("segments").and_then(Value::as_array) else {
        return Err(Error::new(
            "The engine that listens gives no times with this model.",
        ));
    };
    let mut lines: Vec<Line> = Vec::new();
    for segment in segments {
        let mut text = segment["text"].as_str().unwrap_or("").replace('\n', "");
        // One that begins without a space goes on in the middle of a word.
        if let (Ear::Local { .. }, Some(last)) = (ear, lines.last_mut())
            && !text.starts_with(char::is_whitespace)
        {
            let end = text.find(char::is_whitespace).unwrap_or(text.len());
            last.text.extend(text.drain(..end));
        }
        let time = |key: &str| segment[key].as_f64().unwrap_or(0.0);
        if !text.trim().is_empty() {
            lines.push(Line {
                start: time("start"),
                end: time("end").max(time("start")),
                text: text.trim().to_string(),
                who: None,
            });
        }
    }
    Ok(lines)
}

/// [`lines`] by a model that tells who speaks: each with the model's own label,
/// which means something within this answer only.
pub fn voices(
    ear: Ear,
    sound: &Sound,
    language: &str,
    hint: &str,
    stop: &Stop,
) -> Result<Vec<(Line, String)>, Error> {
    let answer = match ear {
        // OpenAI's has a format of its own, and takes no hint.
        Ear::Service {
            engine: Engine::OpenAi,
            ..
        } => ask(ear, sound, "diarized_json", language, "", stop)?,
        _ => ask(ear, sound, "verbose_json", language, hint, stop)?,
    };
    let label = |value: &Value| match value {
        Value::String(label) => label.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    };
    let list = |key: &str| answer[key].as_array().map_or(&[][..], Vec::as_slice);
    // A segment can be a monologue of two minutes, so the words come first.
    let words = list("words");
    if words.iter().any(|word| !word["speaker"].is_null()) {
        return Ok(from_words(words, label));
    }
    Ok(list("segments")
        .iter()
        .filter_map(|segment| Some((said(segment, "text")?, label(&segment["speaker"]))))
        .collect())
}

fn said(part: &Value, key: &str) -> Option<Line> {
    let text = part[key].as_str()?.trim();
    let start = part["start"].as_f64().unwrap_or(0.0);
    (!text.is_empty()).then(|| Line {
        start,
        end: part["end"].as_f64().unwrap_or(start).max(start),
        text: text.to_string(),
        who: None,
    })
}

/// Words joined into lines somebody can read: to the end of a sentence, or for
/// as long as a subtitle may be, and never across two speakers.
fn from_words(words: &[Value], label: impl Fn(&Value) -> String) -> Vec<(Line, String)> {
    const LONGEST: f64 = 7.0;
    const WIDEST: usize = 84;
    // A full stop sooner than this belongs to a number or a title.
    const SHORTEST: f64 = 1.2;
    let mut lines: Vec<(Line, String)> = Vec::new();
    let mut open = false;
    for word in words {
        let Some(next) = said(word, "word") else {
            continue;
        };
        let who = label(&word["speaker"]);
        match lines.last_mut().filter(|(line, before)| {
            open && *before == who
                && next.end - line.start <= LONGEST
                && line.text.chars().count() + next.text.chars().count() < WIDEST
        }) {
            Some((line, _)) => {
                line.text.push(' ');
                line.text.push_str(&next.text);
                line.end = next.end.max(line.end);
            }
            None => lines.push((next, who)),
        }
        open = lines.last().is_some_and(|(line, _)| {
            let text = line
                .text
                .trim_end_matches(['"', '\'', ')', ']', '»', '”', '’']);
            !(text.ends_with(['.', '!', '?', '…']) && line.end - line.start >= SHORTEST)
        });
    }
    lines
}

fn ask(
    ear: Ear,
    sound: &Sound,
    format: &str,
    language: &str,
    hint: &str,
    stop: &Stop,
) -> Result<Value, Error> {
    let answer = ask_once(ear, sound, format, language, hint, stop);
    match (&answer, ear) {
        // A provider behind OpenRouter has limits of its own for the
        // dictionary. Spelling is not worth losing the words over.
        (
            Err(why),
            Ear::Service {
                engine: Engine::OpenRouter,
                ..
            },
        ) if why.status == Some(400) && !hint.is_empty() => {
            ask_once(ear, sound, format, language, "", stop)
        }
        _ => answer,
    }
}

fn ask_once(
    ear: Ear,
    sound: &Sound,
    format: &str,
    language: &str,
    hint: &str,
    stop: &Stop,
) -> Result<Value, Error> {
    let language = if language == "auto" { "" } else { language };
    let mut fields = vec![("response_format", format), ("language", language)];
    let (url, service, key, attribution) = match ear {
        Ear::Local { url, short } => {
            fields.push(("prompt", hint));
            if short && sound.seconds() <= SHORT_SECONDS {
                fields.push(("audio_ctx", SHORT_CONTEXT));
            }
            (format!("{url}{HEARING_PATH}"), "whisper", "", false)
        }
        Ear::Service {
            engine,
            base_url,
            key,
            model,
        } => {
            fields.push(("model", model));
            if engine != Engine::OpenRouter || model.starts_with("openai/") {
                fields.push(("prompt", hint));
            } else {
                // One field for each: a list in a single one is read as one.
                let terms = hint.split([',', '\n']).map(str::trim);
                let terms = terms.filter(|term| !term.is_empty());
                fields.extend(
                    terms
                        .take(terms_taken(model))
                        .map(|term| ("keyterms[]", term)),
                );
            }
            if engine == Engine::OpenRouter
                && format != "json"
                && let Some((_, options)) = SPEAKERS.iter().find(|(name, _)| *name == model)
            {
                fields.push(("provider", options));
                fields.push(("timestamp_granularities[]", "segment"));
                fields.push(("timestamp_granularities[]", "word"));
            }
            if format == "diarized_json" {
                // Refused without it from thirty seconds on.
                fields.push(("chunking_strategy", "auto"));
            }
            (
                format!("{}/audio/transcriptions", base_url.trim_end_matches('/')),
                engine.facts().name,
                key,
                engine.attribution(),
            )
        }
    };
    let timeout = match ear {
        Ear::Local { .. } => LOCAL_TIMEOUT,
        // It answers in one piece, but many times faster than speech.
        Ear::Service { .. } => Duration::from_secs_f64((sound.seconds() * 2.0).max(60.0)),
    };
    let (content_type, body) = form(&fields, &sound.wav());
    Call {
        service,
        url: &url,
        key,
        attribution,
        timeout,
        stop,
    }
    .post(&content_type, body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::service;
    use crate::record::RATE;

    fn sound(seconds: usize) -> Sound {
        Sound {
            pcm: vec![0; seconds * RATE * 2],
            levels: Vec::new(),
        }
    }

    #[test]
    fn whisper_s_segments_are_joined_where_it_cut_them() {
        let answer = r#"{"text":" Bu değ\niller\n çalışıyor.\n"}"#;
        let (url, asked) = service(200, answer, Duration::ZERO);
        let ear = Ear::Local {
            url: &url,
            short: true,
        };
        let text = transcribe(ear, &sound(2), "tr", "margo", &Stop::default());
        assert_eq!(text.unwrap(), "Bu değiller çalışıyor.");
        let asked = asked.recv().unwrap();
        assert!(asked.starts_with("POST /v1/audio/transcriptions "));
        for field in ["audio_ctx", "language", "prompt"] {
            assert!(asked.contains(&format!("name=\"{field}\"")), "{field}");
        }
        assert!(!asked.contains("Authorization"));
    }

    #[test]
    fn a_word_whisper_cut_in_two_is_one_again() {
        let answer = r#"{"segments":[
            {"start":0.0,"end":2.0,"text":" Bu değ"},
            {"start":2.0,"end":4.5,"text":"iller mi? Evet"},
            {"start":4.5,"end":5.0,"text":"."},
            {"start":6.0,"end":7.0,"text":" Tamam."}]}"#;
        let (url, asked) = service(200, answer, Duration::ZERO);
        let ear = Ear::Local {
            url: &url,
            short: false,
        };
        let heard = lines(ear, &sound(8), "tr", "", &Stop::default()).unwrap();
        let heard: Vec<(f64, &str)> = heard.iter().map(|l| (l.start, l.text.as_str())).collect();
        assert_eq!(
            heard,
            [(0.0, "Bu değiller"), (2.0, "mi? Evet."), (6.0, "Tamam.")]
        );
        assert!(asked.recv().unwrap().contains("verbose_json"));
    }

    #[test]
    fn a_long_recording_gets_all_of_whisper_s_attention() {
        let (url, asked) = service(200, r#"{"text":"x"}"#, Duration::ZERO);
        let ear = Ear::Local {
            url: &url,
            short: true,
        };
        transcribe(ear, &sound(16), "auto", "", &Stop::default()).unwrap();
        let asked = asked.recv().unwrap();
        assert!(!asked.contains("audio_ctx") && !asked.contains("language"));
    }

    fn openrouter<'a>(url: &'a str, model: &'a str) -> Ear<'a> {
        Ear::Service {
            engine: Engine::OpenRouter,
            base_url: url,
            key: "k",
            model,
        }
    }

    #[test]
    fn a_line_never_runs_from_one_voice_into_the_other() {
        let answer = r#"{"text":"x","words":[
            {"word":"Nasılsın?","start":0.0,"end":0.5,"speaker":"b"},
            {"word":"İyiyim.","start":0.6,"end":1.0,"speaker":"a"},
            {"word":"Dr.","start":1.1,"end":1.3,"speaker":"a"},
            {"word":"Ali","start":1.4,"end":1.9,"speaker":"a"},
            {"word":"geldi.","start":2.0,"end":2.5,"speaker":"a"},
            {"word":"Gidelim.","start":2.6,"end":3.0,"speaker":"a"}]}"#;
        let (url, asked) = service(200, answer, Duration::ZERO);
        let ear = openrouter(&url, "deepgram/nova-3");
        let heard = voices(ear, &sound(4), "tr", "margo, Slurm", &Stop::default()).unwrap();
        let heard: Vec<(&str, f64, &str)> = heard
            .iter()
            .map(|(line, who)| (who.as_str(), line.start, line.text.as_str()))
            .collect();
        assert_eq!(
            heard,
            [
                ("b", 0.0, "Nasılsın?"),
                ("a", 0.6, "İyiyim. Dr. Ali geldi."),
                ("a", 2.6, "Gidelim.")
            ]
        );
        let asked = asked.recv().unwrap();
        assert_eq!(asked.matches("name=\"keyterms[]\"").count(), 2);
        assert!(asked.contains("diarize") && !asked.contains("name=\"prompt\""));
    }

    #[test]
    fn a_model_that_takes_no_dictionary_is_sent_none() {
        let (url, asked) = service(200, r#"{"text":"x"}"#, Duration::ZERO);
        let ear = openrouter(&url, "some/model");
        transcribe(ear, &sound(1), "tr", "Slurm", &Stop::default()).unwrap();
        assert!(!asked.recv().unwrap().contains("Slurm"));
    }

    #[test]
    fn silence_is_a_failure_and_not_an_empty_text() {
        let (url, asked) = service(200, r#"{"text":" \n"}"#, Duration::ZERO);
        let ear = Ear::Service {
            engine: Engine::Groq,
            base_url: &format!("{url}/v1/"),
            key: "k",
            model: "whisper-large-v3-turbo",
        };
        assert!(transcribe(ear, &sound(1), "", "", &Stop::default()).is_err());
        let asked = asked.recv().unwrap();
        assert!(asked.starts_with("POST /v1/audio/transcriptions "));
        assert!(asked.contains("whisper-large-v3-turbo"));
    }

    /// With a real whisper-server and model:
    /// `MDIKTE_SERVER=… MDIKTE_MODEL=… MDIKTE_WAVS=a.wav:b.wav cargo test -p
    /// mdikte --release -- --ignored whisper_hears --nocapture`
    #[test]
    #[ignore = "needs whisper-server and a model"]
    fn whisper_hears() {
        let var = |name: &str| std::env::var(name).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let server = crate::local::Server::new("whisper", None, dir.path());
        let (binary, model) = (var("MDIKTE_SERVER"), var("MDIKTE_MODEL"));
        let command: Vec<String> = [&binary, "-m", &model, "--inference-path", HEARING_PATH]
            .into_iter()
            .chain(["-l", "auto", "-sns", "-nlp"])
            .map(String::from)
            .collect();
        let began = std::time::Instant::now();
        let lease = server.lease(&command).unwrap();
        println!("loaded in {:.1} s", began.elapsed().as_secs_f64());
        for path in var("MDIKTE_WAVS").split(':') {
            let wav = std::fs::read(path).unwrap();
            let at = wav.windows(4).position(|w| w == b"data").unwrap() + 8;
            let sound = Sound {
                pcm: wav[at..].to_vec(),
                levels: Vec::new(),
            };
            for short in [false, true] {
                let began = std::time::Instant::now();
                let ear = Ear::Local {
                    url: &lease.url,
                    short,
                };
                let hint = "Kubernetes, Grafana, Slurm, margo, backup, commit, pull request";
                let text = transcribe(ear, &sound, "tr", hint, &Stop::default());
                println!(
                    "{:4.1} s of sound, short {short:5}: {:4.1} s  {}",
                    sound.seconds(),
                    began.elapsed().as_secs_f64(),
                    text.unwrap_or_else(|why| why.to_string())
                );
            }
        }
    }
}
