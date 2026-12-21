use std::collections::VecDeque;
use std::time::Instant;

use crate::core::types::{DownloadProgress, ModelInfo};

use super::limits::{PROGRESS_INTERVAL, SPEED_WINDOW};

/// Throttles progress events and measures speed over a trailing window.
pub(super) struct Tracker<'a> {
    model_id: String,
    total: u64,
    pub(super) received: u64,
    on_progress: &'a (dyn Fn(DownloadProgress) + Send + Sync),
    last_emit: Option<Instant>,
    /// (time, received) at each emit, oldest first.
    samples: VecDeque<(Instant, u64)>,
}

impl<'a> Tracker<'a> {
    pub(super) fn new(
        info: &ModelInfo,
        on_progress: &'a (dyn Fn(DownloadProgress) + Send + Sync),
    ) -> Self {
        Self {
            model_id: info.id.clone(),
            total: info.size_bytes,
            received: 0,
            on_progress,
            last_emit: None,
            samples: VecDeque::new(),
        }
    }

    /// A new starting point drops the speed history.
    pub(super) fn reset(&mut self, received: u64) {
        self.received = received;
        self.samples.clear();
        self.samples.push_back((Instant::now(), received));
    }

    pub(super) fn update(&mut self, received: u64) {
        self.received = received;
        if self.last_emit.is_none_or(|t| t.elapsed() >= PROGRESS_INTERVAL) {
            self.emit_stage("downloading");
        }
    }

    pub(super) fn emit_stage(&mut self, stage: &str) {
        let now = Instant::now();
        let speed = if stage == "downloading" { self.speed(now) } else { 0.0 };
        self.last_emit = Some(now);
        (self.on_progress)(DownloadProgress {
            model_id: self.model_id.clone(),
            received_bytes: self.received,
            total_bytes: self.total,
            speed_bps: speed,
            stage: stage.into(),
            error: None,
        });
    }

    fn speed(&mut self, now: Instant) -> f64 {
        self.samples.push_back((now, self.received));
        // Keep one sample at or beyond the window edge so the span stays ~SPEED_WINDOW.
        while self.samples.len() > 2
            && self.samples.get(1).is_some_and(|(t, _)| now.duration_since(*t) >= SPEED_WINDOW)
        {
            self.samples.pop_front();
        }
        match self.samples.front() {
            Some(&(t0, r0)) => {
                let secs = now.duration_since(t0).as_secs_f64();
                if secs >= 0.05 && self.received >= r0 {
                    (self.received - r0) as f64 / secs
                } else {
                    0.0
                }
            }
            None => 0.0,
        }
    }
}
