//! OpenAI-compatible endpoints and the few protocol differences they keep.

/// Which segment times a service can give back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Timing {
    /// The selected model answers with times.
    Selected,
    /// Only a whisper model does.
    Whisper,
    /// Another model is asked for files.
    File,
    None,
}

/// How a service is told how much to think.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reasoning {
    Custom,
    Requesty,
    Gemini,
    DeepSeek,
    Router,
}

/// How a service lists its models.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Catalog {
    OpenAi,
    Audio,
    Managed,
    Gemini,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preset {
    pub id: &'static str,
    pub service: &'static str,
    pub base_url: &'static str,
    pub transcription: bool,
    pub timing: Timing,
    pub reasoning: Reasoning,
    pub catalog: Catalog,
    /// Takes the headers that name the calling program.
    pub attribution: bool,
    /// Hears audio inside a chat request only.
    pub audio_chat: bool,
}

const PLAIN: Preset = Preset {
    id: "other",
    service: "Other",
    base_url: "",
    transcription: true,
    timing: Timing::Selected,
    reasoning: Reasoning::Custom,
    catalog: Catalog::Custom,
    attribution: false,
    audio_chat: false,
};

pub const PRESETS: &[Preset] = &[
    Preset {
        id: "groq",
        service: "Groq",
        base_url: "https://api.groq.com/openai/v1",
        timing: Timing::Whisper,
        catalog: Catalog::Audio,
        ..PLAIN
    },
    Preset {
        id: "requesty",
        service: "Requesty",
        base_url: "https://router.requesty.ai/v1",
        timing: Timing::File,
        reasoning: Reasoning::Requesty,
        catalog: Catalog::Managed,
        attribution: true,
        ..PLAIN
    },
    Preset {
        id: "gemini",
        service: "Google AI Studio",
        base_url: "https://generativelanguage.googleapis.com/v1beta/openai",
        timing: Timing::None,
        reasoning: Reasoning::Gemini,
        catalog: Catalog::Gemini,
        audio_chat: true,
        ..PLAIN
    },
    Preset {
        id: "deepseek",
        service: "DeepSeek",
        base_url: "https://api.deepseek.com",
        transcription: false,
        reasoning: Reasoning::DeepSeek,
        catalog: Catalog::OpenAi,
        ..PLAIN
    },
    Preset {
        id: "opencode",
        service: "OpenCode Go",
        base_url: "https://opencode.ai/zen/go/v1",
        transcription: false,
        reasoning: Reasoning::Router,
        catalog: Catalog::OpenAi,
        ..PLAIN
    },
    PLAIN,
];

pub fn preset(id: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.id == id)
}
