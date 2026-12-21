pub(super) fn is_sentence_end_char(c: char) -> bool {
    matches!(c, '.' | '!' | '?' | '…')
}

/// Closing quotes and brackets that may follow a sentence end ("…конец.»").
pub(super) fn is_closer(c: char) -> bool {
    matches!(c, '"' | '\'' | '»' | '”' | '’' | ')' | ']')
}

pub(super) fn ends_sentence(text: &str) -> bool {
    text.trim_end().trim_end_matches(is_closer).chars().last().is_some_and(is_sentence_end_char)
}

/// Punctuation that closes the words before it and must not open a segment.
pub(super) fn starts_with_trailing_punct(text: &str) -> bool {
    text.trim_start()
        .chars()
        .next()
        .is_some_and(|c| is_sentence_end_char(c) || is_closer(c) || matches!(c, ',' | ';' | ':'))
}

pub(super) fn collapse_ws(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Splits after an end mark followed by whitespace, so "3.5" stays whole and
/// trailing marks and closers stay with their sentence. Pieces are never empty.
pub(super) fn split_sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut push = |cur: &mut String| {
        let piece = collapse_ws(cur);
        if !piece.is_empty() {
            out.push(piece);
        }
        cur.clear();
    };
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        cur.push(c);
        if !is_sentence_end_char(c) {
            continue;
        }
        while let Some(&n) = chars.peek() {
            if !(is_sentence_end_char(n) || is_closer(n)) {
                break;
            }
            cur.push(n);
            chars.next();
        }
        if chars.peek().is_some_and(|n| n.is_whitespace()) {
            push(&mut cur);
        }
    }
    push(&mut cur);
    out
}
