//! Event names match `src/lib/api.ts`.

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::core::queue::QueueEvents;
use crate::core::types::{DownloadProgress, Job, TranscriptSummary};

pub const JOB_UPDATED: &str = "job-updated";
pub const QUEUE_CHANGED: &str = "queue-changed";
pub const TRANSCRIPT_READY: &str = "transcript-ready";
pub const QUEUE_RUNNING: &str = "queue-running";
pub const MODEL_DOWNLOAD: &str = "model-download";

/// A failed emit is only logged: the UI re-reads state anyway.
pub fn emit<S: Serialize + Clone>(app: &AppHandle, event: &str, payload: S) {
    if let Err(e) = app.emit(event, payload) {
        log::warn!("cannot emit {event}: {e}");
    }
}

pub fn emit_download(app: &AppHandle, progress: &DownloadProgress) {
    emit(app, MODEL_DOWNLOAD, progress);
}

pub struct TauriEvents {
    app: AppHandle,
}

impl TauriEvents {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl QueueEvents for TauriEvents {
    fn job_updated(&self, job: &Job) {
        emit(&self.app, JOB_UPDATED, job);
    }

    fn queue_changed(&self, jobs: &[Job]) {
        emit(&self.app, QUEUE_CHANGED, jobs);
    }

    fn transcript_ready(&self, summary: &TranscriptSummary) {
        emit(&self.app, TRANSCRIPT_READY, summary);
    }

    fn running_changed(&self, running: bool) {
        super::activity::set_busy(running);
        emit(&self.app, QUEUE_RUNNING, running);
    }
}
