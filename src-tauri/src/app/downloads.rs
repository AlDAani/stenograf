//! Active downloads live in `AppState::downloads`, one per model id, so
//! `list_models` reports progress after a page reload and `cancel_download`
//! reaches the running download.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use tauri::{AppHandle, State};

use crate::core::cancel::CancelFlag;
use crate::core::error::{AppError, AppResult};
use crate::core::models;
use crate::core::types::{DownloadProgress, ErrorInfo, ModelInfo, ModelState};

use super::commands::blocking;
use super::events::emit_download;
use super::state::{ActiveDownload, AppState};

/// How long `delete_model` and a repeated `download_model` wait for a
/// canceled download to let go of its file.
const CANCEL_WAIT: Duration = Duration::from_secs(10);
const CANCEL_POLL: Duration = Duration::from_millis(100);

fn model_info(id: &str) -> AppResult<ModelInfo> {
    models::find(id).ok_or_else(|| AppError::NotFound(id.to_string()))
}

fn progress(
    info: &ModelInfo,
    stage: &str,
    received: u64,
    error: Option<ErrorInfo>,
) -> DownloadProgress {
    DownloadProgress {
        model_id: info.id.clone(),
        received_bytes: received,
        total_bytes: info.size_bytes,
        speed_bps: 0.0,
        stage: stage.into(),
        error,
    }
}

fn is_active_stage(stage: &str) -> bool {
    matches!(stage, "downloading" | "verifying")
}

static NEXT_GENERATION: AtomicU64 = AtomicU64::new(1);

/// Removes this call's entry on drop, so a panic inside the download cannot
/// leave a stuck "downloading" row. Only the same generation is removed: once
/// a canceled download lets go of its slot, a newer one may own it.
struct DownloadGuard {
    state: AppState,
    id: String,
    generation: u64,
}

impl Drop for DownloadGuard {
    fn drop(&mut self) {
        remove_own_entry(&self.state, &self.id, self.generation);
    }
}

fn remove_own_entry(state: &AppState, id: &str, generation: u64) {
    let mut downloads = state.downloads.lock();
    if downloads.get(id).is_some_and(|d| d.generation == generation) {
        downloads.remove(id);
    }
}

#[tauri::command]
pub async fn list_models(state: State<'_, AppState>) -> AppResult<Vec<ModelState>> {
    let s = state.inner().clone();
    blocking(move || {
        let mut list = s.models.states();
        let downloads = s.downloads.lock();
        for model in &mut list {
            model.downloading = downloads
                .get(&model.info.id)
                .map(|d| d.progress.clone())
                .filter(|p| is_active_stage(&p.stage));
        }
        Ok(list)
    })
    .await
}

/// Resolves when the download ends, also on a user cancel (the "canceled"
/// event tells the UI). A second call for a running download returns at once;
/// a call right after a cancel waits for the old download to stop first.
#[tauri::command]
pub async fn download_model(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> AppResult<()> {
    let info = model_info(&id)?;
    let s = state.inner().clone();
    let cancel = CancelFlag::new();
    let generation = NEXT_GENERATION.fetch_add(1, Ordering::Relaxed);
    let start = progress(&info, "downloading", 0, None);

    let waiting_since = Instant::now();
    loop {
        {
            let mut downloads = s.downloads.lock();
            match downloads.get(&id) {
                None => {
                    downloads.insert(
                        id.clone(),
                        ActiveDownload {
                            cancel: cancel.clone(),
                            progress: start.clone(),
                            generation,
                        },
                    );
                    break;
                }
                Some(d) if !d.cancel.is_canceled() => return Ok(()),
                Some(_) => {}
            }
        }
        if waiting_since.elapsed() > CANCEL_WAIT {
            return Err(AppError::Download(String::new()));
        }
        tokio::time::sleep(CANCEL_POLL).await;
    }

    let task_state = s.clone();
    let task_app = app.clone();
    let task_info = info.clone();
    // Stays false only if the download thread panicked; then the terminal
    // event is sent below.
    let reported = Arc::new(AtomicBool::new(false));
    let task_reported = reported.clone();
    let result = blocking(move || {
        // Dropped last, so the slot frees only after the final event: a new
        // download never sees its "downloading" overtaken by this "canceled".
        let _guard =
            DownloadGuard { state: task_state.clone(), id: task_info.id.clone(), generation };
        let result = run_download(&task_app, &task_state, &task_info, &cancel, &start, generation);
        match &result {
            Ok(()) => {}
            Err(AppError::Canceled) => {
                emit_download(&task_app, &progress(&task_info, "canceled", 0, None));
            }
            Err(e) => {
                emit_download(&task_app, &progress(&task_info, "failed", 0, Some(e.info())));
            }
        }
        task_reported.store(true, Ordering::SeqCst);
        result
    })
    .await;

    match result {
        Ok(()) => Ok(()),
        Err(AppError::Canceled) => {
            log::info!("model download canceled: {id}");
            Ok(())
        }
        Err(e) => {
            log::warn!("model download failed: {id}: {e}");
            if !reported.load(Ordering::SeqCst) {
                emit_download(&app, &progress(&info, "failed", 0, Some(e.info())));
            }
            Err(e)
        }
    }
}

/// Runs on a blocking-pool thread. The terminal "canceled" and "failed"
/// events are the caller's.
fn run_download(
    app: &AppHandle,
    state: &AppState,
    info: &ModelInfo,
    cancel: &CancelFlag,
    start: &DownloadProgress,
    generation: u64,
) -> AppResult<()> {
    if state.models.is_installed(info) {
        remove_own_entry(state, &info.id, generation);
        emit_download(app, &progress(info, "done", info.size_bytes, None));
        return Ok(());
    }
    emit_download(app, start);

    let on_progress = |p: DownloadProgress| {
        if is_active_stage(&p.stage) {
            if let Some(entry) =
                state.downloads.lock().get_mut(&p.model_id).filter(|d| d.generation == generation)
            {
                entry.progress = p.clone();
            }
        } else {
            remove_own_entry(state, &p.model_id, generation);
        }
        emit_download(app, &p);
    };
    // Driven from this blocking thread so the reqwest future need not be `Send`.
    tauri::async_runtime::block_on(state.models.download(info, cancel, &on_progress)).map(|_| ())
}

#[tauri::command]
pub async fn cancel_download(state: State<'_, AppState>, id: String) -> AppResult<()> {
    if let Some(d) = state.downloads.lock().get(&id) {
        d.cancel.cancel();
    }
    Ok(())
}

/// Cancels a running download first and unloads the engine so no handle
/// stays open.
#[tauri::command]
pub async fn delete_model(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let info = model_info(&id)?;
    let s = state.inner().clone();

    let was_downloading = match s.downloads.lock().get(&id) {
        Some(d) => {
            d.cancel.cancel();
            true
        }
        None => false,
    };
    if was_downloading {
        let started = Instant::now();
        while s.downloads.lock().contains_key(&id) {
            if started.elapsed() > CANCEL_WAIT {
                return Err(AppError::Other(String::new()));
            }
            tokio::time::sleep(CANCEL_POLL).await;
        }
    }

    blocking(move || {
        s.queue.unload_model();
        s.models.delete(&info)
    })
    .await
}
