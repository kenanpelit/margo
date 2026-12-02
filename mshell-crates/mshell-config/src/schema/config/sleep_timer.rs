//! `sleep_timer.*` — the sleep timer in the Keep Awake menu (and the
//! optional `SleepTimer` pill): pause every media player after a while,
//! then optionally suspend or power off.

use super::*;

/// What happens after the players are paused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SleepEndAction {
    /// Only pause the players.
    Nothing,
    /// Pause, then suspend (the configured session Suspend command).
    #[default]
    Suspend,
    /// Pause, then power off (the configured session Shutdown command).
    Poweroff,
}

impl SleepEndAction {
    /// Every action, in menu / dropdown order.
    pub const ALL: [SleepEndAction; 3] = [Self::Nothing, Self::Suspend, Self::Poweroff];

    /// Short UI label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Nothing => "Only pause",
            Self::Suspend => "Suspend",
            Self::Poweroff => "Power off",
        }
    }

    /// The config / CLI word (`nothing`, `suspend`, `poweroff`).
    pub fn key(self) -> &'static str {
        match self {
            Self::Nothing => "nothing",
            Self::Suspend => "suspend",
            Self::Poweroff => "poweroff",
        }
    }

    /// Parse a config / CLI word; also takes `pause`, `none`, `shutdown`.
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "nothing" | "none" | "pause" => Some(Self::Nothing),
            "suspend" | "sleep" => Some(Self::Suspend),
            "poweroff" | "power-off" | "shutdown" => Some(Self::Poweroff),
            _ => None,
        }
    }

    /// Position in [`Self::ALL`] (dropdown index).
    pub fn index(self) -> u32 {
        Self::ALL.iter().position(|a| *a == self).unwrap_or(1) as u32
    }

    /// Inverse of [`Self::index`]; out of range → the default.
    pub fn from_index(i: u32) -> Self {
        Self::ALL.get(i as usize).copied().unwrap_or_default()
    }
}

impl PatchField for SleepEndAction {
    fn patch_field(
        &mut self,
        new: Self,
        path: &StorePath,
        notify: &mut dyn FnMut(&StorePath),
        _keys: Option<&KeyMap>,
    ) {
        if *self != new {
            *self = new;
            notify(path);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct SleepTimerConfig {
    /// After pausing the players: `nothing`, `suspend` or `poweroff`.
    pub end_action: SleepEndAction,
    /// Lower the volume of playing players over the last 30 seconds, and
    /// put it back after pausing them.
    #[serde(default = "default_true")]
    pub fade: bool,
    /// A notification one minute before the end, with a "+10 min" button.
    #[serde(default = "default_true")]
    pub warn: bool,
}

impl Default for SleepTimerConfig {
    fn default() -> Self {
        Self {
            end_action: SleepEndAction::Suspend,
            fade: true,
            warn: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn end_action_words_round_trip() {
        for a in SleepEndAction::ALL {
            assert_eq!(SleepEndAction::parse(a.key()), Some(a));
            assert_eq!(SleepEndAction::from_index(a.index()), a);
        }
        assert_eq!(
            SleepEndAction::parse("Shutdown"),
            Some(SleepEndAction::Poweroff)
        );
        assert_eq!(SleepEndAction::parse("reboot"), None);
        assert_eq!(SleepEndAction::from_index(9), SleepEndAction::Suspend);
    }

    #[test]
    fn missing_keys_take_the_defaults() {
        let c: SleepTimerConfig = yaml_serde::from_str("end_action: poweroff\n").unwrap();
        assert_eq!(c.end_action, SleepEndAction::Poweroff);
        assert!(c.fade && c.warn);
        let c: SleepTimerConfig = yaml_serde::from_str("{}").unwrap();
        assert_eq!(c, SleepTimerConfig::default());
    }
}
