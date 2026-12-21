use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use transcribe_cpp::{CancelToken, Capabilities, Error as TcError, RunOptions, Transcript};

use super::chunk::chunk_segments;
use super::model::{map_err, Loaded};
use super::EngineProgress;
use crate::core::cancel::CancelFlag;
use crate::core::chunking;
use crate::core::error::{AppError, AppResult};
use crate::core::types::{Ms, Pcm16k, Segment};

const CHUNK_TARGET_SECS: f32 = 120.0;
const CHUNK_SEARCH_SECS: f32 = 8.0;

/// Whisper detects the language once per call, on its first 30 s window, and
/// keeps it for the rest of the call. Chunks this short give each window its own
/// detection, so a recording that switches language switches in the text too.
/// Every chunk but the last lands between 20 and 28 s.
const DETECT_CHUNK_TARGET_SECS: f32 = 28.0;

/// Under 100 ms there is no speech worth a model call.
const MIN_CHUNK_SAMPLES: usize = 1_600;

const CANCEL_POLL: Duration = Duration::from_millis(50);

pub(super) struct Recognized {
    pub segments: Vec<Segment>,
    pub language: Option<String>,
}

pub(super) fn recognize(
    loaded: &mut Loaded,
    model_path: &Path,
    pcm: &Pcm16k,
    options: &RunOptions,
    cancel: &CancelFlag,
    on_progress: &mut dyn FnMut(EngineProgress),
) -> AppResult<Recognized> {
    let detects = options.language.is_none() && loaded.caps.supports_language_detect;
    let chunks = chunking::plan_chunks(
        &pcm.samples,
        chunk_target_secs(&loaded.caps, detects),
        CHUNK_SEARCH_SECS,
    );
    let total = pcm.samples.len().max(1);

    loaded.cancel_token.reset();
    let token = loaded.cancel_token.clone();
    let recognized = with_cancel_watcher(cancel, &token, || {
        let mut segments = Vec::new();
        let mut heard = LanguageTally::default();
        for chunk in &chunks {
            if cancel.is_canceled() {
                return Err(AppError::Canceled);
            }
            let start = chunk.start.min(pcm.samples.len());
            let end = chunk.end.min(pcm.samples.len()).max(start);
            let offset_ms = samples_to_ms(start);

            let mut chunk_segs = Vec::new();
            if end - start >= MIN_CHUNK_SAMPLES {
                let samples = &pcm.samples[start..end];
                if let Some(t) = run_chunk(loaded, samples, options, offset_ms, cancel, model_path)?
                {
                    chunk_segs =
                        chunk_segments(&t, offset_ms, samples_to_ms(end), loaded.is_gigaam);
                    heard.add(t.language.as_deref(), &chunk_segs);
                }
            }

            let new_text = chunk_segs.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join(" ");
            segments.extend(chunk_segs);
            on_progress(EngineProgress {
                fraction: (end as f32 / total as f32).clamp(0.0, 1.0),
                new_text,
            });
        }
        if cancel.is_canceled() {
            return Err(AppError::Canceled);
        }
        Ok(Recognized { segments, language: heard.main() })
    })?;

    if chunks.is_empty() {
        on_progress(EngineProgress { fraction: 1.0, new_text: String::new() });
    }
    Ok(recognized)
}

fn run_chunk(
    loaded: &mut Loaded,
    samples: &[f32],
    options: &RunOptions,
    offset_ms: Ms,
    cancel: &CancelFlag,
    model_path: &Path,
) -> AppResult<Option<Transcript>> {
    match loaded.session.run(samples, options) {
        Ok(t) => Ok(Some(t)),
        Err(TcError::OutputTruncated { partial, .. })
        | Err(TcError::OutputRepetition { partial, .. }) => {
            log::warn!("engine: chunk at {offset_ms} ms decoded partially");
            Ok(partial.map(|p| *p))
        }
        Err(TcError::InputTooShort(_)) => Ok(None),
        Err(_) if cancel.is_canceled() => Err(AppError::Canceled),
        Err(e) => Err(map_err(e, model_path)),
    }
}

/// `plan_chunks` may stretch a chunk to 1.5x the target, so stay well inside
/// the model's audio limit when it has one.
pub(super) fn chunk_target_secs(caps: &Capabilities, detects_language: bool) -> f32 {
    let target = if detects_language { DETECT_CHUNK_TARGET_SECS } else { CHUNK_TARGET_SECS };
    if caps.max_audio_ms == 0 {
        return target;
    }
    let limit = caps.max_audio_ms as f32 / 1000.0;
    target.min((limit / 1.6).max(CHUNK_SEARCH_SECS * 2.0))
}

/// The transcript's language is the one most of its text was heard in, not
/// whichever came first.
#[derive(Default)]
pub(super) struct LanguageTally(Vec<(String, usize)>);

impl LanguageTally {
    pub(super) fn add(&mut self, language: Option<&str>, segments: &[Segment]) {
        let Some(language) = language.map(str::trim).filter(|l| !l.is_empty()) else {
            return;
        };
        let chars: usize = segments.iter().map(|s| s.text.chars().count()).sum();
        match self.0.iter_mut().find(|(l, _)| l == language) {
            Some((_, n)) => *n += chars,
            None => self.0.push((language.to_string(), chars)),
        }
    }

    /// Ties go to the language heard first.
    pub(super) fn main(self) -> Option<String> {
        let mut best: Option<(String, usize)> = None;
        for (language, n) in self.0 {
            if best.as_ref().is_none_or(|(_, b)| n > *b) {
                best = Some((language, n));
            }
        }
        best.map(|(l, _)| l)
    }
}

/// Forwards the app's cancel flag into the native run while `body` runs, so a
/// long chunk stops mid-way instead of finishing first.
pub(super) fn with_cancel_watcher<R>(
    cancel: &CancelFlag,
    token: &CancelToken,
    body: impl FnOnce() -> R,
) -> R {
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        // Must fire on a panic in `body` too: the scope joins the watcher before
        // re-raising, so a watcher still looping would hang the worker and the
        // queue's catch_unwind would never run.
        let _stop_watcher = SetOnDrop(&done);
        scope.spawn(|| {
            while !done.load(Ordering::SeqCst) {
                if cancel.is_canceled() {
                    token.cancel();
                    break;
                }
                std::thread::sleep(CANCEL_POLL);
            }
        });
        body()
    })
}

struct SetOnDrop<'a>(&'a AtomicBool);

impl Drop for SetOnDrop<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

fn samples_to_ms(samples: usize) -> Ms {
    (samples as u64 * 1000) / Pcm16k::RATE as u64
}
