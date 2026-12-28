//! The AI menu's prompt library: reusable prompts in categories, kept in
//! `$XDG_DATA_HOME/mshell/prompts.json` (one process-wide [`DocStore`]).
//!
//! Pure: drafts, validation, search/filter, ordering, pin/use bookkeeping
//! and the `wtype` argv for "paste into the focused window". The GTK side
//! is `prompts_tab.rs`.

use mshell_config::doc_store::DocStore;
use mshell_config::schema::config::PromptPasteKeys;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock};

/// Category given to a prompt saved without one.
pub(crate) const DEFAULT_CATEGORY: &str = "General";
/// Longest title / category kept (characters).
pub(crate) const MAX_TITLE: usize = 120;
pub(crate) const MAX_CATEGORY: usize = 60;
/// Longest prompt text kept (bytes; prompts are paragraphs, not files).
pub(crate) const MAX_TEXT: usize = 64 * 1024;

fn is_false(v: &bool) -> bool {
    !*v
}

fn is_zero(v: &u64) -> bool {
    *v == 0
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Prompt {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub category: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub pinned: bool,
    /// Unix seconds of the last Send/Insert/Copy/Paste (0 = never).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub last_used: u64,
}

/// The whole `prompts.json` document. A missing file starts with a few
/// starter prompts; once saved, an emptied library stays empty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PromptDoc {
    #[serde(default)]
    pub prompts: Vec<Prompt>,
}

fn starter(id: &str, category: &str, title: &str, text: &str) -> Prompt {
    Prompt {
        id: id.to_string(),
        title: title.to_string(),
        category: category.to_string(),
        text: text.to_string(),
        pinned: false,
        last_used: 0,
    }
}

impl Default for PromptDoc {
    fn default() -> Self {
        Self {
            prompts: vec![
                starter(
                    "starter-proofread",
                    "Writing",
                    "Proofread",
                    "Proofread the following text. Fix spelling, grammar and punctuation, keep my wording and tone, and list what you changed:\n\n",
                ),
                starter(
                    "starter-shorter",
                    "Writing",
                    "Make it shorter",
                    "Rewrite the following to be about half as long without losing any facts:\n\n",
                ),
                starter(
                    "starter-review",
                    "Coding",
                    "Review this code",
                    "Review this code for bugs, edge cases and readability. Point to exact lines and suggest concrete fixes:\n\n",
                ),
                starter(
                    "starter-explain",
                    "Coding",
                    "Explain this error",
                    "Explain what this error means, the most likely cause, and how to fix it:\n\n",
                ),
                starter(
                    "starter-summary",
                    "Summarize",
                    "TL;DR",
                    "Summarize the following in five bullet points, most important first:\n\n",
                ),
                starter(
                    "starter-translate",
                    "Translate",
                    "Translate to English",
                    "Translate the following into natural English. Keep formatting and names:\n\n",
                ),
            ],
        }
    }
}

pub(crate) fn prompts_path() -> PathBuf {
    margo_fs::xdg::data_home()
        .join("mshell")
        .join("prompts.json")
}

/// The one prompt library every monitor's AI menu shares.
pub(crate) fn prompt_store() -> &'static Arc<DocStore<PromptDoc>> {
    static STORE: LazyLock<Arc<DocStore<PromptDoc>>> =
        LazyLock::new(|| DocStore::new("Prompt library", prompts_path()));
    &STORE
}

/// A prompt being added (`id: None`) or edited.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Draft {
    pub id: Option<String>,
    pub title: String,
    pub category: String,
    pub text: String,
}

fn clip_chars(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

/// Trimmed, single-line, length-capped category ([`DEFAULT_CATEGORY`]
/// when blank).
pub(crate) fn normalize_category(raw: &str) -> String {
    let one_line = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.is_empty() {
        DEFAULT_CATEGORY.to_string()
    } else {
        clip_chars(&one_line, MAX_CATEGORY)
    }
}

/// Check a draft; the error is shown under the editor.
pub(crate) fn validate(d: &Draft) -> Result<(), &'static str> {
    if d.title.trim().is_empty() {
        return Err("Give the prompt a title.");
    }
    if d.text.trim().is_empty() {
        return Err("The prompt text is empty.");
    }
    if d.text.len() > MAX_TEXT {
        return Err("The prompt text is too long (64 KiB at most).");
    }
    Ok(())
}

static ID_SEQ: AtomicU64 = AtomicU64::new(0);

fn new_id(now_ms: u128) -> String {
    format!("p-{now_ms}-{}", ID_SEQ.fetch_add(1, Ordering::Relaxed))
}

/// Add or update a prompt from a valid draft; returns its id. Editing an
/// id that no longer exists (deleted on another monitor) adds it anew.
pub(crate) fn upsert(doc: &mut PromptDoc, d: &Draft, now_ms: u128) -> Result<String, &'static str> {
    validate(d)?;
    let title = clip_chars(
        &d.title.split_whitespace().collect::<Vec<_>>().join(" "),
        MAX_TITLE,
    );
    let category = normalize_category(&d.category);
    if let Some(id) = &d.id
        && let Some(p) = doc.prompts.iter_mut().find(|p| &p.id == id)
    {
        p.title = title;
        p.category = category;
        p.text = d.text.clone();
        return Ok(id.clone());
    }
    let mut id = new_id(now_ms);
    while doc.prompts.iter().any(|p| p.id == id) {
        id = new_id(now_ms);
    }
    doc.prompts.push(Prompt {
        id: id.clone(),
        title,
        category,
        text: d.text.clone(),
        pinned: false,
        last_used: 0,
    });
    Ok(id)
}

pub(crate) fn delete(doc: &mut PromptDoc, id: &str) {
    doc.prompts.retain(|p| p.id != id);
}

pub(crate) fn toggle_pin(doc: &mut PromptDoc, id: &str) {
    if let Some(p) = doc.prompts.iter_mut().find(|p| p.id == id) {
        p.pinned = !p.pinned;
    }
}

pub(crate) fn mark_used(doc: &mut PromptDoc, id: &str, now_secs: u64) {
    if let Some(p) = doc.prompts.iter_mut().find(|p| p.id == id) {
        p.last_used = now_secs;
    }
}

/// The draft for editing an existing prompt.
pub(crate) fn draft_of(p: &Prompt) -> Draft {
    Draft {
        id: Some(p.id.clone()),
        title: p.title.clone(),
        category: p.category.clone(),
        text: p.text.clone(),
    }
}

fn category_of(p: &Prompt) -> String {
    normalize_category(&p.category)
}

/// Every category in use, case-insensitively unique and sorted.
pub(crate) fn categories(doc: &PromptDoc) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in &doc.prompts {
        let c = category_of(p);
        if !out.iter().any(|o| o.eq_ignore_ascii_case(&c)) {
            out.push(c);
        }
    }
    out.sort_by_key(|c| c.to_lowercase());
    out
}

/// Prompts matching every whitespace-separated term of `query` (in title,
/// category or text, case-insensitive) and, when given, `category`.
/// Pinned first, then by category, then title.
pub(crate) fn filter<'a>(
    doc: &'a PromptDoc,
    query: &str,
    category: Option<&str>,
) -> Vec<&'a Prompt> {
    let terms: Vec<String> = query.split_whitespace().map(mshell_text::fold).collect();
    let mut out: Vec<&Prompt> = doc
        .prompts
        .iter()
        .filter(|p| category.is_none_or(|c| category_of(p).eq_ignore_ascii_case(c)))
        .filter(|p| {
            if terms.is_empty() {
                return true;
            }
            let hay = mshell_text::fold(&format!("{}\n{}\n{}", p.title, p.category, p.text));
            terms.iter().all(|t| hay.contains(t))
        })
        .collect();
    out.sort_by(|a, b| {
        b.pinned
            .cmp(&a.pinned)
            .then_with(|| {
                category_of(a)
                    .to_lowercase()
                    .cmp(&category_of(b).to_lowercase())
            })
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    out
}

/// One-line preview of a prompt's text for its row.
pub(crate) fn preview(text: &str, max_chars: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() > max_chars {
        let mut s: String = flat.chars().take(max_chars.saturating_sub(1)).collect();
        s.push('…');
        s
    } else {
        flat
    }
}

/// `wtype` arguments that paste (or type) into the focused window. `Type`
/// reads the text from stdin (`-`), never from argv.
pub(crate) fn wtype_args(keys: PromptPasteKeys) -> Vec<&'static str> {
    match keys {
        PromptPasteKeys::CtrlV => vec!["-M", "ctrl", "-k", "v", "-m", "ctrl"],
        PromptPasteKeys::CtrlShiftV => vec![
            "-M", "ctrl", "-M", "shift", "-k", "v", "-m", "shift", "-m", "ctrl",
        ],
        PromptPasteKeys::ShiftInsert => vec!["-M", "shift", "-k", "Insert", "-m", "shift"],
        PromptPasteKeys::TypeText => vec!["-"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(title: &str, category: &str, text: &str) -> Draft {
        Draft {
            id: None,
            title: title.into(),
            category: category.into(),
            text: text.into(),
        }
    }

    fn empty() -> PromptDoc {
        PromptDoc {
            prompts: Vec::new(),
        }
    }

    #[test]
    fn a_missing_file_starts_with_starter_categories() {
        let doc = PromptDoc::default();
        assert_eq!(
            categories(&doc),
            vec!["Coding", "Summarize", "Translate", "Writing"]
        );
        // An emptied, saved library stays empty.
        let saved: PromptDoc = serde_json::from_str(r#"{"prompts":[]}"#).unwrap();
        assert!(saved.prompts.is_empty());
        // Older/partial records parse.
        let doc: PromptDoc =
            serde_json::from_str(r#"{"prompts":[{"id":"a","title":"T","text":"x"}]}"#).unwrap();
        assert_eq!(doc.prompts[0].category, "");
        assert_eq!(categories(&doc), vec![DEFAULT_CATEGORY]);
    }

    #[test]
    fn validation_rejects_blank_and_huge_prompts() {
        assert!(validate(&draft(" ", "", "x")).is_err());
        assert!(validate(&draft("T", "", " \n")).is_err());
        assert!(validate(&draft("T", "", &"a".repeat(MAX_TEXT + 1))).is_err());
        assert!(validate(&draft("T", "", "x")).is_ok());
    }

    #[test]
    fn upsert_adds_then_edits_and_normalizes() {
        let mut doc = empty();
        let id = upsert(&mut doc, &draft("  My   prompt ", "  ", "Do it"), 5).unwrap();
        assert_eq!(doc.prompts[0].title, "My prompt");
        assert_eq!(doc.prompts[0].category, DEFAULT_CATEGORY);
        let mut d = draft_of(&doc.prompts[0]);
        d.category = "Work\nstuff".into();
        d.text = "Done".into();
        assert_eq!(upsert(&mut doc, &d, 6).unwrap(), id);
        assert_eq!(doc.prompts.len(), 1);
        assert_eq!(doc.prompts[0].category, "Work stuff");
        assert_eq!(doc.prompts[0].text, "Done");
        // Two adds in the same millisecond still get distinct ids.
        let a = upsert(&mut doc, &draft("A", "", "a"), 7).unwrap();
        let b = upsert(&mut doc, &draft("B", "", "b"), 7).unwrap();
        assert_ne!(a, b);
        // Editing a prompt deleted elsewhere re-adds it.
        let mut gone = draft("C", "", "c");
        gone.id = Some("nope".into());
        upsert(&mut doc, &gone, 8).unwrap();
        assert_eq!(doc.prompts.len(), 4);
        assert!(upsert(&mut doc, &draft("", "", "c"), 9).is_err());
    }

    #[test]
    fn delete_pin_and_use() {
        let mut doc = PromptDoc::default();
        let n = doc.prompts.len();
        toggle_pin(&mut doc, "starter-summary");
        mark_used(&mut doc, "starter-summary", 42);
        let p = doc
            .prompts
            .iter()
            .find(|p| p.id == "starter-summary")
            .unwrap();
        assert!(p.pinned);
        assert_eq!(p.last_used, 42);
        delete(&mut doc, "starter-summary");
        delete(&mut doc, "missing");
        assert_eq!(doc.prompts.len(), n - 1);
    }

    #[test]
    fn filter_matches_all_terms_and_orders_pinned_first() {
        let mut doc = PromptDoc::default();
        let titles = |v: Vec<&Prompt>| v.iter().map(|p| p.title.clone()).collect::<Vec<_>>();
        assert_eq!(
            titles(filter(&doc, "CODE review", None)),
            vec!["Review this code"]
        );
        assert_eq!(
            titles(filter(&doc, "", Some("writing"))),
            vec!["Make it shorter", "Proofread"]
        );
        assert!(filter(&doc, "zzz", None).is_empty());
        toggle_pin(&mut doc, "starter-translate");
        let all = titles(filter(&doc, "", None));
        assert_eq!(all[0], "Translate to English");
        assert_eq!(all[1], "Explain this error"); // Coding, then by title
        // The search also looks inside the text.
        assert_eq!(titles(filter(&doc, "bullet", None)), vec!["TL;DR"]);
    }

    #[test]
    fn preview_is_one_line_and_capped() {
        assert_eq!(preview("a\n\n  b", 10), "a b");
        assert_eq!(preview("abcdefghij", 5), "abcd…");
    }

    #[test]
    fn paste_argv_is_fixed_and_never_carries_the_text() {
        assert_eq!(
            wtype_args(PromptPasteKeys::CtrlV),
            ["-M", "ctrl", "-k", "v", "-m", "ctrl"]
        );
        assert_eq!(wtype_args(PromptPasteKeys::TypeText), ["-"]);
        assert!(wtype_args(PromptPasteKeys::CtrlShiftV).contains(&"shift"));
        assert!(wtype_args(PromptPasteKeys::ShiftInsert).contains(&"Insert"));
    }
}
