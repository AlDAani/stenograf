use std::sync::OnceLock;

use regex::Regex;

/// A word character as the regex crate's Unicode `\w` sees it: letters and
/// digits of any script, combining marks, connector punctuation. The regex
/// is consulted only for rare non-ASCII characters such as `и` + U+0306.
pub(super) fn is_word_char(c: char) -> bool {
    if c.is_alphanumeric() || c == '_' {
        return true;
    }
    if c.is_ascii() {
        return false;
    }
    static WORD: OnceLock<Option<Regex>> = OnceLock::new();
    match WORD.get_or_init(|| Regex::new(r"^\w$").ok()) {
        Some(re) => {
            let mut buf = [0u8; 4];
            re.is_match(c.encode_utf8(&mut buf))
        }
        None => false,
    }
}

/// Constant patterns always compile; if one somehow does not, the caller
/// skips that step.
pub(super) fn cached(
    cell: &'static OnceLock<Option<Regex>>,
    pattern: &str,
) -> Option<&'static Regex> {
    cell.get_or_init(|| Regex::new(pattern).ok()).as_ref()
}

/// Joins two word parts into one word ("как-то", "don't", "it’s"), so "ну-ка"
/// or "как-бы" are never taken for the fillers "ну" or "как бы".
pub(super) fn is_joiner(c: char) -> bool {
    matches!(c, '-' | '\'' | '’' | '‐')
}

/// A word with the separator text (spaces, punctuation) before it.
pub(super) struct Token<'a> {
    pub lead: &'a str,
    pub word: &'a str,
    pub lower: String,
}

/// The words of `text` and the separator text after the last one.
pub(super) fn tokenize(text: &str) -> (Vec<Token<'_>>, &str) {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut tokens = Vec::new();
    let mut sep_start = 0;
    let mut i = 0;
    while i < chars.len() {
        let (pos, c) = chars[i];
        if !is_word_char(c) {
            i += 1;
            continue;
        }
        let word_start = pos;
        let mut j = i + 1;
        while j < chars.len() {
            let cj = chars[j].1;
            if is_word_char(cj) {
                j += 1;
            } else if is_joiner(cj) && j + 1 < chars.len() && is_word_char(chars[j + 1].1) {
                j += 2;
            } else {
                break;
            }
        }
        let word_end = if j < chars.len() { chars[j].0 } else { text.len() };
        let word = &text[word_start..word_end];
        tokens.push(Token { lead: &text[sep_start..word_start], word, lower: word.to_lowercase() });
        sep_start = word_end;
        i = j;
    }
    (tokens, &text[sep_start..])
}

pub(super) fn has_clause_punct(sep: &str) -> bool {
    sep.chars().any(|c| {
        matches!(
            c,
            ',' | '.'
                | '!'
                | '?'
                | ';'
                | ':'
                | '…'
                | '—'
                | '–'
                | '('
                | ')'
                | '«'
                | '»'
                | '"'
                | '“'
                | '”'
                | '\n'
        )
    })
}

pub(super) fn has_sentence_end(sep: &str) -> bool {
    sep.chars().any(|c| matches!(c, '.' | '!' | '?' | '…'))
}
