use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::core::audio;
use crate::core::cancel::CancelFlag;
use crate::core::engine::{Engine, EngineOutput, EngineProgress};
use crate::core::error::{AppError, AppResult};
use crate::core::export::{self, ExportOptions};
use crate::core::library::Library;
use crate::core::models::{self, ModelStore};
use crate::core::types::{ExportFormat, ModelInfo, Pcm16k, Transcript, TranscriptSummary};

/// Everything a job needs from the library, model store, decoder and engine,
/// so the pipeline runs in tests against a fake with no real model.
pub(super) trait JobBackend {
    fn find_unchanged(&self, source_path: &str, size: u64, mtime: u64)
        -> Option<TranscriptSummary>;
    /// `AppError::ModelMissing` unless the model is installed.
    fn resolve_model(&self, model_id: &str) -> AppResult<(ModelInfo, PathBuf)>;
    fn decode(
        &mut self,
        path: &Path,
        cancel: &CancelFlag,
        on_progress: &mut dyn FnMut(f32),
    ) -> AppResult<Pcm16k>;
    fn transcribe(
        &mut self,
        model: &ModelInfo,
        model_path: &Path,
        pcm: &Pcm16k,
        language: &str,
        cancel: &CancelFlag,
        on_progress: &mut dyn FnMut(EngineProgress),
    ) -> AppResult<EngineOutput>;
    fn save(&self, transcript: &Transcript) -> AppResult<()>;
    fn export(
        &self,
        transcript: &Transcript,
        formats: &[ExportFormat],
        dir: &Path,
        opts: &ExportOptions,
    ) -> AppResult<Vec<PathBuf>>;
    fn unload(&mut self);
    /// Drops anything a panicking job may have left half-updated.
    fn reset_after_panic(&mut self);
}

/// Runs on the worker thread, so the engine never has to be `Send`.
pub(super) type BackendFactory = Box<dyn FnOnce() -> Box<dyn JobBackend> + Send>;

pub(super) fn real_backend(library: Arc<Library>, models: Arc<ModelStore>) -> BackendFactory {
    Box::new(move || Box::new(RealBackend { library, models, engine: None }) as Box<dyn JobBackend>)
}

struct RealBackend {
    library: Arc<Library>,
    models: Arc<ModelStore>,
    /// Created on first use, so nothing is loaded until a job needs it.
    engine: Option<Engine>,
}

impl JobBackend for RealBackend {
    fn find_unchanged(
        &self,
        source_path: &str,
        size: u64,
        mtime: u64,
    ) -> Option<TranscriptSummary> {
        self.library.find_unchanged(source_path, size, mtime)
    }

    fn resolve_model(&self, model_id: &str) -> AppResult<(ModelInfo, PathBuf)> {
        let info =
            models::find(model_id).ok_or_else(|| AppError::ModelMissing(model_id.to_string()))?;
        if !self.models.is_installed(&info) {
            return Err(AppError::ModelMissing(info.name.clone()));
        }
        let path = self.models.path_of(&info);
        Ok((info, path))
    }

    fn decode(
        &mut self,
        path: &Path,
        cancel: &CancelFlag,
        on_progress: &mut dyn FnMut(f32),
    ) -> AppResult<Pcm16k> {
        audio::decode_file(path, cancel, on_progress)
    }

    fn transcribe(
        &mut self,
        model: &ModelInfo,
        model_path: &Path,
        pcm: &Pcm16k,
        language: &str,
        cancel: &CancelFlag,
        on_progress: &mut dyn FnMut(EngineProgress),
    ) -> AppResult<EngineOutput> {
        let engine = self.engine.get_or_insert_with(Engine::new);
        engine.transcribe(model, model_path, pcm, language, cancel, on_progress)
    }

    fn save(&self, transcript: &Transcript) -> AppResult<()> {
        self.library.save(transcript)
    }

    fn export(
        &self,
        transcript: &Transcript,
        formats: &[ExportFormat],
        dir: &Path,
        opts: &ExportOptions,
    ) -> AppResult<Vec<PathBuf>> {
        export::write_exports(transcript, formats, dir, opts)
    }

    fn unload(&mut self) {
        if let Some(engine) = self.engine.as_mut() {
            engine.unload();
        }
    }

    fn reset_after_panic(&mut self) {
        // Dropping a broken engine could panic again; that must not kill the worker.
        let engine = self.engine.take();
        let _ = panic::catch_unwind(AssertUnwindSafe(move || drop(engine)));
    }
}
