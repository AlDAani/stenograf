use symphonia::core::codecs::CodecParameters;
use symphonia::core::units::TimeBase;

use super::fixtures::{pcm_blocks, write_mkv};
use crate::core::audio::probe::track_duration_secs;
use crate::core::audio::probe_duration_ms;

#[test]
fn matroska_duration_counts_timestamp_ticks() {
    let mut mkv = CodecParameters::new();
    mkv.with_sample_rate(48_000)
        .with_time_base(TimeBase::new(1_000_000, 1_000_000_000))
        .with_n_frames(60_053);
    let d = track_duration_secs(&mkv).expect("duration");
    assert!((d - 60.053).abs() < 1e-9, "{d}");
}

#[test]
fn he_aac_duration_uses_mdhd_timescale_not_codec_rate() {
    let mut he = CodecParameters::new();
    he.with_sample_rate(24_000).with_time_base(TimeBase::new(1, 48_000)).with_n_frames(48_000 * 90);
    assert_eq!(track_duration_secs(&he), Some(90.0));
}

#[test]
fn duration_without_time_base_counts_samples() {
    let mut raw = CodecParameters::new();
    raw.with_sample_rate(8_000).with_n_frames(16_000);
    assert_eq!(track_duration_secs(&raw), Some(2.0));
    assert_eq!(track_duration_secs(&CodecParameters::new()), None);
}

#[test]
fn mkv_probe_uses_time_base() {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path().join("pcm.mkv");
    write_mkv(&p, "A_PCM/INT/LIT", None, 48_000, &pcm_blocks(10), 10_000.0);
    assert_eq!(probe_duration_ms(&p), Some(10_000));
}
