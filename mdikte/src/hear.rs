//! A recording written down by whatever answers on OpenAI's
//! `/audio/transcriptions`: whisper.cpp on this machine, or a service.

use std::time::Duration;

use serde_json::Value;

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
        name: &'a str,
        /// The address up to `/audio/transcriptions`.
        base_url: &'a str,
        key: &'a str,
        model: &'a str,
        attribution: bool,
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
            });
        }
    }
    Ok(lines)
}

fn ask(
    ear: Ear,
    sound: &Sound,
    format: &str,
    language: &str,
    hint: &str,
    stop: &Stop,
) -> Result<Value, Error> {
    let language = if language == "auto" { "" } else { language };
    let mut fields = vec![
        ("response_format", format),
        ("language", language),
        ("prompt", hint),
    ];
    let (url, call) = match ear {
        Ear::Local { url, short } => {
            if short && sound.seconds() <= SHORT_SECONDS {
                fields.push(("audio_ctx", SHORT_CONTEXT));
            }
            (format!("{url}{HEARING_PATH}"), ("whisper", "", false))
        }
        Ear::Service {
            name,
            base_url,
            key,
            model,
            attribution,
        } => {
            fields.push(("model", model));
            let base = base_url.trim_end_matches('/');
            (
                format!("{base}/audio/transcriptions"),
                (name, key, attribution),
            )
        }
    };
    let timeout = match ear {
        Ear::Local { .. } => LOCAL_TIMEOUT,
        // It answers in one piece, but many times faster than speech.
        Ear::Service { .. } => Duration::from_secs_f64((sound.seconds() * 2.0).max(60.0)),
    };
    let (service, key, attribution) = call;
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

    #[test]
    fn silence_is_a_failure_and_not_an_empty_text() {
        let (url, asked) = service(200, r#"{"text":" \n"}"#, Duration::ZERO);
        let ear = Ear::Service {
            name: "Groq",
            base_url: &format!("{url}/v1/"),
            key: "k",
            model: "whisper-large-v3-turbo",
            attribution: false,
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
