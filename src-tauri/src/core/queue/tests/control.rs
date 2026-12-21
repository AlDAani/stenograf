use std::thread;
use std::time::{Duration, Instant};

use super::fake::{harness, harness_with, job, wait_all_finished, wait_status, wait_until, Ev};
use super::{test_media, TempDir};
use crate::core::queue::job::new_job;
use crate::core::queue::persist::save_jobs;
use crate::core::types::{JobStatus, Settings};

#[test]
fn pause_lets_the_current_job_finish_then_cancel_and_remove() {
    let h = harness(false);
    let slow = h.dir.file("slow.mp4");
    let next = h.dir.file("t.mp4");
    let jobs = h.queue.add_paths_with(vec![slow, next], &test_media).unwrap();
    h.queue.start();
    wait_status(&h.queue, &jobs[0].id, JobStatus::Decoding);

    h.queue.pause();
    assert!(!h.queue.is_running());
    h.queue.cancel(&jobs[0].id).unwrap();
    wait_status(&h.queue, &jobs[0].id, JobStatus::Canceled);
    thread::sleep(Duration::from_millis(50));
    assert_eq!(job(&h.queue, &jobs[1].id).status, JobStatus::Queued);

    h.queue.cancel(&jobs[1].id).unwrap();
    assert_eq!(job(&h.queue, &jobs[1].id).status, JobStatus::Canceled);
    h.queue.remove(&jobs[1].id).unwrap();
    assert_eq!(h.queue.list().len(), 1);
    assert!(h.queue.remove(&jobs[1].id).is_err());

    h.queue.start();
    assert!(!h.queue.is_running(), "nothing queued: start does nothing");
    h.queue.clear_finished();
    assert!(h.queue.list().is_empty());
    assert!(h.events.events().contains(&Ev::Queue(0)));
}

#[test]
fn removing_the_running_job_cancels_it() {
    let h = harness(false);
    let id =
        h.queue.add_paths_with(vec![h.dir.file("slow.mp4")], &test_media).unwrap().remove(0).id;
    h.queue.start();
    wait_status(&h.queue, &id, JobStatus::Decoding);
    h.queue.remove(&id).unwrap();
    assert!(h.queue.list().is_empty());
    wait_until("worker to drop the removed job", || h.queue.shared.state.lock().current.is_none());
    assert!(h.log.lock().saved.is_empty());
}

#[test]
fn interrupted_jobs_auto_start_after_load_and_unload_works_when_idle() {
    let dir = TempDir::new();
    let file = dir.file("a.mp4");
    let mut saved = new_job(&file, "gigaam-v4");
    saved.status = JobStatus::Transcribing;
    save_jobs(&dir.path().join("data/queue.json"), std::slice::from_ref(&saved)).unwrap();

    let h = harness_with(Settings { auto_start: true, ..Settings::default() }, dir);
    wait_status(&h.queue, &saved.id, JobStatus::Done);
    wait_all_finished(&h.queue);
    h.queue.unload_model();
    assert_eq!(h.log.lock().unloads, 1);
    let ready = h.events.events().into_iter().filter(|e| *e == Ev::Ready(saved.id.clone())).count();
    assert_eq!(ready, 1);
}

#[test]
fn unload_while_busy_stops_the_job_and_requeues_it() {
    let h = harness(false);
    let id =
        h.queue.add_paths_with(vec![h.dir.file("slow.mp4")], &test_media).unwrap().remove(0).id;
    h.queue.start();
    wait_status(&h.queue, &id, JobStatus::Decoding);
    // Paused, so the requeued job is not picked up again here.
    h.queue.pause();

    let started = Instant::now();
    h.queue.unload_model();
    assert!(started.elapsed() < Duration::from_secs(5), "the 10 s decode was stopped");
    assert_eq!(h.log.lock().unloads, 1);
    let st = h.queue.shared.state.lock();
    assert!(st.current.is_none());
    let after = &st.jobs[0];
    assert_eq!(
        (after.status, after.progress, after.started_at, after.finished_at),
        (JobStatus::Queued, 0.0, None, None)
    );
    drop(st);
    assert_eq!(h.events.statuses_of(&id).last(), Some(&JobStatus::Queued));
}

#[test]
fn a_job_removed_while_saving_still_announces_its_transcript() {
    let h = harness(false);
    let id =
        h.queue.add_paths_with(vec![h.dir.file("late.mp4")], &test_media).unwrap().remove(0).id;
    h.queue.start();
    wait_until("save to start", || h.log.lock().saving);
    h.queue.remove(&id).unwrap();
    h.log.lock().release_save = true;
    wait_until("worker to finish", || h.queue.shared.state.lock().current.is_none());
    assert_eq!(h.log.lock().saved.len(), 1);
    let ev = h.events.events();
    assert!(ev.contains(&Ev::Ready(id.clone())));
    let removed_at = ev.iter().rposition(|e| *e == Ev::Queue(0)).unwrap();
    assert!(
        !ev[removed_at..].iter().any(|e| matches!(e, Ev::Job(j, _) if *j == id)),
        "no job event after the removal brings the row back"
    );
}
