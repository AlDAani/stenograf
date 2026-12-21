use std::path::{Path, PathBuf};

use super::backend::JobBackend;
use crate::core::error::AppError;
use crate::core::export::ExportOptions;
use crate::core::i18n::Locale;
use crate::core::types::{
    ErrorCode, ErrorInfo, OutputMode, Settings, Transcript, TranscriptSummary,
};

const PREVIEW_CHARS: usize = 200;

pub(super) fn summarize(t: &Transcript) -> TranscriptSummary {
    let text = t
        .segments
        .iter()
        .map(|s| s.text.trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    TranscriptSummary {
        id: t.id.clone(),
        source_path: t.source_path.clone(),
        title: t.title.clone(),
        duration_ms: t.duration_ms,
        model_id: t.model_id.clone(),
        language: t.language.clone(),
        created_at: t.created_at,
        word_count: text.split_whitespace().count(),
        preview: text.chars().take(PREVIEW_CHARS).collect(),
    }
}

/// Folder mode without a folder means library only.
pub(super) fn export_dir(settings: &Settings, source: &Path) -> Option<PathBuf> {
    match settings.output_mode {
        OutputMode::NextToSource => source.parent().map(Path::to_path_buf),
        OutputMode::Folder => settings
            .output_dir
            .as_deref()
            .map(str::trim)
            .filter(|d| !d.is_empty())
            .map(PathBuf::from),
        OutputMode::LibraryOnly => None,
    }
}

/// The transcript is already saved, so a failure is only a warning.
pub(super) fn auto_export(
    backend: &dyn JobBackend,
    settings: &Settings,
    transcript: &Transcript,
    source: &Path,
) -> Option<ErrorInfo> {
    if settings.auto_export.is_empty() {
        return None;
    }
    let dir = export_dir(settings, source)?;
    let opts = ExportOptions {
        timestamps_in_text: settings.timestamps_in_text,
        remove_fillers: settings.remove_fillers,
        locale: Locale::resolve(settings.ui_language),
    };
    let result = std::fs::create_dir_all(&dir)
        .map_err(AppError::from)
        .and_then(|_| backend.export(transcript, &settings.auto_export, &dir, &opts));
    let e = result.err()?;
    log::warn!("queue: export of {} failed: {e}", transcript.title);
    Some(ErrorInfo { code: ErrorCode::Export, detail: e.detail() })
}
