mod attempt;
mod body;
mod fetch;
mod hash;
mod http;
pub(super) mod limits;
mod progress;
mod response;
mod wait;

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::time::Duration;

use sha2::Digest;

use crate::core::cancel::CancelFlag;
use crate::core::error::{AppError, AppResult};
use crate::core::types::{DownloadProgress, ModelInfo};

use super::fs::remove_if_exists;
use super::store::ModelStore;
use attempt::Attempt;
use fetch::fetch_once;
use hash::{hash_file, HashState};
use limits::{BACKOFF_BASE_MS, MAX_RETRIES};
use progress::Tracker;
use wait::sleep_unless_canceled;

impl ModelStore {
    /// Downloads or resumes `info` into `<file_name>.part`, verifies SHA-256 and
    /// renames it. Progress goes "downloading" (at most ~5 events a second),
    /// "verifying", "done". Cancel keeps the part for a later resume; a checksum
    /// mismatch deletes it. Network errors are retried with backoff.
    pub async fn download(
        &self,
        info: &ModelInfo,
        cancel: &CancelFlag,
        on_progress: &(dyn Fn(DownloadProgress) + Send + Sync),
    ) -> AppResult<PathBuf> {
        let final_path = self.path_of(info);
        let mut tracker = Tracker::new(info, on_progress);

        if self.is_installed(info) {
            tracker.received = info.size_bytes;
            tracker.emit_stage("done");
            return Ok(final_path);
        }

        let part_path = self.part_path(info);
        let client = http::build_client()?;
        let hashed = fetch_with_retries(&client, info, &part_path, cancel, &mut tracker).await?;

        tracker.emit_stage("verifying");
        let state = match hashed {
            Some(state) => state,
            None => hash_file(&part_path, cancel).await.map_err(Attempt::into_app)?,
        };
        let digest = hex::encode(state.hasher.finalize());
        if !digest.eq_ignore_ascii_case(info.sha256.trim()) {
            log::warn!(
                "model {}: sha256 {digest} != {} ({} bytes)",
                info.id,
                info.sha256,
                state.len
            );
            remove_if_exists(&part_path)?;
            return Err(AppError::Checksum);
        }

        // Replaces an existing target on both macOS and Windows.
        tokio::fs::rename(&part_path, &final_path).await?;
        tracker.received = state.len;
        tracker.emit_stage("done");
        Ok(final_path)
    }
}

/// Returns the hash of the finished part. It is carried across attempts so a
/// resume after a network error does not re-read the bytes already on disk.
async fn fetch_with_retries(
    client: &reqwest::Client,
    info: &ModelInfo,
    part_path: &Path,
    cancel: &CancelFlag,
    tracker: &mut Tracker<'_>,
) -> AppResult<Option<HashState>> {
    let mut hash: Option<HashState> = None;
    // Consecutive failures; an attempt that brought new bytes resets the count.
    let mut failures: u32 = 0;

    loop {
        if cancel.is_canceled() {
            return Err(AppError::Canceled);
        }
        let before = hash.as_ref().map_or(0, |h| h.len);
        match fetch_once(client, info, part_path, &mut hash, cancel, tracker).await {
            Ok(()) => return Ok(hash),
            Err(Attempt::Fatal(e)) => return Err(e),
            Err(Attempt::Retry(msg)) => {
                if hash.as_ref().map_or(0, |h| h.len) > before {
                    failures = 0;
                }
                if failures >= MAX_RETRIES {
                    return Err(AppError::Download(msg));
                }
                failures += 1;
                log::warn!("model {}: attempt {failures} failed: {msg}", info.id);
                let delay = Duration::from_millis(BACKOFF_BASE_MS << (failures - 1));
                if !sleep_unless_canceled(delay, cancel).await {
                    return Err(AppError::Canceled);
                }
            }
        }
    }
}
