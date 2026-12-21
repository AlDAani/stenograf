mod conversion;
mod engine;
mod real_model;
mod segments;

use super::TimedToken;
use crate::core::types::{Ms, Segment};

fn tok(text: &str, start: Ms, end: Ms) -> TimedToken {
    TimedToken { text: text.to_string(), start_ms: start, end_ms: end }
}

/// Back-to-back words of `ms_each` from `t0`, each with a leading space.
fn words(list: &[&str], t0: Ms, ms_each: Ms) -> Vec<TimedToken> {
    list.iter()
        .enumerate()
        .map(|(i, w)| {
            let i = i as Ms;
            tok(&format!(" {w}"), t0 + i * ms_each, t0 + (i + 1) * ms_each)
        })
        .collect()
}

fn texts(segs: &[Segment]) -> Vec<&str> {
    segs.iter().map(|s| s.text.as_str()).collect()
}
