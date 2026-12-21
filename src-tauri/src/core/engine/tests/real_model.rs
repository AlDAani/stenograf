//! GigaAM-v4 on a real recording. Needs STENOGRAF_TEST_MODEL (the GGUF) and
//! STENOGRAF_TEST_WAV (16 kHz WAV):
//! `cargo test --release --lib core::engine -- --ignored --nocapture`

use std::path::Path;
use std::time::Instant;

use crate::core::cancel::CancelFlag;
use crate::core::engine::Engine;
use crate::core::error::AppError;
use crate::core::types::Pcm16k;

fn read_wav(path: &str) -> Pcm16k {
    let mut reader = hound::WavReader::open(path).expect("open wav");
    let spec = reader.spec();
    assert_eq!(spec.sample_rate, 16_000, "expected 16 kHz");
    let ch = spec.channels.max(1) as usize;
    let interleaved: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader.samples::<f32>().map(|s| s.expect("sample")).collect(),
        hound::SampleFormat::Int => {
            let scale = (1i64 << (spec.bits_per_sample - 1)) as f32;
            reader.samples::<i32>().map(|s| s.expect("sample") as f32 / scale).collect()
        }
    };
    let samples = interleaved.chunks(ch).map(|f| f.iter().sum::<f32>() / ch as f32).collect();
    Pcm16k { samples }
}

#[test]
#[ignore]
fn real_model_gigaam_recording() {
    let (Ok(model_path), Ok(wav_path)) =
        (std::env::var("STENOGRAF_TEST_MODEL"), std::env::var("STENOGRAF_TEST_WAV"))
    else {
        eprintln!("skipped: set STENOGRAF_TEST_MODEL and STENOGRAF_TEST_WAV");
        return;
    };
    let pcm = read_wav(&wav_path);
    let audio_secs = pcm.duration_ms() as f64 / 1000.0;

    let info = crate::core::models::find("gigaam-v4").expect("catalog entry");
    let path = Path::new(&model_path);
    let mut engine = Engine::new();
    let load_start = Instant::now();
    engine.ensure_loaded(&info, path).expect("load");
    let load_secs = load_start.elapsed().as_secs_f64();

    let mut progress = Vec::new();
    let mut live_chars = 0usize;
    let out = engine
        .transcribe(&info, path, &pcm, "auto", &CancelFlag::new(), &mut |p| {
            progress.push(p.fraction);
            live_chars += p.new_text.chars().count();
        })
        .expect("transcribe");

    println!("audio: {audio_secs:.1} s, model load: {load_secs:.2} s");
    println!("progress calls: {} -> {:?}", progress.len(), progress);
    println!("live text chars: {live_chars}");
    println!("segments: {}", out.segments.len());
    for s in out.segments.iter().take(5) {
        let (a, b) = (s.start_ms as f64 / 1000.0, s.end_ms as f64 / 1000.0);
        println!("  [{a:>7.2} -> {b:>7.2}] {}", s.text);
    }
    let longest = out.segments.iter().map(|s| s.end_ms - s.start_ms).max().unwrap_or(0);
    let word_count: usize = out.segments.iter().map(|s| s.text.split_whitespace().count()).sum();
    println!("longest segment: {longest} ms, words: {word_count}");
    println!(
        "processing: {:.2} s, speed: {:.0}x realtime",
        out.processing_seconds,
        audio_secs / out.processing_seconds.max(1e-9)
    );

    assert_eq!(out.language, "", "GigaAM-v4 reports no language and gets no hint");
    assert!(!out.segments.is_empty());
    assert!(out.segments.windows(2).all(|w| w[0].start_ms <= w[1].start_ms));
    assert!(out.segments.last().map(|s| s.end_ms).unwrap_or(0) <= pcm.duration_ms() + 100);
    assert_eq!(progress.last().copied(), Some(1.0));

    let warm = engine
        .transcribe(&info, path, &pcm, "auto", &CancelFlag::new(), &mut |_| {})
        .expect("warm transcribe");
    println!(
        "warm run: {:.2} s, speed: {:.0}x realtime, same segments: {}",
        warm.processing_seconds,
        audio_secs / warm.processing_seconds.max(1e-9),
        warm.segments == out.segments
    );

    let canceled = CancelFlag::new();
    canceled.cancel();
    let r = engine.transcribe(&info, path, &pcm, "auto", &canceled, &mut |_| {});
    assert!(matches!(r, Err(AppError::Canceled)));

    let flag = CancelFlag::new();
    let trip = flag.clone();
    let mut calls = 0;
    let r = engine.transcribe(&info, path, &pcm, "auto", &flag, &mut |_| {
        calls += 1;
        trip.cancel();
    });
    assert!(matches!(r, Err(AppError::Canceled)));
    assert_eq!(calls, 1, "a cancel during the first chunk stops before the second");
}
