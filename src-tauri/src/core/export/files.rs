use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use super::manifest::{sha256_hex, Manifest, ManifestEntry};
use super::names::file_suffix;
use crate::core::error::{AppError, AppResult};
use crate::core::library::replace_file;
use crate::core::types::ExportFormat;

/// A transcript export is far smaller; anything bigger is never ours.
const MAX_RECOGNIZE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_NUMBERED: usize = 99;
const TEMP_PREFIX: &str = ".stenograf-";
const TEMP_SUFFIX: &str = ".tmp";
/// An export takes milliseconds; a temp file this old was left by a crash.
const STALE_TEMP_AGE: std::time::Duration = std::time::Duration::from_secs(60 * 60);

/// A name this source already owns unchanged wins; then the first of
/// `<stem>.<ext>`, `<stem> (2).<ext>`, ... that is free or may be replaced.
pub(super) fn choose_target(
    dir: &Path,
    stem: &str,
    format: ExportFormat,
    owner: &str,
    rendered: &[u8],
    manifest: &Manifest,
) -> AppResult<PathBuf> {
    let suffix = file_suffix(format);
    let mut candidates = Vec::with_capacity(MAX_NUMBERED);
    for n in 1..=MAX_NUMBERED {
        let name =
            if n == 1 { format!("{stem}.{suffix}") } else { format!("{stem} ({n}).{suffix}") };
        let path = dir.join(&name);
        if path.parent() != Some(dir) {
            return Err(AppError::Export(format!("invalid file name: {name}")));
        }
        candidates.push((name, path));
    }

    // So "001 (2).txt" of course two stays course two's even after "001.txt"
    // is deleted.
    for (name, path) in &candidates {
        let Some(entry) = manifest.files.get(name) else {
            continue;
        };
        if entry.source == owner && is_regular_file(path) {
            if let Some(existing) = read_capped(path) {
                if sha256_hex(&existing) == entry.sha256 {
                    return Ok(path.clone());
                }
            }
        }
    }

    for (name, path) in candidates {
        match fs::symlink_metadata(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(path),
            // Symlinks, folders and other people's files are left alone.
            Ok(meta)
                if meta.is_file()
                    && may_overwrite(&path, manifest.files.get(&name), format, owner, rendered) =>
            {
                return Ok(path)
            }
            _ => continue,
        }
    }
    Err(AppError::Export(format!("no free name for {stem}.{suffix} in {}", dir.display())))
}

fn is_regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
}

pub(super) fn read_capped(path: &Path) -> Option<Vec<u8>> {
    let file = fs::File::open(path).ok()?;
    let mut buf = Vec::new();
    file.take(MAX_RECOGNIZE_BYTES + 1).read_to_end(&mut buf).ok()?;
    (buf.len() as u64 <= MAX_RECOGNIZE_BYTES).then_some(buf)
}

/// For a regular file this source does not own unchanged. Listed for another
/// source or changed since: only if it already holds exactly the new bytes.
/// Not listed: also when it is the JSON transcript of this same source, which
/// names its source inside, so a lost manifest does not orphan it.
fn may_overwrite(
    path: &Path,
    entry: Option<&ManifestEntry>,
    format: ExportFormat,
    owner: &str,
    rendered: &[u8],
) -> bool {
    if entry.is_some_and(|e| e.source != owner) {
        return false;
    }
    let Some(existing) = read_capped(path) else {
        return false;
    };
    if existing == rendered {
        return true;
    }
    if entry.is_some() || format != ExportFormat::Json {
        return false;
    }
    serde_json::from_slice::<serde_json::Value>(&existing).ok().is_some_and(|v| {
        let source = v.get("sourcePath").and_then(|p| p.as_str()).unwrap_or("");
        let id = v.get("id").and_then(|p| p.as_str()).unwrap_or("");
        let key = if source.trim().is_empty() { format!("id:{id}") } else { source.to_string() };
        v.get("segments").is_some() && key == owner
    })
}

/// Temp file in the same folder, synced, then renamed over the target, so a
/// reader never sees a half-written export.
pub(super) fn write_atomic(dir: &Path, target: &Path, bytes: &[u8]) -> AppResult<()> {
    let tmp = dir.join(format!("{TEMP_PREFIX}{}{TEMP_SUFFIX}", uuid::Uuid::new_v4().simple()));
    let result = (|| -> std::io::Result<()> {
        let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        replace_file(&tmp, target)
    })();
    if let Err(e) = result {
        let _ = fs::remove_file(&tmp);
        return Err(AppError::Io(e));
    }
    Ok(())
}

/// Hidden leftovers of an export interrupted by a crash or power loss, which
/// the user would otherwise never see or clean up.
pub(super) fn remove_stale_temps(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let now = std::time::SystemTime::now();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if !(name.starts_with(TEMP_PREFIX) && name.ends_with(TEMP_SUFFIX)) {
            continue;
        }
        let stale = entry
            .metadata()
            .ok()
            .filter(|m| m.is_file())
            .and_then(|m| m.modified().ok())
            .and_then(|t| now.duration_since(t).ok())
            .is_some_and(|age| age > STALE_TEMP_AGE);
        if stale {
            let _ = fs::remove_file(entry.path());
        }
    }
}
