use std::sync::Arc;
use std::time::Instant;

use super::super::text_cache::SEARCH_TEXT_IDLE;
use super::super::SEARCH_BATCH;
use super::{file_names, lib, transcript};
use crate::core::library::Library;

#[test]
fn summary_paths_do_not_load_search_text() {
    let (_tmp, lib) = lib();
    lib.save(&transcript("a", "x", 1, &["яблоко"])).unwrap();
    lib.save(&transcript("b", "y", 2, &["груша"])).unwrap();
    let fresh = Library::new(lib.dir().clone()).unwrap();
    fresh.list().unwrap();
    fresh.find_unchanged("/media/x", 100, 200).unwrap();
    fresh.save(&transcript("c", "z", 3, &["слива"])).unwrap();
    assert!(fresh.texts.lock().map.is_empty());
    assert!(!fresh.texts.lock().is_warm());
}

#[test]
fn search_text_is_loaded_by_search_and_kept_current_by_saves() {
    let (_tmp, lib) = lib();
    for (id, word) in [("a", "яблоко"), ("b", "груша"), ("c", "слива")] {
        lib.save(&transcript(id, "x", 1, &[word])).unwrap();
    }
    let fresh = Library::new(lib.dir().clone()).unwrap();
    assert_eq!(fresh.search("груша", 10).unwrap().len(), 1);
    assert_eq!(fresh.texts.lock().map.len(), 3);
    fresh.save(&transcript("d", "w", 4, &["вишня"])).unwrap();
    assert_eq!(fresh.texts.lock().map.len(), 4);
    assert_eq!(fresh.search("вишня", 10).unwrap()[0].transcript_id, "d");
    fresh.delete("a").unwrap();
    assert_eq!(fresh.texts.lock().map.len(), 3);
}

#[test]
fn idle_search_text_is_dropped() {
    let (_tmp, lib) = lib();
    lib.save(&transcript("a", "x", 1, &["яблоко"])).unwrap();
    assert_eq!(lib.search("яблоко", 10).unwrap().len(), 1);
    lib.list().unwrap();
    assert_eq!(lib.texts.lock().map.len(), 1);
    // A clock younger than the idle period cannot express "long ago".
    let Some(old) = Instant::now().checked_sub(SEARCH_TEXT_IDLE) else {
        return;
    };
    lib.texts.lock().last_search = Some(old);
    lib.find_unchanged("/media/x", 100, 200).unwrap();
    assert!(lib.texts.lock().map.is_empty());
    assert!(!lib.texts.lock().is_warm());
    assert_eq!(lib.search("яблоко", 10).unwrap().len(), 1);
}

#[test]
fn search_reads_in_batches_and_stops_early() {
    let (_tmp, lib) = lib();
    let total = SEARCH_BATCH * 2 + 5;
    for n in 0..total as u64 {
        lib.save(&transcript(&format!("t{n}"), "x", n, &["общее слово"])).unwrap();
    }
    let fresh = Library::new(lib.dir().clone()).unwrap();
    assert_eq!(fresh.search("общее", 3).unwrap().len(), 3);
    assert_eq!(fresh.texts.lock().map.len(), SEARCH_BATCH);
    let hits = fresh.search("слово", 1000).unwrap();
    assert_eq!(hits.len(), total);
    assert_eq!(hits[0].transcript_id, format!("t{}", total - 1));
    assert_eq!(fresh.texts.lock().map.len(), total);
}

#[test]
fn concurrent_saves_and_edits_never_corrupt_or_lose_changes() {
    let (_tmp, lib) = lib();
    let lib = Arc::new(lib);
    lib.save(&transcript("edit", "x", 1, &["0"; 8])).unwrap();
    let mut handles = Vec::new();
    for n in 0..8u64 {
        let lib = Arc::clone(&lib);
        handles.push(std::thread::spawn(move || {
            for round in 0..25u64 {
                let texts: Vec<String> =
                    (0..50).map(|i| format!("поток {n} круг {round} фраза {i}")).collect();
                let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
                lib.save(&transcript("same", "x", n, &refs)).unwrap();
                lib.save(&transcript(&format!("own{n}"), "x", n, &refs)).unwrap();
                assert_eq!(lib.load("same").unwrap().segments.len(), 50);
                lib.search("фраза", 5).unwrap();
            }
            lib.update_segment("edit", n as usize, &format!("e{n}")).unwrap();
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(lib.load("same").unwrap().segments.len(), 50);
    let edited = lib.load("edit").unwrap();
    for (i, s) in edited.segments.iter().enumerate() {
        assert_eq!(s.text, format!("e{i}"));
    }
    assert_eq!(lib.list().unwrap().len(), 10);
    let fresh = Library::new(lib.dir().clone()).unwrap();
    assert_eq!(fresh.list().unwrap(), lib.list().unwrap());
    assert!(file_names(lib.dir()).iter().all(|n| n.ends_with(".json")));
}

/// Rough speed check at the target size: `--ignored --nocapture`.
#[test]
#[ignore]
fn search_speed_1000x2000() {
    let (_tmp, lib) = lib();
    for n in 0..1000u64 {
        let texts: Vec<String> = (0..2000)
            .map(|i| format!("это фраза номер {i} про обучение моделей и данные {n}"))
            .collect();
        let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
        lib.save(&transcript(&format!("t{n}"), "x", n, &refs)).unwrap();
    }
    let fresh = Library::new(lib.dir().clone()).unwrap();
    let text_mb = |lib: &Library| -> usize {
        let bytes: usize = lib.texts.lock().map.values().map(|(_, t)| t.heap_bytes()).sum();
        bytes >> 20
    };
    let t = Instant::now();
    fresh.list().unwrap();
    eprintln!("cold index build: {:?}", t.elapsed());
    let t = Instant::now();
    fresh.list().unwrap();
    eprintln!("warm list: {:?}", t.elapsed());
    eprintln!("search text held after list: {} MB", text_mb(&fresh));
    let t = Instant::now();
    let hits = fresh.search("несуществующее", 200).unwrap();
    eprintln!("cold search: {} hits in {:?}", hits.len(), t.elapsed());
    eprintln!("search text held after search: {} MB", text_mb(&fresh));
    for q in ["несуществующее", "номер 1999 данные 7", "обучение", "ДАННЫЕ 999"]
    {
        let t = Instant::now();
        let hits = fresh.search(q, 200).unwrap();
        eprintln!("search {q:?}: {} hits in {:?}", hits.len(), t.elapsed());
    }
}
