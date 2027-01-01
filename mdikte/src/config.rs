//! The settings: `~/.config/margo/mdikte.toml`.
//!
//! Written by Settings → Dictation and by hand. Anything left out has its
//! default. API keys are not in here.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::engines::Engine;
use crate::profiles::Profiles;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// What is spoken: a code, or "auto".
    pub language: String,
    /// What the second hold key listens for.
    pub second_language: String,
    pub hearing: Hearing,
    pub editing: Editing,
    pub local: Local,
    pub recording: Recording,
    pub text: Text,
    pub keys: Keys,
    pub indicator: Indicator,
    pub history: History,
    pub dictionary: Learning,
    /// Addresses other than a service's own, and the one of an own server.
    pub addresses: BTreeMap<Engine, String>,
    pub profiles: Profiles,
    pub files: Files,
    pub meetings: Meetings,
    pub assistant: Assistant,
}

/// Audio and video files.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Files {
    /// Subtitles beside the text.
    pub times: bool,
    pub edit: bool,
    /// Who speaks, in front of every line.
    pub speakers: bool,
    /// The longest line of a subtitle, 0 for no limit.
    pub wrap: u32,
    pub prompt: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Meetings {
    /// A microphone other than the one for dictation.
    pub source: String,
    /// The output the others come out of, or empty for the one in use.
    pub output: String,
    pub edit: bool,
    /// Who writes the minutes.
    pub engine: Engine,
    pub models: BTreeMap<Engine, String>,
    pub effort: String,
    pub prompt: String,
    pub my_name: String,
    pub their_name: String,
    pub participants: Vec<String>,
    pub keep_audio: bool,
    pub max_minutes: u32,
}

/// Commands that are spoken, and questions about a selection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Assistant {
    pub engine: Engine,
    pub models: BTreeMap<Engine, String>,
    pub effort: String,
    /// Where the programs work; empty for the home directory.
    pub folder: String,
    pub prompt: String,
    /// What Claude may do without asking, in its own words.
    pub permissions: String,
    /// What Codex may write to, in its own words.
    pub sandbox: String,
    /// Put the answer into the window in front, and not on the clipboard.
    pub type_answer: bool,
    /// How long a conversation goes on, 0 for not at all.
    pub remember_minutes: u32,
    pub timeout_seconds: u32,
}

/// Who writes a recording down.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hearing {
    pub engine: Engine,
    /// Asked when the first one fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup: Option<Engine>,
    /// The model chosen for each engine, kept while another one is in use.
    pub models: BTreeMap<Engine, String>,
}

/// Who puts a transcript right, and translates it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Editing {
    pub enabled: bool,
    pub engine: Engine,
    pub models: BTreeMap<Engine, String>,
    /// How much it may think: "none" to "max", or empty for the model's own.
    pub effort: String,
    /// The user's own rules in place of the built-in ones.
    pub prompt: String,
}

/// The models on this machine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Local {
    /// "auto", "cpu", or the number of a graphics device.
    pub device: String,
    /// 0 leaves it to the program.
    pub threads: u32,
    pub short_audio: bool,
    /// Read the model in at the start and not at the first dictation.
    pub preload: bool,
    /// Minutes without a dictation until the memory is given back; 0 never.
    pub unload_minutes: u32,
    /// Programs other than the ones found.
    pub whisper_program: String,
    pub llama_program: String,
    pub models_dir: String,
    /// What the editing model can hold, in tokens.
    pub context: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Recording {
    /// The microphone's name, or empty for the default one.
    pub source: String,
    pub max_seconds: u32,
    /// Stop by itself after this much silence; 0 never.
    pub stop_after_silence: f64,
    pub skip_silent: bool,
    pub silence_db: f64,
    pub speech_margin_db: f64,
    pub min_voiced_seconds: f64,
    /// Drop the stock phrases whisper invents for near silence.
    pub drop_invented: bool,
    pub cues: bool,
    pub mute_output: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Deliver {
    /// Type a short text, paste a long one.
    #[default]
    Auto,
    Type,
    Paste,
    /// Leave it on the clipboard.
    Copy,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Text {
    pub deliver: Deliver,
    /// "auto" follows the program in front.
    pub paste_shortcut: String,
    pub restore_clipboard: bool,
    pub append_space: bool,
    pub spoken_commands: bool,
    /// A program every text goes through.
    pub script: String,
}

/// Keys that are held while talking. The other shortcuts are margo's.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Keys {
    pub hold: String,
    pub second_hold: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Corner {
    #[default]
    BottomLeft,
    BottomRight,
    TopLeft,
    TopRight,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Indicator {
    pub corner: Corner,
    /// A monitor's name, or empty for the one in use.
    pub monitor: String,
    pub follow_pointer: bool,
    /// Offer the lengths and the formality while recording.
    pub choices: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct History {
    pub limit: u32,
    pub keep_audio: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Learning {
    /// Learn names and terms from finished dictations.
    pub learn: bool,
}

/// The longest a recording may be set to: the indicator's clock has no hours.
pub const LONGEST_SECONDS: u32 = 59 * 60;

impl Default for Config {
    fn default() -> Self {
        Config {
            language: "auto".into(),
            second_language: "en".into(),
            hearing: Hearing::default(),
            editing: Editing::default(),
            local: Local::default(),
            recording: Recording::default(),
            text: Text::default(),
            keys: Keys::default(),
            indicator: Indicator::default(),
            history: History::default(),
            dictionary: Learning::default(),
            addresses: BTreeMap::new(),
            profiles: Profiles::default(),
            files: Files::default(),
            meetings: Meetings::default(),
            assistant: Assistant::default(),
        }
    }
}

impl Default for Files {
    fn default() -> Self {
        Files {
            times: false,
            edit: false,
            speakers: false,
            wrap: 42,
            prompt: String::new(),
        }
    }
}

impl Default for Meetings {
    fn default() -> Self {
        Meetings {
            source: String::new(),
            output: String::new(),
            edit: false,
            engine: Engine::Claude,
            models: BTreeMap::new(),
            effort: String::new(),
            prompt: String::new(),
            my_name: String::new(),
            their_name: String::new(),
            participants: Vec::new(),
            keep_audio: false,
            max_minutes: 240,
        }
    }
}

impl Default for Assistant {
    fn default() -> Self {
        Assistant {
            engine: Engine::Claude,
            models: BTreeMap::new(),
            effort: String::new(),
            folder: String::new(),
            prompt: String::new(),
            permissions: "auto".into(),
            sandbox: "workspace-write".into(),
            type_answer: true,
            remember_minutes: 30,
            timeout_seconds: 240,
        }
    }
}

impl Meetings {
    pub fn model(&self) -> &str {
        better(&self.models, self.engine)
    }
}

impl Assistant {
    pub fn model(&self) -> &str {
        better(&self.models, self.engine)
    }
}

/// Minutes and commands are worth more thought than commas.
fn better(models: &BTreeMap<Engine, String>, engine: Engine) -> &str {
    let default = match engine {
        Engine::Claude => "sonnet",
        Engine::Antigravity => "",
        engine => engine.facts().editing_model,
    };
    chosen(models, engine, default)
}

impl Default for Hearing {
    fn default() -> Self {
        Hearing {
            engine: Engine::Whisper,
            backup: None,
            models: BTreeMap::new(),
        }
    }
}

impl Default for Editing {
    fn default() -> Self {
        Editing {
            // Off: it sends the text to somebody, which nobody asked for yet.
            enabled: false,
            engine: Engine::Claude,
            models: BTreeMap::new(),
            effort: "none".into(),
            prompt: String::new(),
        }
    }
}

impl Default for Local {
    fn default() -> Self {
        Local {
            device: "auto".into(),
            threads: 0,
            short_audio: true,
            preload: true,
            unload_minutes: 10,
            whisper_program: String::new(),
            llama_program: String::new(),
            models_dir: String::new(),
            context: 8192,
        }
    }
}

impl Default for Recording {
    fn default() -> Self {
        Recording {
            source: String::new(),
            max_seconds: 300,
            stop_after_silence: 0.0,
            skip_silent: true,
            silence_db: -55.0,
            speech_margin_db: 10.0,
            min_voiced_seconds: 0.3,
            drop_invented: true,
            cues: false,
            mute_output: false,
        }
    }
}

impl Default for Text {
    fn default() -> Self {
        Text {
            deliver: Deliver::Auto,
            paste_shortcut: "auto".into(),
            restore_clipboard: false,
            append_space: false,
            spoken_commands: false,
            script: String::new(),
        }
    }
}

impl Default for Indicator {
    fn default() -> Self {
        Indicator {
            corner: Corner::BottomLeft,
            monitor: String::new(),
            follow_pointer: false,
            choices: true,
        }
    }
}

impl Default for History {
    fn default() -> Self {
        History {
            limit: 200,
            keep_audio: false,
        }
    }
}

impl Hearing {
    pub fn model(&self, engine: Engine) -> &str {
        chosen(&self.models, engine, engine.facts().hearing_model)
    }
}

impl Editing {
    pub fn model(&self, engine: Engine) -> &str {
        chosen(&self.models, engine, engine.facts().editing_model)
    }
}

fn chosen<'a>(
    models: &'a BTreeMap<Engine, String>,
    engine: Engine,
    default: &'static str,
) -> &'a str {
    match models.get(&engine).map(|model| model.trim()) {
        Some(model) if !model.is_empty() => model,
        _ => default,
    }
}

pub fn path() -> PathBuf {
    margo_fs::xdg::margo_config_dir().join("mdikte.toml")
}

impl Config {
    /// The settings at `path`; the defaults when there are none. A file that
    /// cannot be read is an error and not a reason to start from nothing: the
    /// caller keeps what it had.
    pub fn load(path: &Path) -> Result<Config, String> {
        match std::fs::read_to_string(path) {
            Ok(text) => Config::parse(&text).map_err(|why| format!("{}: {why}", path.display())),
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
            Err(why) => Err(format!("{}: {why}", path.display())),
        }
    }

    fn parse(text: &str) -> Result<Config, String> {
        let config: Config = toml::from_str(text).map_err(|why| why.to_string())?;
        Ok(config.within_limits())
    }

    /// Write them, unless the file there is one that cannot be read.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = toml::to_string_pretty(self).map_err(|why| why.to_string())?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|why| why.to_string())?;
        }
        margo_fs::side_file::save(path, text.as_bytes(), |old| Config::parse(old).map(drop))
            .map_err(|why| why.to_string())
    }

    fn within_limits(mut self) -> Config {
        self.recording.max_seconds = self.recording.max_seconds.clamp(5, LONGEST_SECONDS);
        // An engine that cannot do the job would fail every dictation.
        if !self.hearing.engine.facts().hears {
            self.hearing.engine = Hearing::default().engine;
        }
        self.hearing.backup = self
            .hearing
            .backup
            .filter(|engine| engine.facts().hears && *engine != self.hearing.engine);
        if !self.editing.engine.facts().edits {
            self.editing.engine = Editing::default().engine;
        }
        // What others said is not given to one that cannot be kept from using
        // its tools on it.
        if !self.meetings.engine.facts().edits || self.meetings.engine == Engine::Antigravity {
            self.meetings.engine = Meetings::default().engine;
        }
        if !self.assistant.engine.facts().edits {
            self.assistant.engine = Assistant::default().engine;
        }
        self.meetings.max_minutes = self.meetings.max_minutes.clamp(1, 24 * 60);
        self
    }

    /// Dikte's settings, its `config.json`, in our terms.
    pub fn from_dikte(old: &Value) -> Config {
        let mut new = Config::default();
        let text = |key: &str| old.get(key).and_then(Value::as_str).map(str::to_string);
        let flag = |key: &str| old.get(key).and_then(Value::as_bool);
        let number = |key: &str| old.get(key).and_then(Value::as_f64);
        macro_rules! take {
            ($read:ident: $($key:literal => $($field:ident).+),* $(,)?) => {
                $(if let Some(value) = $read($key) { new.$($field).+ = value; })*
            };
        }
        let count = |key: &str| number(key).map(|n| n.clamp(0.0, 1e6) as u32);
        take!(text:
            "language" => language,
            "second_language" => second_language,
            "cleanup_reasoning" => editing.effort,
            "cleanup_prompt" => editing.prompt,
            "local_binary" => local.whisper_program,
            "local_llm_binary" => local.llama_program,
            "local_models_dir" => local.models_dir,
            "mic_target" => recording.source,
            "paste_shortcut" => text.paste_shortcut,
            "post_script" => text.script,
            "hold_shortcut" => keys.hold,
            "second_hold_shortcut" => keys.second_hold,
            "overlay_screen" => indicator.monitor,
            "profile_override" => profiles.everywhere,
            "file_cleanup_prompt" => files.prompt,
            "meeting_mic_target" => meetings.source,
            "meeting_reasoning" => meetings.effort,
            "meeting_prompt" => meetings.prompt,
            "meeting_self_name" => meetings.my_name,
            "meeting_other_name" => meetings.their_name,
            "assistant_reasoning" => assistant.effort,
            "assistant_dir" => assistant.folder,
            "assistant_prompt" => assistant.prompt,
            "assistant_permission_mode" => assistant.permissions,
            "assistant_codex_sandbox" => assistant.sandbox,
        );
        take!(flag:
            "cleanup_enabled" => editing.enabled,
            "local_short_audio" => local.short_audio,
            "local_preload" => local.preload,
            "skip_silent" => recording.skip_silent,
            "filter_hallucinations" => recording.drop_invented,
            "audio_cues" => recording.cues,
            "mute_output_while_recording" => recording.mute_output,
            "restore_clipboard" => text.restore_clipboard,
            "append_space" => text.append_space,
            "voice_commands" => text.spoken_commands,
            "overlay_follows_pointer" => indicator.follow_pointer,
            "overlay_lengths" => indicator.choices,
            "keep_audio" => history.keep_audio,
            "dictionary_learning" => dictionary.learn,
            "profile_style" => profiles.style,
            "profile_by_app" => profiles.by_app,
            "translation_enabled" => profiles.translation,
            "style_learning" => profiles.learning,
            "file_timestamps" => files.times,
            "meeting_keep_audio" => meetings.keep_audio,
            "assistant_paste" => assistant.type_answer,
        );
        take!(number:
            "silence_db" => recording.silence_db,
            "speech_margin_db" => recording.speech_margin_db,
            "min_voiced_seconds" => recording.min_voiced_seconds,
        );
        take!(count:
            "local_threads" => local.threads,
            "local_llm_context" => local.context,
            "max_seconds" => recording.max_seconds,
            "history_limit" => history.limit,
            "assistant_session_minutes" => assistant.remember_minutes,
            "assistant_timeout" => assistant.timeout_seconds,
        );

        new.local.unload_minutes = match flag("local_idle_unload") {
            Some(false) => 0,
            _ => count("local_idle_minutes").unwrap_or(new.local.unload_minutes),
        };
        // It names a card by an id of Dikte's own; only the processor carries over.
        if flag("local_gpu") == Some(false) || text("local_device").as_deref() == Some("cpu") {
            new.local.device = "cpu".into();
        }
        new.text.deliver = match (flag("auto_paste"), text("paste_method").as_deref()) {
            (Some(false), _) => Deliver::Copy,
            (_, Some("type")) => Deliver::Type,
            (_, Some("clipboard")) => Deliver::Paste,
            _ => Deliver::Auto,
        };
        new.indicator.corner = match text("overlay_corner").as_deref() {
            Some("bottom-right") => Corner::BottomRight,
            Some("top-left") => Corner::TopLeft,
            Some("top-right") => Corner::TopRight,
            _ => Corner::BottomLeft,
        };

        // A service behind "custom" is named by its preset.
        let engine = |role: &str| {
            let provider = text(&format!("{role}_provider"))?;
            let id = match provider.as_str() {
                "local" if role == "transcribe" => "whisper",
                "local" => "llama",
                "agy" => "antigravity",
                "custom" => match text(&format!("{role}_custom_preset")) {
                    Some(preset) if Engine::from_id(&preset).is_some() => {
                        return Engine::from_id(&preset);
                    }
                    _ => "custom",
                },
                other => other,
            };
            Engine::from_id(id)
        };
        if let Some(found) = engine("transcribe") {
            new.hearing.engine = found;
        }
        if let Some(found) = engine("cleanup") {
            new.editing.engine = found;
        }
        // What Dikte begins with (OpenRouter) is no choice of the user's.
        for (role, chosen) in [
            ("meeting", &mut new.meetings.engine),
            ("assistant", &mut new.assistant.engine),
        ] {
            if let Some(found) = engine(role).filter(|found| *found != Engine::OpenRouter) {
                *chosen = found;
            }
        }
        if let Some(people) = text("meeting_participants") {
            new.meetings.participants = people
                .split([',', '\n'])
                .map(|name| name.trim().to_string())
                .filter(|name| !name.is_empty())
                .collect();
        }
        // Only what differs from our own choice is a choice of the user's.
        for (key, engine) in [
            ("local_model", Engine::Whisper),
            ("transcribe_model", Engine::OpenAi),
            ("groq_transcribe_model", Engine::Groq),
            ("openrouter_transcribe_model", Engine::OpenRouter),
            ("requesty_transcribe_model", Engine::Requesty),
            ("gemini_transcribe_model", Engine::Gemini),
            ("custom_transcribe_model", Engine::Custom),
        ] {
            if let Some(model) = text(key).filter(|m| *m != engine.facts().hearing_model) {
                new.hearing.models.insert(engine, model);
            }
        }
        for (key, engine) in [
            ("local_llm_model", Engine::Llama),
            ("cleanup_model", Engine::OpenRouter),
            ("cleanup_claude_model", Engine::Claude),
            ("cleanup_codex_model", Engine::Codex),
            ("cleanup_agy_model", Engine::Antigravity),
            ("cleanup_gemini_model", Engine::Gemini),
            ("cleanup_deepseek_model", Engine::DeepSeek),
            ("cleanup_opencode_model", Engine::OpenCode),
            ("cleanup_requesty_model", Engine::Requesty),
            ("cleanup_custom_model", Engine::Custom),
        ] {
            if let Some(model) = text(key).filter(|m| *m != engine.facts().editing_model) {
                new.editing.models.insert(engine, model);
            }
        }
        for models in [&mut new.hearing.models, &mut new.editing.models] {
            models.retain(|_, model| !model.trim().is_empty());
        }
        if let Some(address) = text("custom_base_url").filter(|a| !a.trim().is_empty()) {
            new.addresses.insert(Engine::Custom, address);
        }

        let part = |key: &str| old.get(key).cloned().unwrap_or(Value::Null);
        new.profiles.default = serde_json::from_value(part("profile_default")).unwrap_or_default();
        new.profiles.named = serde_json::from_value(part("profiles")).unwrap_or_default();
        if !new.editing.enabled && new.editing.engine == Engine::OpenRouter {
            // What Dikte begins with, and not a choice of the user's.
            new.editing.engine = Editing::default().engine;
        }
        new.within_limits()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn settings_come_back_as_they_were_written() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("margo/mdikte.toml");
        assert_eq!(Config::load(&path), Ok(Config::default()));
        let mut config = Config::default();
        config.hearing.engine = Engine::Antigravity;
        config.hearing.backup = Some(Engine::Whisper);
        let model = "gemini-helium-low".to_string();
        config.hearing.models.insert(Engine::Antigravity, model);
        config.profiles.default.translate_to = "en".into();
        config.save(&path).unwrap();
        assert_eq!(Config::load(&path), Ok(config));
    }

    #[test]
    fn a_line_or_two_is_enough() {
        let config = Config::parse("language = \"tr\"\n[keys]\nhold = \"Alt_R\"\n").unwrap();
        assert_eq!(config.language, "tr");
        assert_eq!(config.keys.hold, "Alt_R");
        assert_eq!(config.recording, Recording::default());
    }

    #[test]
    fn a_broken_file_is_said_and_not_written_over() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mdikte.toml");
        std::fs::write(&path, "language = ").unwrap();
        assert!(Config::load(&path).is_err());
        assert!(Config::default().save(&path).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "language = ");
    }

    #[test]
    fn what_cannot_work_is_put_right() {
        let text = "[hearing]\nengine = \"claude\"\nbackup = \"whisper\"\n\
                    [recording]\nmax_seconds = 90000\n";
        let config = Config::parse(text).unwrap();
        assert_eq!(config.hearing.engine, Engine::Whisper);
        assert_eq!(config.hearing.backup, None);
        assert_eq!(config.recording.max_seconds, LONGEST_SECONDS);
    }

    #[test]
    fn dikte_s_settings_are_taken_over() {
        let config = Config::from_dikte(&json!({
            "language": "tr",
            "hold_shortcut": "RightAlt",
            "voice_commands": true,
            "append_space": true,
            "cleanup_enabled": false,
            "transcribe_provider": "local",
            "local_model": "ggml-large-v3-turbo-q5_0.bin",
            "cleanup_provider": "custom",
            "cleanup_custom_preset": "deepseek",
            "cleanup_deepseek_model": "deepseek-pro",
            "local_idle_unload": false,
            "overlay_corner": "top-right",
            "auto_paste": false,
            "profile_default": {"translate_to": "en"},
            "profiles": [{"name": "Mail", "apps": ["thunderbird"], "style": {"formality": "formal"}}],
        }));
        assert_eq!(config.language, "tr");
        assert_eq!(config.keys.hold, "RightAlt");
        assert!(config.text.spoken_commands && config.text.append_space);
        assert!(!config.editing.enabled);
        assert_eq!(config.hearing, Hearing::default());
        assert_eq!(config.editing.engine, Engine::DeepSeek);
        assert_eq!(config.editing.model(Engine::DeepSeek), "deepseek-pro");
        assert_eq!(config.local.unload_minutes, 0);
        assert_eq!(config.indicator.corner, Corner::TopRight);
        assert_eq!(config.text.deliver, Deliver::Copy);
        assert_eq!(config.profiles.default.translate_to, "en");
        assert_eq!(config.profiles.named[0].style.formality, "formal");
    }

    #[test]
    fn an_editor_that_dikte_began_with_is_no_choice() {
        let engine = |enabled: bool| {
            let old = json!({"cleanup_enabled": enabled, "cleanup_provider": "openrouter"});
            Config::from_dikte(&old).editing.engine
        };
        assert_eq!(engine(true), Engine::OpenRouter);
        assert_eq!(engine(false), Editing::default().engine);
    }

    #[test]
    fn a_settings_file_of_something_else_changes_nothing() {
        assert_eq!(
            Config::from_dikte(&json!([1, 2])),
            Config::from_dikte(&json!({}))
        );
        assert_eq!(
            Config::from_dikte(&json!({"max_seconds": "x"})).recording,
            Recording::default()
        );
    }
}
