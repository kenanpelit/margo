//! A request that failed: what it means in one sentence, and how the conversation
//! goes on without it.

use crate::{Message, Role};

/// Starts a failed reply in the conversation (and in its saved copy).
pub const MARK: &str = "⚠ ";

/// Longest sentence of the service that is shown as it is.
const MAX: usize = 140;

/// Whether `message` is the note of a failed request, not a reply.
pub fn is_failure(message: &Message) -> bool {
    message.role == Role::Assistant && message.text.starts_with(MARK)
}

/// The conversation as the model may see it: without failed replies and the
/// questions that got none. They used to be sent along as the model's own words.
pub fn without_failures(messages: &[Message]) -> Vec<Message> {
    let mut out: Vec<Message> = Vec::with_capacity(messages.len());
    for message in messages {
        if is_failure(message) {
            if out.last().is_some_and(|m| m.role == Role::User) {
                out.pop();
            }
        } else if message.role == Role::User || !message.text.is_empty() {
            out.push(message.clone());
        }
    }
    out
}

/// What the service said, in one sentence somebody can act on.
pub fn summary(message: &str) -> String {
    let message = message.trim().trim_start_matches(MARK).trim();
    let lower = message.to_lowercase();
    let says = |words: &[&str]| words.iter().any(|w| lower.contains(w));
    if says(&["quota", "rate limit", "rate_limit", "too many requests"]) {
        if lower.contains("limit: 0") {
            return "Your plan has no quota for this model.".into();
        }
        return match retry_after(&lower) {
            Some(seconds) => format!("The quota is used up. Try again in {seconds} s."),
            None => "The quota is used up.".into(),
        };
    }
    if says(&[
        "api key",
        "api_key",
        "api-key",
        "unauthorized",
        "authentication",
    ]) {
        return "The API key was not accepted.".into();
    }
    if lower.starts_with("request failed") || lower.starts_with("no response from the api") {
        return "The service could not be reached.".into();
    }
    if says(&["overloaded", "unavailable", "high demand"]) {
        return "The service is busy. Try again in a moment.".into();
    }
    first_sentence(message)
}

/// The seconds in "retry in 28.5s" / "try again in 20s", rounded up.
fn retry_after(lower: &str) -> Option<u64> {
    let rest = ["retry in ", "try again in "]
        .iter()
        .find_map(|key| lower.split_once(key))?
        .1;
    let end = rest.find(|c: char| !c.is_ascii_digit() && c != '.')?;
    let (number, unit) = rest.split_at(end);
    let seconds = number.parse::<f64>().ok()?;
    // Not "ms", and "6m0s" stops at its "m".
    unit.starts_with('s').then_some(seconds.ceil() as u64)
}

fn first_sentence(message: &str) -> String {
    let line = message.lines().next().unwrap_or_default().trim();
    let sentence = match line.split_once(". ") {
        Some((first, _)) => format!("{first}."),
        None => line.to_string(),
    };
    if sentence.chars().count() <= MAX {
        return sentence;
    }
    let cut: String = sentence.chars().take(MAX).collect();
    format!("{}…", cut.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    const GEMINI: &str = "You exceeded your current quota, please check your plan and billing \
        details. For more information on this error, head to: https://ai.google.dev/x.\n\
        * Quota exceeded for metric: generate_content_free_tier_requests, limit: 20, model: g\n\
        Please retry in 28.537940745s.";

    #[test]
    fn a_page_of_error_is_one_sentence() {
        for (message, said) in [
            (GEMINI, "The quota is used up. Try again in 29 s."),
            (
                "Quota exceeded for metric: x, limit: 0, model: gemini-2.5-pro\nPlease retry in 28s.",
                "Your plan has no quota for this model.",
            ),
            (
                "Rate limit reached. Please try again in 6m0s.",
                "The quota is used up.",
            ),
            ("invalid x-api-key", "The API key was not accepted."),
            (
                "request failed: Dns Failed",
                "The service could not be reached.",
            ),
            (
                "The model is overloaded. Please try again later.",
                "The service is busy. Try again in a moment.",
            ),
            (
                "models/abc is not found. Call ListModels to see more.",
                "models/abc is not found.",
            ),
        ] {
            assert_eq!(summary(message), said, "{message}");
            assert_eq!(summary(&format!("{MARK}{message}")), said);
        }
        assert_eq!(summary(&"x".repeat(400)).chars().count(), MAX + 1);
    }

    #[test]
    fn the_model_never_sees_a_failure() {
        let messages = [
            Message::user("one"),
            Message::assistant("reply"),
            Message::user("two"),
            Message::assistant(format!("{MARK}quota")),
            Message::user("three"),
            Message::assistant(""),
        ];
        let sent = without_failures(&messages);
        let texts: Vec<&str> = sent.iter().map(|m| m.text.as_str()).collect();
        assert_eq!(texts, ["one", "reply", "three"]);
        assert!(is_failure(&messages[3]) && !is_failure(&messages[1]));
        // Somebody may well start a question with the sign.
        assert!(!is_failure(&Message::user(format!("{MARK}what is this?"))));
    }
}
