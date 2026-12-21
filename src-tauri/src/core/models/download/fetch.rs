use std::path::Path;

use reqwest::header::RANGE;
use tokio::fs::OpenOptions;
use tokio::io::BufWriter;

use crate::core::cancel::CancelFlag;
use crate::core::error::AppError;
use crate::core::types::ModelInfo;

use super::super::fs::{file_len, remove_if_exists};
use super::attempt::Attempt;
use super::body::write_body;
use super::hash::{hash_file, HashState};
use super::http::{network_error, CONNECTION_LOST, NO_RESPONSE};
use super::limits::{IO_BUF, RESPONSE_TIMEOUT};
use super::progress::Tracker;
use super::response::check_response;
use super::wait::cancelable;

/// One HTTP request that brings the part file closer to completion. Ok means
/// the part holds exactly `size_bytes` and `hash` covers all of it.
pub(super) async fn fetch_once(
    client: &reqwest::Client,
    info: &ModelInfo,
    part_path: &Path,
    hash: &mut Option<HashState>,
    cancel: &CancelFlag,
    tracker: &mut Tracker<'_>,
) -> Result<(), Attempt> {
    let existing = sync_hash(info, part_path, hash, cancel).await?;
    tracker.reset(existing);
    tracker.emit_stage("downloading");
    if existing == info.size_bytes {
        return Ok(());
    }

    let response = send(client, info, existing, cancel).await?;
    let append = check_response(&response, info, existing, part_path, hash)?;

    let file = if append {
        OpenOptions::new().create(true).append(true).open(part_path).await?
    } else {
        let file =
            OpenOptions::new().create(true).write(true).truncate(true).open(part_path).await?;
        *hash = Some(HashState::empty());
        tracker.reset(0);
        file
    };
    let state = hash.get_or_insert_with(HashState::empty);
    let writer = BufWriter::with_capacity(IO_BUF, file);
    write_body(response, writer, state, info, cancel, tracker).await?;

    if state.len < info.size_bytes {
        return Err(Attempt::Retry(CONNECTION_LOST.into()));
    }
    Ok(())
}

/// Returns the part's length with `hash` brought in line with it.
async fn sync_hash(
    info: &ModelInfo,
    part_path: &Path,
    hash: &mut Option<HashState>,
    cancel: &CancelFlag,
) -> Result<u64, Attempt> {
    let mut existing = file_len(part_path).await?;
    if existing > info.size_bytes {
        remove_if_exists(part_path)?;
        existing = 0;
    }
    // Within one download the hash already matches after a network error; an
    // old part left by an earlier run is read once.
    if hash.as_ref().map(|h| h.len) != Some(existing) {
        *hash = Some(if existing == 0 {
            HashState::empty()
        } else {
            hash_file(part_path, cancel).await?
        });
    }
    Ok(existing)
}

async fn send(
    client: &reqwest::Client,
    info: &ModelInfo,
    existing: u64,
    cancel: &CancelFlag,
) -> Result<reqwest::Response, Attempt> {
    let mut request = client.get(&info.url);
    if existing > 0 {
        request = request.header(RANGE, format!("bytes={existing}-"));
    }
    match cancelable(tokio::time::timeout(RESPONSE_TIMEOUT, request.send()), cancel).await {
        None => Err(Attempt::Fatal(AppError::Canceled)),
        Some(Err(_elapsed)) => Err(Attempt::Retry(NO_RESPONSE.into())),
        Some(Ok(Ok(response))) => Ok(response),
        Some(Ok(Err(e))) => Err(network_error(&e)),
    }
}
