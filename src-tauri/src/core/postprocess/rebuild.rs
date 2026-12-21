use super::lexicon::{takes_capital, KEEP_REPEATS};
use super::tidy::{tidy_gap, GAP};
use super::words::{has_sentence_end, Token};

/// Joins the kept words. Separators between kept neighbours are copied byte
/// for byte; where words were removed, the separators around them are merged
/// (a [`GAP`] standing for each removed word) and only that piece is tidied.
pub(super) fn rebuild(
    text: &str,
    tokens: &[Token<'_>],
    trailing: &str,
    removed: &[bool],
) -> String {
    let mut out = String::with_capacity(text.len());
    let mut sep = String::new();
    // Tracked as words come, since rescanning `sep` per word is quadratic on a
    // long run of one repeated word.
    let mut sep_blank = true;
    let mut gaps = 0usize;
    let mut newlines = 0usize;
    let mut last_kept: Option<&str> = None;
    let mut changed = false;
    let mut capital: Option<char> = None;
    for (idx, tok) in tokens.iter().enumerate() {
        sep.push_str(tok.lead);
        sep_blank &= tok.lead.chars().all(char::is_whitespace);
        newlines = newlines.max(tok.lead.matches('\n').count());
        let sentence_start = idx == 0 || has_sentence_end(tok.lead);
        if removed[idx] {
            changed = true;
            gaps += 1;
            sep.push(GAP);
            if sentence_start || capital.is_some() {
                if let Some(first) = tok.word.chars().next().filter(|c| c.is_uppercase()) {
                    capital = Some(first);
                }
            }
            continue;
        }
        let is_repeat = last_kept == Some(tok.lower.as_str())
            && sep_blank
            && !tok.lower.chars().any(|c| c.is_numeric())
            && !KEEP_REPEATS.contains(&tok.lower.as_str());
        if is_repeat {
            changed = true;
            gaps += 1;
            sep.push(GAP);
            continue;
        }
        if gaps > 0 {
            out.push_str(&tidy_gap(&sep, newlines, last_kept.is_none(), false));
        } else {
            out.push_str(&sep);
        }
        sep.clear();
        sep_blank = true;
        gaps = 0;
        newlines = 0;
        match capital.take() {
            Some(opener) if takes_capital(tok.word, opener) => {
                let mut chars = tok.word.chars();
                if let Some(first) = chars.next() {
                    out.extend(first.to_uppercase());
                    out.push_str(chars.as_str());
                }
            }
            _ => out.push_str(tok.word),
        }
        last_kept = Some(tok.lower.as_str());
    }
    if !changed {
        return text.to_string();
    }
    sep.push_str(trailing);
    newlines = newlines.max(trailing.matches('\n').count());
    if gaps > 0 {
        out.push_str(&tidy_gap(&sep, newlines, last_kept.is_none(), true));
    } else {
        out.push_str(&sep);
    }
    out
}
