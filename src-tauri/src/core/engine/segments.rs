use super::text::{collapse_ws, ends_sentence, split_sentences, starts_with_trailing_punct};
use super::TimedToken;
use crate::core::types::{Ms, Segment};

const PAUSE_BREAK_MS: Ms = 800;

struct Pending {
    start: Ms,
    end: Ms,
    text: String,
    /// The segment ends a sentence and is long enough: break before the next word.
    sentence_end: bool,
}

impl Pending {
    fn duration(&self) -> Ms {
        self.end.saturating_sub(self.start)
    }

    fn push(&mut self, text: &str, min_ms: Ms) {
        self.text.push_str(text);
        self.sentence_end = ends_sentence(&self.text) && self.duration() >= min_ms;
    }

    fn finish(self, out: &mut Vec<Segment>) {
        let text = collapse_ws(&self.text);
        if !text.is_empty() {
            out.push(Segment {
                speaker: None,
                start_ms: self.start,
                end_ms: self.end.max(self.start),
                text,
            });
        }
    }
}

/// Groups tokens into readable segments. A segment breaks at a pause of 800 ms
/// or more, after a sentence end once it is `min_ms` long, or at the next word
/// once it reaches `max_ms`.
///
/// Breaks wait for a token that starts a word, so "3" "." "5" and "." "." "."
/// stay whole and a closing quote stays with its sentence. Only a run with no
/// word boundary for `2 * max_ms` (text without spaces) is cut inside a word.
/// Whitespace-only tokens mark a word boundary; their times are ignored.
pub fn build_segments(tokens: &[TimedToken], min_ms: Ms, max_ms: Ms) -> Vec<Segment> {
    let mut out = Vec::new();
    let mut cur: Option<Pending> = None;

    for tok in tokens {
        if tok.text.trim().is_empty() {
            if let Some(p) = cur.as_mut() {
                p.text.push(' ');
            }
            continue;
        }

        let start = tok.start_ms;
        let end = tok.end_ms.max(start);

        if let Some(mut p) = cur.take() {
            let word_start =
                tok.text.starts_with(char::is_whitespace) || p.text.ends_with(char::is_whitespace);
            let break_here = start.saturating_sub(p.end) >= PAUSE_BREAK_MS
                || (word_start && p.sentence_end)
                || (word_start && p.duration() >= max_ms)
                || p.duration() >= max_ms.saturating_mul(2);
            if break_here && starts_with_trailing_punct(&tok.text) {
                // The mark belongs to the words before the pause. Its time is
                // not taken, so the segment does not stretch over the silence.
                p.push(&tok.text, min_ms);
                cur = Some(p);
                continue;
            }
            if break_here {
                p.finish(&mut out);
            } else {
                cur = Some(p);
            }
        }

        let p = cur.get_or_insert_with(|| Pending {
            start,
            end,
            text: String::new(),
            sentence_end: false,
        });
        p.end = p.end.max(end);
        p.push(&tok.text, min_ms);
    }

    if let Some(p) = cur {
        p.finish(&mut out);
    }
    out
}

/// Splits a segment longer than `max_ms` at sentence ends, sharing its span in
/// proportion to sentence length since the model gave no finer timing.
/// Sentences merge greedily so each piece stays under `max_ms` where possible;
/// a single sentence stays whole.
pub(super) fn split_long_segment(seg: Segment, max_ms: Ms) -> Vec<Segment> {
    let dur = seg.end_ms.saturating_sub(seg.start_ms);
    if dur <= max_ms {
        return vec![seg];
    }
    let sentences = split_sentences(&seg.text);
    if sentences.len() < 2 {
        return vec![seg];
    }

    let total_chars: usize = sentences.iter().map(|s| s.chars().count().max(1)).sum();
    let ms_per_char = dur as f64 / total_chars as f64;
    let at = |chars: usize| seg.start_ms + (chars as f64 * ms_per_char).round() as Ms;

    let mut out = Vec::new();
    let mut piece = String::new();
    let mut piece_start = seg.start_ms;
    let mut chars_done = 0usize;
    for s in &sentences {
        let len = s.chars().count().max(1);
        if !piece.is_empty() && at(chars_done + len).saturating_sub(piece_start) > max_ms {
            let end = at(chars_done);
            out.push(Segment {
                speaker: None,
                start_ms: piece_start,
                end_ms: end,
                text: std::mem::take(&mut piece),
            });
            piece_start = end;
        }
        if !piece.is_empty() {
            piece.push(' ');
        }
        piece.push_str(s);
        chars_done += len;
    }
    out.push(Segment { speaker: None, start_ms: piece_start, end_ms: seg.end_ms, text: piece });
    out
}
