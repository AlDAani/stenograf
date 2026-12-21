use std::collections::HashMap;
use std::ops::Deref;
use std::path::PathBuf;
use std::sync::Arc;

use parking_lot::{Mutex, RwLock};
use tauri::{AppHandle, Manager};

use crate::core::cancel::CancelFlag;
use crate::core::error::{AppError, AppResult};
use crate::core::library::Library;
use crate::core::models::ModelStore;
use crate::core::queue::Queue;
use crate::core::settings;
use crate::core::types::{DownloadProgress, Settings};

use super::events::TauriEvents;
use super::recording::Recorder;

pub struct ActiveDownload {
    pub cancel: CancelFlag,
    pub progress: DownloadProgress,
    /// Unique per `download_model` call: a download winding down after a
    /// cancel touches only its own entry, never one a newer call added.
    pub generation: u64,
}

pub struct Inner {
    pub data_dir: PathBuf,
    pub settings_path: PathBuf,
    pub settings: Arc<RwLock<Settings>>,
    pub library: Arc<Library>,
    pub models: Arc<ModelStore>,
    pub queue: Queue,
    pub downloads: Mutex<HashMap<String, ActiveDownload>>,
    pub recorder: Recorder,
}

#[derive(Clone)]
pub struct AppState(Arc<Inner>);

impl Deref for AppState {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        &self.0
    }
}

pub fn init_state(app: &AppHandle) -> AppResult<AppState> {
    let data_dir =
        app.path().app_data_dir().map_err(|e| AppError::Other(format!("app data dir: {e}")))?;
    std::fs::create_dir_all(&data_dir)?;

    let settings_path = settings::default_path(&data_dir);
    let settings = Arc::new(RwLock::new(settings::load(&settings_path)));
    let library = Arc::new(Library::new(data_dir.join("transcripts"))?);
    let models = Arc::new(ModelStore::new(data_dir.join("models"))?);
    let events = Arc::new(TauriEvents::new(app.clone()));
    let queue = Queue::new(
        data_dir.join("queue.json"),
        library.clone(),
        models.clone(),
        settings.clone(),
        events,
    )?;

    Ok(AppState(Arc::new(Inner {
        data_dir,
        settings_path,
        settings,
        library,
        models,
        queue,
        downloads: Mutex::new(HashMap::new()),
        recorder: Recorder::default(),
    })))
}
