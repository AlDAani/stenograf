use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    /// Empty means many languages with auto-detection.
    pub languages: Vec<String>,
    pub file_name: String,
    pub url: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub recommended: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelState {
    pub info: ModelInfo,
    pub installed: bool,
    pub downloading: Option<DownloadProgress>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub model_id: String,
    pub received_bytes: u64,
    pub total_bytes: u64,
    pub speed_bps: f64,
    /// "downloading" | "verifying" | "done" | "failed" | "canceled"
    pub stage: String,
    pub error: Option<super::ErrorInfo>,
}
