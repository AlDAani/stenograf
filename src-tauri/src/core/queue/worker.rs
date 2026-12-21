use std::any::Any;
use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::backend::{BackendFactory, JobBackend};
use super::pipeline;
use super::shared::Shared;
use super::state::{reset_for_rerun, Taken};
use crate::core::error::AppError;
use crate::core::types::{now_secs, ErrorInfo, Job, JobStatus, TranscriptSummary};

/// After an unload no job starts for this long, so the caller can delete the
/// model file before a job loads it again.
const UNLOAD_HOLD: Duration = Duration::from_secs(2);

enum Work {
    Job(Taken),
    Unload(u64),
    Shutdown,
}

#[derive(Debug)]
pub(super) enum JobOutcome {
    Done { summary: TranscriptSummary, warning: Option<ErrorInfo> },
    Skipped,
    Failed(ErrorInfo),
    Canceled,
}

pub(super) fn worker_main(shared: Arc<Shared>, factory: BackendFactory) {
    let mut backend = factory();
    loop {
        match next_work(&shared) {
            Work::Shutdown => return,
            Work::Unload(seq) => unload(&shared, backend.as_mut(), seq),
            Work::Job(taken) => {
                let outcome = run_guarded(&shared, backend.as_mut(), &taken);
                finish_job(&shared, &taken.id, outcome);
            }
        }
    }
}

/// A panic fails only its job; the engine is dropped since it may be broken.
fn run_guarded(shared: &Shared, backend: &mut dyn JobBackend, taken: &Taken) -> JobOutcome {
    let result = panic::catch_unwind(AssertUnwindSafe(|| {
        pipeline::process_job(shared, backend, &taken.id, &taken.cancel, taken.bypass_skip)
    }));
    result.unwrap_or_else(|payload| {
        backend.reset_after_panic();
        let msg = panic_message(payload.as_ref());
        log::error!("queue: job {} panicked: {msg}", taken.id);
        JobOutcome::Failed(AppError::Other(msg).info())
    })
}

fn unload(shared: &Shared, backend: &mut dyn JobBackend, seq: u64) {
    if panic::catch_unwind(AssertUnwindSafe(|| backend.unload())).is_err() {
        backend.reset_after_panic();
    }
    {
        let mut st = shared.state.lock();
        st.unload_done = seq;
        st.hold_until = Some(Instant::now() + UNLOAD_HOLD);
    }
    shared.unloaded.notify_all();
}

fn next_work(shared: &Shared) -> Work {
    let mut st = shared.state.lock();
    loop {
        if st.shutdown {
            return Work::Shutdown;
        }
        if st.unload_requested > st.unload_done {
            return Work::Unload(st.unload_requested);
        }
        if st.running {
            if let Some(until) = st.hold_until {
                if Instant::now() < until {
                    shared.wake.wait_until(&mut st, until);
                    continue;
                }
                st.hold_until = None;
            }
            if let Some(taken) = st.take_next() {
                return Work::Job(taken);
            }
            st.running = false;
            drop(st);
            shared.events.running_changed(false);
            st = shared.state.lock();
            continue;
        }
        shared.wake.wait(&mut st);
    }
}

fn panic_message(payload: &(dyn Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "panic".to_string()
    }
}

fn finish_job(shared: &Shared, id: &str, outcome: JobOutcome) {
    let mut ready = None;
    {
        let _order = shared.emit.lock();
        let updated = {
            let mut st = shared.state.lock();
            let current = st.current.take();
            let preempted = current.as_ref().is_some_and(|c| c.preempted);
            let requeue = preempted && matches!(outcome, JobOutcome::Canceled);
            if requeue && current.as_ref().is_some_and(|c| c.bypass_skip) {
                st.bypass_skip.insert(id.to_string());
            }
            match st.jobs.iter_mut().find(|j| j.id == id) {
                // Removed meanwhile: a saved transcript is still in the library,
                // so it is still announced.
                None => {
                    if let JobOutcome::Done { summary, .. } = outcome {
                        ready = Some(summary);
                    }
                    None
                }
                Some(job) if requeue => {
                    reset_for_rerun(job);
                    Some(job.clone())
                }
                Some(job) => {
                    ready = apply_outcome(job, outcome);
                    Some(job.clone())
                }
            }
        };
        // Sent before the slower file write and under `emit`, so a racing
        // removal cannot be overtaken by it.
        if let Some(job) = updated {
            shared.events.job_updated(&job);
        }
    }
    if let Some(summary) = ready {
        shared.events.transcript_ready(&summary);
    }
    shared.persist(true);
}

fn apply_outcome(job: &mut Job, outcome: JobOutcome) -> Option<TranscriptSummary> {
    job.finished_at = Some(now_secs());
    job.error = None;
    job.warning = None;
    match outcome {
        JobOutcome::Done { summary, warning } => {
            job.status = JobStatus::Done;
            job.progress = 1.0;
            job.warning = warning;
            job.partial_text.clear();
            return Some(summary);
        }
        JobOutcome::Skipped => {
            job.status = JobStatus::Skipped;
            job.progress = 1.0;
        }
        JobOutcome::Failed(info) => {
            job.status = JobStatus::Failed;
            job.error = Some(info);
        }
        JobOutcome::Canceled => job.status = JobStatus::Canceled,
    }
    None
}
