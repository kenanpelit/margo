use std::hash::{Hash, Hasher};
use std::sync::{Arc, OnceLock};

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Clone, Debug)]
pub struct ClipboardEntry {
    pub id: u64,
    pub timestamp: OffsetDateTime,
    pub mime_type: String,
    /// The payload. Empty when [`Self::data_in_blob`] is set.
    pub data: Vec<u8>,
    /// The payload is not held in memory: it lives in the persisted,
    /// content-addressed blob for `content_hash` and is read back only
    /// when the entry is pasted (see `persist::read_blob`). Set for
    /// image / binary entries restored from disk, so the history keeps
    /// just their thumbnails resident.
    pub data_in_blob: bool,
    pub preview: EntryPreview,
    pub content_hash: u64,
    /// Pinned (favourite) entries are exempt from `max_entries`
    /// eviction and every auto-clear policy, and persist to disk
    /// regardless of the persist mode.
    pub pinned: bool,
    /// What the menu derives from the payload (category, search text,
    /// size), worked out on first use and kept: the payload never changes,
    /// and redoing it for the whole history on every menu open and search
    /// keystroke was the menu's main cost. Build entries with
    /// `facts: OnceLock::new()`.
    pub facts: OnceLock<EntryFacts>,
}

/// What [`ClipboardEntry::facts`] caches.
#[derive(Clone, Debug)]
pub struct EntryFacts {
    pub category: ClipCategory,
    /// Search target, folded ([`mshell_text::fold`]): the full text for text
    /// entries, the MIME type for the others.
    pub haystack: Arc<str>,
    /// Characters and lines of a text entry; 0 for the others.
    pub chars: usize,
    pub lines: usize,
}

/// Coarse content category used by the clipboard menu's type tabs +
/// per-row icon. Text copies are refined into URL / Colour / Code /
/// Email when they match (see [`detect_text_category`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipCategory {
    Text,
    Image,
    File,
    Url,
    Color,
    Code,
    Email,
}

/// Classify a *text* payload into a finer category. Order matters:
/// colour + url + email are specific shapes checked before the
/// catch-all code/text split.
pub fn detect_text_category(s: &str) -> ClipCategory {
    let t = s.trim();
    if t.is_empty() {
        return ClipCategory::Text;
    }
    if parse_color_hex(t).is_some() || parse_color_func(t).is_some() {
        return ClipCategory::Color;
    }
    let lower = t.to_ascii_lowercase();
    let single_line = !t.contains('\n');
    if single_line
        && (lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("www."))
        && !t.contains(' ')
    {
        return ClipCategory::Url;
    }
    if single_line && looks_like_email(t) {
        return ClipCategory::Email;
    }
    let codey = (t.contains('\n') && (t.contains('{') || t.contains(';') || t.contains("()")))
        || t.starts_with("$ ")
        || t.starts_with("#!/");
    if codey {
        return ClipCategory::Code;
    }
    ClipCategory::Text
}

/// `#rgb` / `#rrggbb` / `#rrggbbaa` → normalised lower-case `#…`.
fn parse_color_hex(t: &str) -> Option<String> {
    let hex = t.strip_prefix('#')?;
    if !matches!(hex.len(), 3 | 6 | 8) || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    Some(format!("#{}", hex.to_ascii_lowercase()))
}

/// `rgb(…)`, `rgba(…)`, `hsl(…)`, `hsla(…)`, lower-cased. The numbers are read
/// here, because the text goes into a style sheet: three of them and perhaps an
/// alpha, with nothing but digits, dots, signs, `%`, `deg` and separators.
fn parse_color_func(t: &str) -> Option<String> {
    let lower = t.to_ascii_lowercase();
    let (name, rest) = lower.split_once('(')?;
    if !matches!(name, "rgb" | "rgba" | "hsl" | "hsla") {
        return None;
    }
    let numbers: Vec<&str> = rest
        .strip_suffix(')')?
        .split([',', '/', ' '])
        .filter(|n| !n.is_empty())
        .collect();
    let is_number = |n: &&str| {
        let n = n.strip_suffix('%').or(n.strip_suffix("deg")).unwrap_or(n);
        n.bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'-'))
            && n.parse::<f32>().is_ok()
    };
    (matches!(numbers.len(), 3 | 4) && numbers.iter().all(is_number)).then_some(lower)
}

fn looks_like_email(t: &str) -> bool {
    let mut parts = t.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !t.contains(char::is_whitespace)
}

impl ClipboardEntry {
    pub fn content_hash(data: &[u8]) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        data.hash(&mut hasher);
        hasher.finish()
    }

    pub fn is_text(&self) -> bool {
        self.mime_type.starts_with("text/")
    }

    /// The colour of a colour copy as CSS takes it (`#rrggbb`, `rgb(…)`,
    /// `hsl(…)`), for the menu's swatch. `None` otherwise.
    pub fn css_color(&self) -> Option<String> {
        if !self.is_text() {
            return None;
        }
        let text = String::from_utf8_lossy(&self.data);
        parse_color_hex(text.trim()).or_else(|| parse_color_func(text.trim()))
    }

    /// The cached [`EntryFacts`], worked out on first call.
    pub fn facts(&self) -> &EntryFacts {
        self.facts.get_or_init(|| {
            let (chars, lines) = if self.is_text() {
                let text = String::from_utf8_lossy(&self.data);
                let text = text.trim();
                (text.chars().count(), text.lines().count().max(1))
            } else {
                (0, 0)
            };
            EntryFacts {
                category: self.category(),
                haystack: Arc::from(self.search_haystack()),
                chars,
                lines,
            }
        })
    }

    /// Coarse content category for the menu's type tabs + per-row icon.
    pub fn category(&self) -> ClipCategory {
        if self.mime_type.starts_with("text/") {
            detect_text_category(&String::from_utf8_lossy(&self.data))
        } else if self.mime_type.starts_with("image/") {
            ClipCategory::Image
        } else {
            ClipCategory::File
        }
    }

    /// Folded haystack for substring search. Text entries match
    /// on their *full* content (not the 200-char preview), so a query
    /// finds text that scrolled off the visible snippet. Image /
    /// binary entries match on their MIME type, so e.g. `png` still
    /// surfaces a copied image.
    pub fn search_haystack(&self) -> String {
        if self.is_text() {
            mshell_text::fold(&String::from_utf8_lossy(&self.data))
        } else {
            mshell_text::fold(&self.mime_type)
        }
    }

    /// Project to a lightweight [`EntryView`] for the menu's list model.
    /// Computes the category + search haystack once and clones only the
    /// (cheap, `Arc`-backed) preview — crucially **never** the raw
    /// `data` payload (up to 10 MB/entry). Building the model from views
    /// instead of [`crate::ClipboardHistory::entries`] is what keeps a
    /// menu open / search keystroke from copying the whole history.
    pub fn to_view(&self) -> EntryView {
        let facts = self.facts();
        EntryView {
            id: self.id,
            timestamp: self.timestamp,
            category: facts.category,
            pinned: self.pinned,
            preview: self.preview.clone(),
            haystack: facts.haystack.clone(),
            chars: facts.chars,
            lines: facts.lines,
        }
    }
}

/// Lightweight, displayable projection of a [`ClipboardEntry`] used as
/// the clipboard menu's per-row model data. Carries only what a row
/// renders — preview + metadata + a folded search haystack —
/// and deliberately **excludes** the entry's raw `data` bytes, so the
/// list model never holds the full clipboard payloads.
#[derive(Clone, Debug)]
pub struct EntryView {
    pub id: u64,
    pub timestamp: OffsetDateTime,
    pub category: ClipCategory,
    pub pinned: bool,
    pub preview: EntryPreview,
    /// Folded search target (full text for text entries, MIME
    /// for image/binary) so the live filter is a cheap substring test.
    /// Shared with the entry's cached [`EntryFacts`], so building a view
    /// copies no text.
    pub haystack: Arc<str>,
    /// Characters and lines of a text entry; 0 for the others.
    pub chars: usize,
    pub lines: usize,
}

#[derive(Clone, Debug)]
pub enum EntryPreview {
    Text(String),
    Image {
        /// `Arc` so cloning a preview (e.g. into a menu row model) is a
        /// refcount bump, not a copy of the whole thumbnail buffer.
        rgba: Arc<[u8]>,
        width: u32,
        height: u32,
    },
    Binary {
        mime_type: String,
        size: usize,
    },
    /// An image restored from disk whose thumbnail has not been decoded
    /// yet. Decoding every restored image at startup cost a full image
    /// decode per entry before the history was ever looked at; instead the
    /// clipboard menu asks [`crate::ClipboardHistory::resolve_preview`]
    /// for it when the row is first shown.
    ImagePending {
        mime_type: String,
    },
}

impl EntryPreview {
    pub const TEXT_PREVIEW_LEN: usize = 200;
    pub const THUMBNAIL_SIZE: u32 = 512;

    /// Build a preview from raw clipboard bytes. Shared by the live
    /// watcher and the on-disk loader so a restored entry renders
    /// identically to a freshly-copied one.
    pub fn build(mime_type: &str, data: &[u8]) -> EntryPreview {
        if mime_type.starts_with("text/") {
            let text = String::from_utf8_lossy(data);
            // Trim leading/trailing whitespace so a copied line with a
            // leading newline/indent doesn't render as a blank line
            // under the `#id`. Only the *preview* is trimmed — the
            // full `data` (what actually gets re-copied) is untouched.
            let truncated: String = text.trim().chars().take(Self::TEXT_PREVIEW_LEN).collect();
            EntryPreview::Text(truncated)
        } else if mime_type.starts_with("image/") {
            crate::thumbnail::generate_thumbnail(data).unwrap_or_else(|| EntryPreview::Binary {
                mime_type: mime_type.to_string(),
                size: data.len(),
            })
        } else {
            EntryPreview::Binary {
                mime_type: mime_type.to_string(),
                size: data.len(),
            }
        }
    }
}

/// On-disk form of a clipboard entry. The (potentially large) RGBA
/// `preview` is intentionally NOT serialized — it's regenerated
/// from `data` on load. Text payloads are stored inline; image /
/// binary payloads live in a content-addressed blob file and are
/// referenced here by `content_hash`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PersistedEntry {
    pub id: u64,
    /// Unix seconds.
    pub timestamp: i64,
    pub mime_type: String,
    pub content_hash: u64,
    pub pinned: bool,
    /// `Some` for text payloads (stored inline). `None` means the
    /// payload is in `blobs/<content_hash>.bin`.
    pub inline_text: Option<String>,
}

impl PersistedEntry {
    pub fn from_entry(e: &ClipboardEntry) -> Self {
        let inline_text = if e.is_text() {
            Some(String::from_utf8_lossy(&e.data).into_owned())
        } else {
            None
        };
        Self {
            id: e.id,
            timestamp: e.timestamp.unix_timestamp(),
            mime_type: e.mime_type.clone(),
            content_hash: e.content_hash,
            pinned: e.pinned,
            inline_text,
        }
    }
}

#[cfg(test)]
mod category_tests {
    use super::*;

    #[test]
    fn a_colour_function_is_read_before_it_is_used_as_css() {
        for ok in [
            "rgb(243, 139, 168)",
            "RGBA(0,0,0,.5)",
            "hsl(210deg 40% 98% / 0.8)",
            "rgb(1 2 3)",
        ] {
            assert_eq!(parse_color_func(ok), Some(ok.to_ascii_lowercase()), "{ok}");
        }
        for no in [
            "rgb(a, b, c)",
            "rgb(1, 2)",
            "rgb(1, 2, 3); } * { color: red",
            "rgb(1, 2, 3); x: y()",
            "calc(1 2 3)",
            "rgb(var(--x), 2, 3)",
        ] {
            assert_eq!(parse_color_func(no), None, "{no}");
        }
    }

    #[test]
    fn detects_hex_colour() {
        assert_eq!(detect_text_category("#ff8800"), ClipCategory::Color);
        assert_eq!(detect_text_category("#f80"), ClipCategory::Color);
        assert_eq!(
            detect_text_category("rgb(255, 136, 0)"),
            ClipCategory::Color
        );
    }

    #[test]
    fn detects_url() {
        assert_eq!(
            detect_text_category("https://example.com/x"),
            ClipCategory::Url
        );
        assert_eq!(detect_text_category("www.example.com"), ClipCategory::Url);
        // A sentence that mentions a url is NOT a url.
        assert_eq!(
            detect_text_category("see https://x.com please"),
            ClipCategory::Text
        );
    }

    #[test]
    fn detects_email() {
        assert_eq!(
            detect_text_category("kenan@example.com"),
            ClipCategory::Email
        );
        assert_eq!(detect_text_category("not@an@email"), ClipCategory::Text);
        assert_eq!(detect_text_category("plain text"), ClipCategory::Text);
    }

    #[test]
    fn detects_code() {
        assert_eq!(
            detect_text_category("fn main() {\n  let x = 1;\n}"),
            ClipCategory::Code
        );
        assert_eq!(detect_text_category("$ ls -la"), ClipCategory::Code);
    }

    #[test]
    fn plain_text_stays_text() {
        assert_eq!(
            detect_text_category("just a normal note"),
            ClipCategory::Text
        );
    }
}
