//! The job queue and its single worker thread: one job at a time, since the
//! GPU is the bottleneck. A pause stops after the current job; a cancel stops
//! it at once. `unload_model` while a job runs stops that job and queues it again.

mod backend;
mod job;
mod output;
mod persist;
mod pipeline;
mod progress;
mod scan;
mod shared;
mod state;
mod worker;

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use parking_lot::RwLock;

use self::backend::{real_backend, BackendFactory};
use self::job::{file_stamp, new_job, probe_duration};
use self::shared::Shared;
use self::state::{job_not_found, CancelEffect, State};
use crate::core::audio;
use crate::core::error::AppResult;
use crate::core::library::Library;
use crate::core::models::ModelStore;
use crate::core::types::{Job, Settings, TranscriptSummary};

/// How long `unload_model` waits: a running job has to stop first, and a model
/// that is still loading cannot be interrupted.
const UNLOAD_WAIT: Duration = Duration::from_secs(30);

/// Implemented by the Tauri layer (emits events) and by the CLI (prints).
pub trait QueueEvents: Send + Sync + 'static {
    fn job_updated(&self, job: &Job);
    fn queue_changed(&self, jobs: &[Job]);
    fn transcript_ready(&self, summary: &TranscriptSummary);
    fn running_changed(&self, running: bool);
}

pub struct Queue {
    shared: Arc<Shared>,
}

impl Queue {
    /// Loads the persisted queue and spawns the idle worker; starts it when
    /// `auto_start` is on and something is queued.
    pub fn new(
        store_path: PathBuf,
        library: Arc<Library>,
        models: Arc<ModelStore>,
        settings: Arc<RwLock<Settings>>,
        events: Arc<dyn QueueEvents>,
    ) -> AppResult<Self> {
        Self::with_backend(store_path, settings, events, real_backend(library, models))
    }

    fn with_backend(
        store_path: PathBuf,
        settings: Arc<RwLock<Settings>>,
        events: Arc<dyn QueueEvents>,
        factory: BackendFactory,
    ) -> AppResult<Self> {
        let state = State { jobs: persist::load_jobs(&store_path), ..State::default() };
        let shared = Arc::new(Shared::new(state, store_path, settings, events));
        let worker_shared = Arc::clone(&shared);
        thread::Builder::new()
            .name("stenograf-queue".into())
            .spawn(move || worker::worker_main(worker_shared, factory))?;
        let queue = Queue { shared };
        if queue.shared.settings.read().auto_start {
            queue.shared.start();
        }
        Ok(queue)
    }

    /// Folders are expanded recursively to media files in natural order
    /// ("2.mp4" before "10.mp4"); paths already waiting or running are skipped.
    pub fn add_paths(&self, paths: Vec<PathBuf>) -> AppResult<Vec<Job>> {
        self.add_paths_with(paths, &audio::is_media_file)
    }

    fn add_paths_with(
        &self,
        paths: Vec<PathBuf>,
        is_media: &dyn Fn(&Path) -> bool,
    ) -> AppResult<Vec<Job>> {
        let files = scan::expand_paths(&paths, is_media);
        let (model_id, auto_start) = self.model_and_auto_start();
        // Metadata is read before taking the lock: for thousands of files on a
        // slow drive it takes seconds, and the worker's progress must not wait.
        let candidates: Vec<Job> = files
            .iter()
            .map(|f| Job { duration_ms: probe_duration(f), ..new_job(f, &model_id) })
            .collect();
        let added = {
            let _order = self.shared.emit.lock();
            let added = {
                let mut st = self.shared.state.lock();
                let mut active = st.active_paths();
                let added: Vec<Job> = candidates
                    .into_iter()
                    .filter(|job| active.insert(job.source_path.clone()))
                    .collect();
                st.jobs.extend(added.iter().cloned());
                added
            };
            if !added.is_empty() {
                self.shared.emit_queue_changed();
            }
            added
        };
        if !added.is_empty() {
            self.shared.persist(true);
            if auto_start {
                self.shared.start();
            }
        }
        Ok(added)
    }

    pub fn list(&self) -> Vec<Job> {
        self.shared.state.lock().jobs.clone()
    }

    pub fn start(&self) {
        self.shared.start();
    }

    /// Stops after the current job.
    pub fn pause(&self) {
        self.shared.pause();
    }

    pub fn is_running(&self) -> bool {
        self.shared.state.lock().running
    }

    pub fn cancel(&self, id: &str) -> AppResult<()> {
        let marked = {
            let _order = self.shared.emit.lock();
            let effect = self.shared.state.lock().cancel(id)?;
            if let CancelEffect::Marked(job) = &effect {
                self.shared.events.job_updated(job);
            }
            matches!(effect, CancelEffect::Marked(_))
        };
        if marked {
            self.shared.persist(true);
        }
        Ok(())
    }

    /// A finished job runs again with the current model, and skip-unchanged
    /// does not apply to that run.
    pub fn retry(&self, id: &str) -> AppResult<()> {
        let (model_id, auto_start) = self.model_and_auto_start();
        let source = self.shared.job(id).ok_or_else(|| job_not_found(id))?.source_path;
        let stamp = file_stamp(Path::new(&source)).ok();
        let updated = {
            let _order = self.shared.emit.lock();
            let updated = self.shared.state.lock().retry(id, &model_id, stamp)?;
            if let Some(job) = &updated {
                self.shared.events.job_updated(job);
            }
            updated
        };
        if updated.is_some() {
            self.shared.persist(true);
            if auto_start {
                self.shared.start();
            }
        }
        Ok(())
    }

    /// A running job is cancelled first.
    pub fn remove(&self, id: &str) -> AppResult<()> {
        {
            let _order = self.shared.emit.lock();
            {
                let mut st = self.shared.state.lock();
                if st.is_current(id) {
                    st.cancel(id)?;
                }
                st.remove(id)?;
            }
            self.shared.emit_queue_changed();
        }
        self.shared.persist(true);
        Ok(())
    }

    pub fn clear_finished(&self) {
        let changed = {
            let _order = self.shared.emit.lock();
            let changed = self.shared.state.lock().clear_finished();
            if changed {
                self.shared.emit_queue_changed();
            }
            changed
        };
        if changed {
            self.shared.persist(true);
        }
    }

    /// Only a waiting job can move.
    pub fn move_job(&self, id: &str, new_index: usize) -> AppResult<()> {
        {
            let _order = self.shared.emit.lock();
            self.shared.state.lock().move_job(id, new_index)?;
            self.shared.emit_queue_changed();
        }
        self.shared.persist(true);
        Ok(())
    }

    /// Unloads the model on the worker thread, e.g. before deleting it, and
    /// returns once done or after `UNLOAD_WAIT`. No job starts for a moment
    /// afterwards, so the caller can delete the file first.
    pub fn unload_model(&self) {
        let mut st = self.shared.state.lock();
        st.unload_requested += 1;
        let target = st.unload_requested;
        // The engine may keep the model mapped while a job runs, and Windows
        // cannot delete a mapped file.
        if st.preempt_current() {
            log::info!("queue: stopping the current job to unload the model");
        }
        self.shared.wake.notify_all();
        let deadline = Instant::now() + UNLOAD_WAIT;
        while st.unload_done < target && !st.shutdown {
            if self.shared.unloaded.wait_until(&mut st, deadline).timed_out() {
                log::warn!("queue: the worker did not confirm unloading the model in time");
                break;
            }
        }
    }

    fn model_and_auto_start(&self) -> (String, bool) {
        let s = self.shared.settings.read();
        (s.model_id.clone(), s.auto_start)
    }
}

impl Drop for Queue {
    fn drop(&mut self) {
        {
            let mut st = self.shared.state.lock();
            st.shutdown = true;
            if let Some(current) = st.current.as_ref() {
                current.cancel.cancel();
            }
        }
        self.shared.wake.notify_all();
    }
}
