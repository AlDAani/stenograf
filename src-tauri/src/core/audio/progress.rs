use std::time::{Duration, Instant};

/// Throttles the caller's callback to one call per 100 ms, never going back.
pub(super) struct Progress<'a> {
    cb: &'a mut dyn FnMut(f32),
    last_at: Option<Instant>,
    last_value: f32,
}

impl<'a> Progress<'a> {
    const INTERVAL: Duration = Duration::from_millis(100);

    pub(super) fn new(cb: &'a mut dyn FnMut(f32)) -> Self {
        Self { cb, last_at: None, last_value: 0.0 }
    }

    pub(super) fn report(&mut self, fraction: f32) {
        if !fraction.is_finite() {
            return;
        }
        // 1.0 is reserved for `finish`, so a caller never sees "done" early.
        let value = fraction.clamp(0.0, 0.999).max(self.last_value);
        let due = self.last_at.map(|t| t.elapsed() >= Self::INTERVAL).unwrap_or(true);
        if due {
            self.last_at = Some(Instant::now());
            self.last_value = value;
            (self.cb)(value);
        }
    }

    pub(super) fn finish(&mut self) {
        self.last_value = 1.0;
        (self.cb)(1.0);
    }
}
