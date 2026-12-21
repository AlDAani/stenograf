use std::collections::HashSet;

use crate::core::types::{Ms, Pcm16k, Segment};

const SIMILAR_JACCARD: f64 = 0.6;
const SIMILAR_CONTAINED: f64 = 0.8;
const QUIETER_DB: f32 = 20.0;
// The echo copy is recognised from a quieter, filtered signal, so word
// endings often differ ("прописаны" / "прописано"); a prefix absorbs that.
const STEM_CHARS: usize = 5;

fn tokens(text: &str) -> HashSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase().replace('ё', "е").chars().take(STEM_CHARS).collect())
        .collect()
}

pub(super) fn similar(a: &str, b: &str) -> bool {
    let (a, b) = (tokens(a), tokens(b));
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let common = a.intersection(&b).count() as f64;
    let jaccard = common / a.union(&b).count() as f64;
    let contained = common / a.len().min(b.len()) as f64;
    jaccard >= SIMILAR_JACCARD || (contained >= SIMILAR_CONTAINED && a.len().min(b.len()) >= 3)
}

fn overlaps(a: &Segment, b: &Segment) -> bool {
    a.start_ms < b.end_ms && b.start_ms < a.end_ms
}

/// Without headphones the mic hears the speakers too, so the call side shows
/// up twice; the "me" copy is the one to drop.
pub(super) fn drop_echo(me: Vec<Segment>, them: &[Segment]) -> (Vec<Segment>, usize) {
    let before = me.len();
    let kept: Vec<Segment> = me
        .into_iter()
        .filter(|m| !them.iter().any(|t| overlaps(m, t) && similar(&m.text, &t.text)))
        .collect();
    let dropped = before - kept.len();
    (kept, dropped)
}

fn rms_db(pcm: &Pcm16k, start: Ms, end: Ms) -> Option<f32> {
    let rate = u64::from(Pcm16k::RATE);
    let from = ((start * rate / 1000) as usize).min(pcm.samples.len());
    let to = ((end * rate / 1000) as usize).min(pcm.samples.len());
    if to <= from {
        return None;
    }
    let energy = pcm.samples[from..to].iter().map(|s| s * s).sum::<f32>() / (to - from) as f32;
    Some(10.0 * energy.max(1e-12).log10())
}

/// A "me" segment much quieter on the mic than the call is over the same span
/// is bleed from the speakers, not the user talking.
pub(super) fn drop_bleed(me: Vec<Segment>, mic: &Pcm16k, call: &Pcm16k) -> (Vec<Segment>, usize) {
    let before = me.len();
    let kept: Vec<Segment> = me
        .into_iter()
        .filter(|s| match (rms_db(mic, s.start_ms, s.end_ms), rms_db(call, s.start_ms, s.end_ms)) {
            (Some(m), Some(c)) => c - m < QUIETER_DB,
            _ => true,
        })
        .collect();
    let dropped = before - kept.len();
    (kept, dropped)
}

pub(super) fn is_silent(pcm: &Pcm16k) -> bool {
    pcm.samples.iter().all(|s| s.abs() < 1e-4)
}
