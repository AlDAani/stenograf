use std::path::Path;

use crate::core::audio::is_media_file;

#[test]
fn media_extensions_match_case_insensitively() {
    assert!(is_media_file(Path::new("/a/b/lesson.mp4")));
    assert!(is_media_file(Path::new("/a/b/Lesson.MP4")));
    assert!(is_media_file(Path::new("x.WaV")));
    assert!(is_media_file(Path::new("x.m2ts")));
    assert!(is_media_file(Path::new("/с пробелами/Урок 1.Mkv")));
}

#[test]
fn non_media_paths_are_rejected() {
    assert!(!is_media_file(Path::new("notes.txt")));
    assert!(!is_media_file(Path::new("mp4")));
    assert!(!is_media_file(Path::new("/a/b/")));
    assert!(!is_media_file(Path::new("archive.mp4.zip")));
    assert!(!is_media_file(Path::new(".mp4")), "a dot-file has no extension");
}
