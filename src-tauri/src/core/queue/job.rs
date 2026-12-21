use std::path::Path;
use std::time::UNIX_EPOCH;

use crate::core::audio;
use crate::core::types::{now_secs, Job, JobStatus, Ms};

/// Container headers sometimes report absurd durations; those are dropped.
const MAX_PROBED_MS: Ms = 48 * 3_600_000;

/// Size and mtime (unix seconds).
pub(super) fn file_stamp(path: &Path) -> std::io::Result<(u64, u64)> {
    let meta = std::fs::metadata(path)?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    Ok((meta.len(), mtime))
}

pub(super) fn file_title(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}

pub(super) fn new_job(path: &Path, model_id: &str) -> Job {
    let (file_size, file_mtime) = file_stamp(path).unwrap_or((0, 0));
    Job {
        id: uuid::Uuid::new_v4().to_string(),
        source_path: path.to_string_lossy().into_owned(),
        title: file_title(path),
        status: JobStatus::Queued,
        progress: 0.0,
        duration_ms: None,
        model_id: model_id.to_string(),
        error: None,
        warning: None,
        added_at: now_secs(),
        started_at: None,
        finished_at: None,
        file_size,
        file_mtime,
        partial_text: String::new(),
    }
}

/// The duration comes from container metadata without decoding, so the UI
/// can estimate the whole queue up front.
pub(super) fn probe_duration(path: &Path) -> Option<Ms> {
    audio::probe_duration_ms(path).filter(|&ms| ms > 0 && ms < MAX_PROBED_MS)
}
