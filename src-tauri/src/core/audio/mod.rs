//! Any audio or video file -> mono 16 kHz f32 PCM. Symphonia first; an
//! external converter (ffmpeg, or afconvert on macOS) for what it cannot read.

mod decode;
mod external;
mod fallback;
mod probe;
mod progress;
mod resample;
mod wav;

#[cfg(test)]
mod tests;

use std::path::Path;

use super::cancel::CancelFlag;
use super::error::{AppError, AppResult};
use super::types::{Ms, Pcm16k};

use self::decode::Fail;
use self::progress::Progress;

pub const MEDIA_EXTENSIONS: &[&str] = &[
    "mp4", "m4v", "mov", "mkv", "webm", "avi", "wmv", "flv", "mpg", "mpeg", "ts", "mts", "m2ts",
    "3gp", "mp3", "m4a", "aac", "wav", "flac", "ogg", "oga", "opus", "wma", "aiff", "aif", "caf",
    "amr",
];

pub fn is_media_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| MEDIA_EXTENSIONS.iter().any(|m| m.eq_ignore_ascii_case(e)))
        .unwrap_or(false)
}

/// Decodes the first audio track. `on_progress` gets 0.0..=1.0 at most ~10
/// times a second and ends with exactly 1.0. Errors: `Canceled` within ~100 ms
/// of the flag, `Io` for an unreadable file, `NoAudioTrack` only when a
/// converter proved there is no audio, `UnsupportedAudio` when nothing
/// installed can read the codec, `Decode` otherwise.
pub fn decode_file(
    path: &Path,
    cancel: &CancelFlag,
    on_progress: &mut dyn FnMut(f32),
) -> AppResult<Pcm16k> {
    if cancel.is_canceled() {
        return Err(AppError::Canceled);
    }
    let mut progress = Progress::new(on_progress);
    progress.report(0.0);

    let samples = match decode::decode_symphonia(path, cancel, &mut progress) {
        Ok(samples) => samples,
        Err(Fail::App(e)) => return Err(e),
        Err(Fail::NoAudio { unknown_audio }) => {
            fallback::after_no_audio(path, cancel, &mut progress, unknown_audio)?
        }
        Err(Fail::Unsupported(reason)) => {
            fallback::after_unsupported(path, cancel, &mut progress, &reason)?
        }
    };
    progress.finish();
    Ok(Pcm16k { samples })
}

/// Duration from container metadata, without decoding. None if unknown.
pub fn probe_duration_ms(path: &Path) -> Option<Ms> {
    probe::duration_secs(path).map(|s| (s * 1000.0).round() as Ms)
}
