use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::backend::JobBackend;
use super::job::{file_stamp, file_title};
use super::output::{auto_export, summarize};
use super::progress::{append_partial, Throttle};
use super::shared::Shared;
use super::worker::JobOutcome;
use crate::core::cancel::CancelFlag;
use crate::core::engine::{EngineOutput, EngineProgress};
use crate::core::error::{AppError, AppResult};
use crate::core::postprocess;
use crate::core::types::{now_secs, JobStatus, ModelInfo, Pcm16k, Segment, Settings, Transcript};

pub(super) fn process_job(
    shared: &Shared,
    backend: &mut dyn JobBackend,
    id: &str,
    cancel: &CancelFlag,
    bypass_skip: bool,
) -> JobOutcome {
    match run(shared, backend, id, cancel, bypass_skip) {
        Ok(outcome) => outcome,
        Err(AppError::Canceled) => JobOutcome::Canceled,
        Err(_) if cancel.is_canceled() => JobOutcome::Canceled,
        Err(e) => JobOutcome::Failed(e.info()),
    }
}

fn check_cancel(cancel: &CancelFlag) -> AppResult<()> {
    if cancel.is_canceled() {
        Err(AppError::Canceled)
    } else {
        Ok(())
    }
}

struct Run<'a> {
    shared: &'a Shared,
    id: &'a str,
    cancel: &'a CancelFlag,
}

fn run(
    shared: &Shared,
    backend: &mut dyn JobBackend,
    id: &str,
    cancel: &CancelFlag,
    bypass_skip: bool,
) -> AppResult<JobOutcome> {
    let Some(job) = shared.job(id) else {
        return Ok(JobOutcome::Canceled);
    };
    let settings = shared.settings.read().clone();
    let source = PathBuf::from(&job.source_path);
    let run = Run { shared, id, cancel };

    // The size and mtime are read now, not at queue time, so a file edited
    // after it was queued is not skipped by mistake.
    let stamp = current_stamp(&source)?;
    shared.update_job(id, false, |j| (j.file_size, j.file_mtime) = stamp);
    if settings.skip_unchanged
        && !bypass_skip
        && backend.find_unchanged(&job.source_path, stamp.0, stamp.1).is_some()
    {
        return Ok(JobOutcome::Skipped);
    }
    check_cancel(cancel)?;

    let (model, model_path) = backend.resolve_model(&job.model_id)?;
    check_cancel(cancel)?;

    let pcm = run.decode(backend, &source)?;
    check_cancel(cancel)?;
    let duration_ms = pcm.duration_ms();
    let output = run.transcribe(backend, &model, &model_path, &pcm, &settings.language)?;
    drop(pcm);
    check_cancel(cancel)?;

    let transcript = Transcript {
        id: job.id.clone(),
        source_path: job.source_path.clone(),
        title: file_title(&source),
        duration_ms,
        model_id: model.id.clone(),
        language: output.language,
        created_at: now_secs(),
        processing_seconds: output.processing_seconds,
        segments: apply_replacements(output.segments, &settings),
        edited: false,
        source_size: stamp.0,
        source_mtime: stamp.1,
    };
    // Once saved the job is Done, so a cancel or removal that arrived during
    // transcription must win here or it would leave files behind.
    check_cancel(cancel)?;
    backend.save(&transcript)?;

    let warning = auto_export(backend, &settings, &transcript, &source);
    Ok(JobOutcome::Done { summary: summarize(&transcript), warning })
}

fn current_stamp(source: &Path) -> AppResult<(u64, u64)> {
    let stamp = match file_stamp(source) {
        Ok(stamp) => stamp,
        Err(e) if e.kind() == ErrorKind::NotFound => {
            return Err(AppError::SourceMissing(source.display().to_string()));
        }
        Err(e) => return Err(AppError::Io(e)),
    };
    if source.is_dir() {
        return Err(AppError::SourceMissing(source.display().to_string()));
    }
    Ok(stamp)
}

fn apply_replacements(segments: Vec<Segment>, settings: &Settings) -> Vec<Segment> {
    if settings.replacements.is_empty() {
        segments
    } else {
        postprocess::apply_to_segments(&segments, &settings.replacements)
    }
}

impl Run<'_> {
    fn decode(&self, backend: &mut dyn JobBackend, source: &Path) -> AppResult<Pcm16k> {
        self.shared.update_job(self.id, true, |j| {
            j.status = JobStatus::Decoding;
            j.progress = 0.0;
            j.error = None;
            j.warning = None;
            j.started_at = Some(now_secs());
            j.finished_at = None;
            j.partial_text.clear();
        });
        self.shared.persist(true);
        let mut throttle = Throttle::new();
        let mut on_progress = |fraction: f32| {
            if throttle.ready() {
                self.shared.update_job(self.id, true, |j| j.progress = fraction.clamp(0.0, 1.0));
                self.shared.persist(false);
            }
        };
        backend.decode(source, self.cancel, &mut on_progress)
    }

    fn transcribe(
        &self,
        backend: &mut dyn JobBackend,
        model: &ModelInfo,
        model_path: &Path,
        pcm: &Pcm16k,
        language: &str,
    ) -> AppResult<EngineOutput> {
        self.shared.update_job(self.id, true, |j| {
            j.status = JobStatus::Transcribing;
            j.progress = 0.0;
            j.duration_ms = Some(pcm.duration_ms());
        });
        self.shared.persist(true);
        let mut throttle = Throttle::new();
        let mut on_progress = |p: EngineProgress| {
            // New text shows at once; bare progress is rate-limited.
            let has_text = !p.new_text.trim().is_empty();
            if throttle.ready() || has_text {
                self.shared.update_job(self.id, true, |j| {
                    // NaN would be saved as `null`, which fails to load back.
                    if p.fraction.is_finite() {
                        j.progress = p.fraction.clamp(0.0, 1.0);
                    }
                    append_partial(&mut j.partial_text, &p.new_text);
                });
                self.shared.persist(false);
            }
        };
        backend.transcribe(model, model_path, pcm, language, self.cancel, &mut on_progress)
    }
}
