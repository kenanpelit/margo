//! Everything that can hear a dictation or edit one, in one list.
//!
//! The settings page, the menu in the bar and the command line all show this
//! list, and say of each engine what it can do, what it needs, and where the
//! words go.

use serde::{Deserialize, Serialize};

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    #[default]
    Whisper,
    Llama,
    Claude,
    Codex,
    Antigravity,
    OpenAi,
    Groq,
    OpenRouter,
    Requesty,
    Gemini,
    DeepSeek,
    OpenCode,
    Custom,
}

/// What has to be there before an engine can be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Needs {
    /// A program and a model file on this machine.
    Model,
    /// A program the user is logged in to.
    Login,
    Key,
    /// An address; a key only if the server asks for one.
    Address,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts {
    pub engine: Engine,
    pub name: &'static str,
    /// Writes down a recording.
    pub hears: bool,
    /// Puts a text right, or translates it.
    pub edits: bool,
    pub needs: Needs,
    /// Who gets the recording or the text, or None when it stays here.
    pub goes_to: Option<&'static str>,
    /// The model to begin with; empty for the engine's own choice.
    pub hearing_model: &'static str,
    pub editing_model: &'static str,
}

const SERVICE: Facts = Facts {
    engine: Engine::Custom,
    name: "",
    hears: true,
    edits: true,
    needs: Needs::Key,
    goes_to: None,
    hearing_model: "",
    editing_model: "",
};

pub const ENGINES: &[Facts] = &[
    Facts {
        engine: Engine::Whisper,
        name: "Whisper",
        edits: false,
        needs: Needs::Model,
        hearing_model: "ggml-large-v3-turbo-q5_0.bin",
        ..SERVICE
    },
    Facts {
        engine: Engine::Llama,
        name: "Local model",
        hears: false,
        needs: Needs::Model,
        ..SERVICE
    },
    Facts {
        engine: Engine::Antigravity,
        name: "Gemini (Antigravity)",
        needs: Needs::Login,
        goes_to: Some("Google"),
        // The quickest of them on a dictation, and as right as the others.
        hearing_model: "gemini-4-hydrogen-low",
        editing_model: "gemini-4-hydrogen-low",
        ..SERVICE
    },
    Facts {
        engine: Engine::Claude,
        name: "Claude",
        hears: false, // takes text and images, no sound
        needs: Needs::Login,
        goes_to: Some("Anthropic"),
        editing_model: "haiku",
        ..SERVICE
    },
    Facts {
        engine: Engine::Codex,
        name: "Codex",
        hears: false,
        needs: Needs::Login,
        goes_to: Some("OpenAI"),
        ..SERVICE
    },
    Facts {
        engine: Engine::Gemini,
        name: "Gemini (API key)",
        goes_to: Some("Google"),
        hearing_model: "gemini-3.5-flash-lite",
        editing_model: "gemini-3.5-flash-lite",
        ..SERVICE
    },
    Facts {
        engine: Engine::OpenAi,
        name: "OpenAI",
        edits: false,
        goes_to: Some("OpenAI"),
        hearing_model: "gpt-4o-transcribe",
        ..SERVICE
    },
    Facts {
        engine: Engine::Groq,
        name: "Groq",
        goes_to: Some("Groq"),
        hearing_model: "whisper-large-v3-turbo",
        ..SERVICE
    },
    Facts {
        engine: Engine::OpenRouter,
        name: "OpenRouter",
        goes_to: Some("OpenRouter"),
        hearing_model: "openai/gpt-4o-transcribe",
        editing_model: "google/gemini-3.5-flash-lite",
        ..SERVICE
    },
    Facts {
        engine: Engine::Requesty,
        name: "Requesty",
        goes_to: Some("Requesty"),
        hearing_model: "openai/gpt-4o-transcribe",
        editing_model: "google/gemini-3.5-flash-lite",
        ..SERVICE
    },
    Facts {
        engine: Engine::DeepSeek,
        name: "DeepSeek",
        hears: false,
        goes_to: Some("DeepSeek"),
        editing_model: "deepseek-flash",
        ..SERVICE
    },
    Facts {
        engine: Engine::OpenCode,
        name: "OpenCode Go",
        hears: false,
        goes_to: Some("OpenCode"),
        editing_model: "deepseek-v4-flash",
        ..SERVICE
    },
    Facts {
        engine: Engine::Custom,
        name: "Own server",
        needs: Needs::Address,
        goes_to: Some("your server"),
        ..SERVICE
    },
];

/// The models on OpenRouter that tell speakers apart, and what each of their
/// providers has to be asked for.
pub const SPEAKERS: &[(&str, &str)] = &[
    (
        "microsoft/mai-transcribe-2",
        r#"{"options":{"azure":{"diarization":{"enabled":true}}}}"#,
    ),
    (
        "elevenlabs/scribe-v2",
        r#"{"options":{"elevenlabs":{"diarize":true}}}"#,
    ),
    (
        "x-ai/grok-stt-1.0",
        r#"{"options":{"xai":{"diarize":true}}}"#,
    ),
    (
        "deepgram/nova-3",
        r#"{"options":{"deepgram":{"diarize":true}}}"#,
    ),
];

/// The models on OpenRouter that take the dictionary as a list of terms, and
/// how many. The others refuse the field.
const TERMS: &[(&str, usize)] = &[
    ("assemblyai/universal-3-5-pro", 100),
    ("assemblyai/universal-3-6-pro", 100),
    ("deepgram/nova-3", 1000),
    ("elevenlabs/scribe-v2", 1000),
    ("elevenlabs/scribe-v2-medical", 1000),
    ("google/gemini-3.5-transcribe", 1000),
    ("meta/muse-voice-transcribe-1.0", 1000),
    ("microsoft/azure-llm-speech", 1000),
    ("microsoft/mai-transcribe-1.5", 1000),
    ("microsoft/mai-transcribe-2", 1000),
    ("microsoft/mai-transcribe-2.5", 1000),
    ("mistralai/voxtral-mini-transcribe", 1000),
    ("mistralai/voxtral-mini-transcribe-3-0", 1000),
    ("mistralai/voxtral-small-transcribe-3-0", 1000),
    ("nvidia/nemotron-3.5-transcribe", 1000),
    ("x-ai/grok-stt-2.0", 1000),
];

/// How many words of the dictionary a model on OpenRouter takes as a list.
pub fn terms_taken(model: &str) -> usize {
    TERMS
        .iter()
        .find(|(name, _)| *name == model)
        .map_or(0, |(_, most)| *most)
}

impl Engine {
    pub fn facts(self) -> &'static Facts {
        ENGINES
            .iter()
            .find(|facts| facts.engine == self)
            .unwrap_or(&SERVICE)
    }

    /// The model that says when something was said, which subtitles and
    /// meetings need: `model` itself, or another one of the same service.
    pub fn timing_model(self, model: &str) -> Option<&str> {
        match self {
            Engine::Whisper | Engine::Groq | Engine::Custom => Some(model),
            Engine::OpenAi => Some("whisper-1"),
            Engine::OpenRouter | Engine::Requesty => Some("openai/whisper-1"),
            _ => None,
        }
    }

    /// The model that tells who speaks.
    pub fn speaker_model(self, model: &str) -> Option<&str> {
        match self {
            Engine::OpenAi => Some("gpt-4o-transcribe-diarize"),
            Engine::OpenRouter => {
                let (known, _) = SPEAKERS.iter().find(|(name, _)| *name == model)?;
                Some(known)
            }
            _ => None,
        }
    }

    /// A model that is talked to: it can put right what it hears in one go.
    pub fn listens_by_rules(self) -> bool {
        matches!(self, Engine::Antigravity | Engine::Gemini)
    }

    /// The name it has in the settings file.
    pub fn id(self) -> &'static str {
        match self {
            Engine::Whisper => "whisper",
            Engine::Llama => "llama",
            Engine::Claude => "claude",
            Engine::Codex => "codex",
            Engine::Antigravity => "antigravity",
            Engine::OpenAi => "openai",
            Engine::Groq => "groq",
            Engine::OpenRouter => "openrouter",
            Engine::Requesty => "requesty",
            Engine::Gemini => "gemini",
            Engine::DeepSeek => "deepseek",
            Engine::OpenCode => "opencode",
            Engine::Custom => "custom",
        }
    }

    pub fn from_id(id: &str) -> Option<Engine> {
        ENGINES.iter().map(|f| f.engine).find(|e| e.id() == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_engine_is_listed_once_under_the_name_it_is_stored_by() {
        for facts in ENGINES {
            let engine = facts.engine;
            assert_eq!(engine.facts(), facts);
            assert_eq!(Engine::from_id(engine.id()), Some(engine));
            let stored = serde_json::to_value(engine).unwrap();
            assert_eq!(stored, engine.id());
            assert!(facts.hears || facts.edits, "{engine:?}");
        }
    }

    #[test]
    fn only_a_model_on_this_machine_keeps_the_words_here() {
        for facts in ENGINES {
            assert_eq!(facts.goes_to.is_none(), facts.needs == Needs::Model);
        }
    }
}
