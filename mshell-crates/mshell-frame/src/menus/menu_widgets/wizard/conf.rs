//! The wizard's share of the compositor's `config.conf`: what is in force when
//! it opens, and the lines to write for what was changed. A choice nobody
//! touched is never written, so a walk to the end leaves the file as it was.

use std::path::PathBuf;

/// The compositor settings the wizard shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Compositor {
    pub layout: String,
    pub variant: String,
    pub options: String,
    pub tap_to_click: bool,
    pub natural_scroll: bool,
    pub disable_while_typing: bool,
    pub twilight: bool,
}

impl Compositor {
    /// What the running compositor goes by: the file, what it sources, and the
    /// built-in defaults for the rest.
    pub(crate) fn read() -> Self {
        Self::from_config(
            &margo_config::parse_config_with_defaults(Some(&path())).unwrap_or_default(),
        )
    }

    fn from_config(c: &margo_config::Config) -> Self {
        Self {
            layout: c.xkb_rules.layout.trim().to_string(),
            variant: c.xkb_rules.variant.trim().to_string(),
            options: c.xkb_rules.options.trim().to_string(),
            tap_to_click: c.tap_to_click,
            natural_scroll: c.trackpad_natural_scrolling,
            disable_while_typing: c.disable_while_typing,
            twilight: c.twilight,
        }
    }

    /// The `key = value` pairs that lead from `self` to `new`.
    pub(crate) fn changes(&self, new: &Self) -> Vec<(&'static str, String)> {
        let bit = |on: bool| if on { "1" } else { "0" }.to_string();
        let texts = [
            ("xkb_rules_layout", &self.layout, &new.layout),
            ("xkb_rules_variant", &self.variant, &new.variant),
            ("xkb_rules_options", &self.options, &new.options),
        ];
        let switches = [
            ("tap_to_click", self.tap_to_click, new.tap_to_click),
            (
                "trackpad_natural_scrolling",
                self.natural_scroll,
                new.natural_scroll,
            ),
            (
                "disable_while_typing",
                self.disable_while_typing,
                new.disable_while_typing,
            ),
            ("twilight", self.twilight, new.twilight),
        ];
        texts
            .into_iter()
            .filter(|(_, old, new)| old != new)
            .map(|(key, _, new)| (key, new.clone()))
            .chain(
                switches
                    .into_iter()
                    .filter(|(_, old, new)| old != new)
                    .map(|(key, _, new)| (key, bit(new))),
            )
            .collect()
    }
}

fn path() -> PathBuf {
    margo_fs::xdg::config_home()
        .join("margo")
        .join("config.conf")
}

/// Write `updates` into `config.conf`. The file is often a link into a dotfiles
/// repo, so it is written through and not replaced.
pub(crate) fn write(updates: &[(&'static str, String)]) -> std::io::Result<()> {
    if updates.is_empty() {
        return Ok(());
    }
    let path = path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let body = match std::fs::read_to_string(&path) {
        Ok(body) => body,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        // A file that is there but can't be read is not one to write over.
        Err(e) => return Err(e),
    };
    std::fs::write(&path, patch(&body, updates))
}

/// `body` with every live line of a key in `updates` set to its new value and
/// the missing keys added at the end. Comments stay, also those behind a value.
fn patch(body: &str, updates: &[(&str, String)]) -> String {
    let mut seen = vec![false; updates.len()];
    let mut out = String::with_capacity(body.len() + 128);
    for line in body.lines() {
        let hit = updates.iter().position(|(key, _)| {
            line.trim_start()
                .strip_prefix(key)
                .is_some_and(|rest| rest.trim_start().starts_with('='))
        });
        match hit {
            Some(i) => {
                seen[i] = true;
                let (key, value) = &updates[i];
                out.push_str(format!("{key} = {value}").trim_end());
                if let Some(at) = line.find(" #") {
                    out.push_str("  ");
                    out.push_str(line[at..].trim_start());
                }
            }
            None => out.push_str(line),
        }
        out.push('\n');
    }
    for ((key, value), _) in updates.iter().zip(&seen).filter(|(_, seen)| !**seen) {
        out.push_str(format!("{key} = {value}").trim_end());
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONF: &str = "# mine\nxkb_rules_layout = tr\nxkb_rules_variant = f\n\
                        xkb_rules_options = ctrl:nocaps   # CapsLock is Ctrl\n\
                        # tap_to_click = 0\ntwilight = 1\n";

    fn parsed(body: &str) -> Compositor {
        let dir = tempfile::tempdir().expect("a directory");
        let file = dir.path().join("config.conf");
        std::fs::write(&file, body).expect("the file");
        Compositor::from_config(
            &margo_config::parse_config_with_defaults(Some(&file)).expect("it parses"),
        )
    }

    /// The fault this module is there for: a Turkish F keyboard came out of an
    /// untouched wizard as a US one.
    #[test]
    fn an_untouched_wizard_writes_nothing() {
        let now = parsed(CONF);
        assert_eq!(
            (now.layout.as_str(), now.variant.as_str()),
            ("tr", "f"),
            "read, not guessed"
        );
        assert_eq!(now.options, "ctrl:nocaps");
        assert!(now.twilight);
        assert!(now.changes(&now.clone()).is_empty());
    }

    #[test]
    fn only_the_changed_lines_differ() {
        let now = parsed(CONF);
        let new = Compositor {
            options: "caps:escape".into(),
            twilight: false,
            ..now.clone()
        };
        let body = patch(CONF, &now.changes(&new));
        assert_eq!(
            body,
            "# mine\nxkb_rules_layout = tr\nxkb_rules_variant = f\n\
             xkb_rules_options = caps:escape  # CapsLock is Ctrl\n\
             # tap_to_click = 0\ntwilight = 0\n"
        );
        assert_eq!(parsed(&body), new);
    }

    /// Emptied, not dropped: a sourced file may set the variant as well.
    #[test]
    fn a_cleared_variant_and_a_missing_key_read_back() {
        let now = parsed(CONF);
        let new = Compositor {
            layout: "de".into(),
            variant: String::new(),
            tap_to_click: !now.tap_to_click,
            ..now.clone()
        };
        let body = patch(CONF, &now.changes(&new));
        assert!(body.contains("xkb_rules_variant =\n"), "{body}");
        assert_eq!(parsed(&body), new);
    }
}
