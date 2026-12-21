use tauri::{AppHandle, Manager, State};

use crate::core::error::AppResult;
use crate::core::types::{SearchHit, Transcript, TranscriptSummary};

use super::super::state::AppState;
use super::blocking;

#[tauri::command]
pub async fn list_transcripts(state: State<'_, AppState>) -> AppResult<Vec<TranscriptSummary>> {
    let s = state.inner().clone();
    blocking(move || s.library.list()).await
}

#[tauri::command]
pub async fn get_transcript(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> AppResult<Transcript> {
    let s = state.inner().clone();
    let transcript = blocking(move || s.library.load(&id)).await?;
    // The player reads the source through the asset protocol; only opened sources are allowed.
    if let Err(e) = app.asset_protocol_scope().allow_file(&transcript.source_path) {
        log::warn!("cannot allow media for playback: {e}");
    }
    Ok(transcript)
}

#[tauri::command]
pub async fn delete_transcript(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let s = state.inner().clone();
    blocking(move || s.library.delete(&id)).await
}

#[tauri::command]
pub async fn update_segment(
    state: State<'_, AppState>,
    id: String,
    index: usize,
    text: String,
) -> AppResult<Transcript> {
    let s = state.inner().clone();
    blocking(move || s.library.update_segment(&id, index, &text)).await
}

#[tauri::command]
pub async fn search(
    state: State<'_, AppState>,
    query: String,
    limit: usize,
) -> AppResult<Vec<SearchHit>> {
    let s = state.inner().clone();
    blocking(move || s.library.search(&query, limit)).await
}
