use super::seg;
use crate::core::export::paragraphs::paragraphs;
use crate::core::types::{Ms, Segment};

fn starts(segs: &[Segment]) -> Vec<Ms> {
    paragraphs(segs).iter().map(|p| p.start_ms).collect()
}

fn texts(segs: &[Segment]) -> Vec<String> {
    paragraphs(segs).iter().map(|p| p.text.clone()).collect()
}

#[test]
fn unpunctuated_speech_is_forced_apart_every_90_s() {
    let segs: Vec<Segment> =
        (0..30).map(|i| seg(i * 5_000, (i + 1) * 5_000, &format!("фраза {i}"))).collect();
    assert_eq!(starts(&segs), vec![0, 90_000]);
}

#[test]
fn finished_sentences_split_at_the_first_end_after_45_s() {
    let segs: Vec<Segment> =
        (0..30).map(|i| seg(i * 5_000, (i + 1) * 5_000, &format!("Фраза {i}."))).collect();
    assert_eq!(starts(&segs), vec![0, 45_000, 90_000, 135_000]);
}

#[test]
fn short_pauses_between_breaths_keep_one_paragraph() {
    assert_eq!(
        texts(&[seg(0, 1_000, "всё,"), seg(4_000, 5_000, "да,"), seg(9_000, 12_000, "поехали.")]),
        vec!["всё, да, поехали."]
    );
}

#[test]
fn two_second_pause_splits_only_after_20_s_and_a_finished_sentence() {
    assert_eq!(
        texts(&[seg(0, 21_000, "Первая мысль."), seg(23_000, 24_000, "Вторая.")]),
        vec!["Первая мысль.", "Вторая."]
    );
    assert_eq!(
        texts(&[seg(0, 21_000, "первая мысль и"), seg(23_000, 24_000, "продолжение")]),
        vec!["первая мысль и продолжение"]
    );
}

#[test]
fn long_silence_always_splits() {
    assert_eq!(texts(&[seg(0, 1_000, "а"), seg(9_000, 10_000, "б")]), vec!["а", "б"]);
}
