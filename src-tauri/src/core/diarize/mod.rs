//! Splits the "them" track of a meeting into speakers with Sortformer
//! (transcribe.cpp diarize role, up to 4 speakers).

mod assign;
mod engine;
mod turns;

#[cfg(test)]
mod tests;

use std::path::Path;

use super::error::AppResult;
use super::types::{ModelInfo, Ms, Pcm16k, Segment};

/// One speaker turn on the track's timeline. `speaker` counts from 1 in order of first appearance.
#[derive(Debug, Clone, PartialEq)]
pub struct Turn {
    pub speaker: u32,
    pub start_ms: Ms,
    pub end_ms: Ms,
}

pub const MODEL_ID: &str = "sortformer-4spk-v2.1";

pub fn model_info() -> ModelInfo {
    ModelInfo {
        id: MODEL_ID.into(),
        name: "Streaming Sortformer 4spk v2.1".into(),
        languages: vec![],
        file_name: "diar_streaming_sortformer_4spk-v2.1-Q8_0.gguf".into(),
        url: "https://huggingface.co/handy-computer/diar_streaming_sortformer_4spk-v2.1-gguf/resolve/main/diar_streaming_sortformer_4spk-v2.1-Q8_0.gguf".into(),
        sha256: "a5dacdc650790266c7a362e54e6bf51952015487edaa606c4e11632bc32442a9".into(),
        size_bytes: 139_310_336,
        recommended: false,
    }
}

pub fn diarize(pcm: &Pcm16k, model_path: &Path) -> AppResult<Vec<Turn>> {
    let raw = engine::run(pcm, model_path)?;
    Ok(turns::tidy(raw))
}

/// Sets `speaker = "them:N"` on each segment from the turn overlapping it most.
/// Segments without any overlapping turn keep "them". Returns the number of distinct speakers.
pub fn assign(segments: &mut [Segment], turns: &[Turn]) -> usize {
    assign::assign(segments, turns)
}
