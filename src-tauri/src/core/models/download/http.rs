use reqwest::header::CONTENT_TYPE;

use crate::core::error::{AppError, AppResult};

use super::attempt::Attempt;
use super::limits::{CONNECT_TIMEOUT, MAX_REDIRECTS};

const USER_AGENT: &str = concat!("Stenograf/", env!("CARGO_PKG_VERSION"));

pub(super) const NO_RESPONSE: &str = "server not responding";
pub(super) const CONNECTION_LOST: &str = "connection lost";

pub(super) fn build_client() -> AppResult<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        // Hugging Face answers with a redirect to its CDN.
        .redirect(reqwest::redirect::Policy::limited(MAX_REDIRECTS))
        .connect_timeout(CONNECT_TIMEOUT)
        .build()
        .map_err(|e| AppError::Download(format!("HTTP client: {e}")))
}

/// A portal, proxy or error page instead of the file.
pub(super) fn is_html(response: &reqwest::Response) -> bool {
    response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.trim_start().to_ascii_lowercase().starts_with("text/html"))
}

pub(super) fn network_error(e: &reqwest::Error) -> Attempt {
    log::warn!("download error: {e:?}");
    if e.is_redirect() {
        return Attempt::Fatal(AppError::Download("too many redirects".into()));
    }
    if e.is_builder() {
        return Attempt::Fatal(AppError::Download("invalid model URL".into()));
    }
    let msg = if e.is_timeout() {
        NO_RESPONSE
    } else if e.is_connect() {
        "cannot connect to the server"
    } else {
        CONNECTION_LOST
    };
    Attempt::Retry(msg.into())
}

/// `Content-Range: bytes <start>-<end>/<total>`, both ends inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ContentRange {
    pub(super) start: u64,
    pub(super) end: u64,
    /// None for `*`.
    pub(super) total: Option<u64>,
}

pub(super) fn parse_content_range(value: &str) -> Option<ContentRange> {
    let rest = value.trim().strip_prefix("bytes")?.trim_start();
    let (span, total) = rest.split_once('/')?;
    let (start, end) = span.split_once('-')?;
    let (start, end) = (start.trim().parse().ok()?, end.trim().parse().ok()?);
    if end < start {
        return None;
    }
    let total = match total.trim() {
        "*" => None,
        t => Some(t.parse().ok()?),
    };
    Some(ContentRange { start, end, total })
}
