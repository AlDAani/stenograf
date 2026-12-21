use std::path::{Path, PathBuf};

use transcribe_cpp::{CancelToken, Capabilities, Error as TcError, Model, Session};

use super::Engine;
use crate::core::error::{AppError, AppResult};
use crate::core::models;
use crate::core::types::ModelInfo;

pub(super) struct Loaded {
    id: String,
    path: PathBuf,
    /// Holds its own handle to the native model, which keeps the model alive.
    pub(super) session: Session,
    pub(super) caps: Capabilities,
    pub(super) is_gigaam: bool,
    pub(super) takes_language_hint: bool,
    /// Installed on `session`; the cancel watcher trips it.
    pub(super) cancel_token: CancelToken,
}

impl Loaded {
    fn is(&self, info: &ModelInfo, path: &Path) -> bool {
        self.id == info.id && self.path == path
    }

    fn load(info: &ModelInfo, path: &Path) -> AppResult<Self> {
        if !path.is_file() {
            return Err(AppError::ModelMissing(path.display().to_string()));
        }
        let model = Model::load(path).map_err(|e| map_err(e, path))?;
        let caps = model.capabilities().map_err(|e| map_err(e, path))?;
        let mut session = model.session().map_err(|e| map_err(e, path))?;
        let cancel_token = CancelToken::new();
        session.set_cancel_token(&cancel_token);
        let is_gigaam = info.id.to_ascii_lowercase().starts_with("gigaam")
            || model.arch().to_ascii_lowercase().contains("gigaam");
        let takes_language_hint =
            !is_gigaam || (!caps.languages.is_empty() && info.id != models::SELF_SWITCHING_MODEL);
        log::info!(
            "engine: loaded {} ({} on {}), max timestamps {:?}, max audio {} ms",
            info.id,
            model.arch(),
            model.backend(),
            caps.max_timestamp_kind,
            caps.max_audio_ms
        );
        Ok(Loaded {
            id: info.id.clone(),
            path: path.to_path_buf(),
            session,
            caps,
            is_gigaam,
            takes_language_hint,
            cancel_token,
        })
    }
}

impl Engine {
    pub(super) fn ensure_loaded(
        &mut self,
        info: &ModelInfo,
        path: &Path,
    ) -> AppResult<&mut Loaded> {
        let loaded = match self.loaded.take() {
            Some(current) if current.is(info, path) => current,
            previous => {
                // Free the previous model before mapping the next one.
                drop(previous);
                Loaded::load(info, path)?
            }
        };
        Ok(self.loaded.insert(loaded))
    }
}

pub(super) fn map_err(e: TcError, model_path: &Path) -> AppError {
    match e {
        TcError::ModelFileNotFound(_) => AppError::ModelMissing(model_path.display().to_string()),
        TcError::ModelLoad(m) => {
            AppError::Engine(format!("cannot load model {} ({m})", model_path.display()))
        }
        TcError::OutOfMemory(m) => AppError::Engine(format!("out of memory ({m})")),
        TcError::Backend(m) => AppError::Engine(format!("GPU backend ({m})")),
        TcError::VersionMismatch(m) => AppError::Engine(format!("engine version mismatch ({m})")),
        TcError::InputTooLong(m) => AppError::Engine(format!("chunk too long ({m})")),
        TcError::Aborted { .. } => AppError::Canceled,
        other => AppError::Engine(other.to_string()),
    }
}
