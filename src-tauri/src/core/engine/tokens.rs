use transcribe_cpp::{Token, Word};

use super::TimedToken;
use crate::core::types::Ms;

const SP_SPACE: char = '\u{2581}';

/// Native times are i64 ms; a negative value means "not provided".
pub(super) fn clamp_ms(v: i64) -> Ms {
    v.max(0) as Ms
}

/// Vocabulary entries such as `<blk>`, `<unk>`, `<|en|>`.
fn is_special_token(text: &str) -> bool {
    let t = text.trim();
    t.len() > 2 && t.starts_with('<') && t.ends_with('>') && !t.contains(char::is_whitespace)
}

/// A token without times starts where the previous one ended.
pub(super) fn convert_tokens(tokens: &[Token], offset_ms: Ms) -> Vec<TimedToken> {
    let mut out = Vec::with_capacity(tokens.len());
    let mut last_end: Ms = 0;
    for t in tokens {
        let text = t.text.replace(SP_SPACE, " ");
        if text.is_empty() || is_special_token(&text) {
            continue;
        }
        let start = if t.t0_ms >= 0 { clamp_ms(t.t0_ms) } else { last_end };
        let end = if t.t1_ms >= 0 { clamp_ms(t.t1_ms) } else { start }.max(start);
        last_end = end;
        out.push(TimedToken { text, start_ms: offset_ms + start, end_ms: offset_ms + end });
    }
    out
}

/// Every word gets a leading space so `build_segments` sees a word boundary.
pub(super) fn convert_words(words: &[Word], offset_ms: Ms) -> Vec<TimedToken> {
    words
        .iter()
        .filter(|w| !w.text.trim().is_empty() && !is_special_token(&w.text))
        .map(|w| {
            let start = clamp_ms(w.t0_ms);
            TimedToken {
                text: format!(" {}", w.text.replace(SP_SPACE, " ").trim()),
                start_ms: offset_ms + start,
                end_ms: offset_ms + clamp_ms(w.t1_ms).max(start),
            }
        })
        .collect()
}
