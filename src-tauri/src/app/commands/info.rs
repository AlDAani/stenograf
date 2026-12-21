use serde::Serialize;
use tauri::{AppHandle, State};

use crate::core::error::AppResult;

use super::super::state::AppState;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub data_dir: String,
    pub backend: String,
    pub os: String,
}

/// Mirrors the target-specific transcribe-cpp features in `Cargo.toml`.
fn backend_name() -> &'static str {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "Metal"
    } else if cfg!(any(all(windows, target_arch = "x86_64"), target_os = "linux")) {
        "Vulkan"
    } else {
        "CPU"
    }
}

fn os_name() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(windows) {
        "windows"
    } else {
        "linux"
    }
}

#[tauri::command]
pub async fn app_info(app: AppHandle, state: State<'_, AppState>) -> AppResult<AppInfo> {
    Ok(AppInfo {
        version: app.package_info().version.to_string(),
        data_dir: state.data_dir.to_string_lossy().into_owned(),
        backend: backend_name().into(),
        os: os_name().into(),
    })
}
