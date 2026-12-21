use tauri::State;

use crate::core::error::AppResult;
use crate::core::settings;
use crate::core::types::Settings;

use super::super::state::AppState;
use super::blocking;

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> AppResult<Settings> {
    Ok(state.settings.read().clone())
}

#[tauri::command]
pub async fn save_settings(state: State<'_, AppState>, settings: Settings) -> AppResult<Settings> {
    let s = state.inner().clone();
    blocking(move || {
        // The write lock spans the save so concurrent saves cannot interleave
        // and the in-memory copy always matches the file.
        let mut current = s.settings.write();
        settings::save(&s.settings_path, &settings)?;
        *current = settings.clone();
        Ok(settings)
    })
    .await
}
