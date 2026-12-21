use std::fs;
use std::io;
use std::time::{Duration, SystemTime};

use super::super::store::MAX_ID_LEN;
use super::super::write_atomic;
use super::{file_names, lib, transcript};
use crate::core::error::AppError;
use crate::core::library::Library;
use crate::core::types::ErrorCode;

#[test]
fn new_creates_dir() {
    let (_tmp, lib) = lib();
    assert!(lib.dir().is_dir());
}

#[test]
fn save_load_roundtrip_and_overwrite_leave_no_temp_files() {
    let (_tmp, lib) = lib();
    let mut t = transcript("a1", "Урок 1.mp4", 10, &["Привет мир", "Второй"]);
    lib.save(&t).unwrap();
    assert_eq!(lib.load("a1").unwrap(), t);
    t.title = "Новое".into();
    lib.save(&t).unwrap();
    assert_eq!(lib.load("a1").unwrap().title, "Новое");
    assert_eq!(file_names(lib.dir()), ["a1.json"]);
}

#[test]
fn missing_and_invalid_ids_are_not_found() {
    let (tmp, lib) = lib();
    fs::write(tmp.path().join("secret.json"), b"{}").unwrap();
    for id in ["nope", "../secret", "..", "", "a/b", "a\\b", "a.json", "a b", "ё", "/etc/passwd"] {
        assert!(matches!(lib.load(id), Err(AppError::NotFound(_))), "load {id:?}");
        assert!(matches!(lib.delete(id), Err(AppError::NotFound(_))), "delete {id:?}");
        assert!(
            matches!(lib.update_segment(id, 0, "x"), Err(AppError::NotFound(_))),
            "update {id:?}"
        );
    }
    assert!(tmp.path().join("secret.json").exists());
    let long = "a".repeat(MAX_ID_LEN + 1);
    assert!(matches!(lib.load(&long), Err(AppError::NotFound(_))));
}

#[test]
fn not_found_carries_no_detail() {
    let (_tmp, lib) = lib();
    let info = lib.load("gone").unwrap_err().info();
    assert_eq!(info.code, ErrorCode::NotFound);
    assert_eq!(info.detail, None);
}

#[test]
fn save_rejects_invalid_id() {
    let (tmp, lib) = lib();
    let t = transcript("../escape", "x", 1, &["a"]);
    assert!(matches!(lib.save(&t), Err(AppError::Other(_))));
    assert!(!tmp.path().join("escape.json").exists());
    assert!(file_names(lib.dir()).is_empty());
}

#[test]
fn delete_removes_file_and_entry() {
    let (_tmp, lib) = lib();
    lib.save(&transcript("d1", "x", 1, &["a"])).unwrap();
    assert_eq!(lib.list().unwrap().len(), 1);
    lib.delete("d1").unwrap();
    assert!(lib.list().unwrap().is_empty());
    assert!(matches!(lib.delete("d1"), Err(AppError::NotFound(_))));
    assert!(matches!(lib.load("d1"), Err(AppError::NotFound(_))));
}

#[test]
fn corrupt_transcript_is_an_invalid_data_io_error() {
    let (_tmp, lib) = lib();
    fs::write(lib.dir().join("bad.json"), b"{oops").unwrap();
    for err in [lib.load("bad").unwrap_err(), lib.update_segment("bad", 0, "x").unwrap_err()] {
        assert!(
            matches!(&err, AppError::Io(e) if e.kind() == io::ErrorKind::InvalidData),
            "{err:?}"
        );
        assert_eq!(err.info().code, ErrorCode::Io);
        assert!(err.info().detail.is_some());
    }
    assert!(matches!(lib.load("gone"), Err(AppError::NotFound(_))));
}

#[test]
fn file_name_is_the_id() {
    let (_tmp, lib) = lib();
    let t = transcript("inner", "x", 1, &["a"]);
    fs::write(lib.dir().join("outer.json"), serde_json::to_vec(&t).unwrap()).unwrap();
    assert_eq!(lib.list().unwrap()[0].id, "outer");
    assert_eq!(lib.load("outer").unwrap().id, "outer");
}

#[test]
fn stale_temps_removed_on_start() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("t");
    fs::create_dir_all(&dir).unwrap();
    let stale = dir.join(".x.json.abc.tmp");
    let fresh = dir.join(".y.json.def.tmp");
    fs::write(&stale, b"x").unwrap();
    fs::write(&fresh, b"y").unwrap();
    let old = SystemTime::now() - Duration::from_secs(2 * 60 * 60);
    fs::File::options().write(true).open(&stale).unwrap().set_modified(old).unwrap();
    Library::new(dir).unwrap();
    assert!(!stale.exists());
    assert!(fresh.exists());
}

#[test]
fn write_atomic_replaces_existing() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path().join("f.json");
    write_atomic(&p, b"one").unwrap();
    write_atomic(&p, b"two").unwrap();
    assert_eq!(fs::read(&p).unwrap(), b"two");
    assert_eq!(file_names(tmp.path()), ["f.json"]);
}
