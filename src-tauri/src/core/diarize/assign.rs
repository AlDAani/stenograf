use std::collections::HashMap;

use super::Turn;
use crate::core::types::{Ms, Segment};

fn overlap(a_start: Ms, a_end: Ms, b_start: Ms, b_end: Ms) -> Ms {
    a_end.min(b_end).saturating_sub(a_start.max(b_start))
}

fn is_them(speaker: &Option<String>) -> bool {
    matches!(speaker.as_deref(), None | Some("them"))
}

pub(super) fn assign(segments: &mut [Segment], turns: &[Turn]) -> usize {
    // Numbered by first use, so a turn no segment landed on leaves no gap ("1, 3").
    let mut numbers: HashMap<u32, usize> = HashMap::new();
    for seg in segments.iter_mut().filter(|s| is_them(&s.speaker)) {
        let best = turns
            .iter()
            .map(|t| (overlap(seg.start_ms, seg.end_ms, t.start_ms, t.end_ms), t))
            .filter(|(o, _)| *o > 0)
            .max_by_key(|(o, t)| (*o, std::cmp::Reverse(t.start_ms)));
        if let Some((_, t)) = best {
            let next = numbers.len() + 1;
            let n = *numbers.entry(t.speaker).or_insert(next);
            seg.speaker = Some(format!("them:{n}"));
        }
    }
    numbers.len()
}
