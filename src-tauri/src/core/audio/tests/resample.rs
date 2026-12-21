use crate::core::audio::resample::MonoTo16k;

fn run(rate: u32, input: &[f32], piece: usize) -> Vec<f32> {
    let mut rs = MonoTo16k::new(rate).expect("resampler");
    let mut out = Vec::new();
    for part in input.chunks(piece.max(1)) {
        rs.push(part, &mut out).expect("push");
    }
    rs.finish(&mut out).expect("finish");
    out
}

fn sine(rate: u32, freq: f64, n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| (0.5 * (2.0 * std::f64::consts::PI * freq * i as f64 / rate as f64).sin()) as f32)
        .collect()
}

#[test]
fn output_length_is_exact_for_any_rate_and_piece_size() {
    for &(rate, n, piece) in &[
        (44_100u32, 441_000usize, 1152usize),
        (48_000, 48_000, 1024),
        (48_000, 1_000, 7),
        (8_000, 12_345, 333),
        (22_050, 3, 3),
        (96_000, 100_003, 4096),
    ] {
        let out = run(rate, &vec![0.1f32; n], piece);
        let expected = (n as f64 * 16_000.0 / rate as f64).round() as usize;
        assert_eq!(out.len(), expected, "rate {rate}, n {n}");
    }
}

#[test]
fn sixteen_khz_passes_through() {
    let input: Vec<f32> = (0..1000).map(|i| (i as f32 / 1000.0) * 2.0 - 1.0).collect();
    assert_eq!(run(16_000, &input, 100), input);
}

#[test]
fn out_of_range_and_nan_samples_are_clamped() {
    assert_eq!(run(16_000, &[2.0, -3.0, f32::NAN], 3), vec![1.0, -1.0, 0.0]);
}

#[test]
fn zero_rate_is_a_decode_error() {
    assert!(MonoTo16k::new(0).is_err());
}

#[test]
fn sine_stays_in_phase_within_one_output_sample() {
    for &rate in &[48_000u32, 44_100, 22_050, 8_000] {
        let f = 440.0f64;
        let out = run(rate, &sine(rate, f, rate as usize * 2), 960);
        assert_eq!(out.len(), 32_000);
        let offset = 1.0 - 16_000.0 / rate as f64;
        let mut max_err = 0.0f64;
        for (i, &v) in out.iter().enumerate().take(31_900).skip(100) {
            let t = (i as f64 + offset) / 16_000.0;
            let ideal = 0.5 * (2.0 * std::f64::consts::PI * f * t).sin();
            max_err = max_err.max((v as f64 - ideal).abs());
        }
        assert!(max_err < 0.002, "rate {rate}: max error {max_err}");
    }
}

#[test]
fn impulse_lands_on_time() {
    for &rate in &[48_000u32, 44_100, 8_000] {
        let mut input = vec![0.0f32; rate as usize];
        input[rate as usize / 10] = 1.0;
        let out = run(rate, &input, 1000);
        let peak = out
            .iter()
            .enumerate()
            .fold(
                (0usize, 0.0f32),
                |best, (i, v)| {
                    if v.abs() > best.1 {
                        (i, v.abs())
                    } else {
                        best
                    }
                },
            )
            .0;
        assert!((1599..=1601).contains(&peak), "rate {rate}: peak at {peak}");
    }
}
