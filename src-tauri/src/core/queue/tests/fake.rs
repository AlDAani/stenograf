use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use parking_lot::{Mutex, RwLock};

use super::TempDir;
use crate::core::cancel::CancelFlag;
use crate::core::engine::{EngineOutput, EngineProgress};
use crate::core::error::{AppError, AppResult};
use crate::core::export::ExportOptions;
use crate::core::i18n::Locale;
use crate::core::queue::backend::{BackendFactory, JobBackend};
use crate::core::queue::job::file_title;
use crate::core::queue::state::is_in_flight;
use crate::core::queue::{Queue, QueueEvents};
use crate::core::types::{
    ExportFormat, Job, JobStatus, ModelInfo, Pcm16k, Segment, Settings, Transcript,
    TranscriptSummary,
};

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Ev {
    Job(String, JobStatus),
    Queue(usize),
    Ready(String),
    Running(bool),
}

#[derive(Default)]
pub(super) struct Recorder(Mutex<Vec<Ev>>);

impl Recorder {
    pub(super) fn events(&self) -> Vec<Ev> {
        self.0.lock().clone()
    }

    pub(super) fn statuses_of(&self, id: &str) -> Vec<JobStatus> {
        self.events()
            .into_iter()
            .filter_map(|e| match e {
                Ev::Job(j, s) if j == id => Some(s),
                _ => None,
            })
            .collect()
    }
}

impl QueueEvents for Recorder {
    fn job_updated(&self, job: &Job) {
        self.0.lock().push(Ev::Job(job.id.clone(), job.status));
    }
    fn queue_changed(&self, jobs: &[Job]) {
        self.0.lock().push(Ev::Queue(jobs.len()));
    }
    fn transcript_ready(&self, summary: &TranscriptSummary) {
        self.0.lock().push(Ev::Ready(summary.id.clone()));
    }
    fn running_changed(&self, running: bool) {
        self.0.lock().push(Ev::Running(running));
    }
}

#[derive(Default)]
pub(super) struct FakeLog {
    pub(super) unchanged: HashSet<String>,
    pub(super) fail_export: bool,
    pub(super) saved: Vec<Transcript>,
    pub(super) exported: Vec<PathBuf>,
    pub(super) export_locales: Vec<Locale>,
    pub(super) unloads: usize,
    pub(super) panics_reset: usize,
    pub(super) saving: bool,
    pub(super) release_save: bool,
}

/// By file name: "panic*" panics while decoding, "slow*" decodes until
/// cancelled (10 s at most), "late*" waits in `save` until `release_save`.
struct FakeBackend(Arc<Mutex<FakeLog>>);

fn fake_model(id: &str) -> ModelInfo {
    ModelInfo {
        id: id.into(),
        name: "Fake".into(),
        languages: vec![],
        file_name: "fake.bin".into(),
        url: String::new(),
        sha256: String::new(),
        size_bytes: 0,
        recommended: false,
    }
}

fn old_summary(source_path: &str) -> TranscriptSummary {
    TranscriptSummary {
        id: "old".into(),
        source_path: source_path.into(),
        title: String::new(),
        duration_ms: 0,
        model_id: String::new(),
        language: String::new(),
        created_at: 0,
        word_count: 0,
        preview: String::new(),
    }
}

impl JobBackend for FakeBackend {
    fn find_unchanged(&self, source_path: &str, _: u64, _: u64) -> Option<TranscriptSummary> {
        self.0.lock().unchanged.contains(source_path).then(|| old_summary(source_path))
    }

    fn resolve_model(&self, model_id: &str) -> AppResult<(ModelInfo, PathBuf)> {
        if model_id == "missing" {
            return Err(AppError::ModelMissing("Missing".into()));
        }
        Ok((fake_model(model_id), PathBuf::from("/models/fake.bin")))
    }

    fn decode(
        &mut self,
        path: &Path,
        cancel: &CancelFlag,
        on_progress: &mut dyn FnMut(f32),
    ) -> AppResult<Pcm16k> {
        let name = file_title(path);
        if name.starts_with("panic") {
            panic!("boom in decoder");
        }
        if name.starts_with("slow") {
            let until = Instant::now() + Duration::from_secs(10);
            while Instant::now() < until {
                if cancel.is_canceled() {
                    return Err(AppError::Canceled);
                }
                thread::sleep(Duration::from_millis(5));
            }
        }
        on_progress(0.5);
        on_progress(1.0);
        Ok(Pcm16k { samples: vec![0.0; 16_000] })
    }

    fn transcribe(
        &mut self,
        _: &ModelInfo,
        _: &Path,
        _: &Pcm16k,
        _: &str,
        _: &CancelFlag,
        on_progress: &mut dyn FnMut(EngineProgress),
    ) -> AppResult<EngineOutput> {
        on_progress(EngineProgress { fraction: 1.0, new_text: "привет мир".into() });
        Ok(EngineOutput {
            segments: vec![Segment {
                speaker: None,
                start_ms: 0,
                end_ms: 1000,
                text: "привет мир".into(),
            }],
            language: "ru".into(),
            processing_seconds: 0.01,
        })
    }

    fn save(&self, t: &Transcript) -> AppResult<()> {
        if t.title.starts_with("late") {
            self.0.lock().saving = true;
            let until = Instant::now() + Duration::from_secs(10);
            while !self.0.lock().release_save && Instant::now() < until {
                thread::sleep(Duration::from_millis(5));
            }
        }
        self.0.lock().saved.push(t.clone());
        Ok(())
    }

    fn export(
        &self,
        _: &Transcript,
        _: &[ExportFormat],
        dir: &Path,
        opts: &ExportOptions,
    ) -> AppResult<Vec<PathBuf>> {
        let mut log = self.0.lock();
        if log.fail_export {
            return Err(AppError::Io(std::io::Error::other("disk full")));
        }
        log.exported.push(dir.to_path_buf());
        log.export_locales.push(opts.locale);
        Ok(vec![])
    }

    fn unload(&mut self) {
        self.0.lock().unloads += 1;
    }

    fn reset_after_panic(&mut self) {
        self.0.lock().panics_reset += 1;
    }
}

pub(super) struct Harness {
    pub(super) queue: Queue,
    pub(super) events: Arc<Recorder>,
    pub(super) log: Arc<Mutex<FakeLog>>,
    pub(super) settings: Arc<RwLock<Settings>>,
    pub(super) dir: TempDir,
}

pub(super) fn harness_with(settings: Settings, dir: TempDir) -> Harness {
    let settings = Arc::new(RwLock::new(settings));
    let events = Arc::new(Recorder::default());
    let log = Arc::new(Mutex::new(FakeLog::default()));
    let factory_log = Arc::clone(&log);
    let factory: BackendFactory =
        Box::new(move || Box::new(FakeBackend(factory_log)) as Box<dyn JobBackend>);
    let queue = Queue::with_backend(
        dir.path().join("data/queue.json"),
        Arc::clone(&settings),
        Arc::clone(&events) as Arc<dyn QueueEvents>,
        factory,
    )
    .unwrap();
    Harness { queue, events, log, settings, dir }
}

pub(super) fn harness(auto_start: bool) -> Harness {
    harness_with(Settings { auto_start, ..Settings::default() }, TempDir::new())
}

pub(super) fn wait_until(what: &str, mut cond: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(5);
    while !cond() {
        assert!(Instant::now() < until, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(5));
    }
}

pub(super) fn wait_all_finished(q: &Queue) -> Vec<Job> {
    wait_until("all jobs to finish", || {
        let st = q.shared.state.lock();
        st.current.is_none() && st.jobs.iter().all(|j| !is_in_flight(j.status))
    });
    q.list()
}

/// A finished status also waits for the worker to let go of the job.
pub(super) fn wait_status(q: &Queue, id: &str, status: JobStatus) {
    wait_until(&format!("{id} -> {status:?}"), || {
        let st = q.shared.state.lock();
        let reached = st.jobs.iter().any(|j| j.id == id && j.status == status);
        reached && (is_in_flight(status) || !st.is_current(id))
    });
}

pub(super) fn job(q: &Queue, id: &str) -> Job {
    q.shared.job(id).unwrap()
}
