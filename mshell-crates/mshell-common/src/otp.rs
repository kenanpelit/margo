//! The sign-in code in a notification, for its "Copy code" button.
//!
//! A number alone says nothing: a year in a file name, a pull request and a song
//! title have four digits too. So a word for "code" has to stand near it.

use mshell_text::fold;

/// Words that mean a sign-in code by themselves (folded). `kodunuz` and the like
/// are caught by their stem in [`is_strong`].
const STRONG: [&str; 8] = [
    "otp",
    "2fa",
    "passcode",
    "verification",
    "verify",
    "dogrulama",
    "authentication",
    "sifreniz",
];

/// Words that also mean other things ("Claude Code", "source code"): they count
/// only right beside the number.
const WEAK: [&str; 7] = ["code", "kod", "pin", "sifre", "parola", "password", "onay"];

/// What makes a `code` before a number something else.
const NOT_A_CODE: [&str; 12] = [
    "claude", "vs", "visual", "source", "exit", "error", "status", "postal", "zip", "hata",
    "posta", "qr",
];

/// How many words a strong word may be away from the number, and from one that
/// could be a year.
const NEAR: usize = 10;
const NEAR_A_YEAR: usize = 2;

/// One run of letters and digits, folded, with the characters around it.
struct Word {
    text: String,
    before: Option<char>,
    after: Option<char>,
    /// What follows `after`, to tell `1234.` from `1234.pdf`.
    after_that: Option<char>,
}

fn words(text: &str) -> Vec<Word> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_alphanumeric() {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && chars[i].is_alphanumeric() {
            i += 1;
        }
        out.push(Word {
            text: fold(&chars[start..i].iter().collect::<String>()),
            before: start.checked_sub(1).map(|b| chars[b]),
            after: chars.get(i).copied(),
            after_that: chars.get(i + 1).copied(),
        });
    }
    out
}

fn is_digits(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_digit())
}

fn is_strong(word: &str) -> bool {
    STRONG.contains(&word) || word.starts_with("kodu")
}

/// The code at word `i`, and how many words it takes: `482913`, `123 456`,
/// `123-456`.
fn number_at(words: &[Word], i: usize) -> Option<(String, usize)> {
    let word = &words[i];
    if !is_digits(&word.text) {
        return None;
    }
    // Part of a file name, a path, a price, a reference, a decimal.
    if matches!(
        word.before,
        Some('#' | '/' | '.' | '_' | '$' | '€' | '₺' | ',')
    ) {
        return None;
    }
    if word.text.len() == 3
        && matches!(word.after, Some(' ' | '-'))
        && let Some(next) = words.get(i + 1)
        && next.text.len() == 3
        && is_digits(&next.text)
        && next.before == word.after
        && !matches!(next.after, Some('-' | '/'))
    {
        return Some((format!("{}{}", word.text, next.text), 2));
    }
    let goes_on = match word.after {
        Some('/' | '_' | '%' | '-') => true,
        Some('.' | ',' | ':') => word.after_that.is_some_and(char::is_alphanumeric),
        _ => false,
    };
    ((4..=8).contains(&word.text.len()) && !goes_on).then(|| (word.text.clone(), 1))
}

/// Whether the words around `words[at..at + len]` call it a code.
fn is_called_a_code(words: &[Word], at: usize, len: usize) -> bool {
    let end = at + len;
    let number = &words[at].text;
    let year = len == 1 && number.len() == 4 && matches!(&number[..2], "19" | "20");
    let near = if year { NEAR_A_YEAR } else { NEAR };
    let near = &words[at.saturating_sub(near)..(end + near).min(words.len())];
    if near.iter().any(|w| is_strong(&w.text)) {
        return true;
    }
    // "G-482913", the way Google writes it.
    if words[at].before == Some('-') && at > 0 && words[at - 1].text == "g" {
        return true;
    }
    // "code 1234", "PIN: 1234", "your code is 1234".
    let weak = |i: usize| {
        WEAK.contains(&words[i].text.as_str())
            && !(i > 0 && NOT_A_CODE.contains(&words[i - 1].text.as_str()))
    };
    let before = match at.checked_sub(1) {
        Some(i) if words[i].text == "is" => i.checked_sub(1),
        i => i,
    };
    if before.is_some_and(weak) {
        return true;
    }
    // "1234 is your Slack code".
    words.get(end).is_some_and(|w| w.text == "is")
        && words.get(end + 1).is_some_and(|w| w.text == "your")
        && (end + 2..(end + 6).min(words.len())).any(weak)
}

/// The sign-in code in `text`, digits only: four to eight of them, or two groups
/// of three. `None` when nothing around the number says that it is one.
pub fn detect_code(text: &str) -> Option<String> {
    let words = words(text);
    (0..words.len()).find_map(|i| {
        let (code, len) = number_at(&words, i)?;
        is_called_a_code(&words, i, len).then_some(code)
    })
}

#[cfg(test)]
mod tests {
    use super::detect_code;

    #[test]
    fn finds_the_code_in_both_languages() {
        for (text, code) in [
            ("Your code is 482913", "482913"),
            ("OTP: 1234", "1234"),
            ("PIN 12345678 now", "12345678"),
            ("482913 is your Slack verification code", "482913"),
            ("4829 is your Uber code", "4829"),
            (
                "Doğrulama kodunuz Kodunuz 482913. Kimseyle paylaşmayın.",
                "482913",
            ),
            ("İşlem için şifreniz: 739201", "739201"),
            ("Tek kullanımlık kodu 5521 ile giriş yapın", "5521"),
            ("Onay: 4417", "4417"),
            ("Kodunuz 2026", "2026"),
            ("G-839201 is your Google code", "839201"),
        ] {
            assert_eq!(detect_code(text).as_deref(), Some(code), "{text}");
        }
    }

    #[test]
    fn two_groups_of_three_are_one_code() {
        assert_eq!(detect_code("Code 123 456").as_deref(), Some("123456"));
        assert_eq!(
            detect_code("Your OTP is 123-456.").as_deref(),
            Some("123456")
        );
        assert_eq!(detect_code("Call 123-456"), None);
    }

    #[test]
    fn a_number_alone_is_not_a_code() {
        for text in [
            "İndirme tamamlandı rapor-2026-12.pdf",
            "PR 2345 is ready to merge",
            "ref#4821",
            "Symphony 1668 by Lully",
            "Meeting at 1400",
            "first 4821 then 9999",
            "Claude Code 2145 files changed",
            "Build failed exit code 1234",
            "",
            "no code in here",
        ] {
            assert_eq!(detect_code(text), None, "{text}");
        }
    }

    #[test]
    fn a_code_word_does_not_make_a_code_of_everything() {
        for text in [
            // Too short, too long, glued to letters.
            "code 123",
            "code 123456789",
            "code abc1234",
            "code 1234abc",
            // A price, a file, a pull request beside a strong word.
            "Verify the payment of $1200",
            "verification-2026.pdf",
            "Verify #2345",
            "E-mail verification was set up for you in 2026",
        ] {
            assert_eq!(detect_code(text), None, "{text}");
        }
    }
}
