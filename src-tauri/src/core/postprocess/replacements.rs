use regex::{Regex, RegexBuilder};

use super::words::is_word_char;
use crate::core::types::{Replacement, Segment};

struct Compiled<'a> {
    re: Regex,
    to: &'a str,
    whole_word: bool,
}

/// Applies replacements in order. `from` is literal (no regex), empty ones are
/// ignored, `to` is inserted as is (no `$1`, no case adaptation). Whole-word
/// matching works on Unicode word boundaries, so Cyrillic works too.
pub fn apply_replacements(text: &str, replacements: &[Replacement]) -> String {
    apply_all(text, &compile(replacements))
}

pub fn apply_to_segments(segments: &[Segment], replacements: &[Replacement]) -> Vec<Segment> {
    let compiled = compile(replacements);
    segments
        .iter()
        .map(|s| Segment {
            speaker: None,
            start_ms: s.start_ms,
            end_ms: s.end_ms,
            text: apply_all(&s.text, &compiled),
        })
        .collect()
}

fn compile(replacements: &[Replacement]) -> Vec<Compiled<'_>> {
    replacements
        .iter()
        .filter(|r| !r.from.is_empty())
        .filter_map(|r| {
            match RegexBuilder::new(&regex::escape(&r.from))
                .case_insensitive(!r.case_sensitive)
                .build()
            {
                Ok(re) => Some(Compiled { re, to: &r.to, whole_word: r.whole_word }),
                Err(e) => {
                    log::warn!("replacement {:?} skipped: {e}", r.from);
                    None
                }
            }
        })
        .collect()
}

fn apply_all(text: &str, compiled: &[Compiled<'_>]) -> String {
    let mut current = text.to_string();
    for c in compiled {
        current = apply_one(&current, c);
    }
    current
}

fn apply_one(text: &str, c: &Compiled<'_>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    let mut pos = 0;
    while pos <= text.len() {
        let Some(m) = c.re.find_at(text, pos) else {
            break;
        };
        if m.start() == m.end() {
            pos = next_boundary(text, m.end());
            continue;
        }
        if !c.whole_word || is_whole_word(text, m.start(), m.end()) {
            out.push_str(&text[last..m.start()]);
            out.push_str(c.to);
            last = m.end();
            pos = m.end();
        } else {
            // Retry one character later: a valid match may overlap the rejected one.
            pos = next_boundary(text, m.start());
        }
    }
    out.push_str(&text[last..]);
    out
}

/// Checked per edge, and only where the match itself starts or ends with a
/// word character: "C++" matches in "на C++ пишем", "гит" does not match in
/// "гитхаб", and a hyphen is a boundary ("гит-репозиторий").
fn is_whole_word(text: &str, start: usize, end: usize) -> bool {
    let matched = &text[start..end];
    if let (Some(first), Some(before)) = (matched.chars().next(), text[..start].chars().next_back())
    {
        if is_word_char(first) && is_word_char(before) {
            return false;
        }
    }
    if let (Some(last), Some(after)) = (matched.chars().next_back(), text[end..].chars().next()) {
        if is_word_char(last) && is_word_char(after) {
            return false;
        }
    }
    true
}

fn next_boundary(text: &str, pos: usize) -> usize {
    match text[pos..].chars().next() {
        Some(c) => pos + c.len_utf8(),
        None => text.len() + 1,
    }
}
