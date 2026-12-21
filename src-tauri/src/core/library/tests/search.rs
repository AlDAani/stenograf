use super::{hit_ids, lib, transcript};

#[test]
fn search_normalizes_case_and_yo() {
    let (_tmp, lib) = lib();
    lib.save(&transcript("s1", "Лекция", 1, &["Ещё раз про ЁЖИКА", "Другое"])).unwrap();
    for q in ["еще", "ЕЩЁ", "ёжика", "ЕЖИК", "  еще   ежик ", "еще еще"]
    {
        let hits = lib.search(q, 10).unwrap();
        assert_eq!(hits.len(), 1, "query {q:?}");
        assert_eq!(hits[0].segment_index, 0);
        assert_eq!(hits[0].text, "Ещё раз про ЁЖИКА");
        assert_eq!(hits[0].title, "Лекция");
    }
}

#[test]
fn empty_query_or_zero_limit_finds_nothing() {
    let (_tmp, lib) = lib();
    lib.save(&transcript("s1", "x", 1, &["еще"])).unwrap();
    assert!(lib.search("", 10).unwrap().is_empty());
    assert!(lib.search("   ", 10).unwrap().is_empty());
    assert!(lib.search("еще", 0).unwrap().is_empty());
}

#[test]
fn search_requires_all_terms_in_one_segment() {
    let (_tmp, lib) = lib();
    lib.save(&transcript("s1", "x", 1, &["кот спит", "пёс бежит", "кот и пёс"])).unwrap();
    let hits = lib.search("кот пес", 10).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].segment_index, 2);
    assert_eq!(hits[0].start_ms, 2000);
    assert!(lib.search("спит пес", 10).unwrap().is_empty());
    assert!(lib.search("спит\nпес", 10).unwrap().is_empty());
    assert_eq!(lib.search("бежи", 10).unwrap().len(), 1);
}

#[test]
fn search_title_match_returns_first_segment_once() {
    let (_tmp, lib) = lib();
    lib.save(&transcript("t1", "Урок про Rust", 1, &["вступление", "про rust подробно"])).unwrap();
    lib.save(&transcript("t2", "Урок Rust пустой", 0, &[])).unwrap();
    let hits = lib.search("rust урок", 10).unwrap();
    let got: Vec<_> =
        hits.iter().map(|h| (h.transcript_id.as_str(), h.segment_index, h.text.as_str())).collect();
    assert_eq!(got, [("t1", 0, "вступление"), ("t2", 0, "")]);
    let hits = lib.search("rust", 10).unwrap();
    assert_eq!(hit_ids(&hits), [("t1", 0), ("t1", 1), ("t2", 0)]);
}

#[test]
fn search_orders_newest_first_and_limits() {
    let (_tmp, lib) = lib();
    lib.save(&transcript("old", "a", 100, &["слово один", "слово два"])).unwrap();
    lib.save(&transcript("new", "b", 200, &["нет", "слово три", "слово четыре"])).unwrap();
    let hits = lib.search("слово", 10).unwrap();
    assert_eq!(hit_ids(&hits), [("new", 1), ("new", 2), ("old", 0), ("old", 1)]);
    let hits = lib.search("слово", 3).unwrap();
    assert_eq!(hits.len(), 3);
    assert_eq!(hits[2].transcript_id, "old");
    assert_eq!(lib.search("слово", 1).unwrap().len(), 1);
}

#[test]
fn search_keeps_char_boundaries_for_multi_char_lowercase() {
    let (_tmp, lib) = lib();
    lib.save(&transcript("u1", "x", 1, &["İstanbul ÉCOLE", "naïve café"])).unwrap();
    assert_eq!(lib.search("école", 10).unwrap().len(), 1);
    assert_eq!(lib.search("CAFÉ", 10).unwrap()[0].segment_index, 1);
    assert_eq!(lib.search("stanbul", 10).unwrap().len(), 1);
}
