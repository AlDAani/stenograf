use std::path::Path;

use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::errors::Error as SymError;

use super::probe::{has_unknown_audio, open_format, pick_audio_track, track_duration_secs};
use super::progress::Progress;
use super::resample::MonoTo16k;
use crate::core::cancel::CancelFlag;
use crate::core::error::AppError;
use crate::core::types::Pcm16k;

/// Why the symphonia path stopped; decides whether a converter is tried.
#[derive(Debug)]
pub(super) enum Fail {
    /// Final: canceled, or the file cannot be opened at all.
    App(AppError),
    NoAudio {
        unknown_audio: bool,
    },
    Unsupported(String),
}

const MAX_CONSECUTIVE_DEMUX_ERRORS: u32 = 64;

const MAX_RESERVE_SECS: f64 = 24.0 * 3600.0;
/// 4 kbit/s: a header claiming more seconds than the file size allows at
/// this bitrate is broken.
const MIN_BYTES_PER_SEC: f64 = 500.0;

/// Container metadata is untrusted: the reservation is capped by a day and by
/// what the file's size can hold, so a corrupt header cannot ask for terabytes.
pub(super) fn reserve_samples(duration_secs: f64, file_len: Option<u64>) -> usize {
    let mut secs = duration_secs.clamp(0.0, MAX_RESERVE_SECS);
    if let Some(len) = file_len {
        secs = secs.min(len as f64 / MIN_BYTES_PER_SEC);
    }
    // At most a day: 16 000 * 86 400 + 16 000 < 2^31, so this fits usize everywhere.
    (secs * Pcm16k::RATE as f64) as usize + Pcm16k::RATE as usize
}

pub(super) fn decode_symphonia(
    path: &Path,
    cancel: &CancelFlag,
    progress: &mut Progress,
) -> Result<Vec<f32>, Fail> {
    let mut format = open_format(path)?;
    let Some(track) = pick_audio_track(format.tracks()) else {
        return Err(Fail::NoAudio { unknown_audio: has_unknown_audio(format.tracks()) });
    };
    let track_id = track.id;
    let params = track.codec_params.clone();

    let mut decoder = symphonia::default::get_codecs()
        .make(&params, &DecoderOptions::default())
        .map_err(|e| Fail::Unsupported(format!("codec not supported ({e})")))?;

    let duration_secs = track_duration_secs(&params).filter(|d| *d > 0.0);
    let time_base = params.time_base.filter(|tb| tb.numer > 0 && tb.denom > 0);

    let mut out: Vec<f32> = Vec::new();
    if let Some(d) = duration_secs {
        // Reserved once so a 3-hour file never needs twice its size while the
        // vector grows. `try_reserve`, because a failed `reserve` aborts the process.
        let file_len = std::fs::metadata(path).ok().map(|m| m.len());
        let want = reserve_samples(d, file_len);
        if let Err(e) = out.try_reserve(want) {
            log::warn!("cannot pre-allocate {want} samples for {}: {e}", path.display());
        }
    }

    let mut resampler: Option<MonoTo16k> = None;
    let mut sample_buf: Option<SampleBuffer<f32>> = None;
    let mut mono: Vec<f32> = Vec::new();
    let mut decoded_frames: u64 = 0;
    let mut skipped_packets: u64 = 0;
    let mut demux_errors_in_row: u32 = 0;
    let mut last_error: Option<String> = None;

    loop {
        if cancel.is_canceled() {
            return Err(Fail::App(AppError::Canceled));
        }
        let packet = match format.next_packet() {
            Ok(p) => {
                demux_errors_in_row = 0;
                p
            }
            Err(SymError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            // Chained streams changed the track list: the first track is what we want.
            Err(SymError::ResetRequired) => break,
            Err(SymError::DecodeError(e)) => {
                demux_errors_in_row += 1;
                last_error = Some(e.to_string());
                if demux_errors_in_row >= MAX_CONSECUTIVE_DEMUX_ERRORS {
                    log::warn!("too many demux errors in {}, stopping: {e}", path.display());
                    break;
                }
                continue;
            }
            Err(e) => {
                if decoded_frames > 0 {
                    log::warn!("stopping early in {}: {e}", path.display());
                    break;
                }
                return Err(Fail::Unsupported(format!("read error ({e})")));
            }
        };
        if packet.track_id() != track_id {
            continue;
        }

        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(SymError::ResetRequired) => {
                decoder.reset();
                continue;
            }
            // One bad packet is skipped; a stream where nothing decodes goes
            // to the converter below.
            Err(e) => {
                skipped_packets += 1;
                last_error = Some(e.to_string());
                continue;
            }
        };

        let spec = *decoded.spec();
        let frames = decoded.frames();
        if frames == 0 || spec.rate == 0 {
            continue;
        }
        let channels = spec.channels.count().max(1);

        // Capacity counts samples, not frames.
        let need = frames * channels;
        if sample_buf.as_ref().map(|b| b.capacity() < need).unwrap_or(true) {
            let cap_frames = decoded.capacity().max(frames) as u64;
            sample_buf = Some(SampleBuffer::<f32>::new(cap_frames, spec));
        }
        let Some(buf) = sample_buf.as_mut() else {
            continue;
        };
        buf.copy_interleaved_ref(decoded);
        downmix(buf.samples(), channels, &mut mono);

        if resampler.as_ref().map(MonoTo16k::input_rate) != Some(spec.rate) {
            if let Some(old) = resampler.take() {
                old.finish(&mut out).map_err(Fail::App)?;
            }
            resampler = Some(MonoTo16k::new(spec.rate).map_err(Fail::App)?);
        }
        if let Some(rs) = resampler.as_mut() {
            rs.push(&mono, &mut out).map_err(Fail::App)?;
        }
        decoded_frames += mono.len() as u64;

        if let Some(total) = duration_secs {
            let pos = match time_base {
                Some(tb) => {
                    let t = tb.calc_time(packet.ts());
                    t.seconds as f64 + t.frac
                }
                None => packet.ts() as f64 / spec.rate as f64,
            };
            progress.report((pos / total) as f32);
        }
    }

    if let Some(rs) = resampler {
        rs.finish(&mut out).map_err(Fail::App)?;
    }
    if decoded_frames == 0 && skipped_packets > 0 {
        let reason = last_error.unwrap_or_default();
        return Err(Fail::Unsupported(format!("no packet could be decoded ({reason})")));
    }
    if skipped_packets > 0 {
        log::warn!(
            "{}: skipped {skipped_packets} corrupt packets (last: {})",
            path.display(),
            last_error.unwrap_or_default()
        );
    }
    Ok(out)
}

pub(super) fn downmix(interleaved: &[f32], channels: usize, mono: &mut Vec<f32>) {
    mono.clear();
    if channels <= 1 {
        mono.extend_from_slice(interleaved);
        return;
    }
    let scale = 1.0 / channels as f32;
    mono.extend(interleaved.chunks_exact(channels).map(|frame| frame.iter().sum::<f32>() * scale));
}
