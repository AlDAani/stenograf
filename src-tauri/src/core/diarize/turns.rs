use std::collections::HashMap;

use super::Turn;
use crate::core::types::Ms;

pub(super) const MERGE_GAP_MS: Ms = 300;
pub(super) const MIN_TURN_MS: Ms = 200;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct RawTurn {
    pub speaker_id: i32,
    pub start_ms: Ms,
    pub end_ms: Ms,
}

/// Merges each speaker's turns across short gaps, drops blips, then renumbers
/// speakers 1.. by first appearance so dropped speakers leave no hole.
pub(super) fn tidy(mut raw: Vec<RawTurn>) -> Vec<Turn> {
    raw.retain(|t| t.end_ms > t.start_ms);
    raw.sort_by_key(|t| (t.speaker_id, t.start_ms, t.end_ms));

    let mut merged: Vec<RawTurn> = Vec::with_capacity(raw.len());
    for t in raw {
        match merged.last_mut() {
            Some(last)
                if last.speaker_id == t.speaker_id && t.start_ms < last.end_ms + MERGE_GAP_MS =>
            {
                last.end_ms = last.end_ms.max(t.end_ms);
            }
            _ => merged.push(t),
        }
    }
    merged.retain(|t| t.end_ms - t.start_ms >= MIN_TURN_MS);
    merged.sort_by_key(|t| (t.start_ms, t.end_ms, t.speaker_id));

    let mut numbers: HashMap<i32, u32> = HashMap::new();
    merged
        .into_iter()
        .map(|t| {
            let next = numbers.len() as u32 + 1;
            let speaker = *numbers.entry(t.speaker_id).or_insert(next);
            Turn { speaker, start_ms: t.start_ms, end_ms: t.end_ms }
        })
        .collect()
}
