use super::{CUE_LINE_CHARS, CUE_MAX_CHARS};

pub(super) fn char_len(s: &str) -> usize {
    s.chars().count()
}

/// Words of a segment; a word longer than a line (a URL, say) is cut into
/// line-sized pieces so every token fits on a line.
pub(super) fn cue_tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for word in text.split(' ').filter(|w| !w.is_empty()) {
        if char_len(word) <= CUE_LINE_CHARS {
            out.push(word.to_string());
            continue;
        }
        let chars: Vec<char> = word.chars().collect();
        for chunk in chars.chunks(CUE_LINE_CHARS) {
            out.push(chunk.iter().collect());
        }
    }
    out
}

/// Two lines are balanced (the break that makes the longer line shortest),
/// which reads better than a greedy fill; text that does not fit two lines
/// is filled greedily.
pub(in crate::core::export) fn wrap(text: &str) -> Vec<String> {
    if char_len(text) <= CUE_LINE_CHARS {
        return vec![text.to_string()];
    }
    let words: Vec<&str> = text.split(' ').collect();
    let mut best: Option<(usize, usize)> = None;
    for k in 1..words.len() {
        let a = char_len(&words[..k].join(" "));
        let b = char_len(&words[k..].join(" "));
        if a <= CUE_LINE_CHARS && b <= CUE_LINE_CHARS {
            let longer = a.max(b);
            if best.is_none_or(|(l, _)| longer < l) {
                best = Some((longer, k));
            }
        }
    }
    if let Some((_, k)) = best {
        return vec![words[..k].join(" "), words[k..].join(" ")];
    }
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for w in words {
        if !cur.is_empty() && char_len(&cur) + 1 + char_len(w) > CUE_LINE_CHARS {
            lines.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(w);
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

pub(super) fn fits_cue(text: &str) -> bool {
    char_len(text) <= CUE_MAX_CHARS && wrap(text).len() <= 2
}
