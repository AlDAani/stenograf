use super::fake::{harness, harness_with, job, wait_all_finished, wait_status, wait_until, Ev};
use super::{test_media, TempDir};
use crate::core::i18n::Locale;
use crate::core::queue::persist::load_jobs;
use crate::core::types::{ErrorCode, ErrorInfo, JobStatus, OutputMode, Settings, UiLanguage};

#[test]
fn processes_jobs_in_order_and_exports_next_to_the_source() {
    let settings = Settings {
        auto_start: false,
        output_mode: OutputMode::NextToSource,
        ui_language: UiLanguage::Ru,
        ..Settings::default()
    };
    let h = harness_with(settings, TempDir::new());
    let b = h.dir.file("in/10.mp4");
    let a = h.dir.file("in/2.mp4");
    let added = h.queue.add_paths_with(vec![b, a.clone(), a.clone()], &test_media).unwrap();
    assert_eq!(added.len(), 2);
    assert_eq!(added[0].title, "2.mp4");
    assert_eq!(added[0].file_size, 4);
    assert!(!h.queue.is_running());
    assert!(h.queue.add_paths_with(vec![a], &test_media).unwrap().is_empty(), "already waiting");

    h.queue.start();
    let jobs = wait_all_finished(&h.queue);
    for j in &jobs {
        assert_eq!(
            (j.status, j.progress, &j.error, &j.warning),
            (JobStatus::Done, 1.0, &None, &None)
        );
    }
    assert_eq!(jobs[0].duration_ms, Some(1000));
    assert!(jobs[0].started_at.is_some() && jobs[0].finished_at.is_some());

    {
        let log = h.log.lock();
        let saved: Vec<&str> = log.saved.iter().map(|t| t.title.as_str()).collect();
        assert_eq!(saved, vec!["2.mp4", "10.mp4"]);
        assert_eq!(log.saved[0].id, jobs[0].id);
        assert_eq!(log.saved[0].source_size, 4);
        let in_dir = std::path::absolute(h.dir.path().join("in")).unwrap();
        assert_eq!(log.exported, vec![in_dir.clone(), in_dir]);
        assert_eq!(log.export_locales, vec![Locale::Ru, Locale::Ru]);
    }

    let statuses = h.events.statuses_of(&jobs[0].id);
    assert_eq!(statuses.first(), Some(&JobStatus::Decoding));
    assert!(statuses.contains(&JobStatus::Transcribing));
    assert_eq!(statuses.last(), Some(&JobStatus::Done));
    let ev = h.events.events();
    assert!(ev.contains(&Ev::Ready(jobs[0].id.clone())));
    assert!(ev.contains(&Ev::Queue(2)));
    assert_eq!(ev.iter().filter(|e| **e == Ev::Running(true)).count(), 1);
    wait_until("running off", || !h.queue.is_running());
    assert!(h.events.events().contains(&Ev::Running(false)));

    let store = h.dir.path().join("data/queue.json");
    wait_until("queue.json to show both jobs done", || {
        let persisted = load_jobs(&store);
        persisted.len() == 2 && persisted.iter().all(|j| j.status == JobStatus::Done)
    });
}

#[test]
fn a_panicking_job_fails_and_the_worker_goes_on() {
    let h = harness(false);
    let bad = h.dir.file("panic.mp4");
    let good = h.dir.file("zzz.mp4");
    h.queue.add_paths_with(vec![bad, good], &test_media).unwrap();
    h.queue.start();
    let jobs = wait_all_finished(&h.queue);
    assert_eq!(jobs[0].status, JobStatus::Failed);
    let error = jobs[0].error.clone().unwrap();
    assert_eq!(error.code, ErrorCode::Other);
    assert!(error.detail.unwrap().contains("boom in decoder"));
    assert_eq!(jobs[1].status, JobStatus::Done);
    assert_eq!(h.log.lock().panics_reset, 1);
}

#[test]
fn unchanged_files_are_skipped_until_retried() {
    let h = harness(false);
    let file = h.dir.file("lesson.mp4");
    let abs = std::path::absolute(&file).unwrap();
    h.log.lock().unchanged.insert(abs.to_string_lossy().into_owned());
    let id = h.queue.add_paths_with(vec![file], &test_media).unwrap().remove(0).id;
    h.queue.start();
    wait_all_finished(&h.queue);
    let skipped = job(&h.queue, &id);
    assert_eq!((skipped.status, skipped.progress), (JobStatus::Skipped, 1.0));
    assert!(h.log.lock().saved.is_empty());

    h.settings.write().model_id = "whisper-x".into();
    h.queue.retry(&id).unwrap();
    h.queue.start();
    wait_status(&h.queue, &id, JobStatus::Done);
    let log = h.log.lock();
    assert_eq!(log.saved.len(), 1);
    assert_eq!(log.saved[0].model_id, "whisper-x");
}

#[test]
fn missing_source_and_missing_model_fail_with_codes() {
    let h = harness(false);
    let gone = h.dir.file("gone.mp4");
    let ok = h.dir.file("ok.mp4");
    let folder = h.dir.file("then-a-folder.mp4");
    let jobs = h.queue.add_paths_with(vec![gone.clone(), ok, folder.clone()], &test_media).unwrap();
    std::fs::remove_file(&gone).unwrap();
    std::fs::remove_file(&folder).unwrap();
    std::fs::create_dir(&folder).unwrap();
    h.queue.start();
    wait_all_finished(&h.queue);
    let gone_job = job(&h.queue, &jobs[0].id);
    assert_eq!(gone_job.status, JobStatus::Failed);
    assert_eq!(gone_job.error.unwrap().code, ErrorCode::SourceMissing);
    let folder_job = job(&h.queue, &jobs[2].id);
    assert_eq!(folder_job.status, JobStatus::Failed);
    assert_eq!(folder_job.error.unwrap().code, ErrorCode::SourceMissing);
    assert_eq!(job(&h.queue, &jobs[1].id).status, JobStatus::Done);

    h.settings.write().model_id = "missing".into();
    h.queue.retry(&jobs[1].id).unwrap();
    h.queue.start();
    wait_status(&h.queue, &jobs[1].id, JobStatus::Failed);
    assert_eq!(
        job(&h.queue, &jobs[1].id).error,
        Some(ErrorInfo { code: ErrorCode::ModelMissing, detail: Some("Missing".into()) })
    );
}

#[test]
fn folder_mode_without_a_folder_keeps_the_library_only() {
    let settings = Settings {
        auto_start: false,
        output_mode: OutputMode::Folder,
        output_dir: None,
        ..Settings::default()
    };
    let h = harness_with(settings, TempDir::new());
    let id = h.queue.add_paths_with(vec![h.dir.file("ok.mp4")], &test_media).unwrap().remove(0).id;
    h.queue.start();
    wait_status(&h.queue, &id, JobStatus::Done);
    assert_eq!(h.log.lock().saved.len(), 1);
    assert!(h.log.lock().exported.is_empty());
}

#[test]
fn a_failed_export_is_a_warning_on_a_done_job() {
    let h = harness(false);
    {
        let mut s = h.settings.write();
        s.output_mode = OutputMode::Folder;
        s.output_dir = Some(h.dir.path().join("out").to_string_lossy().into_owned());
    }
    h.log.lock().fail_export = true;
    let id = h.queue.add_paths_with(vec![h.dir.file("ok.mp4")], &test_media).unwrap().remove(0).id;
    h.queue.start();
    wait_status(&h.queue, &id, JobStatus::Done);
    let done = job(&h.queue, &id);
    assert_eq!(done.error, None);
    assert_eq!(
        done.warning,
        Some(ErrorInfo { code: ErrorCode::Export, detail: Some("disk full".into()) })
    );
    assert!(h.dir.path().join("out").is_dir());

    h.log.lock().fail_export = false;
    h.queue.retry(&id).unwrap();
    h.queue.start();
    wait_status(&h.queue, &id, JobStatus::Done);
    assert_eq!(job(&h.queue, &id).warning, None);
}
