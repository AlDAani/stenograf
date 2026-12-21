use super::echo::{drop_bleed, drop_echo, similar};
use super::merge::{merge, with_speaker};
use crate::core::types::{Pcm16k, Segment};

fn seg(start: u64, end: u64, text: &str) -> Segment {
    Segment { start_ms: start, end_ms: end, text: text.into(), speaker: None }
}

#[test]
fn similar_texts_match_despite_case_and_punctuation() {
    assert!(similar("Давайте обсудим контракты сегодня.", "давайте обсудим контракты сегодня"));
    assert!(similar(
        "обсудим контракты сегодня",
        "Итак, давайте обсудим контракты сегодня вечером"
    ));
    assert!(!similar("привет как дела", "обсудим контракты сегодня"));
    assert!(!similar("", "что-то"));
    assert!(similar(
        "Вот только там ожидается поле permission level, где прописаны часы первый",
        "Вот только там ожидается поле permission level, где прописано число, потому что так когда-то предлагалось",
    ));
}

#[test]
fn echo_is_dropped_only_when_overlapping_and_similar() {
    let me = vec![
        seg(0, 2_000, "мой собственный вопрос"),
        seg(5_000, 8_000, "давайте обсудим контракты сегодня"),
        seg(20_000, 22_000, "давайте обсудим контракты сегодня"),
    ];
    let them = vec![seg(5_200, 8_100, "Давайте обсудим контракты сегодня.")];
    let (kept, dropped) = drop_echo(me, &them);
    assert_eq!(dropped, 1);
    assert_eq!(kept.iter().map(|s| s.start_ms).collect::<Vec<_>>(), vec![0, 20_000]);
}

#[test]
fn bleed_far_quieter_than_the_call_is_dropped() {
    let mic = Pcm16k { samples: [vec![0.3; 16_000], vec![0.001; 16_000]].concat() };
    let call = Pcm16k { samples: vec![0.3; 32_000] };
    let (kept, dropped) = drop_bleed(vec![seg(0, 1_000, "a"), seg(1_000, 2_000, "b")], &mic, &call);
    assert_eq!(dropped, 1);
    assert_eq!(kept[0].text, "a");
}

#[test]
fn merge_orders_by_start_and_keeps_labels() {
    let me = with_speaker(vec![seg(0, 1, "a"), seg(10, 11, "c")], "me");
    let them = with_speaker(vec![seg(5, 6, "b"), seg(10, 12, "d")], "them");
    let all = merge(me, them);
    let order: Vec<_> = all.iter().map(|s| (s.text.as_str(), s.speaker.as_deref())).collect();
    assert_eq!(
        order,
        vec![("a", Some("me")), ("b", Some("them")), ("c", Some("me")), ("d", Some("them"))]
    );
}
