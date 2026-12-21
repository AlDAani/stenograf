use std::path::Path;

pub(super) fn write_sine(path: &Path, rate: u32, channels: u16, secs: f64, freq: f64) -> usize {
    let spec = hound::WavSpec {
        channels,
        sample_rate: rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = hound::WavWriter::create(path, spec).expect("create wav");
    let frames = (rate as f64 * secs) as usize;
    for i in 0..frames {
        let v = (0.5
            * (2.0 * std::f64::consts::PI * freq * i as f64 / rate as f64).sin()
            * 32_767.0) as i16;
        for _ in 0..channels {
            w.write_sample(v).expect("write sample");
        }
    }
    w.finalize().expect("finalize wav");
    frames
}

/// Minimal Matroska at the default 1 ms TimestampScale: one mono track
/// labelled `codec`, the given `(timestamp_ms, frame)` blocks and an Info
/// Duration of `duration_ms`.
pub(super) fn write_mkv(
    path: &Path,
    codec: &str,
    private: Option<&[u8]>,
    rate: u32,
    blocks: &[(u64, Vec<u8>)],
    duration_ms: f64,
) {
    fn el(id: &[u8], data: &[u8]) -> Vec<u8> {
        let mut v = id.to_vec();
        v.push(0x01); // 8-byte size vint
        v.extend_from_slice(&(data.len() as u64).to_be_bytes()[1..]);
        v.extend_from_slice(data);
        v
    }
    fn uint(x: u64) -> Vec<u8> {
        let b = x.to_be_bytes();
        let first = b.iter().position(|&c| c != 0).unwrap_or(7);
        b[first..].to_vec()
    }
    let ebml = el(
        b"\x1a\x45\xdf\xa3",
        &[el(b"\x42\x82", b"matroska"), el(b"\x42\x87", &uint(4)), el(b"\x42\x85", &uint(2))]
            .concat(),
    );
    let info = el(
        b"\x15\x49\xa9\x66",
        &[el(b"\x2a\xd7\xb1", &uint(1_000_000)), el(b"\x44\x89", &duration_ms.to_be_bytes())]
            .concat(),
    );
    let audio = el(
        b"\xe1",
        &[
            el(b"\xb5", &(rate as f64).to_be_bytes()),
            el(b"\x9f", &uint(1)),
            el(b"\x62\x64", &uint(16)),
        ]
        .concat(),
    );
    let mut track = [
        el(b"\xd7", &uint(1)),
        el(b"\x73\xc5", &uint(1)),
        el(b"\x83", &uint(2)),
        el(b"\x86", codec.as_bytes()),
    ]
    .concat();
    if let Some(p) = private {
        track.extend(el(b"\x63\xa2", p));
    }
    track.extend(audio);
    let tracks = el(b"\x16\x54\xae\x6b", &el(b"\xae", &track));
    let mut clusters = Vec::new();
    for group in blocks.chunks(100) {
        let ctime = group[0].0;
        let mut body = el(b"\xe7", &uint(ctime));
        for (ts, frame) in group {
            let mut block = vec![0x81];
            block.extend_from_slice(&((ts - ctime) as i16).to_be_bytes());
            block.push(0x80);
            block.extend_from_slice(frame);
            body.extend(el(b"\xa3", &block));
        }
        clusters.extend(el(b"\x1f\x43\xb6\x75", &body));
    }
    let segment = el(b"\x18\x53\x80\x67", &[info, tracks, clusters].concat());
    std::fs::write(path, [ebml, segment].concat()).expect("write mkv");
}

/// 100 ms blocks of 48 kHz mono s16le sine.
pub(super) fn pcm_blocks(secs: u32) -> Vec<(u64, Vec<u8>)> {
    (0..secs as u64 * 10)
        .map(|b| {
            let frame = (0..4_800u64)
                .flat_map(|k| {
                    let t = (b * 4_800 + k) as f64 / 48_000.0;
                    let v =
                        (0.5 * (2.0 * std::f64::consts::PI * 440.0 * t).sin() * 32_767.0) as i16;
                    v.to_le_bytes()
                })
                .collect();
            (b * 100, frame)
        })
        .collect()
}

/// 48 kHz mono AAC-LC encoded by afconvert and split from ADTS, plus its
/// AudioSpecificConfig.
#[cfg(target_os = "macos")]
pub(super) fn aac_blocks(dir: &Path, secs: f64) -> (Vec<(u64, Vec<u8>)>, Vec<u8>) {
    let wav = dir.join("aac-src.wav");
    write_sine(&wav, 48_000, 1, secs, 440.0);
    let adts = dir.join("a.aac");
    let status = std::process::Command::new("/usr/bin/afconvert")
        .args(["-f", "adts", "-d", "aac"])
        .arg(&wav)
        .arg(&adts)
        .status()
        .expect("run afconvert");
    assert!(status.success());
    let data = std::fs::read(&adts).expect("read adts");
    let mut blocks = Vec::new();
    let mut p = 0usize;
    while p + 7 <= data.len() {
        assert!(data[p] == 0xFF && data[p + 1] & 0xF0 == 0xF0, "ADTS sync");
        let header = if data[p + 1] & 1 == 1 { 7 } else { 9 };
        let len = ((data[p + 3] as usize & 3) << 11)
            | ((data[p + 4] as usize) << 3)
            | (data[p + 5] as usize >> 5);
        let ts = blocks.len() as u64 * 1024 * 1000 / 48_000;
        blocks.push((ts, data[p + header..p + len].to_vec()));
        p += len;
    }
    // AAC-LC (2), 48 kHz (index 3), mono.
    (blocks, vec![0x11, 0x88])
}
