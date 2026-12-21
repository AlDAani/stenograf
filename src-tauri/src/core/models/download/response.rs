use std::path::Path;

use reqwest::header::CONTENT_RANGE;
use reqwest::{Response, StatusCode};

use crate::core::error::AppError;
use crate::core::types::ModelInfo;

use super::super::fs::remove_if_exists;
use super::attempt::Attempt;
use super::hash::HashState;
use super::http::{is_html, parse_content_range, ContentRange};

const WRONG_SIZE: &str = "server sent a file of a different size";

/// True when the body continues the part file, false when it replaces it.
pub(super) fn check_response(
    response: &Response,
    info: &ModelInfo,
    existing: u64,
    part_path: &Path,
    hash: &mut Option<HashState>,
) -> Result<bool, Attempt> {
    let status = response.status();
    if status.is_success() && is_html(response) {
        // Keeping a captive portal page would put it in front of the real bytes.
        log::warn!("model {}: server answered with an HTML page", info.id);
        return Err(Attempt::Retry("received a web page instead of the model".into()));
    }
    match status {
        StatusCode::PARTIAL_CONTENT => {
            check_partial(response, info, existing, part_path, hash)?;
            Ok(true)
        }
        StatusCode::OK => {
            check_full(response, info, existing)?;
            Ok(false)
        }
        StatusCode::RANGE_NOT_SATISFIABLE => {
            restart(part_path, hash)?;
            Err(Attempt::Retry("server rejected the resume".into()))
        }
        s if s.is_server_error()
            || s == StatusCode::TOO_MANY_REQUESTS
            || s == StatusCode::REQUEST_TIMEOUT =>
        {
            Err(Attempt::Retry(format!("HTTP {}", s.as_u16())))
        }
        s => Err(Attempt::Fatal(AppError::Download(format!("HTTP {}", s.as_u16())))),
    }
}

fn check_partial(
    response: &Response,
    info: &ModelInfo,
    existing: u64,
    part_path: &Path,
    hash: &mut Option<HashState>,
) -> Result<(), Attempt> {
    let range = response
        .headers()
        .get(CONTENT_RANGE)
        .and_then(|v| v.to_str().ok())
        .and_then(parse_content_range);
    if let Some(ContentRange { total: Some(total), .. }) = range {
        if total != info.size_bytes {
            // Another file or a broken proxy: the part stays for a later try.
            log::warn!("model {}: server size {total} != {}", info.id, info.size_bytes);
            return Err(Attempt::Retry(WRONG_SIZE.into()));
        }
    }
    match range {
        Some(r) if r.start == existing && r.end < info.size_bytes => Ok(()),
        _ => {
            restart(part_path, hash)?;
            Err(Attempt::Retry("server sent the wrong part of the file".into()))
        }
    }
}

fn check_full(response: &Response, info: &ModelInfo, existing: u64) -> Result<(), Attempt> {
    if let Some(len) = response.content_length() {
        if len != info.size_bytes {
            log::warn!("model {}: Content-Length {len} != {}", info.id, info.size_bytes);
            return Err(Attempt::Retry(WRONG_SIZE.into()));
        }
    }
    if existing > 0 {
        log::info!("model {}: server ignored Range, starting over", info.id);
    }
    Ok(())
}

fn restart(part_path: &Path, hash: &mut Option<HashState>) -> std::io::Result<()> {
    remove_if_exists(part_path)?;
    *hash = Some(HashState::empty());
    Ok(())
}
