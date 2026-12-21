use std::path::Path;
use std::process::Command;

use tauri::AppHandle;

use super::status::RecordingStatus;
use crate::app::events;
use crate::app::state::AppState;
use crate::core::cancel::CancelFlag;
use crate::core::diarize;
use crate::core::engine::Engine;
use crate::core::error::{AppError, AppResult};
use crate::core::i18n::Locale;
use crate::core::meeting::{self, THEM_FILE};
use crate::core::models;
use crate::core::types::{now_secs, Transcript};

pub fn run(app: &AppHandle, state: &AppState, dir: &Path) {
    // A panic inside the engine must not leave the UI stuck in "processing".
    let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| transcribe(app, state, dir)))
            .unwrap_or_else(|_| Err(AppError::Engine("meeting transcription panicked".into())));
    match result {
        Ok(id) => {
            state.recorder.update(app, |s| *s = Default::default());
            if let Ok(summary) = state.library.list() {
                if let Some(s) = summary.into_iter().find(|s| s.id == id) {
                    events::emit(app, events::TRANSCRIPT_READY, s);
                }
            }
        }
        Err(e) => {
            log::error!("meeting transcription failed: {e}");
            state.recorder.update(app, |s| {
                s.status = RecordingStatus::Error;
                s.error = Some(e.info());
            });
        }
    }
}

// A second Engine beside the queue's: the queue and a meeting may hold a model each.
fn transcribe(app: &AppHandle, state: &AppState, dir: &Path) -> AppResult<String> {
    let settings = state.settings.read().clone();
    let model = models::find(&settings.model_id)
        .ok_or_else(|| AppError::ModelMissing(settings.model_id.clone()))?;
    if !state.models.is_installed(&model) {
        return Err(AppError::ModelMissing(model.name.clone()));
    }
    let model_path = state.models.path_of(&model);
    let diarizer_info = diarize::model_info();
    let diarizer =
        state.models.is_installed(&diarizer_info).then(|| state.models.path_of(&diarizer_info));

    let mut engine = Engine::new();
    let mut last = 0.0f32;
    let mut on_progress = |p: f32| {
        if p - last >= 0.01 || p >= 1.0 {
            last = p;
            state.recorder.update(app, |s| s.progress = p);
        }
    };
    let out = meeting::transcribe_meeting(
        dir,
        &mut engine,
        &model,
        &model_path,
        diarizer.as_deref(),
        &CancelFlag::default(),
        &mut on_progress,
    )?;

    let source = dir.join(THEM_FILE);
    let meta = std::fs::metadata(&source).ok();
    let transcript = Transcript {
        id: uuid::Uuid::new_v4().to_string(),
        source_path: source.to_string_lossy().into_owned(),
        title: title(Locale::resolve(settings.ui_language)),
        duration_ms: out.duration_ms,
        model_id: model.id.clone(),
        language: settings.language.clone(),
        created_at: now_secs(),
        processing_seconds: out.processing_seconds,
        segments: out.segments,
        edited: false,
        source_size: meta.as_ref().map(|m| m.len()).unwrap_or(0),
        source_mtime: 0,
    };
    state.library.save(&transcript)?;
    Ok(transcript.id)
}

// The crate has no calendar dependency; `date` gives local time on macOS.
fn title(locale: Locale) -> String {
    let fmt = match locale {
        Locale::Ru => "+%d.%m, %H:%M",
        Locale::En => "+%-d %b, %H:%M",
    };
    let when = Command::new("date")
        .env("LC_ALL", "C")
        .arg(fmt)
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let word = match locale {
        Locale::Ru => "Встреча",
        Locale::En => "Meeting",
    };
    format!("{word} {when}").trim().to_string()
}
