//! Transcript storage: one JSON file per transcript in `<app data>/transcripts/<id>.json`.
//!
//! Two in-memory caches, both keyed by each file's fingerprint, so a file is
//! parsed again only when it changes: the summary index (`list`,
//! `find_unchanged`), kept for the life of the process, and the normalized
//! search text, built by the first `search` and dropped once searches go
//! idle (`SEARCH_TEXT_IDLE`), so running the queue never holds the whole
//! library's text in memory.

mod hits;
mod index;
mod parallel;
mod search;
mod store;
mod summary;
#[cfg(test)]
mod tests;
mod text_cache;

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use parking_lot::Mutex;

use self::index::{fingerprint, Entry, Slot};
use self::search::{Query, SearchText};
use self::store::{is_valid_id, not_found, read_transcript, sync_dir, write_temp};
use self::text_cache::TextCache;
use super::error::{AppError, AppResult};
use super::types::{SearchHit, Transcript, TranscriptSummary};

pub(crate) use self::store::{remove_stale_temps, replace_file, write_atomic};

/// Transcripts whose search text is loaded together during a search; a
/// search that fills its limit early stops loading.
const SEARCH_BATCH: usize = 64;

pub struct Library {
    dir: PathBuf,
    /// Held while the directory is rescanned and while a save is renamed into
    /// place, so the index never disagrees with this process's last write.
    cache: Mutex<HashMap<String, Slot>>,
    /// Lock order: `edit_lock`, `cache`, `texts`. Files are read with
    /// `texts` released.
    texts: Mutex<TextCache>,
    /// Serializes `update_segment` so two edits cannot lose each other.
    edit_lock: Mutex<()>,
}

impl Library {
    pub fn new(dir: PathBuf) -> AppResult<Self> {
        fs::create_dir_all(&dir)?;
        remove_stale_temps(&dir);
        Ok(Library {
            dir,
            cache: Mutex::new(HashMap::new()),
            texts: Mutex::new(TextCache::default()),
            edit_lock: Mutex::new(()),
        })
    }

    pub fn dir(&self) -> &PathBuf {
        &self.dir
    }

    /// Atomic; overwrites a transcript with the same id.
    pub fn save(&self, t: &Transcript) -> AppResult<()> {
        if !is_valid_id(&t.id) {
            return Err(AppError::Other(format!("invalid transcript id {:?}", t.id)));
        }
        fs::create_dir_all(&self.dir)?;
        let path = self.path_of(&t.id);
        let bytes = serde_json::to_vec(t)?;
        // Write, fsync and building the search text run without the index
        // locks; the text is built only while searches are running.
        let tmp = write_temp(&path, &bytes)?;
        let text = self.texts.lock().is_warm().then(|| SearchText::build(t));

        let mut cache = self.cache.lock();
        if let Err(e) = replace_file(&tmp, &path) {
            let _ = fs::remove_file(&tmp);
            return Err(e.into());
        }
        sync_dir(&self.dir);
        let mut texts = self.texts.lock();
        texts.map.remove(&t.id);
        match fingerprint(&path) {
            Ok(fp) => {
                if let Some(text) = text.filter(|_| texts.is_warm()) {
                    texts.map.insert(t.id.clone(), (fp.clone(), Arc::new(text)));
                }
                let entry = Entry::build(t, &t.id, fp);
                cache.insert(t.id.clone(), Slot::Good(Arc::new(entry)));
            }
            Err(_) => {
                cache.remove(&t.id);
            }
        }
        Ok(())
    }

    pub fn load(&self, id: &str) -> AppResult<Transcript> {
        let path = self.existing_path(id)?;
        read_transcript(&path, id).map_err(|e| match e {
            AppError::Io(ref io) if io.kind() == io::ErrorKind::NotFound => not_found(),
            other => other,
        })
    }

    pub fn delete(&self, id: &str) -> AppResult<()> {
        let path = self.existing_path(id)?;
        let mut cache = self.cache.lock();
        let result = fs::remove_file(&path);
        self.texts.lock().map.remove(id);
        match result {
            Ok(()) => {
                cache.remove(id);
                Ok(())
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                cache.remove(id);
                Err(not_found())
            }
            Err(e) => Err(e.into()),
        }
    }

    /// Newest first; unreadable files are skipped with a warning.
    pub fn list(&self) -> AppResult<Vec<TranscriptSummary>> {
        self.drop_idle_texts();
        Ok(self.entries()?.iter().map(|e| e.summary.clone()).collect())
    }

    /// Case-insensitive, ё == е. Every whitespace-separated term must occur
    /// in one segment; a title match returns the first segment. Newest
    /// transcripts first, then segment order.
    pub fn search(&self, query: &str, limit: usize) -> AppResult<Vec<SearchHit>> {
        let Some(query) = Query::new(query) else {
            return Ok(Vec::new());
        };
        if limit == 0 {
            return Ok(Vec::new());
        }
        let entries = self.entries()?;
        {
            let live: HashSet<&str> = entries.iter().map(|e| e.summary.id.as_str()).collect();
            let mut texts = self.texts.lock();
            texts.map.retain(|id, _| live.contains(id.as_str()));
            texts.last_search = Some(Instant::now());
        }
        let mut hits = Vec::new();
        'batches: for batch in entries.chunks(SEARCH_BATCH) {
            let texts = self.texts_for(batch);
            for (entry, text) in batch.iter().zip(texts) {
                if hits.len() >= limit {
                    break 'batches;
                }
                let Some(text) = text else { continue };
                let indices = text.matching_segments(&query, limit - hits.len());
                if !indices.is_empty() {
                    self.push_hits(entry, &indices, &mut hits);
                }
            }
        }
        hits.truncate(limit);
        Ok(hits)
    }

    /// The newest transcript of `source_path` made from a file of this size
    /// and mtime, for skip-unchanged.
    pub fn find_unchanged(
        &self,
        source_path: &str,
        size: u64,
        mtime: u64,
    ) -> Option<TranscriptSummary> {
        self.drop_idle_texts();
        let entries = match self.entries() {
            Ok(e) => e,
            Err(e) => {
                log::warn!("library: cannot scan {}: {e}", self.dir.display());
                return None;
            }
        };
        entries
            .iter()
            .find(|e| {
                e.summary.source_path == source_path
                    && e.source_size == size
                    && e.source_mtime == mtime
            })
            .map(|e| e.summary.clone())
    }

    pub fn update_segment(&self, id: &str, index: usize, text: &str) -> AppResult<Transcript> {
        let _edit = self.edit_lock.lock();
        let mut t = self.load(id)?;
        let seg = t
            .segments
            .get_mut(index)
            .ok_or_else(|| AppError::NotFound(format!("#{}", index + 1)))?;
        seg.text = text.to_string();
        t.edited = true;
        self.save(&t)?;
        Ok(t)
    }

    fn path_of(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.json"))
    }

    /// Invalid ids from outside (UI, CLI) are reported as missing, so a
    /// crafted id like `../settings` never leaves the directory.
    fn existing_path(&self, id: &str) -> AppResult<PathBuf> {
        if is_valid_id(id) {
            Ok(self.path_of(id))
        } else {
            Err(not_found())
        }
    }
}
