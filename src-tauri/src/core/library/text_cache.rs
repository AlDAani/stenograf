use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::index::{fingerprint, Entry, Fingerprint};
use super::parallel::par_map;
use super::search::SearchText;
use super::store::read_transcript;
use super::Library;

/// The search text is dropped when no search has run for this long, so a
/// long queue run after a search session gives the memory back.
pub(super) const SEARCH_TEXT_IDLE: Duration = Duration::from_secs(10 * 60);

#[derive(Default)]
pub(super) struct TextCache {
    pub(super) map: HashMap<String, (Fingerprint, Arc<SearchText>)>,
    pub(super) last_search: Option<Instant>,
}

impl TextCache {
    /// Searches are running, so saves keep the text up to date.
    pub(super) fn is_warm(&self) -> bool {
        self.last_search.is_some()
    }
}

impl Library {
    pub(super) fn drop_idle_texts(&self) {
        let mut texts = self.texts.lock();
        if texts.last_search.is_some_and(|t| t.elapsed() >= SEARCH_TEXT_IDLE) {
            *texts = TextCache::default();
        }
    }

    /// Search text for each entry of `batch`, in order. Missing or outdated
    /// texts are read in parallel with the lock released; `None` for a file
    /// that cannot be read now.
    pub(super) fn texts_for(&self, batch: &[Arc<Entry>]) -> Vec<Option<Arc<SearchText>>> {
        let mut out: Vec<Option<Arc<SearchText>>> = Vec::with_capacity(batch.len());
        let mut missing = Vec::new();
        {
            let texts = self.texts.lock();
            for (i, entry) in batch.iter().enumerate() {
                let id = &entry.summary.id;
                match texts.map.get(id) {
                    Some((fp, text)) if fp == &entry.fingerprint => {
                        out.push(Some(Arc::clone(text)));
                    }
                    _ => {
                        out.push(None);
                        missing.push((i, id.clone(), self.path_of(id)));
                    }
                }
            }
        }
        if missing.is_empty() {
            return out;
        }
        let loaded = par_map(missing, |(i, id, path)| {
            let text = read_search_text(&path, &id);
            (i, id, text)
        });
        let mut texts = self.texts.lock();
        for (i, id, text) in loaded {
            if let Some((fp, text)) = text {
                let text = Arc::new(text);
                texts.map.insert(id, (fp, Arc::clone(&text)));
                out[i] = Some(text);
            }
        }
        out
    }
}

/// The fingerprint is taken before the read, so a file that changes
/// meanwhile looks stale on the next search.
fn read_search_text(path: &Path, id: &str) -> Option<(Fingerprint, SearchText)> {
    let fp = fingerprint(path).ok()?;
    match read_transcript(path, id) {
        Ok(t) => Some((fp, SearchText::build(&t))),
        Err(e) => {
            log::warn!("library: cannot read {} for search: {e}", path.display());
            None
        }
    }
}
