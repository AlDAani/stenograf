use transcribe_cpp::{TimestampKind, Transcript};

use super::segments::{build_segments, split_long_segment};
use super::text::collapse_ws;
use super::tokens::{clamp_ms, convert_tokens, convert_words};
use super::TimedToken;
use crate::core::types::{Ms, Segment};

const SEGMENT_MIN_MS: Ms = 3_000;
const SEGMENT_MAX_MS: Ms = 15_000;
const LONG_SEGMENT_MS: Ms = 20_000;

/// One chunk's transcript as absolute-time segments, from the finest timing
/// the model actually returned: tokens or words (GigaAM, Parakeet), segments
/// (Whisper), else the whole text spread over the chunk.
pub(super) fn chunk_segments(
    result: &Transcript,
    offset_ms: Ms,
    chunk_end_ms: Ms,
    prefer_tokens: bool,
) -> Vec<Segment> {
    if prefer_tokens || result.segments.is_empty() {
        if let Some(segs) = from_tokens(result, offset_ms) {
            return segs;
        }
    }
    if let Some(segs) = from_segments(result, offset_ms) {
        return segs;
    }
    let text = collapse_ws(&result.text);
    if text.is_empty() {
        return Vec::new();
    }
    let whole =
        Segment { speaker: None, start_ms: offset_ms, end_ms: chunk_end_ms.max(offset_ms), text };
    split_long_segment(whole, LONG_SEGMENT_MS)
}

fn from_tokens(result: &Transcript, offset_ms: Ms) -> Option<Vec<Segment>> {
    let group = |toks: Vec<TimedToken>| {
        Some(build_segments(&toks, SEGMENT_MIN_MS, SEGMENT_MAX_MS)).filter(|s| !s.is_empty())
    };
    group(convert_tokens(&result.tokens, offset_ms))
        .or_else(|| group(convert_words(&result.words, offset_ms)))
}

fn from_segments(result: &Transcript, offset_ms: Ms) -> Option<Vec<Segment>> {
    let timed =
        result.timestamp_kind != TimestampKind::None && result.segments.iter().any(|s| s.t1_ms > 0);
    if !timed {
        return None;
    }
    let segs: Vec<Segment> = result
        .segments
        .iter()
        .filter_map(|s| {
            let text = collapse_ws(&s.text);
            if text.is_empty() {
                return None;
            }
            let start = offset_ms + clamp_ms(s.t0_ms);
            let end = (offset_ms + clamp_ms(s.t1_ms)).max(start);
            Some(Segment { speaker: None, start_ms: start, end_ms: end, text })
        })
        .flat_map(|s| split_long_segment(s, LONG_SEGMENT_MS))
        .collect();
    (!segs.is_empty()).then_some(segs)
}
