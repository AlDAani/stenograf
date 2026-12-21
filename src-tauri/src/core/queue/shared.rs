use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::{Condvar, Mutex, ReentrantMutex, RwLock};

use super::persist::save_jobs;
use super::state::State;
use super::QueueEvents;
use crate::core::types::{Job, Settings};

/// Progress-only changes reach the disk at most twice a second.
const PERSIST_EVERY: Duration = Duration::from_millis(500);

/// Lock order: `emit`, then `io`, then `state`. Events are sent with no
/// `state` or `io` lock held, so a handler may read the queue.
pub(super) struct Shared {
    pub(super) state: Mutex<State>,
    /// Wakes the worker: new work, start, unload request, shutdown.
    pub(super) wake: Condvar,
    /// Wakes `unload_model` callers once the worker has unloaded.
    pub(super) unloaded: Condvar,
    /// Held across a change to the job list and the event reporting it, so
    /// events leave in the order of the changes and a late `job_updated` cannot
    /// bring back a job a `queue_changed` already dropped. Reentrant, so an
    /// event handler on the same thread can still call into the queue.
    pub(super) emit: ReentrantMutex<()>,
    /// Serializes writes of queue.json and remembers the last one.
    pub(super) io: Mutex<Option<Instant>>,
    pub(super) store_path: PathBuf,
    pub(super) settings: Arc<RwLock<Settings>>,
    pub(super) events: Arc<dyn QueueEvents>,
}

impl Shared {
    pub(super) fn new(
        state: State,
        store_path: PathBuf,
        settings: Arc<RwLock<Settings>>,
        events: Arc<dyn QueueEvents>,
    ) -> Self {
        Shared {
            state: Mutex::new(state),
            wake: Condvar::new(),
            unloaded: Condvar::new(),
            emit: ReentrantMutex::new(()),
            io: Mutex::new(None),
            store_path,
            settings,
            events,
        }
    }

    pub(super) fn persist(&self, force: bool) {
        let mut last = self.io.lock();
        if !force && last.is_some_and(|t| t.elapsed() < PERSIST_EVERY) {
            return;
        }
        let jobs = self.state.lock().jobs.clone();
        if let Err(e) = save_jobs(&self.store_path, &jobs) {
            log::warn!("queue: cannot save {}: {e}", self.store_path.display());
        }
        *last = Some(Instant::now());
    }

    pub(super) fn job(&self, id: &str) -> Option<Job> {
        self.state.lock().jobs.iter().find(|j| j.id == id).cloned()
    }

    /// None when the job is gone; then nothing is emitted, so a removed job
    /// never comes back in the UI.
    pub(super) fn update_job(&self, id: &str, emit: bool, f: impl FnOnce(&mut Job)) -> Option<Job> {
        let _order = self.emit.lock();
        let updated = {
            let mut st = self.state.lock();
            let job = st.jobs.iter_mut().find(|j| j.id == id)?;
            f(job);
            job.clone()
        };
        if emit {
            self.events.job_updated(&updated);
        }
        Some(updated)
    }

    /// Callers hold `emit` across their change and this.
    pub(super) fn emit_queue_changed(&self) {
        let jobs = self.state.lock().jobs.clone();
        self.events.queue_changed(&jobs);
    }

    pub(super) fn start(&self) {
        {
            let mut st = self.state.lock();
            if st.running || !st.has_queued() {
                return;
            }
            st.running = true;
        }
        self.wake.notify_all();
        self.events.running_changed(true);
    }

    pub(super) fn pause(&self) {
        {
            let mut st = self.state.lock();
            if !st.running {
                return;
            }
            st.running = false;
        }
        self.events.running_changed(false);
    }
}
