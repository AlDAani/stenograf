use super::job_with;
use crate::core::error::AppError;
use crate::core::queue::progress::{append_partial, PARTIAL_TEXT_CHARS};
use crate::core::queue::state::{CancelEffect, State};
use crate::core::types::JobStatus;

fn state_of(jobs: &[(&str, JobStatus)]) -> State {
    State {
        jobs: jobs.iter().map(|(id, status)| job_with(id, *status)).collect(),
        ..State::default()
    }
}

fn ids(st: &State) -> Vec<&str> {
    st.jobs.iter().map(|j| j.id.as_str()).collect()
}

#[test]
fn cancel_marks_a_waiting_job_and_flags_the_current_one() {
    let mut st =
        state_of(&[("a", JobStatus::Queued), ("b", JobStatus::Queued), ("c", JobStatus::Done)]);
    let taken = st.take_next().unwrap();
    assert_eq!(taken.id, "a");

    assert_eq!(st.cancel("a").unwrap(), CancelEffect::Flagged);
    assert!(taken.cancel.is_canceled());
    assert_eq!(st.jobs[0].status, JobStatus::Queued, "the worker marks the current job");

    match st.cancel("b").unwrap() {
        CancelEffect::Marked(job) => assert_eq!(job.status, JobStatus::Canceled),
        other => panic!("unexpected {other:?}"),
    }
    assert!(st.jobs[1].finished_at.is_some());
    assert_eq!(st.cancel("c").unwrap(), CancelEffect::Nothing);
    assert!(matches!(st.cancel("zzz"), Err(AppError::NotFound(_))));
}

#[test]
fn preempt_requeues_unless_the_user_cancels() {
    let mut st = state_of(&[("a", JobStatus::Queued)]);
    assert!(!st.preempt_current(), "nothing running");
    let taken = st.take_next().unwrap();
    assert!(st.preempt_current());
    assert!(taken.cancel.is_canceled());
    assert!(st.current.as_ref().unwrap().preempted);

    assert_eq!(st.cancel("a").unwrap(), CancelEffect::Flagged);
    assert!(!st.current.as_ref().unwrap().preempted);
    assert!(st.preempt_current());
    assert!(!st.current.as_ref().unwrap().preempted, "a cancelled job stays cancelled");
}

#[test]
fn retry_requeues_finished_jobs_and_bypasses_skip_once() {
    let mut st = state_of(&[("f", JobStatus::Failed), ("q", JobStatus::Queued)]);
    let job = st.retry("f", "gigaam-v4", Some((99, 77))).unwrap().unwrap();
    assert_eq!(job.status, JobStatus::Queued);
    assert_eq!(job.progress, 0.0);
    assert_eq!((job.error, job.warning), (None, None));
    assert_eq!(job.model_id, "gigaam-v4");
    assert_eq!((job.started_at, job.finished_at), (None, None));
    assert_eq!((job.file_size, job.file_mtime), (99, 77));
    assert!(job.partial_text.is_empty());
    assert!(st.bypass_skip.contains("f"));

    assert_eq!(st.retry("q", "gigaam-v4", None).unwrap(), None);
    assert_eq!(st.jobs[1].model_id, "old-model");

    let taken = st.take_next().unwrap();
    assert_eq!((taken.id.as_str(), taken.bypass_skip), ("f", true));
    assert!(st.bypass_skip.is_empty());
}

#[test]
fn every_finished_status_can_be_retried() {
    for status in [JobStatus::Done, JobStatus::Canceled, JobStatus::Skipped] {
        let mut st = state_of(&[("x", status)]);
        assert!(st.retry("x", "m", None).unwrap().is_some(), "{status:?}");
    }
}

#[test]
fn only_waiting_jobs_move_and_clear_keeps_them() {
    let mut st = state_of(&[
        ("a", JobStatus::Queued),
        ("b", JobStatus::Done),
        ("c", JobStatus::Queued),
        ("d", JobStatus::Failed),
    ]);
    st.move_job("c", 0).unwrap();
    assert!(st.move_job("b", 0).is_err());
    st.move_job("a", 100).unwrap();
    assert_eq!(ids(&st), vec!["c", "b", "d", "a"]);

    assert!(st.clear_finished());
    assert_eq!(ids(&st), vec!["c", "a"]);
    assert!(!st.clear_finished());
}

#[test]
fn partial_text_keeps_the_tail_on_char_boundaries() {
    let mut s = String::new();
    append_partial(&mut s, "привет");
    append_partial(&mut s, "  ");
    append_partial(&mut s, "мир");
    assert_eq!(s, "привет мир");
    for _ in 0..100 {
        append_partial(&mut s, "ёжик в тумане");
    }
    assert_eq!(s.chars().count(), PARTIAL_TEXT_CHARS);
    assert!(s.ends_with("ёжик в тумане"));
}
