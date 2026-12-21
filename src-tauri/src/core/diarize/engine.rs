use std::path::Path;

use transcribe_cpp::{DiarizeOptions, Model, Role};

use super::turns::RawTurn;
use crate::core::error::{AppError, AppResult};
use crate::core::types::Pcm16k;

fn engine_err(context: &str, e: impl std::fmt::Display) -> AppError {
    AppError::Engine(format!("diarize: {context}: {e}"))
}

// Not cached in a static: a Metal-backed model still alive at process exit
// trips GGML_ASSERT in ggml-metal's device destructor and aborts the app.
fn load(path: &Path) -> AppResult<Model> {
    let model = Model::load(path).map_err(|e| engine_err("load model", e))?;
    if !model.roles().contains(Role::Diarize) {
        return Err(AppError::Engine(format!(
            "diarize: {} is not a diarization model",
            path.display()
        )));
    }
    Ok(model)
}

pub(super) fn run(pcm: &Pcm16k, model_path: &Path) -> AppResult<Vec<RawTurn>> {
    if pcm.samples.is_empty() {
        return Ok(Vec::new());
    }
    let model = load(model_path)?;
    let mut session = model.diarize_session().map_err(|e| engine_err("open session", e))?;
    let segments =
        session.run(&pcm.samples, &DiarizeOptions::default()).map_err(|e| engine_err("run", e))?;
    Ok(segments
        .into_iter()
        .map(|s| RawTurn {
            speaker_id: s.speaker_id,
            start_ms: s.t0_ms.max(0) as u64,
            end_ms: s.t1_ms.max(0) as u64,
        })
        .collect())
}
