use std::path::Path;

use super::external;
use super::probe;
use super::progress::Progress;
use crate::core::cancel::CancelFlag;
use crate::core::error::{AppError, AppResult};

/// Symphonia read the container but found nothing it can decode. A converter
/// may still find AC-3, E-AC-3 or DTS (symphonia lists them with a null
/// codec); only its positive "no audio stream" makes this `NoAudioTrack`.
pub(super) fn after_no_audio(
    path: &Path,
    cancel: &CancelFlag,
    progress: &mut Progress,
    unknown_audio: bool,
) -> AppResult<Vec<f32>> {
    external::convert(path, cancel, progress, None, !unknown_audio).map_err(|e| {
        log::info!("fallback for {} after 'no audio': {e}", path.display());
        let reason = if unknown_audio { "unknown audio codec" } else { "no decodable audio track" };
        with_reason(reason, e)
    })
}

pub(super) fn after_unsupported(
    path: &Path,
    cancel: &CancelFlag,
    progress: &mut Progress,
    reason: &str,
) -> AppResult<Vec<f32>> {
    log::info!("symphonia cannot decode {}: {reason}; trying external converter", path.display());
    let hint = probe::duration_secs(path);
    external::convert(path, cancel, progress, hint, false).map_err(|e| with_reason(reason, e))
}

pub(super) fn with_reason(reason: &str, err: AppError) -> AppError {
    let join = |detail: String| {
        if detail.is_empty() {
            reason.to_string()
        } else {
            format!("{reason}; {detail}")
        }
    };
    match err {
        AppError::Decode(d) => AppError::Decode(join(d)),
        AppError::UnsupportedAudio(d) => AppError::UnsupportedAudio(join(d)),
        other => other,
    }
}
