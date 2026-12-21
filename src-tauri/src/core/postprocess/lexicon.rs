//! Russian and English filler vocabulary. Every rule here holds for both
//! languages at once, whatever the UI language is.

use std::sync::OnceLock;

use regex::Regex;

use super::words::{cached, is_joiner};

/// Removed only when set off on both sides by clause punctuation or the edge
/// of the text: "Вот, смотрите" but not "вот этот тест", "как бы он не упал",
/// "что-то типа этого", "короче, чем".
pub(super) const BOUNDED_FILLERS: &[&[&str]] = &[
    &["вот"],
    &["типа"],
    &["короче"],
    &["как", "бы"],
    &["так", "сказать"],
    &["в", "общем"],
    &["это", "самое"],
];

/// Never collapsed when repeated: the repetition carries meaning ("да да",
/// "очень очень") or is grammatical ("that that", "had had").
pub(super) const KEEP_REPEATS: &[&str] = &[
    "да",
    "нет",
    "так",
    "ну",
    "очень",
    "давно",
    "долго",
    "много",
    "чуть",
    "еле",
    "ха",
    "хи",
    "тук",
    "бах",
    "that",
    "had",
    "no",
    "yes",
    "very",
    "so",
    "really",
    "ha",
    "bye",
];

/// "э", "ээ", "эм", "ммм", "ааа", "хм", "uh", "um", "erm", "hmm". Left out on
/// purpose as real words or abbreviations: "а", "аа" (battery size), "мм"
/// (millimetres), "ага", "угу", "mhm" (they mean yes), "ah", "eh", "oh", and
/// "er", "err" ("to err", "the ER").
fn is_hesitation_part(w: &str) -> bool {
    static RE: OnceLock<Option<Regex>> = OnceLock::new();
    cached(&RE, r"^(?:э+|э+м+|м{3,}|а{3,}|х+м+|к+х+м+|u+h+|u+h*m+|e+r+m+|h+m+|m{3,})$")
        .is_some_and(|re| re.is_match(w))
}

/// Hyphenated hesitations ("э-э", "м-м-м", "а-а") count when every part is
/// one, a single repeated "а", "м" or "э" included.
pub(super) fn is_hesitation(lower: &str) -> bool {
    if is_hesitation_part(lower) {
        return true;
    }
    let parts: Vec<&str> = lower.split(is_joiner).collect();
    parts.len() >= 2
        && parts.iter().all(|p| {
            let mut chars = p.chars();
            let single_letter_run = match chars.next() {
                Some(first) => matches!(first, 'а' | 'м' | 'э') && chars.all(|c| c == first),
                None => false,
            };
            single_letter_run || is_hesitation_part(p)
        })
}

/// Capitals of two letters or more ("ЭМ", "UM", "HMM") read as an
/// abbreviation, not a hesitation.
pub(super) fn is_abbreviation(word: &str) -> bool {
    let mut letters = word.chars().filter(|c| c.is_alphabetic()).peekable();
    letters.peek().is_some() && word.chars().count() >= 2 && letters.all(char::is_uppercase)
}

fn is_cyrillic(c: char) -> bool {
    matches!(c, '\u{0400}'..='\u{052F}')
}

/// The capital of a removed sentence opener goes only to a plain lowercase
/// word of the same script: "эээ, мы" -> "Мы", "uh, the" -> "The", but never
/// "iPhone" -> "IPhone", "npm" after a Russian opener, or "x86" -> "X86".
pub(super) fn takes_capital(word: &str, opener: char) -> bool {
    let Some(first) = word.chars().next() else {
        return false;
    };
    first.is_lowercase()
        && is_cyrillic(first) == is_cyrillic(opener)
        && !word.chars().any(|c| c.is_uppercase() || c.is_numeric())
}
