use transcribe_cpp::{Capabilities, TimestampKind, Transcript};

use super::{texts, tok};
use crate::core::engine::build_segments;
use crate::core::engine::chunk::chunk_segments;
use crate::core::engine::options::{pick_language, pick_timestamps};
use crate::core::engine::run::{chunk_target_secs, LanguageTally};
use crate::core::engine::segments::split_long_segment;
use crate::core::engine::text::split_sentences;
use crate::core::engine::tokens::convert_tokens;
use crate::core::types::Segment;

#[test]
fn convert_tokens_handles_sentencepiece_and_offsets() {
    let raw = vec![
        transcribe_cpp::Token {
            text: "▁При".into(), t0_ms: 0, t1_ms: 120, ..Default::default()
        },
        transcribe_cpp::Token {
            text: "вет".into(), t0_ms: 120, t1_ms: 300, ..Default::default()
        },
        transcribe_cpp::Token {
            text: "<blk>".into(),
            t0_ms: 300,
            t1_ms: 320,
            ..Default::default()
        },
        transcribe_cpp::Token {
            text: "▁мир".into(), t0_ms: -1, t1_ms: -1, ..Default::default()
        },
    ];
    let t = convert_tokens(&raw, 10_000);
    assert_eq!(
        t,
        vec![tok(" При", 10_000, 10_120), tok("вет", 10_120, 10_300), tok(" мир", 10_300, 10_300),]
    );
    let s = build_segments(&t, 3000, 15000);
    assert_eq!(texts(&s), vec!["Привет мир"]);
}

#[test]
fn split_sentences_keeps_closers_and_numbers() {
    assert_eq!(
        split_sentences("Он сказал «да.» Потом 3.5 часа ждал! Конец"),
        vec!["Он сказал «да.»", "Потом 3.5 часа ждал!", "Конец"]
    );
    assert_eq!(split_sentences("  "), Vec::<String>::new());
}

#[test]
fn long_whisper_segment_splits_at_sentences() {
    let seg = Segment {
        speaker: None,
        start_ms: 1000,
        end_ms: 41000,
        text: "Первое предложение тут. Второе предложение тут. Третье тоже здесь. \
               Четвёртое последнее."
            .into(),
    };
    let parts = split_long_segment(seg.clone(), 20_000);
    assert!(parts.len() >= 2, "{parts:?}");
    assert_eq!(parts.first().map(|p| p.start_ms), Some(1000));
    assert_eq!(parts.last().map(|p| p.end_ms), Some(41000));
    for w in parts.windows(2) {
        assert_eq!(w[0].end_ms, w[1].start_ms);
    }
    assert!(parts.iter().all(|p| p.end_ms - p.start_ms <= 20_000));
    let joined = parts.iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join(" ");
    assert_eq!(joined, seg.text);
}

#[test]
fn long_segment_without_sentences_stays_whole() {
    let seg = Segment {
        speaker: None,
        start_ms: 0,
        end_ms: 30000,
        text: "одна длинная фраза без точки".into(),
    };
    assert_eq!(split_long_segment(seg.clone(), 20_000), vec![seg]);
    let short =
        Segment { speaker: None, start_ms: 0, end_ms: 5000, text: "Раз. Два.".into() };
    assert_eq!(split_long_segment(short.clone(), 20_000), vec![short]);
}

#[test]
fn timestamp_request_is_clamped_to_model_max() {
    use TimestampKind as K;
    assert_eq!(pick_timestamps(K::Token, K::Token), K::Token);
    assert_eq!(pick_timestamps(K::Token, K::Word), K::Word);
    assert_eq!(pick_timestamps(K::Segment, K::Token), K::Segment);
    assert_eq!(pick_timestamps(K::Segment, K::None), K::None);
    assert_eq!(pick_timestamps(K::Token, K::Auto), K::Token);
}

#[test]
fn language_hint_rules() {
    let caps = |langs: &[&str]| Capabilities {
        native_sample_rate: 16000,
        languages: langs.iter().map(|s| s.to_string()).collect(),
        translate_target_languages: Vec::new(),
        max_timestamp_kind: TimestampKind::Segment,
        supports_language_detect: true,
        supports_translate: false,
        supports_streaming: false,
        supports_spec_decode: false,
        max_audio_ms: 0,
    };
    let any = caps(&[]);
    assert_eq!(pick_language("auto", true, &any), None);
    assert_eq!(pick_language("", true, &any), None);
    assert_eq!(pick_language("RU", true, &any), Some("ru".into()));
    assert_eq!(pick_language("ru", false, &any), None);
    let ru_kk = caps(&["ru", "kk"]);
    assert_eq!(pick_language("kk", true, &ru_kk), Some("kk".into()));
    assert_eq!(pick_language("KK", true, &ru_kk), Some("kk".into()));
    assert_eq!(pick_language("auto", true, &ru_kk), None);
    assert_eq!(pick_language("de", true, &ru_kk), None);
    let en_ru = caps(&["en", "ru"]);
    assert_eq!(pick_language("ru", true, &en_ru), Some("ru".into()));
    assert_eq!(pick_language("de", true, &en_ru), None);
    assert_eq!(pick_language("ru", false, &en_ru), None);
}

#[test]
fn chunk_without_timing_becomes_one_segment() {
    let t = Transcript {
        text: "  просто   текст ".into(),
        timestamp_kind: TimestampKind::None,
        ..Default::default()
    };
    let s = chunk_segments(&t, 5000, 9000, false);
    assert_eq!(
        s,
        vec![Segment {
            speaker: None, start_ms: 5000, end_ms: 9000, text: "просто текст".into()
        }]
    );
}

#[test]
fn chunk_with_segments_offsets_times() {
    let t = Transcript {
        text: "a".into(),
        timestamp_kind: TimestampKind::Segment,
        segments: vec![
            transcribe_cpp::Segment {
                t0_ms: 0,
                t1_ms: 1000,
                text: " a ".into(),
                ..Default::default()
            },
            transcribe_cpp::Segment {
                t0_ms: 1000,
                t1_ms: 2000,
                text: "".into(),
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    let s = chunk_segments(&t, 120_000, 240_000, false);
    assert_eq!(
        s,
        vec![Segment { speaker: None, start_ms: 120_000, end_ms: 121_000, text: "a".into() }]
    );
}

#[test]
fn auto_language_gets_one_detection_per_whisper_window() {
    let caps = Capabilities {
        native_sample_rate: 16000,
        languages: Vec::new(),
        translate_target_languages: Vec::new(),
        max_timestamp_kind: TimestampKind::Segment,
        supports_language_detect: true,
        supports_translate: false,
        supports_streaming: false,
        supports_spec_decode: false,
        max_audio_ms: 0,
    };
    assert_eq!(chunk_target_secs(&caps, false), 120.0);
    assert!(chunk_target_secs(&caps, true) <= 30.0);
}

#[test]
fn transcript_language_is_the_one_most_text_was_heard_in() {
    let seg = |text: &str| Segment { speaker: None, start_ms: 0, end_ms: 1, text: text.into() };
    let mut tally = LanguageTally::default();
    tally.add(Some("en"), &[seg("Hello there")]);
    tally.add(None, &[seg("ignored text without a language")]);
    tally.add(Some("ru"), &[seg("Привет, это длинный русский кусок")]);
    tally.add(Some("en"), &[seg("Bye")]);
    assert_eq!(tally.main(), Some("ru".into()));
    assert_eq!(LanguageTally::default().main(), None);
}
