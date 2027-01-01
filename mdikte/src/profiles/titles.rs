//! Which site a browser tab is on, from nothing but its title.

use super::program_key;
use crate::text::{fold, head, is_alnum, regex, squeeze, word_set};
use std::collections::HashSet;
use std::sync::LazyLock;

/// Browsers by every name they can arrive under.
static BROWSERS: LazyLock<HashSet<&str>> =
    LazyLock::new(|| word_set(include_str!("../../words/browsers.txt")));
/// The words a browser's own name is made of. A part of a title made only of
/// these ("Mozilla Firefox", "Zen Browser") is the browser, not the site.
static BROWSER_WORDS: LazyLock<HashSet<&str>> =
    LazyLock::new(|| word_set(include_str!("../../words/browser-words.txt")));
/// Public suffixes of two parts, so that news.bbc.co.uk is "bbc", not "co".
static TWO_PART_SUFFIXES: LazyLock<HashSet<&str>> =
    LazyLock::new(|| word_set(include_str!("../../words/two-part-suffixes.txt")));

/// What a tab with no site in it is called.
const BLANK: &[&str] = &[
    "new tab",
    "yeni sekme",
    "about:blank",
    "about:newtab",
    "about:home",
    "new private tab",
    "start page",
    "untitled",
    "adsız",
    "private browsing",
    "yeni gizli sekme",
];
/// Parts of a title that say where in a site one is, not which site: when the
/// last part is one of these and the first a name, the site came first ("Gmail
/// - Inbox (3) - Opera").
const GENERIC: &[&str] = &[
    "inbox",
    "home",
    "chat",
    "chats",
    "messages",
    "general",
    "dashboard",
    "settings",
    "search",
    "notifications",
    "feed",
    "timeline",
    "explore",
    "gelen kutusu",
    "ana sayfa",
    "sohbetler",
    "mesajlar",
    "bildirimler",
    "ayarlar",
];

/// Whether the program in front is a browser whose title names the site.
pub fn is_browser(program: &str) -> bool {
    let key = program_key(program);
    let parts: Vec<&str> = key.split('.').collect();
    BROWSERS.contains(key.as_str())
        || (parts.len() >= 3
            && parts.iter().all(|p| !p.is_empty())
            && parts.last().is_some_and(|last| BROWSERS.contains(last)))
}

/// Whether `keyword` stands in `title` as whole words, without regard to case:
/// "Mail" is in "Inbox - Mail" and not in "Gmail".
pub fn site_in(keyword: &str, title: &str) -> bool {
    let (keyword, title) = (fold(keyword), fold(title));
    let keyword = keyword.trim();
    let is_word = |c: char| c == '_' || is_alnum(c);
    !keyword.is_empty()
        && title.match_indices(keyword).any(|(at, found)| {
            !title[..at].ends_with(is_word) && !title[at + found.len()..].starts_with(is_word)
        })
}

fn is_browser_part(part: &str) -> bool {
    let folded = fold(part);
    let mut words = folded
        .split(|c: char| !(c == '_' || is_alnum(c)))
        .filter(|w| !w.is_empty())
        .peekable();
    words.peek().is_some() && words.all(|w| BROWSER_WORDS.contains(w))
}

/// What a browser profile is called, in the part before the browser's own name
/// ("WhatsApp — Original profile — Zen Browser").
fn is_browser_profile(part: &str) -> bool {
    let name = regex!(
        r"^(?:personal|work|school|guest|default|kişisel|iş|okul|misafir|varsayilan|original profile|default profile|default-release|default-esr|orijinal profil|varsayilan profil|(?:profile|profil) \d+)$"
    );
    part.contains('@') || name.is_some_and(|re| re.is_match(fold(part).trim()))
}

#[derive(Default)]
struct Title {
    parts: Vec<String>,
    /// Microsoft Edge wrote it.
    edge: bool,
    /// A browser profile's name was taken off.
    profiled: bool,
}

/// The parts of a title that belong to the page. The browser's own name goes,
/// but never the only part left ("Google - Google Chrome" keeps Google).
fn parse(title: &str) -> Title {
    // Edge writes its name with a zero-width space in it.
    let title = title.replace('\u{200b}', "");
    let separator = regex!(r"\s+(?:\u{2014}|\u{2013}|-|\||\u{b7})\s+");
    let mut parts: Vec<String> = match separator {
        Some(re) => re.split(&title).map(|p| p.trim().to_string()).collect(),
        None => vec![title.trim().to_string()],
    };
    parts.retain(|p| !p.is_empty());
    if let [only] = parts.as_slice()
        && is_browser_part(only)
    {
        return Title::default();
    }
    let edge = parts.last().is_some_and(|last| {
        matches!(
            fold(last).replace(' ', "").as_str(),
            "microsoftedge" | "microsoftedgebeta" | "microsoftedgedev" | "microsoftedgecanary"
        )
    });
    let mut named = false;
    while parts.len() > 1 && parts.last().is_some_and(|last| is_browser_part(last)) {
        parts.pop();
        named = true;
    }
    let profiled =
        named && parts.len() > 1 && parts.last().is_some_and(|last| is_browser_profile(last));
    if profiled {
        parts.pop();
    }
    let counter = regex!(r"[(\[]\d+\+?[)\]]");
    let more_pages = regex!(r"(?i)\s+(?:and \d+ more pages?|ve \d+ sayfa daha)$");
    for part in &mut parts {
        if let (Some(counter), Some(more)) = (counter, more_pages) {
            *part = squeeze(&more.replace(&counter.replace_all(part, " "), ""));
        }
    }
    parts.retain(|p| !p.is_empty());
    if let [only] = parts.as_slice()
        && BLANK.contains(&fold(only).as_str())
    {
        parts.clear();
    }
    Title {
        parts,
        edge,
        profiled,
    }
}

/// Which part names the site: the last, unless the first is a single name and
/// the last only says where in the site one is.
fn site_part(parts: &[String]) -> Option<&String> {
    let (first, last) = (parts.first()?, parts.last()?);
    let site_first = parts.len() > 1
        && first.split_whitespace().count() == 1
        && first.starts_with(char::is_uppercase)
        && GENERIC.contains(&fold(last).as_str());
    Some(if site_first { first } else { last })
}

/// The parts of a title a site keyword is looked for in, best first. Never the
/// whole title, nor the parts in between: a page whose own text names another
/// site ("Why I left Gmail - Medium") belongs to the site it is on.
pub fn site_segments(title: &str) -> Vec<String> {
    let title = parse(title);
    let parts = &title.parts;
    let (Some(site), Some(last)) = (site_part(parts), parts.last()) else {
        return Vec::new();
    };
    let mut out = vec![site.clone(), last.clone()];
    if parts.len() > 1 {
        if GENERIC.contains(&fold(last).as_str()) {
            out.push(parts[0].clone());
        }
        // Edge puts a profile's name last under any name the user gave it, so
        // one that was not recognised may be the last part.
        if title.edge && !title.profiled {
            out.push(parts[parts.len() - 2].clone());
        }
    }
    let mut seen = HashSet::new();
    out.retain(|part| seen.insert(part.clone()));
    out
}

/// A keyword for the site a tab belongs to, for the user to check: a domain is
/// turned into its name, a long part cut to its last word.
pub fn propose_site(title: &str) -> String {
    let title = parse(title);
    let Some(site) = site_part(&title.parts) else {
        return String::new();
    };
    if regex!(r"^[\w-]+(?:\.[\w-]+)+$").is_some_and(|re| re.is_match(site)) {
        let lower = site.to_lowercase();
        let labels: Vec<&str> = lower.split('.').collect();
        let suffix = labels[labels.len() - 2..].join(".");
        let two_part = labels.len() >= 3 && TWO_PART_SUFFIXES.contains(suffix.as_str());
        return labels[labels.len() - if two_part { 3 } else { 2 }].to_string();
    }
    let words: Vec<&str> = site.split_whitespace().collect();
    let site = match words.as_slice() {
        [.., last] if words.len() > 3 => last,
        _ => site.as_str(),
    };
    head(site, 60).to_string()
}
