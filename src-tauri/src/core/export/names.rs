use std::path::Path;

use crate::core::types::{ExportFormat, Transcript};

/// Windows device names that cannot be file names, with any extension.
const RESERVED_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9", "COM¹", "COM²",
    "COM³", "LPT¹", "LPT²", "LPT³", "CONIN$", "CONOUT$",
];

/// Leaves room for " (99).transcript.json" within the common 255-byte name
/// limit (a Cyrillic letter takes 2 bytes).
pub(super) const MAX_STEM_BYTES: usize = 200;

const FALLBACK_STEM: &str = "transcript";

pub(super) fn file_suffix(format: ExportFormat) -> &'static str {
    match format {
        ExportFormat::Json => "transcript.json",
        other => other.extension(),
    }
}

pub(super) fn safe_stem(t: &Transcript) -> String {
    let stem_of = |p: &str| {
        Path::new(p).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
    };
    let from_source = stem_of(&t.source_path);
    let raw = if from_source.trim().is_empty() { stem_of(&t.title) } else { from_source };
    sanitize_stem(&raw)
}

/// A stem safe on macOS and Windows: separators, the characters Windows
/// forbids and control characters are stripped, leading dots ("..", hidden
/// files) and trailing dots and spaces are trimmed, device names get a
/// leading "_", and the length is capped.
pub(super) fn sanitize_stem(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| {
            !c.is_control() && !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
        })
        .collect();
    let mut s = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    s = s.trim_start_matches(['.', ' ']).to_string();
    if s.len() > MAX_STEM_BYTES {
        let mut cut = MAX_STEM_BYTES;
        while !s.is_char_boundary(cut) {
            cut -= 1;
        }
        s.truncate(cut);
    }
    let s = s.trim_end_matches(['.', ' ']).to_string();
    if s.is_empty() {
        return FALLBACK_STEM.to_string();
    }
    let base = s.split('.').next().unwrap_or_default().trim_end().to_ascii_uppercase();
    if RESERVED_NAMES.contains(&base.as_str()) {
        return format!("_{s}");
    }
    s
}
