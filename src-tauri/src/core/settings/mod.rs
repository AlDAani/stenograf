//! Settings persistence: `<app data>/settings.json`.

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::error::AppResult;
use super::library::write_atomic;
use super::types::Settings;

/// Never fails. A missing file gives defaults, and so do missing fields, so
/// files written by older versions keep loading. A file that cannot be read
/// or parsed is moved to `settings.json.bak`; when it is a JSON object, the
/// fields that still parse on their own are kept and written back.
pub fn load(path: &Path) -> Settings {
    let bytes = match fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Settings::default(),
        Err(e) => {
            log::warn!("settings: cannot read {}: {e}; using defaults", path.display());
            backup(path);
            return Settings::default();
        }
    };
    match serde_json::from_slice::<Settings>(&bytes) {
        Ok(s) => s,
        Err(e) => {
            log::warn!("settings: corrupt {}: {e}; using defaults", path.display());
            let salvaged = salvage(&bytes);
            // Only once the original is safe in `.bak`, and only when there
            // is something to keep: a missing file already means defaults.
            if backup(path) && salvaged != Settings::default() {
                if let Err(e) = save(path, &salvaged) {
                    log::warn!("settings: cannot write salvaged {}: {e}", path.display());
                }
            }
            salvaged
        }
    }
}

pub fn save(path: &Path, settings: &Settings) -> AppResult<()> {
    if let Some(dir) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(dir)?;
    }
    let mut bytes = serde_json::to_vec_pretty(settings)?;
    bytes.push(b'\n');
    write_atomic(path, &bytes)?;
    Ok(())
}

pub fn default_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("settings.json")
}

fn backup_path(path: &Path) -> PathBuf {
    let mut name: OsString = path.as_os_str().to_owned();
    name.push(".bak");
    PathBuf::from(name)
}

/// Replaces an older `.bak`, so the next save starts clean and the user's
/// original content is not lost.
fn backup(path: &Path) -> bool {
    let bak = backup_path(path);
    match fs::rename(path, &bak) {
        Ok(()) => true,
        Err(e) => {
            log::warn!("settings: cannot move {} to {}: {e}", path.display(), bak.display());
            false
        }
    }
}

fn salvage(bytes: &[u8]) -> Settings {
    let Ok(Value::Object(file)) = serde_json::from_slice::<Value>(bytes) else {
        return Settings::default();
    };
    let Ok(Value::Object(mut base)) = serde_json::to_value(Settings::default()) else {
        return Settings::default();
    };
    for (key, value) in file {
        let mut candidate = base.clone();
        candidate.insert(key.clone(), value.clone());
        if serde_json::from_value::<Settings>(Value::Object(candidate)).is_ok() {
            base.insert(key, value);
        }
    }
    serde_json::from_value(Value::Object(base)).unwrap_or_default()
}
