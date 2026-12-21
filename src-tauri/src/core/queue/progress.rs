use std::time::{Duration, Instant};

/// Progress events per job go out at most ~10 times a second.
const PROGRESS_EVERY: Duration = Duration::from_millis(100);
pub(super) const PARTIAL_TEXT_CHARS: usize = 400;

pub(super) struct Throttle {
    last: Option<Instant>,
}

impl Throttle {
    pub(super) fn new() -> Self {
        Throttle { last: None }
    }

    pub(super) fn ready(&mut self) -> bool {
        let now = Instant::now();
        if self.last.is_some_and(|t| now.duration_since(t) < PROGRESS_EVERY) {
            return false;
        }
        self.last = Some(now);
        true
    }
}

/// Keeps only the last `PARTIAL_TEXT_CHARS` characters, cut on a char boundary.
pub(super) fn append_partial(partial: &mut String, new_text: &str) {
    let new_text = new_text.trim();
    if new_text.is_empty() {
        return;
    }
    if !partial.is_empty() {
        partial.push(' ');
    }
    partial.push_str(new_text);
    let count = partial.chars().count();
    if count > PARTIAL_TEXT_CHARS {
        let cut =
            partial.char_indices().nth(count - PARTIAL_TEXT_CHARS).map(|(i, _)| i).unwrap_or(0);
        partial.drain(..cut);
    }
}
