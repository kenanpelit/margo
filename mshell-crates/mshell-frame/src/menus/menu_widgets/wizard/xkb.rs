//! The keyboard layouts this machine knows, read from the list that comes with
//! xkeyboard-config, so the wizard can offer every layout and name its variants.

use std::path::PathBuf;

/// A layout and its variants, each as xkb's code and the name to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Layout {
    pub code: String,
    pub name: String,
    pub variants: Vec<(String, String)>,
}

/// Offered when the list is missing, so the page is never without a choice.
const FALLBACK: &str = "! layout\n  us English (US)\n  gb English (UK)\n  tr Turkish\n  de German\n  \
                        fr French\n  es Spanish\n  it Italian\n  ru Russian\n  ua Ukrainian\n  \
                        ara Arabic\n! variant\n  f tr: Turkish (F)\n  dvorak us: English (Dvorak)\n";

/// Every layout installed here, by name.
pub(crate) fn installed() -> Vec<Layout> {
    let root = std::env::var_os("XKB_CONFIG_ROOT")
        .map_or_else(|| PathBuf::from("/usr/share/X11/xkb"), PathBuf::from);
    ["evdev.lst", "base.lst"]
        .iter()
        .filter_map(|f| std::fs::read_to_string(root.join("rules").join(f)).ok())
        .map(|list| parse(&list))
        .find(|layouts| !layouts.is_empty())
        .unwrap_or_else(|| parse(FALLBACK))
}

/// Read the `! layout` and `! variant` parts of a rules list. A variant line
/// names its layout before the colon: `f   tr: Turkish (F)`.
pub(crate) fn parse(list: &str) -> Vec<Layout> {
    let mut layouts: Vec<Layout> = Vec::new();
    let mut part = "";
    for line in list.lines() {
        if let Some(name) = line.strip_prefix('!') {
            part = name.trim();
            continue;
        }
        let Some((code, name)) = line.trim().split_once(char::is_whitespace) else {
            continue;
        };
        let name = name.trim();
        match part {
            // A slot for a file of one's own, empty on nearly every machine.
            "layout" if code == "custom" => {}
            "layout" => layouts.push(Layout {
                code: code.to_string(),
                name: name.to_string(),
                variants: Vec::new(),
            }),
            "variant" => {
                if let Some((of, name)) = name.split_once(':')
                    && let Some(layout) = layouts.iter_mut().find(|l| l.code == of.trim())
                {
                    layout
                        .variants
                        .push((code.to_string(), name.trim().to_string()));
                }
            }
            _ => {}
        }
    }
    layouts.sort_by_key(|l| l.name.to_lowercase());
    layouts
}

/// The layout a locale such as `tr_TR.UTF-8` suggests, by its country.
pub(crate) fn of_locale(layouts: &[Layout], locale: &str) -> Option<String> {
    let country = locale.split('_').nth(1)?.split(['.', '@']).next()?;
    let code = country.to_lowercase();
    layouts.iter().any(|l| l.code == code).then_some(code)
}

/// What a `layout` / `variant` pair of the config is called. Both may hold
/// several, matched by position (`us,tr` with `,f`). A code that is not in the
/// list stands for itself.
pub(crate) fn describe(layouts: &[Layout], layout: &str, variant: &str) -> String {
    let variants: Vec<&str> = variant.split(',').map(str::trim).collect();
    layout
        .split(',')
        .map(str::trim)
        .enumerate()
        .map(|(i, code)| {
            let variant = variants.get(i).copied().unwrap_or("");
            let known = layouts.iter().find(|l| l.code == code);
            let named = known.and_then(|l| l.variants.iter().find(|(c, _)| c == variant));
            match (known, named) {
                (_, Some((_, name))) => name.clone(),
                (Some(l), None) if variant.is_empty() => l.name.clone(),
                (Some(l), None) => format!("{} ({variant})", l.name),
                (None, _) if variant.is_empty() => code.to_string(),
                (None, _) => format!("{code} ({variant})"),
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = "! model\n  pc105           Generic 105-key PC\n\n! layout\n  \
                        us              English (US)\n  tr              Turkish\n  \
                        al              Albanian\n  \
                        custom          A user-defined custom Layout\n\n! variant\n  \
                        f               tr: Turkish (F)\n  \
                        intl            tr: Turkish (intl., with dead keys)\n  \
                        tr              de: Turkish (Germany)\n\n! option\n  \
                        ctrl:nocaps     Caps Lock as Ctrl\n";

    #[test]
    fn layouts_come_by_name_with_their_own_variants() {
        let layouts = parse(LIST);
        let codes: Vec<&str> = layouts.iter().map(|l| l.code.as_str()).collect();
        assert_eq!(codes, ["al", "us", "tr"]);
        assert_eq!(
            layouts[2].variants,
            [
                ("f".to_string(), "Turkish (F)".to_string()),
                (
                    "intl".to_string(),
                    "Turkish (intl., with dead keys)".to_string()
                ),
            ]
        );
        assert!(layouts[1].variants.is_empty());
    }

    #[test]
    fn a_pair_is_named_like_the_list_names_it() {
        let layouts = parse(LIST);
        assert_eq!(describe(&layouts, "tr", "f"), "Turkish (F)");
        assert_eq!(describe(&layouts, "tr", ""), "Turkish");
        assert_eq!(
            describe(&layouts, "us,tr", ",f"),
            "English (US), Turkish (F)"
        );
        assert_eq!(describe(&layouts, "tr", "mine"), "Turkish (mine)");
        assert_eq!(describe(&layouts, "xx", ""), "xx");
    }

    #[test]
    fn a_locale_suggests_the_layout_of_its_country() {
        let layouts = parse(LIST);
        assert_eq!(of_locale(&layouts, "tr_TR.UTF-8").as_deref(), Some("tr"));
        assert_eq!(of_locale(&layouts, "en_US.UTF-8").as_deref(), Some("us"));
        assert_eq!(of_locale(&layouts, "ja_JP.UTF-8"), None);
        assert_eq!(of_locale(&layouts, "C"), None);
    }

    #[test]
    fn the_fallback_is_a_list_too() {
        let layouts = parse(FALLBACK);
        assert_eq!(layouts.len(), 10);
        assert_eq!(describe(&layouts, "tr", "f"), "Turkish (F)");
    }
}
