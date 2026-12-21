use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use super::parallel::par_map;
use super::store::{read_transcript, transcript_id_of};
use super::summary::summarize;
use super::Library;
use crate::core::error::AppResult;
use crate::core::types::{Transcript, TranscriptSummary};

/// Identity of a file version: a changed fingerprint means "read it again".
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Fingerprint {
    len: u64,
    modified: Option<SystemTime>,
    /// Every atomic save creates a new inode, which catches same-length
    /// rewrites on filesystems with coarse mtimes. Always 0 off Unix.
    inode: u64,
    is_file: bool,
}

pub(super) fn fingerprint(path: &Path) -> io::Result<Fingerprint> {
    let meta = fs::metadata(path)?;
    #[cfg(unix)]
    let inode = std::os::unix::fs::MetadataExt::ino(&meta);
    #[cfg(not(unix))]
    let inode = 0;
    Ok(Fingerprint {
        len: meta.len(),
        modified: meta.modified().ok(),
        inode,
        is_file: meta.is_file(),
    })
}

pub(super) enum Slot {
    Good(Arc<Entry>),
    /// Remembered so an unreadable version is warned about only once.
    Bad(Fingerprint),
}

impl Slot {
    fn fingerprint(&self) -> &Fingerprint {
        match self {
            Slot::Good(e) => &e.fingerprint,
            Slot::Bad(fp) => fp,
        }
    }
}

pub(super) struct Entry {
    pub(super) fingerprint: Fingerprint,
    pub(super) summary: TranscriptSummary,
    pub(super) source_size: u64,
    pub(super) source_mtime: u64,
}

impl Entry {
    pub(super) fn build(t: &Transcript, id: &str, fingerprint: Fingerprint) -> Entry {
        Entry {
            fingerprint,
            summary: summarize(t, id),
            source_size: t.source_size,
            source_mtime: t.source_mtime,
        }
    }
}

impl Library {
    pub(super) fn entries(&self) -> AppResult<Vec<Arc<Entry>>> {
        let mut cache = self.cache.lock();
        self.refresh(&mut cache)?;
        let mut out: Vec<Arc<Entry>> = cache
            .values()
            .filter_map(|s| match s {
                Slot::Good(e) => Some(Arc::clone(e)),
                Slot::Bad(_) => None,
            })
            .collect();
        drop(cache);
        out.sort_by(|a, b| {
            b.summary
                .created_at
                .cmp(&a.summary.created_at)
                .then_with(|| a.summary.id.cmp(&b.summary.id))
        });
        Ok(out)
    }

    fn refresh(&self, cache: &mut HashMap<String, Slot>) -> AppResult<()> {
        let read_dir = match fs::read_dir(&self.dir) {
            Ok(r) => r,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                cache.clear();
                return Ok(());
            }
            Err(e) => return Err(e.into()),
        };
        let mut seen = HashSet::new();
        let mut stale = Vec::new();
        for dirent in read_dir {
            let Ok(dirent) = dirent else { continue };
            let path = dirent.path();
            let Some(id) = transcript_id_of(&path) else {
                continue;
            };
            let Ok(fp) = fingerprint(&path) else { continue };
            if !fp.is_file {
                continue;
            }
            seen.insert(id.clone());
            if cache.get(&id).is_some_and(|s| s.fingerprint() == &fp) {
                continue;
            }
            stale.push((id, path, fp));
        }
        cache.retain(|id, _| seen.contains(id));
        for (id, slot) in index_files(stale) {
            cache.insert(id, slot);
        }
        Ok(())
    }
}

fn index_files(stale: Vec<(String, PathBuf, Fingerprint)>) -> Vec<(String, Slot)> {
    par_map(stale, |(id, path, fp)| {
        let slot = match read_transcript(&path, &id) {
            Ok(t) => Slot::Good(Arc::new(Entry::build(&t, &id, fp))),
            Err(e) => {
                log::warn!("library: skipping unreadable {}: {e}", path.display());
                Slot::Bad(fp)
            }
        };
        (id, slot)
    })
}
