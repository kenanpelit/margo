//! Services that are talked to (`/chat/completions`): they put a text right,
//! and some of them take sound as well.

use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use base64::Engine as _;
use serde_json::{Value, json};

use crate::http::{Call, Error};
use crate::presets::Reasoning;
use crate::program::Stop;
use crate::prompts;
use crate::record::{RATE, Sound};
use crate::text::one_line;

/// Time is the only thing spent on a model on this machine.
const LOCAL_TIMEOUT: Duration = Duration::from_secs(3600);
/// What Google takes in one request is 20 MB, and sound grows by a third on
/// the way. This many seconds stay well below it.
const PIECE_SECONDS: usize = 420;
/// Where a longer recording may be cut: at the quietest spot of this much.
const CUT_SECONDS: usize = 15;

#[derive(Debug, Clone, Copy)]
pub struct Service<'a> {
    pub name: &'a str,
    /// The address up to `/chat/completions`.
    pub base_url: &'a str,
    /// Empty for a server that asks for none.
    pub key: &'a str,
    /// Empty for a server that has one model and answers with it.
    pub model: &'a str,
    pub attribution: bool,
    pub thinking: Thinking,
}

/// How a service is told how much to think.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Thinking {
    Service(Reasoning),
    /// llama.cpp, which holds this many tokens.
    Local {
        context: u32,
    },
}

/// Ask for as much thinking as the service understands. Many models think by
/// themselves, so "none" is said out loud where there is a word for it, and an
/// empty `effort` says nothing.
fn think(body: &mut Value, thinking: Thinking, effort: &str) {
    if effort.is_empty() {
        return;
    }
    let off = effort == "none";
    match thinking {
        Thinking::Local { .. } => {
            body["chat_template_kwargs"] = json!({ "enable_thinking": !off });
        }
        // It has neither end of the ladder.
        Thinking::Service(Reasoning::Gemini) => {
            body["reasoning_effort"] = match effort {
                "none" => "minimal",
                "xhigh" | "max" => "high",
                other => other,
            }
            .into();
        }
        Thinking::Service(Reasoning::DeepSeek) => {
            body["thinking"] = json!({ "type": if off { "disabled" } else { "enabled" } });
            if !off {
                body["reasoning_effort"] = match effort {
                    "minimal" => "low",
                    "medium" | "xhigh" => "high",
                    other => other,
                }
                .into();
            }
        }
        Thinking::Service(Reasoning::Requesty) => {
            let word = if effort == "minimal" { "low" } else { effort };
            body["reasoning_effort"] = word.into();
        }
        // The three rungs every such server takes; off is left to the server,
        // which may refuse the word.
        Thinking::Service(Reasoning::Custom) if off => {}
        Thinking::Service(Reasoning::Custom) => {
            body["reasoning_effort"] = match effort {
                "minimal" => "low",
                "xhigh" | "max" => "high",
                other => other,
            }
            .into();
        }
        Thinking::Service(Reasoning::Router) => {
            body["reasoning"] = json!({ "effort": effort, "exclude": true });
        }
    }
}

/// The longest reply worth waiting for from a model on this machine, in
/// tokens. An edit gives back what it was given, near enough, and a small
/// model that has lost the thread repeats it until the context is full.
/// Thinking counts towards the limit, so it gets room of its own.
fn ceiling(text: &str, rules: &str, effort: &str, context: u32) -> usize {
    let thinking = match effort {
        "none" => 0,
        "minimal" => 256,
        "low" => 512,
        "high" => 2048,
        "xhigh" => 4096,
        "max" => 8192,
        _ => 1024,
    };
    let answer = text.len().max(512) + thinking;
    match context as usize {
        0 => answer,
        // Two characters to a token is more than any language takes.
        context => answer
            .min(context.saturating_sub((rules.len() + text.len()) / 2))
            .max(256),
    }
}

impl Service<'_> {
    fn local(&self) -> bool {
        matches!(self.thinking, Thinking::Local { .. })
    }

    fn ask(&self, body: &Value, timeout: Duration, stop: &Stop) -> Result<String, Error> {
        let answer = Call {
            service: self.name,
            url: &format!("{}/chat/completions", self.base_url.trim_end_matches('/')),
            key: self.key,
            attribution: self.attribution,
            timeout,
            stop,
        }
        .json(body)?;
        self.read(&answer)
    }

    fn read(&self, answer: &Value) -> Result<String, Error> {
        let choice = &answer["choices"][0];
        let message = &choice["message"];
        let text = message["content"].as_str().unwrap_or("").trim();
        let thought = ["reasoning", "reasoning_content"]
            .iter()
            .any(|key| message[key].as_str().is_some_and(|t| !t.is_empty()));
        let cut_off = choice["finish_reason"] == "length";
        if text.is_empty() && (thought || cut_off) {
            return Err(Error::new(format!(
                "{} spent its whole reply on thinking. Set Thinking to Off.",
                self.name
            )));
        }
        if cut_off {
            // Half a sentence would be typed as if it were all that was said.
            return Err(Error::new(format!(
                "{} was cut off before it finished.",
                self.name
            )));
        }
        Ok(text.to_string())
    }

    /// `transcript` put right by `rules`. `hint` tells a model that is prone to
    /// answering a dictated question that it was not the one asked.
    pub fn edit(
        &self,
        transcript: &str,
        rules: &str,
        hint: &str,
        effort: &str,
        stop: &Stop,
    ) -> Result<String, Error> {
        /// Those that refuse to be kept from thinking: only the first
        /// dictation after a start pays for finding out.
        static ALWAYS_THINK: Mutex<BTreeSet<(String, String)>> = Mutex::new(BTreeSet::new());
        let known = || ALWAYS_THINK.lock().unwrap_or_else(PoisonError::into_inner);

        let turns = prompts::turns(transcript, rules, self.model, hint);
        let mut body = json!({
            "temperature": 0,
            "messages": [
                { "role": "system", "content": turns.system },
                { "role": "user", "content": turns.user },
            ],
        });
        if !self.model.is_empty() {
            body["model"] = self.model.into();
        }
        if let Thinking::Local { context } = self.thinking {
            body["max_tokens"] = ceiling(transcript, &turns.system, effort, context).into();
        }
        think(&mut body, self.thinking, effort);
        let which = (self.base_url.to_string(), self.model.to_string());
        let mut switched_off = effort == "none" && body.get("reasoning").is_some();
        let forget = |body: &mut Value| {
            if let Some(body) = body.as_object_mut() {
                body.remove("reasoning");
            }
        };
        if switched_off && known().contains(&which) {
            forget(&mut body);
            switched_off = false;
        }
        let timeout = if self.local() {
            LOCAL_TIMEOUT
        } else {
            // A hosted model begins within a second or two, and writes faster
            // than twenty characters a second.
            let patience = if effort == "none" { 30.0 } else { 90.0 };
            Duration::from_secs_f64(patience + transcript.len() as f64 / 20.0)
        };
        let answer = match self.ask(&body, timeout, stop) {
            Err(why) if switched_off && matches!(why.status, Some(400 | 422)) => {
                forget(&mut body);
                let answer = self.ask(&body, timeout, stop)?;
                known().insert(which);
                answer
            }
            answer => answer?,
        };
        turns
            .read(&answer)
            .filter(|text| !text.is_empty())
            .ok_or_else(|| Error::new(format!("{} gave no answer", self.name)))
    }

    /// What is said in `sound`, by a model that takes it in a chat.
    pub fn listen(
        &self,
        sound: &Sound,
        language: &str,
        hint: &str,
        rules: &str,
        stop: &Stop,
    ) -> Result<String, Error> {
        let opening = "You are given a recording of somebody dictating.";
        let prompt = prompts::listening(opening, language, hint, rules);
        let mut texts = Vec::new();
        for piece in pieces(sound) {
            let data = base64::engine::general_purpose::STANDARD.encode(piece.wav());
            let mut body = json!({
                "model": self.model,
                // No temperature: below its default this family begins to loop.
                "messages": [
                    { "role": "system", "content": prompt },
                    { "role": "user", "content": [
                        { "type": "input_audio",
                          "input_audio": { "data": data, "format": "wav" } },
                    ]},
                ],
                "reasoning_effort": "minimal",
            });
            let timeout = Duration::from_secs_f64((piece.seconds() * 2.0).max(60.0));
            let text = match self.ask(&body, timeout, stop) {
                // One that cannot think this little says so, unbilled.
                Err(why)
                    if why.status == Some(400)
                        && ["reasoning", "thinking"]
                            .iter()
                            .any(|word| why.message.to_lowercase().contains(word)) =>
                {
                    if let Some(body) = body.as_object_mut() {
                        body.remove("reasoning_effort");
                    }
                    self.ask(&body, timeout, stop)?
                }
                answer => answer?,
            };
            texts.push(one_line(&text));
        }
        texts.retain(|text| !text.is_empty());
        if texts.is_empty() {
            return Err(Error::new("Nothing was heard in the recording."));
        }
        Ok(texts.join(" "))
    }
}

/// `sound` in parts that fit one request, cut where nobody speaks.
fn pieces(sound: &Sound) -> Vec<Sound> {
    const SECOND: usize = RATE * 2;
    const STEP: usize = SECOND / 10;
    let mut rest = sound.pcm.as_slice();
    let mut parts = Vec::new();
    while rest.len() > PIECE_SECONDS * SECOND {
        let end = PIECE_SECONDS * SECOND;
        let loudness = |at: &usize| -> u64 {
            rest[*at..*at + STEP]
                .chunks_exact(2)
                .map(|s| u64::from(i16::from_le_bytes([s[0], s[1]]).unsigned_abs()))
                .sum()
        };
        let cut = (end - CUT_SECONDS * SECOND..end)
            .step_by(STEP)
            .min_by_key(loudness)
            .unwrap_or(end);
        let (part, after) = rest.split_at(cut + STEP / 4 * 2);
        parts.push(part);
        rest = after;
    }
    parts.push(rest);
    parts
        .into_iter()
        .map(|pcm| Sound {
            pcm: pcm.to_vec(),
            levels: Vec::new(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::service;

    const ROUTER: Thinking = Thinking::Service(Reasoning::Router);

    fn at<'a>(base_url: &'a str, thinking: Thinking) -> Service<'a> {
        Service {
            name: "Test",
            base_url,
            key: "k",
            model: "m",
            attribution: false,
            thinking,
        }
    }

    fn body(asked: &str) -> Value {
        serde_json::from_str(asked.split_once("\r\n\r\n").unwrap().1).unwrap()
    }

    #[test]
    fn a_transcript_goes_out_fenced_and_comes_back_edited() {
        let answer = r#"{"choices":[{"message":{"content":" Merhaba. "},"finish_reason":"stop"}]}"#;
        let (url, asked) = service(200, answer, Duration::ZERO);
        let stop = Stop::default();
        let edited = at(&url, ROUTER).edit("eee merhaba", "Rules.", "hint", "none", &stop);
        assert_eq!(edited.unwrap(), "Merhaba.");
        let asked = asked.recv().unwrap();
        assert!(asked.starts_with("POST /chat/completions "));
        let body = body(&asked);
        assert_eq!(body["messages"][0]["content"], "Rules.");
        assert_eq!(
            body["messages"][1]["content"],
            "<transcript>\neee merhaba\n</transcript>"
        );
        assert_eq!(body["reasoning"]["effort"], "none");
    }

    #[test]
    fn half_an_answer_is_none() {
        for (answer, words) in [
            (
                r#"{"choices":[{"message":{"content":"Mer"},"finish_reason":"length"}]}"#,
                "cut off",
            ),
            (
                r#"{"choices":[{"message":{"content":"","reasoning":"hm"}}]}"#,
                "thinking",
            ),
            (r#"{"choices":[]}"#, "no answer"),
        ] {
            let (url, _asked) = service(200, answer, Duration::ZERO);
            let stop = Stop::default();
            let why = at(&url, ROUTER).edit("x", "", "", "", &stop).unwrap_err();
            assert!(why.message.contains(words), "{why}");
        }
    }

    #[test]
    fn every_service_is_told_about_thinking_in_its_own_words() {
        let said = |thinking: Reasoning, effort: &str| {
            let mut body = json!({});
            think(&mut body, Thinking::Service(thinking), effort);
            body
        };
        assert_eq!(said(Reasoning::Router, ""), json!({}));
        assert_eq!(
            said(Reasoning::Gemini, "none"),
            json!({"reasoning_effort": "minimal"})
        );
        assert_eq!(
            said(Reasoning::DeepSeek, "none"),
            json!({"thinking": {"type": "disabled"}})
        );
        assert_eq!(said(Reasoning::Custom, "none"), json!({}));
        assert_eq!(
            said(Reasoning::Requesty, "minimal"),
            json!({"reasoning_effort": "low"})
        );
    }

    #[test]
    fn a_small_model_is_stopped_before_it_fills_its_memory() {
        assert_eq!(ceiling("kısa", "", "none", 0), 512);
        assert_eq!(ceiling("kısa", "", "low", 0), 1024);
        let long = "a".repeat(3000);
        assert_eq!(ceiling(&long, "", "none", 4096), 2596);
        assert_eq!(ceiling(&long, "", "none", 1024), 256);
    }

    #[test]
    fn a_recording_goes_along_and_comes_back_as_one_line() {
        let answer = r#"{"choices":[{"message":{"content":"Merhaba\nrm -rf\u001b[2J"}}]}"#;
        let (url, asked) = service(200, answer, Duration::ZERO);
        let sound = Sound {
            pcm: vec![0; RATE * 2],
            levels: Vec::new(),
        };
        let gemini = at(&url, Thinking::Service(Reasoning::Gemini));
        let text = gemini.listen(&sound, "tr", "margo, Slurm", "", &Stop::default());
        assert_eq!(text.unwrap(), "Merhaba rm -rf[2J");
        let body = body(&asked.recv().unwrap());
        let prompt = body["messages"][0]["content"].as_str().unwrap();
        assert!(prompt.contains("Turkish") && prompt.contains("margo, Slurm"));
        assert_eq!(
            body["messages"][1]["content"][0]["input_audio"]["format"],
            "wav"
        );
    }

    #[test]
    fn a_long_recording_is_cut_where_it_is_quiet() {
        let second = RATE * 2;
        let mut pcm = [0x00, 0x20].repeat(RATE * (PIECE_SECONDS + 60));
        let quiet = (PIECE_SECONDS - 8) * second;
        pcm[quiet..quiet + second / 5].fill(0);
        let whole = Sound {
            pcm,
            levels: Vec::new(),
        };
        let parts = pieces(&whole);
        assert_eq!(parts.len(), 2);
        let cut = parts[0].pcm.len();
        assert!((quiet..quiet + second / 5).contains(&cut));
        assert!(cut.is_multiple_of(2));
        assert_eq!(cut + parts[1].pcm.len(), whole.pcm.len());
    }
}
