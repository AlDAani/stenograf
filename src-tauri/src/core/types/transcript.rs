use serde::{Deserialize, Serialize};

use super::Ms;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Segment {
    pub start_ms: Ms,
    pub end_ms: Ms,
    pub text: String,
    /// "me", "them" or "them:N" for meeting recordings; None for plain media.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transcript {
    /// Same id as the job that produced it.
    pub id: String,
    pub source_path: String,
    pub title: String,
    pub duration_ms: Ms,
    pub model_id: String,
    /// Language reported by or given to the model, "" when unknown.
    pub language: String,
    /// Unix seconds.
    pub created_at: u64,
    /// Recognition time only, decoding excluded.
    pub processing_seconds: f64,
    pub segments: Vec<Segment>,
    pub edited: bool,
    #[serde(default)]
    pub source_size: u64,
    /// Unix seconds.
    #[serde(default)]
    pub source_mtime: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptSummary {
    pub id: String,
    pub source_path: String,
    pub title: String,
    pub duration_ms: Ms,
    pub model_id: String,
    pub language: String,
    pub created_at: u64,
    pub word_count: usize,
    pub preview: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub transcript_id: String,
    pub title: String,
    pub segment_index: usize,
    pub start_ms: Ms,
    pub text: String,
}
