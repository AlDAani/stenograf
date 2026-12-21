//! Splits long PCM at quiet points so the engine can report progress, stream
//! partial text and be canceled between chunks without cutting a word.

/// Half-open sample range `[start, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chunk {
    pub start: usize,
    pub end: usize,
}

const RATE: f32 = 16_000.0;
/// 30 ms at 16 kHz.
const FRAME: usize = 480;
/// Half a frame, so a pause straddling two frames is never missed.
const HOP: usize = FRAME / 2;

/// Chunks of about `target_secs`, each boundary moved to the quietest 30 ms
/// frame within `search_secs` before it. Chunks cover the input without gaps
/// or overlap.
///
/// Once less than `1.5 * target` remains, the rest becomes the last chunk, so
/// there is never a tiny tail the model cannot recognize. Every other chunk is
/// between `target - search` and `target` long; the search is capped at half
/// the target.
pub fn plan_chunks(samples: &[f32], target_secs: f32, search_secs: f32) -> Vec<Chunk> {
    let n = samples.len();
    if n == 0 {
        return Vec::new();
    }
    if !target_secs.is_finite() || target_secs <= 0.0 {
        return vec![Chunk { start: 0, end: n }];
    }
    let target = ((target_secs * RATE) as usize).max(1);
    let search = if search_secs.is_finite() && search_secs > 0.0 {
        (search_secs * RATE) as usize
    } else {
        0
    };
    let search = search.min(target / 2);

    let mut chunks = Vec::with_capacity(n / target + 1);
    let mut start = 0usize;
    loop {
        let remaining = n - start;
        // remaining < 1.5 * target, without floats.
        if remaining.saturating_mul(2) < target.saturating_mul(3) {
            chunks.push(Chunk { start, end: n });
            return chunks;
        }
        let nominal = start + target;
        let end = quietest_point(samples, nominal - search, nominal);
        chunks.push(Chunk { start, end });
        start = end;
    }
}

/// Middle of the quietest frame lying fully inside `[lo, hi)`, or `hi` when no
/// frame fits. Ties go to the frame nearest `hi` to keep chunks near the
/// target. Always in `(lo, hi]`.
fn quietest_point(samples: &[f32], lo: usize, hi: usize) -> usize {
    let mut best_point = hi;
    let mut best_energy = f64::INFINITY;
    if hi < lo + FRAME {
        return best_point;
    }
    let mut frame_start = hi - FRAME;
    loop {
        let energy = mean_square(&samples[frame_start..frame_start + FRAME]);
        // Strict `<`: a NaN energy never wins, and ties keep the later frame.
        if energy < best_energy {
            best_energy = energy;
            best_point = frame_start + FRAME / 2;
        }
        if frame_start < lo + HOP {
            break;
        }
        frame_start -= HOP;
    }
    best_point
}

/// RMS without the root: same ordering, cheaper.
fn mean_square(frame: &[f32]) -> f64 {
    let sum: f64 = frame.iter().map(|&s| (s as f64) * (s as f64)).sum();
    sum / frame.len() as f64
}

#[cfg(test)]
mod tests;
