use crate::core::types::Segment;

pub(super) fn with_speaker(segments: Vec<Segment>, speaker: &str) -> Vec<Segment> {
    segments.into_iter().map(|s| Segment { speaker: Some(speaker.to_string()), ..s }).collect()
}

/// Stable on equal starts, so "me" stays before "them" at the same instant.
pub(super) fn merge(me: Vec<Segment>, them: Vec<Segment>) -> Vec<Segment> {
    let mut all: Vec<Segment> = me.into_iter().chain(them).collect();
    all.sort_by_key(|s| s.start_ms);
    all
}
