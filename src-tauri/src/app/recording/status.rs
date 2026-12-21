use std::path::PathBuf;
use std::process::{Child, ChildStdin};
use std::sync::Arc;
use std::time::Instant;

use parking_lot::Mutex;
use serde::Serialize;
use tauri::AppHandle;

use crate::app::events;
use crate::core::types::ErrorInfo;

pub const RECORDING_STATE: &str = "recording-state";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum RecordingStatus {
    #[default]
    Idle,
    Recording,
    Processing,
    Error,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RecordingSnapshot {
    pub status: RecordingStatus,
    /// Unix milliseconds.
    pub started_at: Option<u64>,
    pub me: f32,
    pub them: f32,
    pub progress: f32,
    pub error: Option<ErrorInfo>,
}

pub struct Session {
    pub child: Child,
    pub stdin: Option<ChildStdin>,
    pub dir: PathBuf,
}

#[derive(Default)]
pub struct Recorder {
    pub snapshot: Arc<Mutex<RecordingSnapshot>>,
    pub session: Mutex<Option<Session>>,
    last_emit: Mutex<Option<Instant>>,
}

impl Recorder {
    pub fn get(&self) -> RecordingSnapshot {
        self.snapshot.lock().clone()
    }

    pub fn update(&self, app: &AppHandle, f: impl FnOnce(&mut RecordingSnapshot)) {
        let snap = {
            let mut s = self.snapshot.lock();
            f(&mut s);
            s.clone()
        };
        *self.last_emit.lock() = Some(Instant::now());
        events::emit(app, RECORDING_STATE, snap);
    }

    /// Level lines arrive ~10/s; this keeps the UI at most that busy.
    pub fn update_levels(&self, app: &AppHandle, me: f32, them: f32) {
        {
            let mut s = self.snapshot.lock();
            s.me = me;
            s.them = them;
        }
        let due = self.last_emit.lock().is_none_or(|t| t.elapsed().as_millis() >= 90);
        if due {
            self.update(app, |_| {});
        }
    }
}
