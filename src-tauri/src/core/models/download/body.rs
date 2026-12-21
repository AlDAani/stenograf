use std::time::Instant;

use futures_util::StreamExt;
use sha2::Digest;
use tokio::fs::File;
use tokio::io::{AsyncWriteExt, BufWriter};

use crate::core::cancel::CancelFlag;
use crate::core::error::AppError;
use crate::core::types::ModelInfo;

use super::attempt::Attempt;
use super::hash::HashState;
use super::http::network_error;
use super::limits::{CANCEL_POLL, STALL_TIMEOUT};
use super::progress::Tracker;

/// Streams the body into the part file, never past `size_bytes`.
pub(super) async fn write_body(
    response: reqwest::Response,
    mut writer: BufWriter<File>,
    state: &mut HashState,
    info: &ModelInfo,
    cancel: &CancelFlag,
    tracker: &mut Tracker<'_>,
) -> Result<(), Attempt> {
    let mut stream = response.bytes_stream();
    let mut last_data = Instant::now();
    // Every exit flushes first so the part file holds exactly the hashed bytes.
    let outcome: Result<(), Attempt> = loop {
        if cancel.is_canceled() {
            break Err(Attempt::Fatal(AppError::Canceled));
        }
        match tokio::time::timeout(CANCEL_POLL, stream.next()).await {
            Err(_) => {
                if last_data.elapsed() >= STALL_TIMEOUT {
                    break Err(Attempt::Retry("server stopped sending data".into()));
                }
            }
            Ok(None) => break Ok(()),
            Ok(Some(Err(e))) => break Err(network_error(&e)),
            Ok(Some(Ok(chunk))) => {
                // A server that keeps sending must not fill the disk; the
                // checksum judges what was kept.
                let room = info.size_bytes.saturating_sub(state.len);
                let take = usize::try_from(room).map_or(chunk.len(), |r| r.min(chunk.len()));
                let piece = &chunk[..take];
                if let Err(e) = writer.write_all(piece).await {
                    break Err(e.into());
                }
                state.hasher.update(piece);
                state.len += take as u64;
                last_data = Instant::now();
                tracker.update(state.len);
                if take < chunk.len() {
                    log::warn!(
                        "model {}: server sent more than {} bytes, the rest was dropped",
                        info.id,
                        info.size_bytes
                    );
                    break Ok(());
                }
            }
        }
    };
    let flushed = writer.flush().await;
    outcome?;
    flushed?;
    Ok(())
}
