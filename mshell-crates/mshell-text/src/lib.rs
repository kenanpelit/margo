//! Text as somebody types it into a search field: `ayse` finds "Ayşe", `isik`
//! finds "Işık", `istanbul` finds "İSTANBUL".

/// One letter, lower-cased and without its Turkish or circumflex mark. One in,
/// one out, so that a match in folded text has the place it has in the original.
pub fn fold_char(c: char) -> char {
    match c.to_lowercase().next().unwrap_or(c) {
        'ı' | 'î' => 'i',
        'ş' => 's',
        'ğ' => 'g',
        'ü' | 'û' => 'u',
        'ö' => 'o',
        'ç' => 'c',
        'â' => 'a',
        // The one a phone or a word processor types.
        '’' | '‘' | '`' | '´' => '\'',
        c => c,
    }
}

/// `s` as a search compares it. Fold both sides.
pub fn fold(s: &str) -> String {
    // The dot of a decomposed `İ` is a character of its own.
    s.chars()
        .filter(|c| *c != '\u{307}')
        .map(fold_char)
        .collect()
}

/// Whether `text` holds `folded_needle` (from [`fold`]).
pub fn contains(text: &str, folded_needle: &str) -> bool {
    folded_needle.is_empty() || fold(text).contains(folded_needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turkish_letters_match_the_plain_ones_both_ways() {
        for (text, typed) in [
            ("Ayşe Yılmaz", "ayse"),
            ("Ayşe Yılmaz", "YILMAZ"),
            ("Işık", "isik"),
            ("İSTANBUL", "istanbul"),
            ("çığ düştü", "CIG DUSTU"),
            ("plain", "PLAIN"),
            ("yazisi", "yazısı"),
            ("14:30’da", "14:30'da"),
        ] {
            assert!(contains(text, &fold(typed)), "{typed} in {text}");
        }
        assert!(!contains("Ayşe", &fold("ayla")));
        assert!(contains("anything", ""));
    }

    #[test]
    fn a_letter_keeps_its_place() {
        assert_eq!(fold("aşı").chars().count(), 3);
        assert_eq!(fold("İki"), "iki");
    }
}
