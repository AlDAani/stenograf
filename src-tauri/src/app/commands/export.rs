use std::path::{Path, PathBuf};

use serde::Deserialize;
use tauri::State;

use crate::core::error::{AppError, AppResult};
use crate::core::export::{self, ExportOptions};
use crate::core::i18n::Locale;
use crate::core::types::{ExportFormat, OutputMode, Settings};

use super::super::state::AppState;
use super::blocking;

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ExportOptionsArg {
    pub timestamps_in_text: bool,
    pub remove_fillers: bool,
}

impl ExportOptionsArg {
    pub(super) fn with_locale(self, locale: Locale) -> ExportOptions {
        ExportOptions {
            timestamps_in_text: self.timestamps_in_text,
            remove_fillers: self.remove_fillers,
            locale,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ExportTarget {
    Chosen(PathBuf),
    SourceDir(PathBuf),
}

/// `dir` from the UI wins; otherwise `Folder` uses `output_dir` (the source
/// folder when unset), and the other modes use the source folder.
pub(super) fn export_target(
    dir: Option<&str>,
    settings: &Settings,
    source_path: &str,
) -> AppResult<ExportTarget> {
    let non_empty = |s: Option<&str>| s.map(str::trim).filter(|s| !s.is_empty()).map(PathBuf::from);
    if let Some(chosen) = non_empty(dir) {
        return Ok(ExportTarget::Chosen(chosen));
    }
    if settings.output_mode == OutputMode::Folder {
        if let Some(out) = non_empty(settings.output_dir.as_deref()) {
            return Ok(ExportTarget::Chosen(out));
        }
    }
    match Path::new(source_path).parent() {
        Some(parent) if !parent.as_os_str().is_empty() => {
            Ok(ExportTarget::SourceDir(parent.to_path_buf()))
        }
        _ => Err(AppError::NotFound(source_path.to_string())),
    }
}

fn prepare_export_dir(target: ExportTarget) -> AppResult<PathBuf> {
    match target {
        ExportTarget::Chosen(dir) => {
            std::fs::create_dir_all(&dir)?;
            Ok(dir)
        }
        ExportTarget::SourceDir(dir) if dir.is_dir() => Ok(dir),
        ExportTarget::SourceDir(dir) => Err(AppError::NotFound(dir.display().to_string())),
    }
}

fn current_locale(state: &AppState) -> Locale {
    Locale::resolve(state.settings.read().ui_language)
}

#[tauri::command]
pub async fn export_transcript(
    state: State<'_, AppState>,
    id: String,
    formats: Vec<ExportFormat>,
    dir: Option<String>,
    options: ExportOptionsArg,
) -> AppResult<Vec<String>> {
    let s = state.inner().clone();
    blocking(move || {
        if formats.is_empty() {
            return Ok(Vec::new());
        }
        let transcript = s.library.load(&id)?;
        let target = export_target(dir.as_deref(), &s.settings.read(), &transcript.source_path)?;
        let out_dir = prepare_export_dir(target)?;
        let options = options.with_locale(current_locale(&s));
        let written = export::write_exports(&transcript, &formats, &out_dir, &options)?;
        Ok(written.into_iter().map(|p| p.to_string_lossy().into_owned()).collect())
    })
    .await
}

/// DOCX is binary, so it is refused here.
#[tauri::command]
pub async fn render_transcript(
    state: State<'_, AppState>,
    id: String,
    format: ExportFormat,
    options: ExportOptionsArg,
) -> AppResult<String> {
    if format == ExportFormat::Docx {
        return Err(AppError::Export("docx cannot be rendered as text".into()));
    }
    let s = state.inner().clone();
    blocking(move || {
        let transcript = s.library.load(&id)?;
        let bytes = export::render(&transcript, format, &options.with_locale(current_locale(&s)))?;
        String::from_utf8(bytes).map_err(|e| AppError::Export(format!("not utf-8: {e}")))
    })
    .await
}
