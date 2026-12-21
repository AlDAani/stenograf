use std::fs;

use super::super::summary::{preview, PREVIEW_CHARS};
use super::super::write_atomic;
use super::{lib, transcript};
use crate::core::error::AppError;

#[test]
fn list_newest_first_with_summary() {
    let (_tmp, lib) = lib();
    lib.save(&transcript("old", "Старый", 100, &["один два", "три"])).unwrap();
    lib.save(&transcript("new", "Новый", 300, &["  четыре\tпять  "])).unwrap();
    lib.save(&transcript("mid", "Средний", 200, &[])).unwrap();
    let list = lib.list().unwrap();
    let ids: Vec<_> = list.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["new", "mid", "old"]);
    assert_eq!(list[2].word_count, 3);
    assert_eq!(list[2].preview, "один два три");
    assert_eq!(list[0].preview, "четыре пять");
    assert_eq!(list[1].word_count, 0);
    assert_eq!(list[1].preview, "");
    assert_eq!(list[0].title, "Новый");
    assert_eq!(list[0].source_path, "/media/Новый");
    assert_eq!(list[0].duration_ms, 60_000);
}

#[test]
fn list_skips_corrupt_and_foreign_files_until_fixed() {
    let (_tmp, lib) = lib();
    lib.save(&transcript("ok", "x", 1, &["a"])).unwrap();
    fs::write(lib.dir().join("broken.json"), b"{not json").unwrap();
    fs::write(lib.dir().join("notes.txt"), b"hello").unwrap();
    fs::write(lib.dir().join(".ok.json.abc.tmp"), b"partial").unwrap();
    fs::create_dir(lib.dir().join("folder.json")).unwrap();
    let ids: Vec<_> = lib.list().unwrap().into_iter().map(|s| s.id).collect();
    assert_eq!(ids, ["ok"]);
    let fixed = serde_json::to_vec(&transcript("broken", "y", 5, &["b"])).unwrap();
    write_atomic(&lib.dir().join("broken.json"), &fixed).unwrap();
    let ids: Vec<_> = lib.list().unwrap().into_iter().map(|s| s.id).collect();
    assert_eq!(ids, ["broken", "ok"]);
}

#[test]
fn index_sees_external_changes_and_a_removed_directory() {
    let (_tmp, lib) = lib();
    lib.save(&transcript("e1", "x", 1, &["яблоко"])).unwrap();
    assert_eq!(lib.search("яблоко", 10).unwrap().len(), 1);
    let same_length = transcript("e1", "x", 1, &["клубни"]);
    write_atomic(&lib.dir().join("e1.json"), &serde_json::to_vec(&same_length).unwrap()).unwrap();
    assert!(lib.search("яблоко", 10).unwrap().is_empty());
    assert_eq!(lib.search("клубни", 10).unwrap().len(), 1);
    fs::remove_file(lib.dir().join("e1.json")).unwrap();
    assert!(lib.list().unwrap().is_empty());
    fs::remove_dir_all(lib.dir()).unwrap();
    assert!(lib.list().unwrap().is_empty());
    lib.save(&transcript("back", "x", 1, &["a"])).unwrap();
    assert_eq!(lib.list().unwrap().len(), 1);
}

#[test]
fn preview_cuts_at_word_boundary() {
    let word = "слово";
    let text = vec![word; 100].join(" ");
    let p = preview([text.as_str()].into_iter());
    assert!(p.ends_with('…'));
    let body = p.trim_end_matches('…');
    assert!(body.chars().count() <= PREVIEW_CHARS);
    assert!(body.chars().count() > PREVIEW_CHARS - word.chars().count() - 2);
    assert!(body.split(' ').all(|w| w == word));
    assert_eq!(preview(["a  b", "c"].into_iter()), "a b c");
}

#[test]
fn preview_hard_cuts_a_single_huge_word() {
    let huge = "x".repeat(500);
    let p = preview([huge.as_str()].into_iter());
    assert_eq!(p.chars().count(), PREVIEW_CHARS + 1);
}

#[test]
fn find_unchanged_matches_newest() {
    let (_tmp, lib) = lib();
    let mut a = transcript("a", "v.mp4", 100, &["x"]);
    a.source_path = "/v.mp4".into();
    let mut b = a.clone();
    b.id = "b".into();
    b.created_at = 200;
    let mut c = a.clone();
    c.id = "c".into();
    c.created_at = 300;
    c.source_size = 999;
    for t in [&a, &b, &c] {
        lib.save(t).unwrap();
    }
    assert_eq!(lib.find_unchanged("/v.mp4", 100, 200).unwrap().id, "b");
    assert_eq!(lib.find_unchanged("/v.mp4", 999, 200).unwrap().id, "c");
    assert!(lib.find_unchanged("/v.mp4", 100, 201).is_none());
    assert!(lib.find_unchanged("/other.mp4", 100, 200).is_none());
}

#[test]
fn update_segment_edits_and_saves() {
    let (_tmp, lib) = lib();
    lib.save(&transcript("u", "x", 1, &["старый текст", "второй"])).unwrap();
    let t = lib.update_segment("u", 1, "Новый Ёж").unwrap();
    assert!(t.edited);
    assert_eq!(t.segments[1].text, "Новый Ёж");
    assert_eq!(lib.load("u").unwrap(), t);
    assert_eq!(lib.search("еж", 10).unwrap()[0].segment_index, 1);
    assert!(matches!(lib.update_segment("u", 2, "x"), Err(AppError::NotFound(_))));
    assert_eq!(lib.load("u").unwrap(), t);
}
