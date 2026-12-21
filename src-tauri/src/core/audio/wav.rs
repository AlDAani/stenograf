//! RIFF/WAVE reader for the converter's output.

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use super::resample::MonoTo16k;
use crate::core::cancel::CancelFlag;
use crate::core::error::{AppError, AppResult};

const FORMAT_PCM: u16 = 1;
const FORMAT_FLOAT: u16 = 3;
const FORMAT_EXTENSIBLE: u16 = 0xFFFE;

#[derive(Debug, Clone, Copy)]
struct Fmt {
    format: u16,
    channels: u16,
    rate: u32,
    bits: u16,
}

fn bad(msg: &str) -> AppError {
    AppError::Decode(format!("WAV: {msg}"))
}

fn read_u16(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn read_u32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// PCM 8/16/24/32-bit or float 32/64, any channel count and rate, streamed in blocks.
pub(super) fn read_16k_mono(path: &Path, cancel: &CancelFlag) -> AppResult<Vec<f32>> {
    let file = File::open(path)?;
    let file_len = file.metadata()?.len();
    let mut r = BufReader::with_capacity(1 << 16, file);
    let (fmt, data_len) = read_header(&mut r, file_len)?;

    let bytes_per_sample = (fmt.bits as usize).div_ceil(8);
    let supported = matches!(
        (fmt.format, fmt.bits),
        (FORMAT_PCM, 8)
            | (FORMAT_PCM, 16)
            | (FORMAT_PCM, 24)
            | (FORMAT_PCM, 32)
            | (FORMAT_FLOAT, 32)
            | (FORMAT_FLOAT, 64)
    );
    if !supported || fmt.channels == 0 {
        return Err(bad("unsupported sample format"));
    }
    let channels = fmt.channels as usize;
    let frame_bytes = bytes_per_sample * channels;
    let total_frames = data_len / frame_bytes as u64;

    let mut out =
        Vec::with_capacity((total_frames as f64 * 16_000.0 / fmt.rate.max(1) as f64) as usize + 16);
    let mut rs = MonoTo16k::new(fmt.rate)?;
    let mut left = total_frames * frame_bytes as u64;
    let mut block = vec![0u8; frame_bytes * 16_384];
    let mut mono = Vec::with_capacity(16_384);
    let scale = 1.0 / channels as f32;
    while left > 0 {
        if cancel.is_canceled() {
            return Err(AppError::Canceled);
        }
        let want = (block.len() as u64).min(left) as usize;
        let got = read_up_to(&mut r, &mut block[..want])?;
        let got = got - got % frame_bytes;
        if got == 0 {
            break;
        }
        left -= got as u64;
        mono.clear();
        for frame in block[..got].chunks_exact(frame_bytes) {
            let sum: f32 =
                frame.chunks_exact(bytes_per_sample).map(|s| sample_to_f32(s, fmt)).sum();
            mono.push(sum * scale);
        }
        rs.push(&mono, &mut out)?;
    }
    rs.finish(&mut out)?;
    Ok(out)
}

/// Leaves `r` at the first sample; the `u64` is the data size in bytes.
fn read_header(r: &mut BufReader<File>, file_len: u64) -> AppResult<(Fmt, u64)> {
    let mut riff = [0u8; 12];
    r.read_exact(&mut riff).map_err(|_| bad("file too short"))?;
    if &riff[0..4] != b"RIFF" || &riff[8..12] != b"WAVE" {
        return Err(bad("bad header"));
    }

    let mut fmt: Option<Fmt> = None;
    let mut pos: u64 = 12;
    let data_len = loop {
        let mut head = [0u8; 8];
        r.read_exact(&mut head).map_err(|_| bad("no data chunk"))?;
        pos += 8;
        let id = [head[0], head[1], head[2], head[3]];
        let size = read_u32(&head, 4) as u64;
        if &id == b"data" {
            let remaining = file_len.saturating_sub(pos);
            // Streaming writers leave 0 or 0xFFFFFFFF here: read to the end.
            break if size == 0 || size == u32::MAX as u64 || size > remaining {
                remaining
            } else {
                size
            };
        }
        let padding = (size & 1) as i64;
        if &id == b"fmt " {
            if !(16..=1024).contains(&size) {
                return Err(bad("bad fmt chunk"));
            }
            let mut body = vec![0u8; size as usize];
            r.read_exact(&mut body).map_err(|_| bad("truncated fmt chunk"))?;
            let mut format = read_u16(&body, 0);
            if format == FORMAT_EXTENSIBLE && body.len() >= 26 {
                // The sub-format GUID starts with the real format tag.
                format = read_u16(&body, 24);
            }
            fmt = Some(Fmt {
                format,
                channels: read_u16(&body, 2),
                rate: read_u32(&body, 4),
                bits: read_u16(&body, 14),
            });
            if padding > 0 {
                r.seek_relative(padding)?;
            }
        } else {
            r.seek_relative(size as i64 + padding)?;
        }
        pos += size + padding as u64;
        if pos >= file_len {
            return Err(bad("no data chunk"));
        }
    };
    let fmt = fmt.ok_or_else(|| bad("no fmt chunk"))?;
    Ok((fmt, data_len))
}

fn read_up_to(r: &mut impl Read, buf: &mut [u8]) -> AppResult<usize> {
    let mut filled = 0;
    while filled < buf.len() {
        match r.read(&mut buf[filled..]) {
            Ok(0) => break,
            Ok(n) => filled += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(AppError::Io(e)),
        }
    }
    Ok(filled)
}

fn sample_to_f32(b: &[u8], fmt: Fmt) -> f32 {
    match (fmt.format, fmt.bits) {
        (FORMAT_PCM, 8) => (b[0] as f32 - 128.0) / 128.0,
        (FORMAT_PCM, 16) => i16::from_le_bytes([b[0], b[1]]) as f32 / 32_768.0,
        (FORMAT_PCM, 24) => {
            let v = i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 8;
            v as f32 / 8_388_608.0
        }
        (FORMAT_PCM, 32) => i32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f32 / 2_147_483_648.0,
        (FORMAT_FLOAT, 32) => f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        (FORMAT_FLOAT, 64) => {
            f64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]) as f32
        }
        _ => 0.0,
    }
}
