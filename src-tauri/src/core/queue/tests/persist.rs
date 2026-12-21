use super::{job_with, TempDir};
use crate::core::queue::persist::{load_jobs, save_jobs, sibling_with_suffix};
use crate::core::types::{ErrorCode, ErrorInfo, JobStatus};

#[test]
fn round_trip_requeues_interrupted_jobs_and_drops_live_text() {
    let dir = TempDir::new();
    let path = dir.path().join("nested/queue.json");
    let jobs = vec![
        job_with("d", JobStatus::Decoding),
        job_with("t", JobStatus::Transcribing),
        job_with("ok", JobStatus::Done),
        job_with("q", JobStatus::Queued),
    ];
    save_jobs(&path, &jobs).unwrap();
    assert!(!sibling_with_suffix(&path, ".tmp").exists());

    let loaded = load_jobs(&path);
    assert_eq!(loaded.len(), 4);
    for j in &loaded[..2] {
        assert_eq!(j.status, JobStatus::Queued);
        assert_eq!(j.progress, 0.0);
        assert_eq!(j.started_at, None);
    }
    assert_eq!(loaded[2].status, JobStatus::Done);
    assert_eq!(loaded[2].finished_at, Some(3));
    assert!(loaded.iter().all(|j| j.partial_text.is_empty()));
    let mut expected = jobs[3].clone();
    expected.partial_text.clear();
    assert_eq!(loaded[3], expected);
}

#[test]
fn corrupt_file_is_moved_aside() {
    let dir = TempDir::new();
    let path = dir.path().join("queue.json");
    std::fs::write(&path, b"{ not json").unwrap();
    assert!(load_jobs(&path).is_empty());
    assert!(!path.exists());
    assert!(sibling_with_suffix(&path, ".bak").exists());
    assert!(load_jobs(&dir.path().join("absent.json")).is_empty());
}

#[test]
fn one_unreadable_job_keeps_the_rest_and_a_backup() {
    let dir = TempDir::new();
    let path = dir.path().join("queue.json");
    let good = serde_json::to_value(job_with("ok", JobStatus::Done)).unwrap();
    let mut bad = serde_json::to_value(job_with("bad", JobStatus::Queued)).unwrap();
    bad["status"] = "fromTheFuture".into();
    let file = serde_json::json!({ "version": 2, "jobs": [good, bad] });
    std::fs::write(&path, serde_json::to_vec(&file).unwrap()).unwrap();
    let loaded = load_jobs(&path);
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].id, "ok");
    assert!(sibling_with_suffix(&path, ".bak").exists());
}

#[test]
fn version_one_text_errors_become_codes() {
    let dir = TempDir::new();
    let path = dir.path().join("queue.json");
    let mut failed = serde_json::to_value(job_with("f", JobStatus::Failed)).unwrap();
    failed["error"] = "Файл не найден: /a.mp4".into();
    failed.as_object_mut().unwrap().remove("warning");
    let mut done = serde_json::to_value(job_with("d", JobStatus::Done)).unwrap();
    done["error"] = "экспорт не удался".into();
    done.as_object_mut().unwrap().remove("warning");
    let mut prefixed = serde_json::to_value(job_with("p", JobStatus::Done)).unwrap();
    prefixed["error"] = "Расшифровка сохранена, но экспорт не удался: io: denied".into();
    prefixed.as_object_mut().unwrap().remove("warning");
    let mut bare = serde_json::to_value(job_with("b", JobStatus::Done)).unwrap();
    bare["error"] = "Расшифровка сохранена, но экспорт не удался: ".into();
    bare.as_object_mut().unwrap().remove("warning");
    let mut clean = serde_json::to_value(job_with("q", JobStatus::Queued)).unwrap();
    clean["error"] = serde_json::Value::Null;
    clean.as_object_mut().unwrap().remove("warning");
    let file = serde_json::json!({ "version": 1, "jobs": [failed, done, clean, prefixed, bare] });
    std::fs::write(&path, serde_json::to_vec(&file).unwrap()).unwrap();

    let loaded = load_jobs(&path);
    assert_eq!(loaded.len(), 5);
    assert_eq!(
        loaded[0].error,
        Some(ErrorInfo {
            code: ErrorCode::Other, detail: Some("Файл не найден: /a.mp4".into())
        })
    );
    assert_eq!(loaded[0].warning, None);
    assert_eq!(loaded[1].error, None);
    assert_eq!(
        loaded[1].warning,
        Some(ErrorInfo {
            code: ErrorCode::Export, detail: Some("экспорт не удался".into())
        })
    );
    assert_eq!((loaded[2].error.clone(), loaded[2].warning.clone()), (None, None));
    assert_eq!(
        loaded[3].warning,
        Some(ErrorInfo { code: ErrorCode::Export, detail: Some("io: denied".into()) })
    );
    assert_eq!(loaded[4].warning, Some(ErrorInfo { code: ErrorCode::Export, detail: None }));
}
