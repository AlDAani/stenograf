use std::path::Path;

use super::dates::format_date;
use super::format_clock;
use super::prepare::one_line;
use crate::core::i18n::Locale;
use crate::core::types::Transcript;

pub(super) fn title_line(t: &Transcript, locale: Locale) -> String {
    let title = one_line(&t.title);
    if !title.is_empty() {
        return title;
    }
    let from_path = Path::new(&t.source_path)
        .file_name()
        .map(|n| one_line(&n.to_string_lossy()))
        .unwrap_or_default();
    if from_path.is_empty() {
        locale.messages().export.untitled.to_string()
    } else {
        from_path
    }
}

/// "Duration: 05:07 · Model: gigaam-v4 · Date: 21 Dec 2026"
pub(super) fn metadata_line(t: &Transcript, locale: Locale) -> String {
    let labels = &locale.messages().export;
    let mut parts = vec![format!("{}: {}", labels.duration, format_clock(t.duration_ms))];
    let model = one_line(&t.model_id);
    if !model.is_empty() {
        parts.push(format!("{}: {model}", labels.model));
    }
    if t.created_at > 0 {
        parts.push(format!("{}: {}", labels.date, format_date(t.created_at, locale)));
    }
    parts.join(" · ")
}
