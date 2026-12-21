use crate::core::postprocess::{apply_replacements, apply_to_segments};
use crate::core::types::{Replacement, Segment};

fn rep(from: &str, to: &str, whole_word: bool, case_sensitive: bool) -> Replacement {
    Replacement { from: from.into(), to: to.into(), whole_word, case_sensitive }
}

#[test]
fn replaces_latin_case_insensitively_inserting_as_is() {
    let r = [rep("ViteSt", "Vitest", true, false)];
    assert_eq!(apply_replacements("запустим vitest и VITEST", &r), "запустим Vitest и Vitest");
}

#[test]
fn cyrillic_whole_word_respects_boundaries() {
    let r = [rep("питон", "Python", true, false)];
    assert_eq!(
        apply_replacements("Питон и питоны, питон. Питон!", &r),
        "Python и питоны, Python. Python!"
    );
}

#[test]
fn hyphen_is_a_boundary_but_a_cyrillic_word_is_not() {
    let r = [rep("гит", "Git", true, false)];
    assert_eq!(
        apply_replacements("гитхаб, гит-репозиторий и гит", &r),
        "гитхаб, Git-репозиторий и Git"
    );
}

#[test]
fn latin_and_cyrillic_glued_together_are_one_word() {
    let r = [rep("react", "React", true, true)];
    assert_eq!(apply_replacements("reactом и react", &r), "reactом и React");
    let r = [rep("api", "API", true, false)];
    assert_eq!(apply_replacements("apiшка, api и апи", &r), "apiшка, API и апи");
}

#[test]
fn combining_mark_counts_as_word_char() {
    let r = [rep("мои", "наши", true, false)];
    assert_eq!(apply_replacements("мои\u{306} мои", &r), "мои\u{306} наши");
}

#[test]
fn metacharacters_are_literal() {
    let r = [rep("c++", "C++", true, false)];
    assert_eq!(apply_replacements("пишем на c++ и c", &r), "пишем на C++ и c");
    let r = [rep("a.b", "X", false, false)];
    assert_eq!(apply_replacements("axb a.b", &r), "axb X");
    let r = [rep("(1)", "[1]", true, true)];
    assert_eq!(apply_replacements("см. (1) и 1", &r), "см. [1] и 1");
}

#[test]
fn replacement_text_is_not_expanded() {
    let r = [rep("цена", "$1 и $0", true, false)];
    assert_eq!(apply_replacements("цена", &r), "$1 и $0");
}

#[test]
fn case_sensitive_and_substring_modes() {
    let r = [rep("Go", "Golang", true, true)];
    assert_eq!(apply_replacements("Go go GO", &r), "Golang go GO");
    let r = [rep("ё", "е", false, true)];
    assert_eq!(apply_replacements("ещё всё", &r), "еще все");
    let r = [rep("ёж", "ёжик", true, false)];
    assert_eq!(apply_replacements("Ёж и ЁЖ", &r), "ёжик и ёжик");
}

#[test]
fn empty_from_ignored_and_order_kept() {
    let r = [rep("", "x", true, false), rep("а", "б", true, true), rep("б", "в", true, true)];
    assert_eq!(apply_replacements("а б", &r), "в в");
    assert_eq!(apply_replacements("", &r), "");
}

#[test]
fn rejected_candidate_does_not_hide_a_later_match() {
    let r = [rep("ab", "X", true, false)];
    assert_eq!(apply_replacements("abab ab", &r), "abab X");
}

#[test]
fn segments_keep_timing() {
    let segs = vec![
        Segment { speaker: None, start_ms: 0, end_ms: 1000, text: "это гит".into() },
        Segment { speaker: None, start_ms: 1000, end_ms: 2500, text: "гитхаб".into() },
    ];
    let out = apply_to_segments(&segs, &[rep("гит", "Git", true, false)]);
    assert_eq!(
        out[0],
        Segment { speaker: None, start_ms: 0, end_ms: 1000, text: "это Git".into() }
    );
    assert_eq!(
        out[1],
        Segment { speaker: None, start_ms: 1000, end_ms: 2500, text: "гитхаб".into() }
    );
}
