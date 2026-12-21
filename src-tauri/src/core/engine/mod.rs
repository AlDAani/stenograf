//! Speech recognition through transcribe.cpp: one cached model, audio run in
//! chunks so progress, live text and cancellation work between and inside chunks.

mod chunk;
mod model;
mod options;
mod run;
mod segments;
mod text;
mod tokens;

#[cfg(test)]
mod tests;

use std::path::Path;
use std::time::Instant;

use super::cancel::CancelFlag;
use super::error::{AppError, AppResult};
use super::types::{ModelInfo, Ms, Pcm16k, Segment};

pub use segments::build_segments;

#[derive(Debug, Clone)]
pub struct EngineProgress {
    pub fraction: f32,
    /// Text of the chunk just finished, for the live preview.
    pub new_text: String,
}

#[derive(Debug, Clone)]
pub struct EngineOutput {
    pub segments: Vec<Segment>,
    /// Language reported by the model, else the hint it was given, else "".
    pub language: String,
    /// Recognition only, model loading excluded.
    pub processing_seconds: f64,
}

/// Times are absolute; the SentencePiece word marker is already a leading space.
#[derive(Debug, Clone, PartialEq)]
pub struct TimedToken {
    pub text: String,
    pub start_ms: Ms,
    pub end_ms: Ms,
}

pub struct Engine {
    loaded: Option<model::Loaded>,
}

impl Engine {
    pub fn new() -> Self {
        Engine { loaded: None }
    }

    pub fn transcribe(
        &mut self,
        model: &ModelInfo,
        model_path: &Path,
        pcm: &Pcm16k,
        language: &str,
        cancel: &CancelFlag,
        on_progress: &mut dyn FnMut(EngineProgress),
    ) -> AppResult<EngineOutput> {
        if cancel.is_canceled() {
            return Err(AppError::Canceled);
        }
        let loaded = self.ensure_loaded(model, model_path)?;
        let run_options = options::run_options(loaded, language);
        let fallback_language = options::fallback_language(&run_options, model);

        let started = Instant::now();
        let recognized =
            run::recognize(loaded, model_path, pcm, &run_options, cancel, on_progress)?;
        Ok(EngineOutput {
            segments: recognized.segments,
            language: recognized.language.unwrap_or(fallback_language),
            processing_seconds: started.elapsed().as_secs_f64(),
        })
    }

    pub fn unload(&mut self) {
        self.loaded = None;
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}
