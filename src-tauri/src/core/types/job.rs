use serde::{Deserialize, Serialize};

use super::Ms;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum JobStatus {
    Queued,
    Decoding,
    Transcribing,
    Done,
    Failed,
    Canceled,
    /// An unchanged file that already has a transcript.
    Skipped,
}

/// Stable error identifiers. User-facing text is produced from these by the
/// UI dictionaries and by `core::i18n`, never stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    Io,
    Decode,
    UnsupportedAudio,
    NoAudioTrack,
    SourceMissing,
    ModelMissing,
    Engine,
    Download,
    Checksum,
    Canceled,
    NotFound,
    Export,
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorInfo {
    pub code: ErrorCode,
    /// Untranslated technical detail (OS error, codec name, model id), if any.
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: String,
    pub source_path: String,
    pub title: String,
    pub status: JobStatus,
    /// 0.0..=1.0 of the current stage.
    pub progress: f32,
    pub duration_ms: Option<Ms>,
    pub model_id: String,
    pub error: Option<ErrorInfo>,
    /// Non-fatal problem of a finished job, e.g. a failed auto-export.
    #[serde(default)]
    pub warning: Option<ErrorInfo>,
    pub added_at: u64,
    pub started_at: Option<u64>,
    pub finished_at: Option<u64>,
    pub file_size: u64,
    pub file_mtime: u64,
    /// Tail of the text recognized so far.
    pub partial_text: String,
}
