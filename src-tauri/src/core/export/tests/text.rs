use super::{lesson, opts, opts_en, render_str, sample, seg, transcript, without_fillers};
use crate::core::types::ExportFormat;

#[test]
fn txt_with_timestamps() {
    let out = render_str(&sample(), ExportFormat::Txt, &opts(true));
    let expected = "Лекция 3: React & <JSX>.mp4\n\n\
[00:00] Ну вот, смотрите, сегодня мы разберём React hooks. Начнём с useState и useEffect. Хук useEffect запускается после рендера, и это важно понимать, потому что side effects не должны блокировать отрисовку интерфейса. Первая строка вторая строка\n\n\
[1:02:05] Финал: final words < > & -->\n";
    assert_eq!(out, expected);
}

#[test]
fn txt_without_timestamps_and_with_fillers_removed() {
    let out = render_str(&sample(), ExportFormat::Txt, &without_fillers());
    assert!(out.starts_with(
        "Лекция 3: React & <JSX>.mp4\n\nСмотрите, сегодня мы разберём React hooks. Начнём"
    ));
    assert!(!out.contains('['));
    assert!(!out.contains("Ну вот"));
}

#[test]
fn fillers_are_removed_across_segment_boundaries() {
    let t = lesson(
        "/a/lec.mp4",
        vec![
            seg(0, 1_000, "Эээ, текст"),
            seg(1_000, 1_500, "эээ"),
            seg(1_500, 3_000, "ну очень важно"),
            seg(3_000, 4_000, "Готово."),
            seg(4_000, 5_000, "Ну, дальше."),
        ],
    );
    let out = render_str(&t, ExportFormat::Txt, &without_fillers());
    assert_eq!(out, "lec.mp4\n\nТекст ну очень важно Готово. Дальше.\n");
}

#[test]
fn md_layout() {
    let out = render_str(&sample(), ExportFormat::Md, &opts(true));
    let mut lines = out.lines();
    assert_eq!(lines.next(), Some("# Лекция 3: React & \\<JSX\\>.mp4"));
    assert_eq!(lines.next(), Some(""));
    assert_eq!(lines.next(), Some("Длительность: 1:02:08 · Модель: gigaam-v4 · Дата: 21.12.2025"));
    assert_eq!(lines.next(), Some(""));
    assert_eq!(
        lines.next(),
        Some("**[00:00]** Ну вот, смотрите, сегодня мы разберём React hooks. Начнём с useState и useEffect. Хук useEffect запускается после рендера, и это важно понимать, потому что side effects не должны блокировать отрисовку интерфейса. Первая строка вторая строка")
    );
    assert!(out.contains("\n\n**[1:02:05]** Финал: final words \\< \\> & --\\>\n"));
    assert!(out.ends_with('\n') && !out.ends_with("\n\n"));
}

#[test]
fn md_header_follows_the_locale() {
    let out = render_str(&sample(), ExportFormat::Md, &opts_en(false));
    assert_eq!(
        out.lines().nth(2),
        Some("Duration: 1:02:08 · Model: gigaam-v4 · Date: 21 Dec 2025")
    );
}

#[test]
fn md_escapes_block_starts_without_timestamps() {
    let t = transcript(vec![
        seg(0, 1_000, "# не заголовок"),
        seg(10_000, 11_000, "1. не список"),
        seg(20_000, 20_500, "обычный"),
        seg(30_000, 31_000, "3.5 миллиона параметров"),
        seg(40_000, 41_000, "2) второй"),
        seg(50_000, 51_000, "7."),
        seg(60_000, 61_000, "> не цитата"),
        seg(70_000, 71_000, "def __init__(self, *args) и <div> [ссылка]"),
    ]);
    let out = render_str(&t, ExportFormat::Md, &opts(false));
    assert!(out.contains("\n\\# не заголовок\n"));
    assert!(out.contains("\n1\\. не список\n"));
    assert!(out.contains("\nобычный\n"));
    assert!(out.contains("\n3.5 миллиона параметров\n"));
    assert!(out.contains("\n2\\) второй\n"));
    assert!(out.contains("\n7\\.\n"));
    assert!(out.contains("\n\\> не цитата\n"));
    assert!(out.contains("\ndef \\_\\_init\\_\\_(self, \\*args) и \\<div\\> \\[ссылка\\]\n"));
}

#[test]
fn empty_transcript_keeps_the_header() {
    let t = transcript(vec![]);
    assert_eq!(render_str(&t, ExportFormat::Txt, &opts(true)), "Лекция 3: React & <JSX>.mp4\n");
    assert_eq!(
        render_str(&t, ExportFormat::Md, &opts(true)),
        "# Лекция 3: React & \\<JSX\\>.mp4\n\nДлительность: 00:00 · Модель: gigaam-v4 · Дата: 21.12.2025\n"
    );
}

#[test]
fn empty_title_falls_back_to_file_name_then_to_a_localized_word() {
    let mut t = transcript(vec![]);
    t.title = "  ".into();
    assert!(render_str(&t, ExportFormat::Txt, &opts(false))
        .starts_with("Лекция 3: React & <JSX>.mp4\n"));
    t.source_path = String::new();
    assert!(render_str(&t, ExportFormat::Txt, &opts(false)).starts_with("Расшифровка\n"));
    assert!(render_str(&t, ExportFormat::Txt, &opts_en(false)).starts_with("Transcript\n"));
}
