use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::core::error::{AppError, AppResult};
use crate::core::types::Transcript;

/// Job ids are UUIDs (36 chars); the bound only keeps file names sane.
pub(super) const MAX_ID_LEN: usize = 128;
const TEMP_SUFFIX: &str = ".tmp";
/// Temp files older than this are leftovers of a crash.
const STALE_TEMP_AGE: Duration = Duration::from_secs(60 * 60);

pub(super) fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID_LEN
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

pub(super) fn transcript_id_of(path: &Path) -> Option<String> {
    if path.extension()? != "json" {
        return None;
    }
    let stem = path.file_stem()?.to_str()?;
    is_valid_id(stem).then(|| stem.to_string())
}

pub(super) fn not_found() -> AppError {
    AppError::NotFound(String::new())
}

/// The file name is the id of record: a file renamed by hand keeps
/// `load`/`save`/`delete` pointing at that file, whatever its JSON says.
/// Corrupt JSON is an `InvalidData` I/O error, so it stays apart from a
/// missing file.
pub(super) fn read_transcript(path: &Path, id: &str) -> AppResult<Transcript> {
    let bytes = fs::read(path)?;
    let mut t: Transcript = serde_json::from_slice(&bytes).map_err(|e| {
        log::warn!("library: corrupt transcript {}: {e}", path.display());
        AppError::Io(io::Error::new(io::ErrorKind::InvalidData, e))
    })?;
    if t.id != id {
        t.id = id.to_string();
    }
    Ok(t)
}

pub(crate) fn remove_stale_temps(dir: &Path) {
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };
    let now = SystemTime::now();
    for dirent in read_dir.flatten() {
        let name = dirent.file_name();
        let Some(name) = name.to_str() else { continue };
        if !(name.starts_with('.') && name.ends_with(TEMP_SUFFIX)) {
            continue;
        }
        let old = dirent
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|m| now.duration_since(m).ok())
            .is_some_and(|age| age > STALE_TEMP_AGE);
        if old {
            let _ = fs::remove_file(dirent.path());
        }
    }
}

/// Temp file in the same directory, fsync, rename over `path`: readers see
/// the old or the new content, never a mix, and the last rename wins.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let tmp = write_temp(path, bytes)?;
    if let Err(e) = replace_file(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    if let Some(dir) = path.parent() {
        sync_dir(dir);
    }
    Ok(())
}

pub(super) fn write_temp(path: &Path, bytes: &[u8]) -> io::Result<PathBuf> {
    let dir = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "bad file name"))?;
    let tmp = dir.join(format!(".{name}.{}{TEMP_SUFFIX}", uuid::Uuid::new_v4().simple()));
    let result = (|| {
        let mut f = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()
    })();
    match result {
        Ok(()) => Ok(tmp),
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            Err(e)
        }
    }
}

/// `fs::rename` replaces the target on every platform. On Windows an
/// antivirus or indexer can hold the target open for a moment and the rename
/// fails with "access denied", so it is retried there.
pub(crate) fn replace_file(from: &Path, to: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        let mut delay = Duration::from_millis(10);
        for _ in 0..6 {
            match fs::rename(from, to) {
                Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
                    std::thread::sleep(delay);
                    delay *= 2;
                }
                other => return other,
            }
        }
    }
    fs::rename(from, to)
}

/// Makes a rename durable on Unix. Windows has no directory handle for this
/// and NTFS journals the rename itself.
pub(super) fn sync_dir(dir: &Path) {
    #[cfg(unix)]
    if let Ok(d) = fs::File::open(dir) {
        let _ = d.sync_all();
    }
    #[cfg(not(unix))]
    let _ = dir;
}
