use super::wrap::{char_len, cue_tokens, fits_cue, wrap};
use super::{Cue, CUE_FALLBACK_MS, CUE_MAX_CHARS, CUE_MAX_MS};
use crate::core::types::{Ms, Segment};

/// Each segment becomes one cue, or several when it runs over the time or
/// character limits: split at word boundaries into roughly equal parts, each
/// timed in proportion to its length. Cues never overlap and never go back
/// in time.
pub(super) fn build_cues(segments: &[Segment]) -> Vec<Cue> {
    let mut cues = Vec::new();
    let mut prev_end: Ms = 0;
    for seg in segments {
        let tokens = cue_tokens(&seg.text);
        if tokens.is_empty() {
            continue;
        }
        let start = seg.start_ms.max(prev_end);
        let end = if seg.end_ms > start { seg.end_ms } else { start + CUE_FALLBACK_MS };
        let pieces = split_evenly(&tokens, end - start);
        for (p_start, p_end, piece) in split_long(proportional(start, end, pieces)) {
            let p_start = p_start.max(prev_end);
            let p_end = p_end.max(p_start + 1);
            cues.push(Cue { start_ms: p_start, end_ms: p_end, lines: wrap(&piece) });
            prev_end = p_end;
        }
    }
    cues
}

/// Greedy pieces: one closes when the next word would not fit a cue, or once
/// the running length passes the next equal-share mark.
fn split_evenly(tokens: &[String], duration: Ms) -> Vec<String> {
    let total_chars = tokens.iter().map(|t| char_len(t)).sum::<usize>() + tokens.len() - 1;
    let by_time = duration.div_ceil(CUE_MAX_MS) as usize;
    let by_chars = total_chars.div_ceil(CUE_MAX_CHARS);
    let parts = by_time.max(by_chars).max(1);
    let target = total_chars as f64 / parts as f64;

    let mut pieces: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut consumed = 0usize;
    for (idx, tok) in tokens.iter().enumerate() {
        if !cur.is_empty() && !fits_cue(&format!("{cur} {tok}")) {
            pieces.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(tok);
        consumed += char_len(tok) + usize::from(idx > 0);
        let mark = target * (pieces.len() + 1) as f64;
        if idx + 1 < tokens.len() && consumed as f64 >= mark - 0.5 {
            pieces.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        pieces.push(cur);
    }
    pieces
}

/// Long words or slow speech can still leave a piece over the time limit:
/// halve such pieces at the space nearest the middle until each fits or is
/// a single word.
fn split_long(mut timed: Vec<(Ms, Ms, String)>) -> Vec<(Ms, Ms, String)> {
    loop {
        let mut split_any = false;
        let mut next = Vec::with_capacity(timed.len());
        for (s, e, text) in timed {
            match split_middle(&text) {
                Some((a, b)) if e - s > CUE_MAX_MS => {
                    next.extend(proportional(s, e, vec![a, b]));
                    split_any = true;
                }
                _ => next.push((s, e, text)),
            }
        }
        timed = next;
        if !split_any {
            return timed;
        }
    }
}

/// Shares `start..end` by length in characters. Cumulative counts keep
/// rounding from drifting, so the last piece ends exactly at `end`.
fn proportional(start: Ms, end: Ms, pieces: Vec<String>) -> Vec<(Ms, Ms, String)> {
    let duration = u128::from(end.saturating_sub(start));
    let weights: Vec<u128> = pieces.iter().map(|p| char_len(p) as u128 + 1).collect();
    let total: u128 = weights.iter().sum::<u128>().max(1);
    let mut cum: u128 = 0;
    let mut out = Vec::with_capacity(pieces.len());
    for (piece, w) in pieces.into_iter().zip(weights) {
        let p_start = start + (duration * cum / total) as Ms;
        cum += w;
        let p_end = start + (duration * cum / total) as Ms;
        out.push((p_start, p_end, piece));
    }
    out
}

fn split_middle(text: &str) -> Option<(String, String)> {
    let half = char_len(text) / 2;
    let (idx, _) = text
        .char_indices()
        .enumerate()
        .filter(|(_, (_, c))| *c == ' ')
        .min_by_key(|(n, _)| n.abs_diff(half))
        .map(|(_, (byte, c))| (byte, c))?;
    Some((text[..idx].to_string(), text[idx + 1..].to_string()))
}
