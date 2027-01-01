//! Whether an engine can be used, and with what it is reached. Settings, the
//! menu in the bar and the command line say the same, because they ask here.

use std::path::Path;

use crate::agents::Agent;
use crate::config::Config;
use crate::engines::{Engine, Needs};
use crate::models::{self, Kind};
use crate::presets::{self, Reasoning};
use crate::{chat, keys};

impl Engine {
    /// The program behind an engine that is logged in to.
    pub fn agent(self) -> Option<Agent> {
        match self {
            Engine::Claude => Some(Agent::Claude),
            Engine::Codex => Some(Agent::Codex),
            Engine::Antigravity => Some(Agent::Antigravity),
            _ => None,
        }
    }

    /// The service's own address, empty for the user's server.
    pub fn address(self) -> &'static str {
        match self {
            Engine::OpenAi => "https://api.openai.com/v1",
            Engine::OpenRouter => "https://openrouter.ai/api/v1",
            other => presets::preset(other.id()).map_or("", |preset| preset.base_url),
        }
    }

    /// Takes the headers that name the calling program.
    pub fn attribution(self) -> bool {
        self == Engine::OpenRouter || presets::preset(self.id()).is_some_and(|p| p.attribution)
    }

    pub fn thinking(self, config: &Config) -> chat::Thinking {
        match self {
            Engine::Llama => chat::Thinking::Local {
                context: config.local.context,
            },
            Engine::OpenRouter => chat::Thinking::Service(Reasoning::Router),
            other => chat::Thinking::Service(
                presets::preset(other.id()).map_or(Reasoning::Custom, |p| p.reasoning),
            ),
        }
    }
}

/// The address in use: the one in the settings, or the service's own.
pub fn address(config: &Config, engine: Engine) -> Result<String, String> {
    let own = config.addresses.get(&engine).map_or("", |a| a.trim());
    match (own, engine.address()) {
        ("", "") => Err("Your own server has no address yet.".into()),
        ("", address) => Ok(address.into()),
        (own, _) => Ok(own.into()),
    }
}

/// What `engine` still needs before it can hear or edit, in words; None when it
/// is ready. Looks at files and the keyring, and asks nobody.
pub fn missing(engine: Engine, hearing: bool, config: &Config, data: &Path) -> Option<String> {
    let facts = engine.facts();
    let model = if hearing {
        config.hearing.model(engine)
    } else {
        config.editing.model(engine)
    };
    match facts.needs {
        Needs::Model => {
            let kind = match engine {
                Engine::Llama => Kind::Llama,
                _ => Kind::Whisper,
            };
            models::command(kind, &config.local, model, data).err()
        }
        Needs::Login => engine
            .agent()
            .filter(|agent| agent.program().is_none())
            .map(|agent| format!("{} is not installed.", agent.name())),
        Needs::Key => keys::get(engine)
            .is_empty()
            .then(|| "It has no API key yet.".into()),
        Needs::Address => address(config, engine).err(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engines::ENGINES;

    #[test]
    fn every_service_with_a_key_has_an_address() {
        for facts in ENGINES {
            let has = !facts.engine.address().is_empty();
            assert_eq!(has, facts.needs == Needs::Key, "{}", facts.name);
        }
    }

    #[test]
    fn an_address_of_one_s_own_wins() {
        let mut config = Config::default();
        let groq = address(&config, Engine::Groq).unwrap();
        assert!(groq.starts_with("https://api.groq.com/"));
        assert!(address(&config, Engine::Custom).is_err());
        let own = "http://localhost:8000/v1".to_string();
        config.addresses.insert(Engine::Custom, format!(" {own} "));
        assert_eq!(address(&config, Engine::Custom), Ok(own));
    }

    #[test]
    fn a_model_that_is_not_there_is_named() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = Config::default();
        config
            .hearing
            .models
            .insert(Engine::Whisper, "none.bin".into());
        config.local.whisper_program = "sh".into();
        let why = missing(Engine::Whisper, true, &config, dir.path()).unwrap();
        assert!(why.contains("none.bin"), "{why}");
    }
}
