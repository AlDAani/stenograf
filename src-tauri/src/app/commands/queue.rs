use std::path::PathBuf;

use tauri::State;

use crate::core::error::AppResult;
use crate::core::types::Job;

use super::super::state::AppState;
use super::blocking;

#[tauri::command]
pub async fn list_jobs(state: State<'_, AppState>) -> AppResult<Vec<Job>> {
    let s = state.inner().clone();
    blocking(move || Ok(s.queue.list())).await
}

#[tauri::command]
pub async fn add_paths(state: State<'_, AppState>, paths: Vec<String>) -> AppResult<Vec<Job>> {
    let s = state.inner().clone();
    let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    blocking(move || s.queue.add_paths(paths)).await
}

#[tauri::command]
pub async fn start_queue(state: State<'_, AppState>) -> AppResult<()> {
    let s = state.inner().clone();
    blocking(move || {
        s.queue.start();
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn pause_queue(state: State<'_, AppState>) -> AppResult<()> {
    let s = state.inner().clone();
    blocking(move || {
        s.queue.pause();
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn queue_running(state: State<'_, AppState>) -> AppResult<bool> {
    let s = state.inner().clone();
    blocking(move || Ok(s.queue.is_running())).await
}

#[tauri::command]
pub async fn cancel_job(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let s = state.inner().clone();
    blocking(move || s.queue.cancel(&id)).await
}

#[tauri::command]
pub async fn retry_job(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let s = state.inner().clone();
    blocking(move || s.queue.retry(&id)).await
}

#[tauri::command]
pub async fn remove_job(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let s = state.inner().clone();
    blocking(move || s.queue.remove(&id)).await
}

#[tauri::command]
pub async fn clear_finished(state: State<'_, AppState>) -> AppResult<()> {
    let s = state.inner().clone();
    blocking(move || {
        s.queue.clear_finished();
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn move_job(state: State<'_, AppState>, id: String, index: usize) -> AppResult<()> {
    let s = state.inner().clone();
    blocking(move || s.queue.move_job(&id, index)).await
}
