use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::core::error::AppResult;
use crate::core::library::{remove_stale_temps, write_atomic};
use crate::core::types::{Job, JobStatus};

/// Version 1 stored errors and export warnings as Russian text in `error`.
const QUEUE_FILE_VERSION: u32 = 2;

#[derive(Serialize)]
struct QueueFileOut<'a> {
    version: u32,
    jobs: &'a [Job],
}

#[derive(Deserialize)]
struct QueueFileIn {
    #[serde(default)]
    version: u32,
    jobs: Vec<Value>,
}

/// A missing file is an empty queue. A corrupt one is moved to `queue.json.bak`
/// so it is not overwritten. Jobs interrupted mid-run become Queued again.
pub(super) fn load_jobs(path: &Path) -> Vec<Job> {
    if let Some(dir) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        remove_stale_temps(dir);
    }
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == ErrorKind::NotFound => return Vec::new(),
        Err(e) => {
            log::warn!("queue: cannot read {}: {e}", path.display());
            return Vec::new();
        }
    };
    let file = match serde_json::from_slice::<QueueFileIn>(&bytes) {
        Ok(file) => file,
        Err(e) => {
            move_aside(path, &e.to_string());
            return Vec::new();
        }
    };
    // One unreadable job (a newer version's status, a hand edit) costs only
    // itself; the original file is kept as `.bak` before the next save.
    let mut dropped = 0usize;
    let mut jobs: Vec<Job> = file
        .jobs
        .into_iter()
        .filter_map(|mut raw| {
            if file.version < 2 {
                migrate_v1(&mut raw);
            }
            serde_json::from_value::<Job>(raw)
                .map_err(|e| {
                    dropped += 1;
                    log::warn!("queue: dropping an unreadable job in {}: {e}", path.display());
                })
                .ok()
        })
        .collect();
    if dropped > 0 {
        let backup = sibling_with_suffix(path, ".bak");
        if let Err(e) = std::fs::copy(path, &backup) {
            log::warn!("queue: cannot keep a copy at {}: {e}", backup.display());
        }
    }
    for job in &mut jobs {
        if matches!(job.status, JobStatus::Decoding | JobStatus::Transcribing) {
            job.status = JobStatus::Queued;
            job.progress = 0.0;
            job.started_at = None;
            job.finished_at = None;
        }
        job.partial_text.clear();
    }
    jobs
}

const V1_EXPORT_PREFIX: &str = "Расшифровка сохранена, но экспорт не удался: ";

/// A v1 `error` string becomes an `other` error, or an `export` warning on a
/// Done job, where it could only have come from a failed auto-export.
fn migrate_v1(raw: &mut Value) {
    let Some(obj) = raw.as_object_mut() else {
        return;
    };
    let Some(Value::String(text)) = obj.get("error").cloned() else {
        return;
    };
    let done = obj.get("status").and_then(Value::as_str) == Some("done");
    let (field, code, detail) = if done {
        let rest = text.strip_prefix(V1_EXPORT_PREFIX).unwrap_or(&text);
        ("warning", "export", Some(rest).filter(|s| !s.is_empty()))
    } else {
        ("error", "other", Some(text.as_str()))
    };
    let migrated = serde_json::json!({ "code": code, "detail": detail });
    obj.insert("error".into(), Value::Null);
    obj.insert(field.into(), migrated);
}

fn move_aside(path: &Path, reason: &str) {
    let backup = sibling_with_suffix(path, ".bak");
    log::warn!("queue: {} is corrupt ({reason}); moved to {}", path.display(), backup.display());
    if let Err(e) = std::fs::rename(path, &backup) {
        log::warn!("queue: cannot move the corrupt file aside: {e}");
    }
}

/// Synced before the rename, so a power loss leaves the old or the new queue,
/// never an empty file that `load_jobs` would have to move aside.
pub(super) fn save_jobs(path: &Path, jobs: &[Job]) -> AppResult<()> {
    if let Some(dir) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let data = serde_json::to_vec(&QueueFileOut { version: QUEUE_FILE_VERSION, jobs })?;
    write_atomic(path, &data)?;
    Ok(())
}

pub(super) fn sibling_with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name =
        path.file_name().map(|n| n.to_os_string()).unwrap_or_else(|| "queue.json".into());
    name.push(suffix);
    path.with_file_name(name)
}
