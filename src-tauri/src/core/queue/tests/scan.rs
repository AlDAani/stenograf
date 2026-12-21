use std::cmp::Ordering;
use std::path::Path;

use super::{test_media, TempDir};
use crate::core::queue::scan::{expand_paths, natural_cmp, natural_path_cmp};

#[test]
fn natural_sort_orders_numbers_by_value() {
    let mut names = vec![
        "10.mp4",
        "2.mp4",
        "1.mp4",
        "Урок 10.mp4",
        "урок 2.mp4",
        "a01.mp4",
        "a1.mp4",
        "B.mp4",
        "a.mp4",
    ];
    names.sort_by(|a, b| natural_cmp(a, b));
    assert_eq!(
        names,
        vec![
            "1.mp4",
            "2.mp4",
            "10.mp4",
            "a.mp4",
            "a1.mp4",
            "a01.mp4",
            "B.mp4",
            "урок 2.mp4",
            "Урок 10.mp4"
        ]
    );
}

#[test]
fn natural_sort_handles_huge_numbers_and_paths() {
    assert_eq!(
        natural_cmp("x99999999999999999999999", "x100000000000000000000000"),
        Ordering::Less
    );
    assert_eq!(
        natural_path_cmp(Path::new("/v/Курс 2/10.mp4"), Path::new("/v/Курс 10/1.mp4")),
        Ordering::Less
    );
    assert_eq!(natural_path_cmp(Path::new("/v/a"), Path::new("/v/a/b")), Ordering::Less);
}

#[test]
fn expand_walks_folders_keeps_media_skips_hidden_and_sorts_naturally() {
    let dir = TempDir::new();
    let root = dir.path().join("course");
    dir.file("course/10.mp4");
    dir.file("course/2.mp4");
    dir.file("course/notes.txt");
    dir.file("course/cover.jpg");
    dir.file("course/.hidden.mp4");
    dir.file("course/._2.mp4");
    dir.file("course/.git/objects.mp4");
    dir.file("course/sub/1.mp3");
    dir.file("course/sub/deeper/3.MOV");
    dir.file("course/$RECYCLE.BIN/S-1-5-21/$R1A2B3C.mp4");
    dir.file("course/System Volume Information/x.mp4");
    let explicit = dir.file("readme.md");

    let inputs = [root.clone(), explicit, root.join("missing.mp4"), root];
    let rel: Vec<String> = expand_paths(&inputs, &test_media)
        .iter()
        .map(|p| p.strip_prefix(dir.path()).unwrap().to_string_lossy().replace('\\', "/"))
        .collect();
    assert_eq!(
        rel,
        vec![
            "course/2.mp4",
            "course/10.mp4",
            "course/sub/1.mp3",
            "course/sub/deeper/3.MOV",
            "readme.md"
        ]
    );
}
