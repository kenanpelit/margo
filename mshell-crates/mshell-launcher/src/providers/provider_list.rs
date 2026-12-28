//! `;` palette — discoverable cheatsheet of every prefix the
//! launcher understands.
//!
//! Walker calls this "providerlist". When the user types `;` the
//! provider shows one row per known launcher prefix with a short
//! example query. Activating a row seeds the search text with a
//! working example (UI hooks the row's `on_activate` to forward a
//! callback the widget supplies on construction).
//!
//! Note that this provider *cannot* introspect the runtime's
//! registered providers — that would require a back-reference
//! that breaks `dyn Provider` object safety. We instead carry a
//! static catalogue of every prefix that *might* be registered;
//! prefixes the user's runtime doesn't actually have just won't
//! produce results when activated, which the user discovers via
//! the empty result list and corrects by tweaking the prefix.

use crate::{item::LauncherItem, provider::Provider};
use std::rc::Rc;

/// One catalogue entry.
struct Entry {
    /// What the user types to invoke this provider.
    prefix: &'static str,
    /// Example query the cheatsheet shows.
    example: &'static str,
    /// Description / label of the provider.
    description: &'static str,
    /// Icon name.
    icon: &'static str,
}

fn activation_example(example: &str) -> &str {
    // Rows like "lock / reboot / shutdown" are documentation, not a literal
    // query. Activation should seed the first concrete query so the row always
    // produces real results.
    example.split(" / ").next().unwrap_or(example)
}

/// How the entry is typed: its prefix and an example, or the example alone.
fn how_to_ask(entry: &Entry) -> String {
    if entry.prefix.is_empty() || entry.prefix == entry.example {
        entry.example.to_string()
    } else {
        format!("{}, for example {}", entry.prefix, entry.example)
    }
}

/// Static catalogue. Order is "most commonly reached for" —
/// users skim from the top.
const ENTRIES: &[Entry] = &[
    Entry {
        prefix: "",
        example: "firefox",
        description: "Apps — fuzzy-search desktop entries",
        icon: "view-app-grid-symbolic",
    },
    Entry {
        prefix: "",
        example: "kitty",
        description: "Windows — open client list (focus by title)",
        icon: "window-symbolic",
    },
    Entry {
        prefix: "",
        example: "2+2",
        description: "Calculator — inline math (sqrt, sin, pi …)",
        icon: "accessories-calculator-symbolic",
    },
    Entry {
        prefix: "= <expr>",
        example: "= 5 usd to eur",
        description: "Calculator — qalc units/currency/% (bare = shows history)",
        icon: "accessories-calculator-symbolic",
    },
    Entry {
        prefix: "",
        example: "lock / reboot / shutdown",
        description: "Session — power actions",
        icon: "system-shutdown-symbolic",
    },
    Entry {
        prefix: "",
        example: "wallpaper next / night / screenshot region",
        description: "Margo — compositor quick-actions",
        icon: "preferences-desktop-symbolic",
    },
    Entry {
        prefix: "",
        example: "display / theme / fonts / launcher",
        description: "Settings — jump to a sidebar section",
        icon: "preferences-system-symbolic",
    },
    Entry {
        prefix: ">run",
        example: ">run firefox",
        description: "Run a PATH executable or shell command (history-aware)",
        icon: "utilities-terminal-symbolic",
    },
    Entry {
        prefix: ">start",
        example: ">start brave",
        description: "Run a start-* script from $PATH",
        icon: "utilities-terminal-symbolic",
    },
    Entry {
        prefix: ">clip",
        example: ">clip url",
        description: "Browse clipboard history",
        icon: "edit-paste-symbolic",
    },
    Entry {
        prefix: ">clear",
        example: ">clear",
        description: "Wipe clipboard history",
        icon: "edit-clear-all-symbolic",
    },
    Entry {
        prefix: ".",
        example: ".arrow",
        description: "Pick a special character (→ ± π ©)",
        icon: "format-text-symbolic",
    },
    Entry {
        prefix: ":",
        example: ":smile",
        description: "Emoji picker (Unicode keyword search)",
        icon: "face-smile-symbolic",
    },
    Entry {
        prefix: "case <text>",
        example: "case parse http response",
        description: "Case convert — camel/snake/kebab/… (bare = selection; Ctrl+Enter types)",
        icon: "format-text-rich-symbolic",
    },
    Entry {
        prefix: "g <query>",
        example: "g rust async",
        description: "Web search — Google (also y / ddg / gh / aur / arch / wiki)",
        icon: "system-search-symbolic",
    },
    Entry {
        prefix: "p <query>",
        example: "p firefox",
        description: "Arch / AUR package search",
        icon: "package-x-generic-symbolic",
    },
    Entry {
        prefix: "yt <query>",
        example: "yt rust lang",
        description: "YouTube — search, play/queue in mpv, Watch later, channels, history (`yt` alone = home)",
        icon: "video-x-generic-symbolic",
    },
    Entry {
        prefix: "audio",
        example: "audio",
        description: "Switch audio default sink / source",
        icon: "audio-volume-high-symbolic",
    },
    Entry {
        prefix: "bt",
        example: "bt",
        description: "Bluetooth devices — connect / disconnect",
        icon: "bluetooth-symbolic",
    },
    Entry {
        prefix: "ssh <host>",
        example: "ssh vhay",
        description: "Open a terminal SSH connection (assh.yml or ~/.ssh/config host)",
        icon: "network-server-symbolic",
    },
    Entry {
        prefix: "mtm <session>",
        example: "mtm work",
        description: "Attach to a running tmux session",
        icon: "utilities-terminal-symbolic",
    },
    Entry {
        prefix: "nv <project>",
        example: "nv margo",
        description: "Neovim — reopen a saved session / project in the terminal",
        icon: "nvim",
    },
    Entry {
        prefix: "pass <query>",
        example: "pass github",
        description: "GNU pass — Enter copies, Ctrl+Enter types; `entry:` lists fields, autotype login, edit",
        icon: "dialog-password-symbolic",
    },
    Entry {
        prefix: "fs <query>",
        example: "fs report",
        description: "Files — fuzzy file/folder search in ~ (Ctrl+Enter reveals)",
        icon: "system-search-symbolic",
    },
    Entry {
        prefix: "web [site]",
        example: "web",
        description: "Favourite websites (most recent first)",
        icon: "web-browser-symbolic",
    },
    Entry {
        prefix: "webapp <name> <url>",
        example: "webapp",
        description: "Web apps — create / list / remove Chromium --app launchers",
        icon: "web-browser-symbolic",
    },
    Entry {
        prefix: "svc <unit>",
        example: "svc blocky",
        description: "systemd units — start / stop / restart (user + system)",
        icon: "system-run-symbolic",
    },
    Entry {
        prefix: "timer <text>",
        example: "timer 10m tea",
        description: "Quick timer / reminder — 10m tea, 14:30 meeting, tomorrow 9am, 10 dk sonra çay (also `t 10m`; bare `timer` lists)",
        icon: "timer-symbolic",
    },
    Entry {
        prefix: "tag [N]",
        example: "tag 3",
        description: "Switch the focused output to tag N (1-9)",
        icon: "view-grid-symbolic",
    },
    Entry {
        prefix: "win [query]",
        example: "win firefox",
        description: "Open-window switcher (alt-tab style)",
        icon: "window-symbolic",
    },
    Entry {
        prefix: "player",
        example: "player",
        description: "MPRIS players — play / pause / next",
        icon: "media-playback-start-symbolic",
    },
    Entry {
        prefix: "cc [query]",
        example: "cc margo",
        description: "Claude Code sessions — jump to a running one, resume a recent one",
        icon: "ai-agents-symbolic",
    },
    Entry {
        prefix: "ai <question>",
        example: "ai what does set -euo pipefail do",
        description: "Ask Claude — answer in place; Enter on it continues the session",
        icon: "ai-agents-symbolic",
    },
    Entry {
        prefix: ";",
        example: ";",
        description: "(this list)",
        icon: "help-browser-symbolic",
    },
];

/// Callback the UI registers — sets the launcher's search entry
/// text. Activating a `;` entry calls this so the user lands on
/// the chosen prefix without retyping.
pub type SetSearchText = Rc<dyn Fn(&str) + 'static>;

pub struct ProviderListProvider {
    set_search: SetSearchText,
}

impl ProviderListProvider {
    /// Construct with a callback that swaps the launcher's
    /// search text. The UI typically wires this to a
    /// `gtk::Entry::set_text` call.
    pub fn new(set_search: SetSearchText) -> Self {
        Self { set_search }
    }
}

impl Provider for ProviderListProvider {
    fn name(&self) -> &str {
        "Providers"
    }

    fn category(&self) -> &str {
        "Help"
    }

    fn handles_search(&self) -> bool {
        false
    }

    fn handles_command(&self, query: &str) -> bool {
        query.trim_start().starts_with(';')
    }

    fn commands(&self) -> Vec<LauncherItem> {
        vec![LauncherItem {
            id: "providers:palette".into(),
            name: "; (provider cheatsheet)".into(),
            description: "Browse every launcher prefix".into(),
            icon: "help-browser-symbolic".into(),
            icon_is_path: false,
            score: 0.0,
            provider_name: "Providers".into(),
            usage_key: None,
            on_activate: Rc::new(|| {}),
        }]
    }

    fn search(&self, query: &str) -> Vec<LauncherItem> {
        if !query.trim_start().starts_with(';') {
            return Vec::new();
        }
        let filter = query
            .trim_start()
            .trim_start_matches(';')
            .trim()
            .to_ascii_lowercase();

        ENTRIES
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                filter.is_empty()
                    || e.description.to_ascii_lowercase().contains(&filter)
                    || e.prefix.to_ascii_lowercase().contains(&filter)
            })
            .map(|(idx, entry)| {
                let setter = self.set_search.clone();
                let target = activation_example(entry.example).to_string();
                LauncherItem {
                    id: format!("providers:{idx}"),
                    name: entry.description.into(),
                    description: how_to_ask(entry),
                    icon: entry.icon.into(),
                    icon_is_path: false,
                    // Stable order — the catalogue's hand-curated
                    // sequence is the right ordering for a
                    // cheatsheet.
                    score: 200.0 - idx as f64,
                    provider_name: "Providers".into(),
                    usage_key: None,
                    on_activate: Rc::new(move || setter(&target)),
                }
            })
            .collect()
    }

    /// Help tab — surface the cheatsheet without the `;`
    /// prefix; `filter` narrows by provider name / description.
    fn browse(&self, filter: &str) -> Vec<LauncherItem> {
        if filter.is_empty() {
            self.search(";")
        } else {
            self.search(&format!(";{filter}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn make(captured: Rc<RefCell<String>>) -> ProviderListProvider {
        let c = captured.clone();
        ProviderListProvider::new(Rc::new(move |s: &str| {
            *c.borrow_mut() = s.to_string();
        }))
    }

    #[test]
    fn semicolon_lists_every_entry() {
        let captured = Rc::new(RefCell::new(String::new()));
        let p = make(captured);
        let items = p.search(";");
        assert_eq!(items.len(), ENTRIES.len());
    }

    #[test]
    fn does_not_handle_regular_search() {
        let captured = Rc::new(RefCell::new(String::new()));
        let p = make(captured);
        assert!(p.search("firefox").is_empty());
    }

    #[test]
    fn lives_in_help_category_not_search() {
        let captured = Rc::new(RefCell::new(String::new()));
        let p = make(captured);
        assert_eq!(p.category(), "Help");
    }

    #[test]
    fn activation_writes_example_to_search() {
        let captured = Rc::new(RefCell::new(String::new()));
        let p = make(captured.clone());
        let items = p.search(";");
        let google = items
            .iter()
            .find(|i| i.description.starts_with("g <query>"))
            .unwrap();
        (google.on_activate)();
        assert_eq!(*captured.borrow(), "g rust async");
    }

    #[test]
    fn activation_uses_first_concrete_example_for_alternatives() {
        let captured = Rc::new(RefCell::new(String::new()));
        let p = make(captured.clone());
        let items = p.search(";");
        let session = items
            .iter()
            .find(|i| i.name.starts_with("Session"))
            .unwrap();
        (session.on_activate)();
        assert_eq!(*captured.borrow(), "lock");

        let margo = items.iter().find(|i| i.name.starts_with("Margo")).unwrap();
        (margo.on_activate)();
        assert_eq!(*captured.borrow(), "wallpaper next");

        let settings = items
            .iter()
            .find(|i| i.name.starts_with("Settings"))
            .unwrap();
        (settings.on_activate)();
        assert_eq!(*captured.borrow(), "display");
    }

    #[test]
    fn activation_writes_system_and_connect_prefixes_to_search() {
        for (prefix, expected) in [
            ("audio", "audio"),
            ("bt", "bt"),
            ("player", "player"),
            ("ssh <host>", "ssh vhay"),
            ("tag [N]", "tag 3"),
            ("svc <unit>", "svc blocky"),
            ("timer <text>", "timer 10m tea"),
        ] {
            let captured = Rc::new(RefCell::new(String::new()));
            let p = make(captured.clone());
            let items = p.search(";");
            let row = items
                .iter()
                .find(|i| i.description.starts_with(prefix))
                .unwrap();
            (row.on_activate)();
            assert_eq!(*captured.borrow(), expected);
        }
    }

    #[test]
    fn filter_narrows_results() {
        let captured = Rc::new(RefCell::new(String::new()));
        let p = make(captured);
        let items = p.search(";emoji");
        assert!(
            items
                .iter()
                .all(|i| i.name.to_lowercase().contains("emoji"))
        );
    }

    #[test]
    fn claude_code_prefixes_are_listed() {
        let captured = Rc::new(RefCell::new(String::new()));
        let p = make(captured.clone());
        let items = p.search(";claude");
        for (prefix, expected) in [
            ("cc [query]", "cc margo"),
            ("ai <question>", "ai what does set -euo pipefail do"),
        ] {
            let row = items
                .iter()
                .find(|i| i.description.starts_with(prefix))
                .unwrap();
            (row.on_activate)();
            assert_eq!(*captured.borrow(), expected);
        }
    }
}
