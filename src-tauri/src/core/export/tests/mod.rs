mod dates;
mod docx;
mod files;
mod json;
mod paragraphs;
mod speakers;
mod subtitles;
mod text;

use std::path::Path;

use super::{render, ExportOptions};
use crate::core::i18n::Locale;
use crate::core::types::{ExportFormat, Ms, Segment, Transcript};

pub(super) const ALL: [ExportFormat; 6] = [
    ExportFormat::Txt,
    ExportFormat::Md,
    ExportFormat::Srt,
    ExportFormat::Vtt,
    ExportFormat::Docx,
    ExportFormat::Json,
];

pub(super) fn seg(start_ms: Ms, end_ms: Ms, text: &str) -> Segment {
    Segment { start_ms, end_ms, text: text.into(), speaker: None }
}

pub(super) fn transcript(segments: Vec<Segment>) -> Transcript {
    let duration_ms = segments.iter().map(|s| s.end_ms).max().unwrap_or(0);
    Transcript {
        id: "job-1".into(),
        source_path: "/Users/test/Лекции/Лекция 3: React & <JSX>.mp4".into(),
        title: "Лекция 3: React & <JSX>.mp4".into(),
        duration_ms,
        model_id: "gigaam-v4".into(),
        language: "ru".into(),
        // 2025-12-21 10:05:00 UTC
        created_at: 1_766_311_500,
        processing_seconds: 12.5,
        segments,
        edited: false,
        source_size: 1234,
        source_mtime: 5678,
    }
}

pub(super) fn lesson(source: &str, segments: Vec<Segment>) -> Transcript {
    let mut t = transcript(segments);
    t.source_path = source.into();
    t.title = Path::new(source).file_name().expect("name").to_string_lossy().into_owned();
    t
}

/// Mixed Russian and English: a 2.5 s pause after the second segment, a long
/// segment, one with a newline, and an hour-plus timestamp at the end.
pub(super) fn sample() -> Transcript {
    transcript(vec![
        seg(0, 2_400, "Ну вот, смотрите, сегодня мы разберём React hooks."),
        seg(2_400, 5_000, "Начнём с useState и useEffect."),
        seg(7_500, 19_000, "Хук useEffect запускается после рендера, и это важно понимать, потому что side effects не должны блокировать отрисовку интерфейса."),
        seg(19_000, 21_000, "Первая строка\nвторая строка"),
        seg(3_725_000, 3_728_500, "Финал: final words < > & -->"),
    ])
}

pub(super) fn opts(timestamps_in_text: bool) -> ExportOptions {
    ExportOptions { timestamps_in_text, remove_fillers: false, locale: Locale::Ru }
}

pub(super) fn opts_en(timestamps_in_text: bool) -> ExportOptions {
    ExportOptions { locale: Locale::En, ..opts(timestamps_in_text) }
}

pub(super) fn without_fillers() -> ExportOptions {
    ExportOptions { remove_fillers: true, ..opts(false) }
}

pub(super) fn render_str(t: &Transcript, f: ExportFormat, o: &ExportOptions) -> String {
    String::from_utf8(render(t, f, o).expect("render")).expect("utf-8")
}
