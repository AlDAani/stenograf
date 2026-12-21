use crate::core::audio::wav::read_16k_mono;
use crate::core::cancel::CancelFlag;

fn spec(channels: u16, sample_rate: u32, bits: u16) -> hound::WavSpec {
    hound::WavSpec {
        channels,
        sample_rate,
        bits_per_sample: bits,
        sample_format: hound::SampleFormat::Int,
    }
}

#[test]
fn mono_16k_s16_reads_exactly() {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path().join("a.wav");
    let mut w = hound::WavWriter::create(&p, spec(1, 16_000, 16)).expect("create");
    let values: Vec<i16> = (0..16_001).map(|i| ((i * 37) % 65_536 - 32_768) as i16).collect();
    for v in &values {
        w.write_sample(*v).expect("write");
    }
    w.finalize().expect("finalize");
    let out = read_16k_mono(&p, &CancelFlag::new()).expect("read");
    assert_eq!(out.len(), values.len());
    for (o, v) in out.iter().zip(&values) {
        assert_eq!(*o, *v as f32 / 32_768.0);
    }
}

#[test]
fn stereo_8k_24bit_is_downmixed_and_resampled() {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path().join("b.wav");
    let mut w = hound::WavWriter::create(&p, spec(2, 8_000, 24)).expect("create");
    for _ in 0..8_000 {
        w.write_sample(1_000_000i32).expect("write");
        w.write_sample(-1_000_000i32).expect("write");
    }
    w.finalize().expect("finalize");
    let out = read_16k_mono(&p, &CancelFlag::new()).expect("read");
    assert_eq!(out.len(), 16_000);
    assert!(out.iter().all(|v| v.abs() < 1e-3), "channels should cancel out");
}

#[test]
fn garbage_header_is_an_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path().join("c.wav");
    std::fs::write(&p, b"RIFF\0\0\0\0WAVEjunk").expect("write");
    assert!(read_16k_mono(&p, &CancelFlag::new()).is_err());
}
