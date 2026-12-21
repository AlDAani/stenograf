use std::fs;
use std::path::{Path, PathBuf};

use super::{lesson, opts, sample, seg, transcript, without_fillers, ALL};
use crate::core::export::manifest::{Manifest, MANIFEST_NAME, MANIFEST_VERSION};
use crate::core::export::names::{sanitize_stem, MAX_STEM_BYTES};
use crate::core::export::{render, write_exports, ExportOptions};
use crate::core::types::ExportFormat;

fn files_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("read dir")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .filter(|n| n != MANIFEST_NAME)
        .collect();
    names.sort();
    names
}

fn names(paths: &[PathBuf]) -> Vec<String> {
    paths.iter().map(|p| p.file_name().expect("name").to_string_lossy().into_owned()).collect()
}

#[test]
fn stems_are_safe_on_windows_and_macos() {
    assert_eq!(sanitize_stem("Лекция 3: React & <JSX>"), "Лекция 3 React & JSX");
    assert_eq!(sanitize_stem("a/b\\c*d?e\"f|g"), "abcdefg");
    assert_eq!(sanitize_stem("../../etc/passwd"), "etcpasswd");
    assert_eq!(sanitize_stem(".hidden"), "hidden");
    assert_eq!(sanitize_stem("name. . "), "name");
    assert_eq!(sanitize_stem("CON"), "_CON");
    assert_eq!(sanitize_stem("com1.backup"), "_com1.backup");
    assert_eq!(sanitize_stem("CONSOLE"), "CONSOLE");
    assert_eq!(sanitize_stem("..."), "transcript");
    assert_eq!(sanitize_stem("tab\there\nnew"), "tabherenew");
    let s = sanitize_stem(&"я".repeat(300));
    assert!(s.len() <= MAX_STEM_BYTES && s.chars().all(|c| c == 'я'));
}

#[test]
fn writes_every_format_once_with_safe_names() {
    let dir = tempfile::tempdir().expect("tempdir");
    let t = sample();
    let mut formats = ALL.to_vec();
    formats.push(ExportFormat::Txt);
    let paths = write_exports(&t, &formats, dir.path(), &opts(true)).expect("write");
    assert_eq!(paths.len(), 6);
    assert!(paths.iter().all(|p| p.parent() == Some(dir.path())));
    assert_eq!(
        files_in(dir.path()),
        vec![
            "Лекция 3 React & JSX.docx",
            "Лекция 3 React & JSX.md",
            "Лекция 3 React & JSX.srt",
            "Лекция 3 React & JSX.transcript.json",
            "Лекция 3 React & JSX.txt",
            "Лекция 3 React & JSX.vtt",
        ]
    );
    let txt = fs::read(&paths[0]).expect("read");
    assert_eq!(txt, render(&t, ExportFormat::Txt, &opts(true)).expect("render"));
}

#[test]
fn rewrites_own_exports_in_place() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut t = sample();
    let first = write_exports(&t, &ALL, dir.path(), &opts(true)).expect("write");
    t.segments[1].text = "Начнём с useState.".into();
    t.edited = true;
    let second = write_exports(&t, &ALL, dir.path(), &opts(false)).expect("rewrite");
    assert_eq!(first, second);
    assert_eq!(files_in(dir.path()).len(), 6, "no temp files or duplicates left");
    let txt = fs::read_to_string(&second[0]).expect("read");
    assert!(txt.contains("Начнём с useState.") && !txt.contains('['));
}

#[test]
fn foreign_files_are_never_overwritten() {
    let dir = tempfile::tempdir().expect("tempdir");
    let t = sample();
    let user_srt = "1\n00:00:01,000 --> 00:00:03,000\nYouTube subtitles\n";
    fs::write(dir.path().join("Лекция 3 React & JSX.srt"), user_srt).expect("seed");
    fs::write(dir.path().join("Лекция 3 React & JSX.txt"), "мои заметки\n").expect("seed");
    fs::write(dir.path().join("Лекция 3 React & JSX.docx"), b"not a docx").expect("seed");
    fs::create_dir(dir.path().join("Лекция 3 React & JSX.md")).expect("seed dir");
    fs::write(
        dir.path().join("Лекция 3 React & JSX.transcript.json"),
        "{\"sourcePath\": \"/other.mp4\", \"segments\": []}",
    )
    .expect("seed");

    let formats = [
        ExportFormat::Srt,
        ExportFormat::Txt,
        ExportFormat::Docx,
        ExportFormat::Md,
        ExportFormat::Json,
    ];
    let paths = write_exports(&t, &formats, dir.path(), &opts(false)).expect("write");
    assert_eq!(
        names(&paths),
        vec![
            "Лекция 3 React & JSX (2).srt",
            "Лекция 3 React & JSX (2).txt",
            "Лекция 3 React & JSX (2).docx",
            "Лекция 3 React & JSX (2).md",
            "Лекция 3 React & JSX (2).transcript.json",
        ]
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("Лекция 3 React & JSX.srt")).expect("read"),
        user_srt
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("Лекция 3 React & JSX.txt")).expect("read"),
        "мои заметки\n"
    );

    let again = write_exports(&t, &formats, dir.path(), &opts(true)).expect("rewrite");
    assert_eq!(again, paths, "a second run reuses the (2) files");
}

#[test]
fn creates_missing_folder_and_falls_back_to_title() {
    let dir = tempfile::tempdir().expect("tempdir");
    let out = dir.path().join("новая папка");
    let mut t = transcript(vec![seg(0, 1_000, "текст")]);
    t.source_path = String::new();
    t.title = "Запись/1.m4a".into();
    let paths = write_exports(&t, &[ExportFormat::Txt], &out, &opts(false)).expect("write");
    assert_eq!(paths, vec![out.join("1.txt")]);
}

#[cfg(unix)]
#[test]
fn symlinks_are_not_followed() {
    let dir = tempfile::tempdir().expect("tempdir");
    let outside = tempfile::tempdir().expect("tempdir");
    let victim = outside.path().join("victim.txt");
    fs::write(&victim, "Лекция 3: React & <JSX>.mp4\nsecret\n").expect("seed");
    std::os::unix::fs::symlink(&victim, dir.path().join("Лекция 3 React & JSX.txt"))
        .expect("symlink");
    let paths =
        write_exports(&sample(), &[ExportFormat::Txt], dir.path(), &opts(false)).expect("write");
    assert_eq!(paths, vec![dir.path().join("Лекция 3 React & JSX (2).txt")]);
    assert_eq!(fs::read_to_string(&victim).expect("read"), "Лекция 3: React & <JSX>.mp4\nsecret\n");
}

#[test]
fn own_subtitles_are_recognized_after_retranscription() {
    let dir = tempfile::tempdir().expect("tempdir");
    let first =
        lesson("/a/lec.mp4", vec![seg(0, 2_400, "Эээ, первая фраза"), seg(2_400, 5_000, "вторая")]);
    let a = write_exports(&first, &ALL, dir.path(), &opts(false)).expect("write");
    let second =
        lesson("/a/lec.mp4", vec![seg(120, 2_600, "Первая фраза"), seg(2_600, 5_000, "вторая.")]);
    let b = write_exports(&second, &ALL, dir.path(), &opts(false)).expect("rewrite");
    let o = ExportOptions { timestamps_in_text: true, ..without_fillers() };
    let c = write_exports(&first, &ALL, dir.path(), &o).expect("rewrite");
    assert_eq!(a, b);
    assert_eq!(a, c);
    assert_eq!(files_in(dir.path()).len(), 6, "{:?}", files_in(dir.path()));
}

#[test]
fn same_stem_from_another_source_gets_its_own_files() {
    let dir = tempfile::tempdir().expect("tempdir");
    let one = lesson("/course1/001.mp4", vec![seg(0, 1_000, "лекция курса один")]);
    let two = lesson("/course2/001.mp4", vec![seg(0, 1_000, "лекция курса два")]);
    let p1 = write_exports(&one, &ALL, dir.path(), &opts(false)).expect("one");
    let p2 = write_exports(&two, &ALL, dir.path(), &opts(false)).expect("two");
    assert_eq!(
        names(&p1),
        vec!["001.txt", "001.md", "001.srt", "001.vtt", "001.docx", "001.transcript.json"]
    );
    assert_eq!(
        names(&p2),
        vec![
            "001 (2).txt",
            "001 (2).md",
            "001 (2).srt",
            "001 (2).vtt",
            "001 (2).docx",
            "001 (2).transcript.json"
        ]
    );
    let txt = fs::read_to_string(dir.path().join("001.txt")).expect("read");
    assert!(txt.contains("курса один"), "{txt}");
    assert_eq!(write_exports(&one, &ALL, dir.path(), &opts(true)).expect("again"), p1);
    fs::remove_file(dir.path().join("001.txt")).expect("remove");
    let again = write_exports(&two, &[ExportFormat::Txt], dir.path(), &opts(true)).expect("again");
    assert_eq!(names(&again), vec!["001 (2).txt"]);
    assert_eq!(files_in(dir.path()).len(), 11);
}

#[test]
fn export_edited_by_the_user_is_kept() {
    let dir = tempfile::tempdir().expect("tempdir");
    let t = lesson("/a/lec.mp4", vec![seg(0, 1_000, "текст")]);
    let p = write_exports(&t, &[ExportFormat::Txt], dir.path(), &opts(false)).expect("write");
    fs::write(&p[0], "lec.mp4\n\nмои правки\n").expect("edit");
    let again = write_exports(&t, &[ExportFormat::Txt], dir.path(), &opts(false)).expect("again");
    assert_eq!(names(&again), vec!["lec (2).txt"]);
    assert_eq!(fs::read_to_string(&p[0]).expect("read"), "lec.mp4\n\nмои правки\n");
}

#[test]
fn broken_manifest_errs_on_the_safe_side() {
    let dir = tempfile::tempdir().expect("tempdir");
    let t = lesson("/a/lec.mp4", vec![seg(0, 1_000, "текст")]);
    let formats = [ExportFormat::Txt, ExportFormat::Json];
    write_exports(&t, &formats, dir.path(), &opts(false)).expect("write");
    fs::write(dir.path().join(MANIFEST_NAME), "{ not json").expect("break");
    let mut changed = t.clone();
    changed.segments[0].text = "другой текст".into();
    let again = write_exports(&changed, &formats, dir.path(), &opts(false)).expect("again");
    assert_eq!(names(&again), vec!["lec (2).txt", "lec.transcript.json"]);
    let manifest = Manifest::load(dir.path());
    assert_eq!(manifest.version, MANIFEST_VERSION);
    assert_eq!(manifest.files.len(), 2);
}
