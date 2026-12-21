use std::time::Duration;

/// Retries after the first failed attempt (network errors, 5xx, stalls).
pub(in crate::core::models) const MAX_RETRIES: u32 = 3;

/// First backoff delay; doubles with every consecutive failure.
#[cfg(not(test))]
pub(super) const BACKOFF_BASE_MS: u64 = 1_000;
#[cfg(test)]
pub(super) const BACKOFF_BASE_MS: u64 = 20;

pub(super) const PROGRESS_INTERVAL: Duration = Duration::from_millis(200);
pub(super) const SPEED_WINDOW: Duration = Duration::from_secs(3);
pub(super) const CANCEL_POLL: Duration = Duration::from_millis(150);
pub(super) const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
pub(super) const MAX_REDIRECTS: usize = 10;
pub(super) const IO_BUF: usize = 1 << 20;

/// No bytes for this long counts as a network error and is retried.
#[cfg(not(test))]
pub(super) const STALL_TIMEOUT: Duration = Duration::from_secs(30);
#[cfg(test)]
pub(super) const STALL_TIMEOUT: Duration = Duration::from_secs(3);

/// Covers connect, TLS and every redirect hop, so a server that accepts the
/// connection but never answers is retried.
#[cfg(not(test))]
pub(in crate::core::models) const RESPONSE_TIMEOUT: Duration = Duration::from_secs(60);
#[cfg(test)]
pub(in crate::core::models) const RESPONSE_TIMEOUT: Duration = Duration::from_secs(2);
