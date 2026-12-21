use std::path::PathBuf;

use super::fixtures::{pcm_blocks, write_mkv, write_sine};
use crate::core::audio::decode::reserve_samples;
use crate::core::audio::{decode_file, probe_duration_ms};
use crate::core::cancel::CancelFlag;
use crate::core::error::AppError;
use crate::core::types::Pcm16k;

#[test]
fn reservation_is_capped_by_a_day_and_by_file_size() {
    let rate = Pcm16k::RATE as usize;
    assert_eq!(reserve_samples(10.0, Some(10_000_000)), 11 * rate);
    assert_eq!(reserve_samples(1e17, None), 86_401 * rate);
    assert_eq!(reserve_samples(f64::INFINITY, None), 86_401 * rate);
    assert_eq!(reserve_samples(1e13, Some(500_000)), 1_001 * rate);
    assert_eq!(reserve_samples(-5.0, Some(1)), rate);
}

#[test]
fn stereo_44k_becomes_16k_mono() {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path().join("sine.wav");
    let frames = write_sine(&p, 44_100, 2, 10.0, 440.0);
    let mut calls = Vec::new();
    let pcm = decode_file(&p, &CancelFlag::new(), &mut |f| calls.push(f)).expect("decode");
    let expected = frames as f64 * 16_000.0 / 44_100.0;
    let err = (pcm.samples.len() as f64 - expected).abs() / expected;
    assert!(err < 0.001, "length {} vs {expected}", pcm.samples.len());
    let peak = pcm.samples.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!((peak - 0.5).abs() < 0.02, "peak {peak}");
    assert!(pcm.samples.iter().all(|v| (-1.0..=1.0).contains(v)));
    assert_eq!(probe_duration_ms(&p), Some(10_000));
    assert_eq!(calls.first(), Some(&0.0));
    assert_eq!(calls.last(), Some(&1.0));
    assert!(calls.windows(2).all(|w| w[0] <= w[1]), "{calls:?}");
}

#[test]
fn mono_16k_passes_through() {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path().join("mono16.wav");
    let frames = write_sine(&p, 16_000, 1, 3.0, 300.0);
    let pcm = decode_file(&p, &CancelFlag::new(), &mut |_| {}).expect("decode");
    assert_eq!(pcm.samples.len(), frames);
    let reader = hound::WavReader::open(&p).expect("open");
    for (got, raw) in pcm.samples.iter().zip(reader.into_samples::<i16>()) {
        let want = raw.expect("sample") as f32 / 32_768.0;
        assert!((got - want).abs() < 1e-6);
    }
    assert_eq!(pcm.duration_ms(), 3_000);
}

/// A header claiming ~3 billion years must not abort on the up-front allocation.
#[cfg(target_os = "macos")]
#[test]
fn aac_mkv_decodes_with_sane_progress_and_bounded_reservation() {
    use super::fixtures::aac_blocks;

    let dir = tempfile::tempdir().expect("tempdir");
    let (blocks, asc) = aac_blocks(dir.path(), 20.0);
    let dur_ms = blocks.len() as f64 * 1024.0 * 1000.0 / 48_000.0;

    let ok = dir.path().join("aac.mkv");
    write_mkv(&ok, "A_AAC", Some(&asc), 48_000, &blocks, dur_ms);
    let probe = probe_duration_ms(&ok).expect("probe");
    assert!((probe as f64 - dur_ms).abs() <= 1.0, "probe {probe} vs {dur_ms}");
    let mut seen = Vec::new();
    let pcm = decode_file(&ok, &CancelFlag::new(), &mut |f| seen.push(f)).expect("decode");
    let err = (pcm.samples.len() as f64 - 320_000.0).abs() / 320_000.0;
    assert!(err < 0.01, "length {}", pcm.samples.len());
    // A fast decode may report only the ends; anything between must not be pinned at 0.999.
    let middle: Vec<f32> = seen.iter().copied().filter(|f| *f > 0.0 && *f < 1.0).collect();
    assert!(middle.len() < 2 || middle[0] < 0.9, "progress jumped to the end: {seen:?}");

    let huge = dir.path().join("huge.mkv");
    write_mkv(&huge, "A_AAC", Some(&asc), 48_000, &blocks, 1e17);
    let pcm = decode_file(&huge, &CancelFlag::new(), &mut |_| {}).expect("decode huge");
    let err = (pcm.samples.len() as f64 - 320_000.0).abs() / 320_000.0;
    assert!(err < 0.01, "length {}", pcm.samples.len());
}

#[test]
fn undecodable_audio_codec_is_not_no_audio_track() {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path().join("ac3.mkv");
    write_mkv(&p, "A_AC3", None, 48_000, &pcm_blocks(1), 1_000.0);
    let result = decode_file(&p, &CancelFlag::new(), &mut |_| {});
    if crate::core::audio::external::ffmpeg_available() {
        assert!(matches!(result, Err(AppError::Decode(_))), "{result:?}");
    } else {
        assert!(
            matches!(&result, Err(AppError::UnsupportedAudio(d)) if d.starts_with("unknown audio codec")),
            "{result:?}"
        );
    }
}

#[test]
fn canceled_before_start() {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path().join("c.wav");
    write_sine(&p, 16_000, 1, 1.0, 300.0);
    let cancel = CancelFlag::new();
    cancel.cancel();
    assert!(matches!(decode_file(&p, &cancel, &mut |_| {}), Err(AppError::Canceled)));
}

#[test]
fn canceled_midway_stops_or_finishes_without_panic() {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path().join("long.wav");
    write_sine(&p, 48_000, 2, 30.0, 300.0);
    let cancel = CancelFlag::new();
    let c2 = cancel.clone();
    let result = decode_file(&p, &cancel, &mut |f| {
        if f > 0.0 {
            c2.cancel();
        }
    });
    assert!(matches!(result, Err(AppError::Canceled) | Ok(_)));
}

#[test]
fn missing_file_is_io_error() {
    let p = PathBuf::from("/definitely/not/here/x.mp4");
    assert!(matches!(decode_file(&p, &CancelFlag::new(), &mut |_| {}), Err(AppError::Io(_))));
    assert_eq!(probe_duration_ms(&p), None);
}

#[test]
fn garbage_is_an_error_not_a_panic() {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path().join("junk.mp3");
    std::fs::write(&p, vec![0x5Au8; 4096]).expect("write");
    // A converter may read it as raw noise; otherwise it must be a typed error.
    if let Err(e) = decode_file(&p, &CancelFlag::new(), &mut |_| {}) {
        assert!(
            matches!(
                e,
                AppError::Decode(_) | AppError::UnsupportedAudio(_) | AppError::NoAudioTrack
            ),
            "{e:?}"
        );
    }
}

/// CAF is not a symphonia container, so this exercises the converter and the WAV reader.
#[cfg(target_os = "macos")]
#[test]
fn caf_goes_through_external_converter() {
    use crate::core::audio::is_media_file;

    let dir = tempfile::tempdir().expect("tempdir");
    let wav = dir.path().join("src.wav");
    write_sine(&wav, 44_100, 2, 5.0, 440.0);
    let caf = dir.path().join("Запись.CAF");
    let status = std::process::Command::new("/usr/bin/afconvert")
        .args(["-f", "caff", "-d", "LEI16@22050"])
        .arg(&wav)
        .arg(&caf)
        .status()
        .expect("run afconvert");
    assert!(status.success());
    assert!(is_media_file(&caf));
    assert_eq!(
        probe_duration_ms(&caf),
        None,
        "symphonia must not open CAF, or this test misses the fallback"
    );
    let mut last = 0.0;
    let pcm =
        decode_file(&caf, &CancelFlag::new(), &mut |f| last = f).expect("decode via fallback");
    let err = (pcm.samples.len() as f64 - 80_000.0).abs() / 80_000.0;
    assert!(err < 0.001, "length {}", pcm.samples.len());
    let peak = pcm.samples.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!((peak - 0.5).abs() < 0.03, "peak {peak}");
    assert_eq!(last, 1.0);
}
