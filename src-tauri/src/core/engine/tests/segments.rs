use super::{texts, tok, words};
use crate::core::engine::{build_segments, TimedToken};

#[test]
fn empty_input_gives_no_segments() {
    assert!(build_segments(&[], 3000, 15000).is_empty());
    assert!(build_segments(&[tok("   ", 0, 100)], 3000, 15000).is_empty());
}

#[test]
fn joins_subwords_and_collapses_whitespace() {
    let t = vec![
        tok(" При", 0, 200),
        tok("вет", 200, 400),
        tok("  ,", 400, 450),
        tok("  мир", 500, 800),
    ];
    let s = build_segments(&t, 3000, 15000);
    assert_eq!(texts(&s), vec!["Привет , мир"]);
    assert_eq!((s[0].start_ms, s[0].end_ms), (0, 800));
}

#[test]
fn sentence_end_breaks_only_after_min_length() {
    let mut t = words(&["Да."], 0, 1000);
    t.extend(words(&["Это", "длинное", "предложение."], 1000, 1000));
    t.extend(words(&["Следующее."], 4000, 500));
    let s = build_segments(&t, 3000, 15000);
    assert_eq!(texts(&s), vec!["Да. Это длинное предложение.", "Следующее."]);
    assert_eq!((s[0].start_ms, s[0].end_ms), (0, 4000));
    assert_eq!((s[1].start_ms, s[1].end_ms), (4000, 4500));
}

#[test]
fn all_sentence_marks_and_closers() {
    for end in ["!", "?", "…", ".»", "?\"", "!)"] {
        let last = format!("четыре{end}");
        let mut t = words(&["раз", "два", "три", &last], 0, 1000);
        t.extend(words(&["дальше"], 4000, 500));
        let s = build_segments(&t, 3000, 15000);
        assert_eq!(s.len(), 2, "mark {end:?}: {:?}", texts(&s));
        assert_eq!(s[1].text, "дальше");
    }
}

#[test]
fn no_break_inside_a_word_after_a_dot() {
    let mut t = words(&["число"], 0, 3500);
    t.push(tok(" 3", 3500, 3600));
    t.push(tok(".", 3600, 3700));
    t.push(tok("5", 3700, 3800));
    t.extend(words(&["конец"], 3800, 500));
    let s = build_segments(&t, 3000, 15000);
    assert_eq!(texts(&s), vec!["число 3.5 конец"]);
}

#[test]
fn ellipsis_from_three_dots_breaks_once() {
    let mut t = words(&["долго", "думал"], 0, 2000);
    t.push(tok(".", 4000, 4050));
    t.push(tok(".", 4050, 4100));
    t.push(tok(".", 4100, 4150));
    t.extend(words(&["потом"], 4150, 500));
    let s = build_segments(&t, 3000, 15000);
    assert_eq!(texts(&s), vec!["долго думал...", "потом"]);
}

#[test]
fn pause_breaks_even_without_punctuation() {
    let mut t = words(&["первая", "часть"], 0, 300);
    t.extend(words(&["вторая"], 600 + 800, 300));
    t.extend(words(&["часть"], 1700 + 799, 300));
    let s = build_segments(&t, 3000, 15000);
    assert_eq!(texts(&s), vec!["первая часть", "вторая часть"]);
    assert_eq!((s[1].start_ms, s[1].end_ms), (1400, 2799));
}

#[test]
fn pause_breaks_between_subword_tokens_too() {
    let t = vec![tok(" сло", 0, 300), tok("во", 2000, 2300)];
    let s = build_segments(&t, 3000, 15000);
    assert_eq!(texts(&s), vec!["сло", "во"]);
}

#[test]
fn punctuation_after_a_pause_stays_with_previous_words() {
    let t = vec![
        tok(" которое", 0, 500),
        tok(" не", 500, 700),
        tok(" ,", 2000, 2050),
        tok(" собственно", 2100, 2600),
    ];
    let s = build_segments(&t, 3000, 15000);
    assert_eq!(texts(&s), vec!["которое не ,", "собственно"]);
    assert_eq!((s[0].start_ms, s[0].end_ms), (0, 700));
    assert_eq!((s[1].start_ms, s[1].end_ms), (2100, 2600));
    let t = vec![tok(" да", 0, 300), tok(",", 300, 350), tok(" нет", 350, 600)];
    assert_eq!(texts(&build_segments(&t, 3000, 15000)), vec!["да, нет"]);
}

#[test]
fn forced_break_past_max_at_word_boundary() {
    let list: Vec<String> = (0..40).map(|i| format!("w{i}")).collect();
    let refs: Vec<&str> = list.iter().map(String::as_str).collect();
    let s = build_segments(&words(&refs, 0, 1000), 3000, 15000);
    assert_eq!(s.len(), 3);
    assert_eq!((s[0].start_ms, s[0].end_ms), (0, 15000));
    assert_eq!((s[1].start_ms, s[1].end_ms), (15000, 30000));
    assert_eq!((s[2].start_ms, s[2].end_ms), (30000, 40000));
    assert!(s[0].text.starts_with("w0 ") && s[0].text.ends_with(" w14"));
}

#[test]
fn forced_break_waits_for_word_start() {
    let mut t = words(&["длинное"], 0, 15000);
    t.push(tok("слово", 15000, 15500));
    t.push(tok("часть", 15500, 16000));
    t.extend(words(&["новое"], 16000, 500));
    let s = build_segments(&t, 3000, 15000);
    assert_eq!(texts(&s), vec!["длинноесловочасть", "новое"]);
}

#[test]
fn standalone_space_token_marks_word_start() {
    let t = vec![tok(" раз", 0, 15000), tok(" ", 15000, 15000), tok("два", 15000, 15500)];
    let s = build_segments(&t, 3000, 15000);
    assert_eq!(texts(&s), vec!["раз", "два"]);
}

#[test]
fn safety_valve_without_any_word_boundary() {
    let t: Vec<TimedToken> = (0..40).map(|i| tok("字", i * 1000, (i + 1) * 1000)).collect();
    let s = build_segments(&t, 3000, 15000);
    assert!(s.len() >= 2);
    assert!(s.iter().all(|x| x.end_ms - x.start_ms <= 31000));
}

#[test]
fn end_never_before_start() {
    let t = vec![tok(" a", 500, 100), tok(" b", 600, 700)];
    let s = build_segments(&t, 3000, 15000);
    assert_eq!(s.len(), 1);
    assert_eq!((s[0].start_ms, s[0].end_ms), (500, 700));
}
