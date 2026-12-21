use std::future::Future;
use std::time::Duration;

use crate::core::cancel::CancelFlag;

use super::limits::CANCEL_POLL;

/// None as soon as `cancel` is set.
pub(super) async fn cancelable<F: Future>(fut: F, cancel: &CancelFlag) -> Option<F::Output> {
    tokio::pin!(fut);
    loop {
        tokio::select! {
            out = &mut fut => return Some(out),
            _ = tokio::time::sleep(CANCEL_POLL) => {
                if cancel.is_canceled() {
                    return None;
                }
            }
        }
    }
}

/// False when canceled before `total` passed.
pub(super) async fn sleep_unless_canceled(total: Duration, cancel: &CancelFlag) -> bool {
    cancelable(tokio::time::sleep(total), cancel).await.is_some()
}
