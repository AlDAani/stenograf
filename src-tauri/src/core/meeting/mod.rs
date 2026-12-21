//! Turns a two-track meeting recording (me.wav = microphone, them.wav = call audio,
//! same timeline) into one transcript with speakers.

mod echo;
mod merge;
#[cfg(test)]
mod tests;

use std::path::Path;
use std::time::Instant;

use super::audio::decode_file;
use super::cancel::CancelFlag;
use super::diarize;
use super::engine::Engine;
use super::error::{AppError, AppResult};
use super::types::{ModelInfo, Pcm16k, Segment};

pub const ME_FILE: &str = "me.wav";
pub const THEM_FILE: &str = "them.wav";
pub const SPEAKER_ME: &str = "me";
pub const SPEAKER_THEM: &str = "them";

#[derive(Debug, Clone)]
pub struct MeetingOutput {
    /// Both tracks merged by start time; speaker is "me", "them" or "them:N".
    pub segments: Vec<Segment>,
    pub duration_ms: u64,
    pub speakers_on_call: usize,
    pub processing_seconds: f64,
    pub echo_dropped: usize,
}

fn load(path: &Path, cancel: &CancelFlag) -> AppResult<Option<Pcm16k>> {
    if !path.is_file() {
        return Ok(None);
    }
    let pcm = decode_file(path, cancel, &mut |_| {})?;
    Ok((!pcm.samples.is_empty() && !echo::is_silent(&pcm)).then_some(pcm))
}

/// `diarizer`: Sortformer model path; None keeps the call side as plain "them".
/// `on_progress` gets 0.0..=1.0 over the whole meeting.
pub fn transcribe_meeting(
    dir: &Path,
    engine: &mut Engine,
    model: &ModelInfo,
    model_path: &Path,
    diarizer: Option<&Path>,
    cancel: &CancelFlag,
    on_progress: &mut dyn FnMut(f32),
) -> AppResult<MeetingOutput> {
    let started = Instant::now();
    let mic = load(&dir.join(ME_FILE), cancel)?;
    let call = load(&dir.join(THEM_FILE), cancel)?;
    if mic.is_none() && call.is_none() {
        return Err(AppError::NoAudioTrack);
    }
    let len = |p: &Option<Pcm16k>| p.as_ref().map_or(0, |p| p.samples.len()) as f32;
    let total = (len(&mic) + len(&call)).max(1.0);
    let mic_share = len(&mic) / total;

    let mut run = |pcm: &Pcm16k, offset: f32, share: f32| -> AppResult<Vec<Segment>> {
        let out = engine.transcribe(model, model_path, pcm, "auto", cancel, &mut |p| {
            on_progress(offset + share * p.fraction.clamp(0.0, 1.0))
        })?;
        Ok(out.segments)
    };
    let mut me = match &mic {
        Some(pcm) => merge::with_speaker(run(pcm, 0.0, mic_share)?, SPEAKER_ME),
        None => Vec::new(),
    };
    let mut them = match &call {
        Some(pcm) => merge::with_speaker(run(pcm, mic_share, 1.0 - mic_share)?, SPEAKER_THEM),
        None => Vec::new(),
    };

    let mut speakers_on_call = usize::from(!them.is_empty());
    if let (Some(model), Some(pcm)) = (diarizer, &call) {
        let turns = diarize::diarize(pcm, model)?;
        speakers_on_call = diarize::assign(&mut them, &turns);
    }

    let mut echo_dropped = 0;
    if let (Some(mic), Some(call)) = (&mic, &call) {
        let (kept, by_text) = echo::drop_echo(me, &them);
        let (kept, by_level) = echo::drop_bleed(kept, mic, call);
        me = kept;
        echo_dropped = by_text + by_level;
    }
    on_progress(1.0);

    let duration_ms = mic.iter().chain(call.iter()).map(Pcm16k::duration_ms).max().unwrap_or(0);
    Ok(MeetingOutput {
        segments: merge::merge(me, them),
        duration_ms,
        speakers_on_call,
        processing_seconds: started.elapsed().as_secs_f64(),
        echo_dropped,
    })
}
