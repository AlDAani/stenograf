use std::sync::OnceLock;

use regex::Regex;

use super::words::cached;

/// Stands for a removed word in a merged separator. `_` is a word character,
/// so it never occurs in separator text itself.
pub(super) const GAP: char = '_';

/// Tidies one merged separator. `at_start` / `at_end`: no kept word before /
/// after it. `newlines`: the most line breaks one original separator in it
/// had, so paragraph breaks survive and no new blank lines appear.
pub(super) fn tidy_gap(sep: &str, newlines: usize, at_start: bool, at_end: bool) -> String {
    if !sep.contains('\n') {
        return tidy_part(sep, at_start, at_end);
    }
    let first = sep.split('\n').next().unwrap_or("");
    let last = sep.rsplit('\n').next().unwrap_or("");
    let head = tidy_part(first, at_start, true);
    let tail = tidy_part(last, true, at_end);
    match (at_start, at_end) {
        (true, true) => String::new(),
        (true, false) => tail,
        (false, true) => head,
        (false, false) => format!("{head}{}{tail}", "\n".repeat(newlines.max(1))),
    }
}

/// One line of a merged separator. Only marks next to a removed word are
/// merged or dropped; a mark set off by a space (" .NET") keeps its space.
fn tidy_part(part: &str, line_start: bool, line_end: bool) -> String {
    // A run of gaps and spaces holding at least one gap.
    const G: &str = r"\s*_[\s_]*";
    static BRACKETS: OnceLock<Option<Regex>> = OnceLock::new();
    static SENTENCE_DUP: OnceLock<Option<Regex>> = OnceLock::new();
    static CLAUSE_AFTER_END: OnceLock<Option<Regex>> = OnceLock::new();
    static CLAUSE_BEFORE_END: OnceLock<Option<Regex>> = OnceLock::new();
    static CLAUSE_DUP: OnceLock<Option<Regex>> = OnceLock::new();
    static DASH_DUP: OnceLock<Option<Regex>> = OnceLock::new();
    static ATTACHED: OnceLock<Option<Regex>> = OnceLock::new();

    let steps: [(&'static OnceLock<Option<Regex>>, String, &str); 6] = [
        // "(эээ)"
        (&BRACKETS, format!(r#"[(\[«"“„]{G}[)\]»"”“]"#), "_"),
        // "закончили. Ну вот." -> "закончили."
        (&SENTENCE_DUP, format!(r"([.!?…])({G})[.!?…]+"), "$1$2"),
        // "Готово. Ну, дальше" -> "Готово. Дальше"
        (&CLAUSE_AFTER_END, format!(r"([.!?…])({G})[,;:]+"), "$1$2"),
        // "это, вот." -> "это."
        (&CLAUSE_BEFORE_END, format!(r"[,;:]+({G}[.!?…])"), "$1"),
        // "это, как бы, важно" -> "это, важно"
        (&CLAUSE_DUP, format!(r"([,;:])({G})[,;:]+"), "$1$2"),
        // "это — ну — важно" -> "это — важно"
        (&DASH_DUP, format!(r"([—–])({G})[—–]"), "$1$2"),
    ];
    let mut s = part.to_string();
    // Matches do not overlap, so one pass cannot merge marks across several
    // gaps (", эээ, ну, ").
    for _ in 0..8 {
        let before = s.clone();
        for (cell, pattern, replacement) in &steps {
            if let Some(re) = cached(cell, pattern) {
                s = re.replace_all(&s, *replacement).into_owned();
            }
        }
        if s == before {
            break;
        }
    }
    // "это эээ, важно" -> "это, важно": a mark glued to a removed word moves
    // left over the space before it.
    if let Some(re) = cached(&ATTACHED, r"[\s_]*_([,.!?;:…)\]»”])") {
        s = re.replace_all(&s, "$1").into_owned();
    }
    let s: String = s.chars().filter(|&c| c != GAP).collect();
    let collapsed = collapse_spaces(&s);
    let mut s = collapsed.as_str();
    if line_start {
        s = s.trim_start_matches(|c: char| {
            c.is_whitespace()
                || matches!(
                    c,
                    ',' | ';' | ':' | '.' | '!' | '?' | '…' | '—' | '–' | ')' | ']' | '»'
                )
        });
    }
    if line_end {
        s = s.trim_end_matches(|c: char| {
            c.is_whitespace() || matches!(c, ',' | ';' | ':' | '—' | '–' | '(' | '[' | '«')
        });
    }
    if s.is_empty() && !line_start && !line_end {
        // Two kept words must not be glued together.
        return " ".to_string();
    }
    s.to_string()
}

fn collapse_spaces(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_space = false;
    for c in s.chars() {
        if c.is_whitespace() {
            if !in_space {
                out.push(' ');
            }
            in_space = true;
        } else {
            out.push(c);
            in_space = false;
        }
    }
    out
}
