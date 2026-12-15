//! `prompt_library.*` — the AI menu's prompt library (the prompts
//! themselves live in `$XDG_DATA_HOME/mshell/prompts.json`).

use super::*;

/// How "Paste into the focused window" delivers a prompt (via `wtype`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize, Store, JsonSchema)]
pub enum PromptPasteKeys {
    /// Copy, then press Ctrl+V (browsers, editors, most GUI apps).
    #[default]
    CtrlV,
    /// Copy, then press Ctrl+Shift+V (terminals).
    CtrlShiftV,
    /// Copy, then press Shift+Insert.
    ShiftInsert,
    /// Type the text as keystrokes (no paste shortcut; newlines press Enter).
    TypeText,
}

impl PatchField for PromptPasteKeys {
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
pub struct PromptLibraryConfig {
    /// Keys the Paste action sends after the AI menu closes.
    pub paste_keys: PromptPasteKeys,
    /// Wait after the menu closes before pasting, so focus is back on the
    /// window underneath (milliseconds, clamped 50–2000).
    #[serde(default = "default_paste_delay_ms")]
    pub paste_delay_ms: u32,
}

fn default_paste_delay_ms() -> u32 {
    250
}

impl Default for PromptLibraryConfig {
    fn default() -> Self {
        Self {
            paste_keys: PromptPasteKeys::default(),
            paste_delay_ms: default_paste_delay_ms(),
        }
    }
}
