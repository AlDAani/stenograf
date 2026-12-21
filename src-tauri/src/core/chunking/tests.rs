use super::*;

const SR: usize = 16_000;

/// Deterministic loud noise: no quiet frame anywhere.
fn loud(n: usize) -> Vec<f32> {
    let mut x: u32 = 0x1234_5678;
    (0..n)
        .map(|_| {
            // xorshift32
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            0.2 + 0.6 * (x as f32 / u32::MAX as f32)
        })
        .collect()
}

fn assert_contiguous(chunks: &[Chunk], n: usize) {
    assert!(!chunks.is_empty());
    assert_eq!(chunks[0].start, 0, "first chunk starts at 0");
    assert_eq!(chunks.last().map(|c| c.end), Some(n), "last chunk ends at n");
    for c in chunks {
        assert!(c.start < c.end, "chunk {c:?} is empty");
    }
    for w in chunks.windows(2) {
        assert_eq!(w[0].end, w[1].start, "gap or overlap between {:?} and {:?}", w[0], w[1]);
    }
}

#[test]
fn empty_input_gives_no_chunks() {
    assert!(plan_chunks(&[], 120.0, 8.0).is_empty());
}

#[test]
fn short_input_is_one_chunk() {
    let s = loud(10 * SR);
    assert_eq!(plan_chunks(&s, 120.0, 8.0), vec![Chunk { start: 0, end: s.len() }]);
    let s = loud(15 * SR - 1);
    assert_eq!(plan_chunks(&s, 10.0, 2.0), vec![Chunk { start: 0, end: s.len() }]);
    assert_eq!(plan_chunks(&[0.5], 120.0, 8.0), vec![Chunk { start: 0, end: 1 }]);
}

#[test]
fn exactly_one_and_a_half_targets_splits() {
    let s = loud(15 * SR);
    let chunks = plan_chunks(&s, 10.0, 2.0);
    assert_eq!(chunks.len(), 2);
    assert_contiguous(&chunks, s.len());
}

#[test]
fn long_input_covers_everything_without_gaps() {
    for &len_secs in &[31usize, 45, 60, 61, 100, 333] {
        let s = loud(len_secs * SR + 123);
        let chunks = plan_chunks(&s, 10.0, 2.0);
        assert_contiguous(&chunks, s.len());
        for c in &chunks[..chunks.len() - 1] {
            let len = c.end - c.start;
            assert!((8 * SR..=10 * SR).contains(&len), "chunk length {len} outside [8 s, 10 s]");
        }
        let last = chunks[chunks.len() - 1];
        assert!(last.end - last.start < 15 * SR, "tail too long");
    }
}

#[test]
fn boundary_lands_in_quiet_frame() {
    let mut s = loud(25 * SR);
    let quiet = (8 * SR + SR / 2)..(8 * SR + SR / 2 + SR / 10);
    for v in &mut s[quiet.clone()] {
        *v = 0.0;
    }
    let chunks = plan_chunks(&s, 10.0, 2.0);
    assert_contiguous(&chunks, s.len());
    let b = chunks[0].end;
    assert!(quiet.contains(&b), "boundary {b} not inside quiet span {quiet:?}");
}

#[test]
fn quiet_outside_window_is_ignored() {
    let mut s = loud(25 * SR);
    for v in &mut s[5 * SR..5 * SR + SR / 10] {
        *v = 0.0;
    }
    let chunks = plan_chunks(&s, 10.0, 2.0);
    let b = chunks[0].end;
    assert!(b > 8 * SR && b <= 10 * SR, "boundary {b} left the search window");
}

#[test]
fn each_boundary_finds_its_own_pause() {
    let mut s = loud(7 * 60 * SR);
    let pauses = [115 * SR, 233 * SR, 350 * SR];
    for &p in &pauses {
        for v in &mut s[p..p + SR / 5] {
            *v = 0.001;
        }
    }
    let chunks = plan_chunks(&s, 120.0, 8.0);
    assert_contiguous(&chunks, s.len());
    assert_eq!(chunks.len(), 4);
    for (c, &p) in chunks.iter().zip(&pauses) {
        assert!(c.end >= p && c.end < p + SR / 5, "boundary {} missed pause at {p}", c.end);
    }
}

#[test]
fn silence_everywhere_keeps_target_length() {
    let s = vec![0.0f32; 50 * SR];
    let chunks = plan_chunks(&s, 10.0, 2.0);
    assert_contiguous(&chunks, s.len());
    for c in &chunks[..chunks.len() - 1] {
        let len = c.end - c.start;
        assert!(len > 10 * SR - FRAME && len <= 10 * SR, "len {len}");
    }
}

#[test]
fn odd_parameters_do_not_panic() {
    let s = loud(40 * SR);
    assert_eq!(plan_chunks(&s, 0.0, 8.0).len(), 1);
    assert_eq!(plan_chunks(&s, f32::NAN, 8.0).len(), 1);
    assert_eq!(plan_chunks(&s, -5.0, 8.0).len(), 1);
    assert_contiguous(&plan_chunks(&s, 10.0, 0.0), s.len());
    assert_contiguous(&plan_chunks(&s, 10.0, f32::NAN), s.len());
    let chunks = plan_chunks(&s, 10.0, 50.0);
    assert_contiguous(&chunks, s.len());
    for c in &chunks[..chunks.len() - 1] {
        assert!(c.end - c.start >= 5 * SR);
    }
    let small = loud(SR);
    assert_contiguous(&plan_chunks(&small, 0.01, 0.005), small.len());
    assert_contiguous(&plan_chunks(&small, 0.00001, 0.0), small.len());
    let mut nan = loud(30 * SR);
    for v in &mut nan[9 * SR..9 * SR + SR / 10] {
        *v = f32::NAN;
    }
    assert_contiguous(&plan_chunks(&nan, 10.0, 2.0), nan.len());
}
