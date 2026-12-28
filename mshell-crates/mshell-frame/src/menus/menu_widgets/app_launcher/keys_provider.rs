//! The launcher's own keys, as rows of the Help tab. The line at the foot of the
//! list names the two that are used all the time; these are the others.

use mshell_launcher::{LauncherItem, Provider};
use std::rc::Rc;

pub(super) const NAME: &str = "Keys";

/// What a key does, and the key.
const KEYS: [(&str, &str); 9] = [
    ("Open a row by its number", "Ctrl + 1 to 9"),
    (
        "The other action of a row",
        "Ctrl + Enter: in a terminal, the folder, copy the address",
    ),
    ("Pin or unpin a row", "Ctrl + Shift + P, or right-click"),
    ("Forget how often a row was used", "Ctrl + Delete"),
    ("Exact or fuzzy search", "Ctrl + E"),
    ("The last search again", "Ctrl + R"),
    ("Next or previous tab", "Tab, Shift + Tab"),
    (
        "Up and down",
        "Arrows, Ctrl + P / N, ten rows: Page Up / Down",
    ),
    ("Close", "Escape"),
];

pub(super) struct KeysProvider;

impl Provider for KeysProvider {
    fn name(&self) -> &str {
        NAME
    }

    fn category(&self) -> &str {
        "Help"
    }

    /// Only on its tab: a search for "pin" is after a program.
    fn handles_search(&self) -> bool {
        false
    }

    fn search(&self, _query: &str) -> Vec<LauncherItem> {
        Vec::new()
    }

    /// All of them; the runtime narrows a tab by name and description.
    fn browse(&self, _filter: &str) -> Vec<LauncherItem> {
        KEYS.iter()
            .enumerate()
            .map(|(i, (what, keys))| LauncherItem {
                id: format!("keys:{i}"),
                name: (*what).to_string(),
                description: (*keys).to_string(),
                icon: "input-keyboard-symbolic".to_string(),
                icon_is_path: false,
                // Above the prefixes, which start at 200.
                score: 300.0 - i as f64,
                provider_name: NAME.to_string(),
                usage_key: None,
                on_activate: Rc::new(|| {}),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keys_are_on_their_tab_and_nowhere_else() {
        assert!(KeysProvider.search("pin").is_empty());
        let rows = KeysProvider.browse("");
        assert_eq!(rows.len(), KEYS.len());
        assert!(rows.windows(2).all(|r| r[0].score > r[1].score));
        assert!(rows.iter().all(|r| r.usage_key.is_none()));
    }
}
