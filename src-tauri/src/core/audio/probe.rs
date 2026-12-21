use std::fs::File;
use std::path::Path;

use symphonia::core::codecs::{CodecParameters, CODEC_TYPE_NULL};
use symphonia::core::formats::{FormatOptions, FormatReader, Track};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use super::decode::Fail;
use crate::core::error::AppError;

pub(super) fn duration_secs(path: &Path) -> Option<f64> {
    let format = open_format(path).ok()?;
    let track = pick_audio_track(format.tracks())?;
    track_duration_secs(&track.codec_params)
}

pub(super) fn open_format(path: &Path) -> Result<Box<dyn FormatReader>, Fail> {
    // Opened here so a missing file is an IO error, not a reason to run a converter.
    let file = File::open(path).map_err(|e| Fail::App(AppError::Io(e)))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(&ext.to_ascii_lowercase());
    }
    // Gapless trims AAC/MP3 encoder delay and padding, so timestamps line up with the video.
    let format_opts = FormatOptions { enable_gapless: true, ..Default::default() };
    symphonia::default::get_probe()
        .format(&hint, mss, &format_opts, &MetadataOptions::default())
        .map(|probed| probed.format)
        .map_err(|e| Fail::Unsupported(format!("container not recognized ({e})")))
}

/// Video tracks come with `CODEC_TYPE_NULL`, so a known codec with a sample
/// rate is preferred, then any known codec.
pub(super) fn pick_audio_track(tracks: &[Track]) -> Option<&Track> {
    tracks
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL && t.codec_params.sample_rate.is_some())
        .or_else(|| tracks.iter().find(|t| t.codec_params.codec != CODEC_TYPE_NULL))
}

/// A null-codec track with a sample rate or channels is audio symphonia
/// cannot decode (A_AC3, A_DTS in Matroska), not the absence of audio.
pub(super) fn has_unknown_audio(tracks: &[Track]) -> bool {
    tracks.iter().any(|t| {
        t.codec_params.codec == CODEC_TYPE_NULL
            && (t.codec_params.sample_rate.is_some() || t.codec_params.channels.is_some())
    })
}

/// `n_frames` is in time-base units, not always samples: Matroska counts
/// TimestampScale ticks, MP4 the `mdhd` timescale (which differs from the
/// codec rate for HE-AAC). The sample rate is only a fallback.
pub(super) fn track_duration_secs(params: &CodecParameters) -> Option<f64> {
    let frames = params.n_frames?;
    let secs = if let Some(tb) = params.time_base.filter(|tb| tb.numer > 0 && tb.denom > 0) {
        let t = tb.calc_time(frames);
        t.seconds as f64 + t.frac
    } else {
        let rate = params.sample_rate.filter(|r| *r > 0)?;
        frames as f64 / rate as f64
    };
    secs.is_finite().then_some(secs)
}
