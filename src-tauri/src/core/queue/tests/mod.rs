mod control;
mod fake;
mod persist;
mod scan;
mod state;
mod worker;

use std::path::{Path, PathBuf};

use crate::core::types::{ErrorCode, ErrorInfo, Job, JobStatus};

/// Removed on drop; avoids a dev-dependency.
pub(super) struct TempDir(PathBuf);

impl TempDir {
    pub(super) fn new() -> Self {
        let dir =
            std::env::temp_dir().join(format!("stenograf-queue-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }

    pub(super) fn path(&self) -> &Path {
        &self.0
    }

    pub(super) fn file(&self, rel: &str) -> PathBuf {
        let p = self.0.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, b"data").unwrap();
        p
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(super) fn job_with(id: &str, status: JobStatus) -> Job {
    Job {
        id: id.into(),
        source_path: format!("/videos/{id}.mp4"),
        title: format!("{id}.mp4"),
        status,
        progress: 0.4,
        duration_ms: None,
        model_id: "old-model".into(),
        error: Some(ErrorInfo { code: ErrorCode::Decode, detail: Some("bad frame".into()) }),
        warning: Some(ErrorInfo { code: ErrorCode::Export, detail: None }),
        added_at: 1,
        started_at: Some(2),
        finished_at: Some(3),
        file_size: 10,
        file_mtime: 20,
        partial_text: "текст".into(),
    }
}

pub(super) fn test_media(path: &Path) -> bool {
    path.extension()
        .map(|e| ["mp4", "mp3", "mov"].contains(&e.to_string_lossy().to_lowercase().as_str()))
        .unwrap_or(false)
}
