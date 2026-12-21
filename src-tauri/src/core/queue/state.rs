use std::collections::HashSet;
use std::time::Instant;

use crate::core::cancel::CancelFlag;
use crate::core::error::{AppError, AppResult};
use crate::core::types::{now_secs, Job, JobStatus};

pub(super) struct Current {
    pub(super) id: String,
    pub(super) cancel: CancelFlag,
    /// Kept so a preempted job keeps its skip-unchanged bypass when requeued.
    pub(super) bypass_skip: bool,
    /// Stopped by `unload_model`, not by the user: the job goes back to Queued.
    pub(super) preempted: bool,
}

#[derive(Default)]
pub(super) struct State {
    pub(super) jobs: Vec<Job>,
    /// The user-facing "processing" switch: `start` sets it, `pause` clears it
    /// while the current job finishes, the worker clears it when nothing is left.
    pub(super) running: bool,
    pub(super) current: Option<Current>,
    /// Jobs retried by the user: skip-unchanged does not apply to their next run.
    pub(super) bypass_skip: HashSet<String>,
    pub(super) unload_requested: u64,
    pub(super) unload_done: u64,
    pub(super) hold_until: Option<Instant>,
    pub(super) shutdown: bool,
}

#[derive(Debug, PartialEq)]
pub(super) enum CancelEffect {
    Marked(Box<Job>),
    /// The current job's flag was set; the worker marks it Canceled.
    Flagged,
    Nothing,
}

pub(super) struct Taken {
    pub(super) id: String,
    pub(super) cancel: CancelFlag,
    pub(super) bypass_skip: bool,
}

pub(super) fn is_in_flight(status: JobStatus) -> bool {
    matches!(status, JobStatus::Queued | JobStatus::Decoding | JobStatus::Transcribing)
}

pub(super) fn job_not_found(id: &str) -> AppError {
    AppError::NotFound(format!("job {id}"))
}

pub(super) fn reset_for_rerun(job: &mut Job) {
    job.status = JobStatus::Queued;
    job.progress = 0.0;
    job.error = None;
    job.warning = None;
    job.started_at = None;
    job.finished_at = None;
    job.partial_text.clear();
}

impl State {
    fn index_of(&self, id: &str) -> AppResult<usize> {
        self.jobs.iter().position(|j| j.id == id).ok_or_else(|| job_not_found(id))
    }

    pub(super) fn is_current(&self, id: &str) -> bool {
        self.current.as_ref().is_some_and(|c| c.id == id)
    }

    pub(super) fn has_queued(&self) -> bool {
        self.jobs.iter().any(|j| j.status == JobStatus::Queued)
    }

    pub(super) fn active_paths(&self) -> HashSet<String> {
        self.jobs.iter().filter(|j| is_in_flight(j.status)).map(|j| j.source_path.clone()).collect()
    }

    pub(super) fn cancel(&mut self, id: &str) -> AppResult<CancelEffect> {
        let idx = self.index_of(id)?;
        if let Some(current) = self.current.as_mut().filter(|c| c.id == id) {
            // The user's cancel wins over a preemption: the job ends Canceled.
            current.preempted = false;
            current.cancel.cancel();
            return Ok(CancelEffect::Flagged);
        }
        let job = &mut self.jobs[idx];
        if !is_in_flight(job.status) {
            return Ok(CancelEffect::Nothing);
        }
        job.status = JobStatus::Canceled;
        job.finished_at = Some(now_secs());
        job.partial_text.clear();
        let job = job.clone();
        self.bypass_skip.remove(id);
        Ok(CancelEffect::Marked(Box::new(job)))
    }

    /// `stamp` is the file's current size and mtime when readable. None when
    /// the job is already waiting or running.
    pub(super) fn retry(
        &mut self,
        id: &str,
        model_id: &str,
        stamp: Option<(u64, u64)>,
    ) -> AppResult<Option<Job>> {
        let idx = self.index_of(id)?;
        let job = &mut self.jobs[idx];
        if is_in_flight(job.status) {
            return Ok(None);
        }
        reset_for_rerun(job);
        job.model_id = model_id.to_string();
        if let Some((size, mtime)) = stamp {
            job.file_size = size;
            job.file_mtime = mtime;
        }
        let job = job.clone();
        self.bypass_skip.insert(id.to_string());
        Ok(Some(job))
    }

    /// The caller cancels a current job first.
    pub(super) fn remove(&mut self, id: &str) -> AppResult<()> {
        let idx = self.index_of(id)?;
        self.jobs.remove(idx);
        self.bypass_skip.remove(id);
        Ok(())
    }

    pub(super) fn clear_finished(&mut self) -> bool {
        let before = self.jobs.len();
        let current = self.current.as_ref().map(|c| c.id.clone());
        self.jobs.retain(|j| is_in_flight(j.status) || current.as_deref() == Some(j.id.as_str()));
        let keep: HashSet<&str> = self.jobs.iter().map(|j| j.id.as_str()).collect();
        self.bypass_skip.retain(|id| keep.contains(id.as_str()));
        self.jobs.len() != before
    }

    pub(super) fn move_job(&mut self, id: &str, new_index: usize) -> AppResult<()> {
        let idx = self.index_of(id)?;
        if self.jobs[idx].status != JobStatus::Queued || self.is_current(id) {
            return Err(AppError::Other(format!("job {id} is not waiting")));
        }
        let job = self.jobs.remove(idx);
        let target = new_index.min(self.jobs.len());
        self.jobs.insert(target, job);
        Ok(())
    }

    pub(super) fn take_next(&mut self) -> Option<Taken> {
        let id = self.jobs.iter().find(|j| j.status == JobStatus::Queued)?.id.clone();
        let cancel = CancelFlag::new();
        let bypass_skip = self.bypass_skip.remove(&id);
        self.current =
            Some(Current { id: id.clone(), cancel: cancel.clone(), bypass_skip, preempted: false });
        Some(Taken { id, cancel, bypass_skip })
    }

    /// Stops the current job so the model can be unloaded; it is queued again
    /// unless the user already cancelled it. Returns true when a job is running.
    pub(super) fn preempt_current(&mut self) -> bool {
        let Some(current) = self.current.as_mut() else {
            return false;
        };
        if !current.cancel.is_canceled() {
            current.preempted = true;
            current.cancel.cancel();
        }
        true
    }
}
