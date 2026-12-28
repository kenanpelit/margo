//! The launcher's words: the result count, the two keys worth a line of their
//! own, and what an empty list says.

/// The other keys are rows of the Help tab (`keys_provider`).
pub(super) const KEYS: &str = "Enter opens · Tab next tab";

/// The footer's result count ("1 result", "12 results").
pub(super) fn result_count_label(n: usize) -> String {
    if n == 1 {
        "1 result".to_string()
    } else {
        format!("{n} results")
    }
}

/// The empty state's headline: what was searched for, or that the
/// category has nothing to list yet.
pub(super) fn empty_title(filter: &str) -> String {
    let query = filter.trim();
    if query.is_empty() {
        "Nothing to show here yet".to_string()
    } else {
        format!("No matches for \u{201c}{query}\u{201d}")
    }
}

#[cfg(test)]
mod tests {
    use super::{empty_title, result_count_label};

    #[test]
    fn result_count_reads_naturally() {
        assert_eq!(result_count_label(0), "0 results");
        assert_eq!(result_count_label(1), "1 result");
        assert_eq!(result_count_label(12), "12 results");
    }

    #[test]
    fn empty_state_names_the_query() {
        assert_eq!(empty_title("  "), "Nothing to show here yet");
        assert_eq!(empty_title(" fire "), "No matches for \u{201c}fire\u{201d}");
    }
}
