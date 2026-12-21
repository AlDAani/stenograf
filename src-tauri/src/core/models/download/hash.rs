use std::path::Path;

use sha2::{Digest, Sha256};
use tokio::io::AsyncReadExt;

use crate::core::cancel::CancelFlag;
use crate::core::error::AppError;

use super::attempt::Attempt;
use super::limits::IO_BUF;

/// SHA-256 over the first `len` bytes of the part file.
pub(super) struct HashState {
    pub(super) hasher: Sha256,
    pub(super) len: u64,
}

impl HashState {
    pub(super) fn empty() -> Self {
        Self { hasher: Sha256::new(), len: 0 }
    }
}

pub(super) async fn hash_file(path: &Path, cancel: &CancelFlag) -> Result<HashState, Attempt> {
    let mut file = tokio::fs::File::open(path).await?;
    let mut state = HashState::empty();
    let mut buf = vec![0u8; IO_BUF];
    loop {
        if cancel.is_canceled() {
            return Err(Attempt::Fatal(AppError::Canceled));
        }
        let n = file.read(&mut buf).await?;
        if n == 0 {
            return Ok(state);
        }
        state.hasher.update(&buf[..n]);
        state.len += n as u64;
    }
}
