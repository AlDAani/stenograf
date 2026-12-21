use super::{opts, opts_en, render_str, seg, transcript};
use crate::core::export::speaker_label;
use crate::core::i18n::Locale;
use crate::core::types::{ExportFormat, Segment, Transcript};

fn said(speaker: &str, start: u64, end: u64, text: &str) -> Segment {
    Segment { speaker: Some(speaker.into()), ..seg(start, end, text) }
}

fn call() -> Transcript {
    transcript(vec![
        said("me", 0, 2_000, "Привет, слышно меня?"),
        said("them", 2_100, 4_000, "Да, отлично слышно."),
        said("them:2", 4_100, 6_000, "И мне тоже."),
        said("me", 6_100, 8_000, "Тогда начнём."),
    ])
}

#[test]
fn labels_follow_the_locale() {
    assert_eq!(speaker_label("me", Locale::En), "Me");
    assert_eq!(speaker_label("me", Locale::Ru), "Я");
    assert_eq!(speaker_label("them", Locale::En), "Other side");
    assert_eq!(speaker_label("them", Locale::Ru), "Собеседник");
    assert_eq!(speaker_label("them:2", Locale::En), "Speaker 2");
    assert_eq!(speaker_label("them:3", Locale::Ru), "Собеседник 3");
    assert_eq!(speaker_label("them:x", Locale::En), "them:x");
}

#[test]
fn txt_gives_each_speaker_turn_its_own_labelled_paragraph() {
    let out = render_str(&call(), ExportFormat::Txt, &opts_en(true));
    assert!(out.ends_with(
        "\n[00:00] Me: Привет, слышно меня?\n\n[00:02] Other side: Да, отлично слышно.\n\n\
[00:04] Speaker 2: И мне тоже.\n\n[00:06] Me: Тогда начнём.\n"
    ));
}

#[test]
fn md_bolds_the_label() {
    let out = render_str(&call(), ExportFormat::Md, &opts(false));
    assert!(out.contains("\n**Я:** Привет, слышно меня?\n"));
    assert!(out.contains("\n**Собеседник 2:** И мне тоже.\n"));
}

#[test]
fn subtitles_prefix_the_cue_text() {
    let srt = render_str(&call(), ExportFormat::Srt, &opts(false));
    assert!(srt.contains("00:00:00,000 --> 00:00:02,000\nЯ: Привет, слышно меня?\n"));
    let vtt = render_str(&call(), ExportFormat::Vtt, &opts_en(false));
    assert!(vtt.contains("\nOther side: Да, отлично слышно.\n"));
}

#[test]
fn plain_transcripts_have_no_labels() {
    let t = transcript(vec![seg(0, 1_000, "Просто текст.")]);
    assert!(render_str(&t, ExportFormat::Txt, &opts_en(false)).ends_with("\nПросто текст.\n"));
}
