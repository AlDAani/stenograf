use transcribe_cpp::{Capabilities, RunOptions, TimestampKind};

use super::model::Loaded;
use crate::core::types::ModelInfo;

/// GigaAM gives token times only; Whisper gives segment times.
pub(super) fn run_options(loaded: &Loaded, language: &str) -> RunOptions {
    let wanted = if loaded.is_gigaam { TimestampKind::Token } else { TimestampKind::Segment };
    RunOptions {
        timestamps: pick_timestamps(wanted, loaded.caps.max_timestamp_kind),
        language: pick_language(language, loaded.takes_language_hint, &loaded.caps),
        ..Default::default()
    }
}

/// For models that report no language (GigaAM never does). A choice the model
/// did not get is not recorded, so GigaAM-v4 (ru+en, takes no hint) yields "":
/// it does not tell which of its two languages it heard, and a stale "ru" in the
/// settings must not label English text as Russian.
pub(super) fn fallback_language(options: &RunOptions, model: &ModelInfo) -> String {
    match &options.language {
        Some(l) => l.clone(),
        None if model.languages.len() == 1 => model.languages[0].clone(),
        None => String::new(),
    }
}

fn ts_rank(k: TimestampKind) -> u8 {
    match k {
        TimestampKind::None => 0,
        TimestampKind::Segment => 1,
        TimestampKind::Word => 2,
        TimestampKind::Token => 3,
        TimestampKind::Auto => 4,
    }
}

/// The library refuses a granularity finer than the model supports.
pub(super) fn pick_timestamps(wanted: TimestampKind, max: TimestampKind) -> TimestampKind {
    if max == TimestampKind::Auto || ts_rank(wanted) <= ts_rank(max) {
        wanted
    } else {
        max
    }
}

/// GigaAM-v4 handles ru+en by itself and has no language input (it lists both
/// languages but ignores a hint), so it gets none. GigaAM Multilingual uses the
/// hint to pick the encoder's language embedding, like any model with a list.
pub(super) fn pick_language(
    requested: &str,
    takes_hint: bool,
    caps: &Capabilities,
) -> Option<String> {
    let lang = requested.trim();
    if !takes_hint || lang.is_empty() || lang.eq_ignore_ascii_case("auto") {
        return None;
    }
    let lang = lang.to_ascii_lowercase();
    // A model with a fixed list rejects anything else, so let it decide.
    if !caps.languages.is_empty() && !caps.languages.iter().any(|l| l.eq_ignore_ascii_case(&lang)) {
        return None;
    }
    Some(lang)
}
