//! A hidden file in each export folder that records which files this app
//! wrote there, for which source, and a SHA-256 of the bytes written. A file
//! counts as ours only when it was exported from the same source and is
//! unchanged since, so re-transcription with other models or options reuses
//! its names, two sources with one file name ("course1/001.mp4",
//! "course2/001.mp4") get separate files, and a file the user edited is kept.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::files::{read_capped, write_atomic};
use crate::core::error::AppError;
use crate::core::types::Transcript;

pub(super) const MANIFEST_NAME: &str = ".stenograf-exports.json";
pub(super) const MANIFEST_VERSION: u32 = 1;

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Manifest {
    #[serde(default)]
    pub version: u32,
    /// File name without the folder.
    #[serde(default)]
    pub files: BTreeMap<String, ManifestEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ManifestEntry {
    /// [`owner_key`] of the transcript the file was exported from.
    pub source: String,
    pub sha256: String,
}

impl Manifest {
    /// Empty when missing or unreadable: then every existing file counts as
    /// foreign, which is the safe side.
    pub fn load(dir: &Path) -> Manifest {
        let path = dir.join(MANIFEST_NAME);
        match fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_file() => {}
            Ok(_) => return Manifest::default(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Manifest::default(),
            Err(e) => {
                log::warn!("cannot read {}: {e}", path.display());
                return Manifest::default();
            }
        }
        let Some(bytes) = read_capped(&path) else {
            log::warn!("cannot read {}", path.display());
            return Manifest::default();
        };
        serde_json::from_slice(&bytes).unwrap_or_else(|e| {
            log::warn!("damaged {}: {e}", path.display());
            Manifest::default()
        })
    }

    /// Forgets vanished files of this stem only, so a folder with thousands
    /// of exports is not scanned on every export.
    pub fn prune(&mut self, dir: &Path, stem: &str) {
        self.files.retain(|name, _| {
            !name.starts_with(stem)
                || fs::symlink_metadata(dir.join(name)).is_ok_and(|m| m.is_file())
        });
    }

    /// A failure only costs recognition next time (a new export then goes to
    /// "(2)"), and the exports are already on disk, so it is logged.
    pub fn save(&mut self, dir: &Path) {
        self.version = MANIFEST_VERSION;
        let result = serde_json::to_vec_pretty(self)
            .map_err(AppError::from)
            .and_then(|bytes| write_atomic(dir, &dir.join(MANIFEST_NAME), &bytes));
        if let Err(e) = result {
            log::warn!("cannot write {MANIFEST_NAME} in {}: {e}", dir.display());
        }
    }
}

pub(super) fn owner_key(t: &Transcript) -> String {
    if t.source_path.trim().is_empty() {
        format!("id:{}", t.id)
    } else {
        t.source_path.clone()
    }
}

pub(super) fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
