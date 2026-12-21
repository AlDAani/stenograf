//! Transcript export: pure renderers, one per format, and a writer that
//! never replaces a file this app did not write.

mod dates;
mod docx;
mod files;
mod header;
mod json;
mod manifest;
mod names;
mod paragraphs;
mod prepare;
mod speakers;
mod subtitles;
#[cfg(test)]
mod tests;
mod text;

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use parking_lot::Mutex;

use super::error::AppResult;
use super::i18n::Locale;
use super::types::{ExportFormat, Ms, Transcript};

use files::{choose_target, remove_stale_temps, write_atomic};
use manifest::{owner_key, sha256_hex, Manifest, ManifestEntry};
use names::safe_stem;
pub use speakers::speaker_label;

#[derive(Debug, Clone, Copy, Default)]
pub struct ExportOptions {
    /// TXT, MD and DOCX: each paragraph starts with its time.
    pub timestamps_in_text: bool,
    pub remove_fillers: bool,
    pub locale: Locale,
}

/// "05:07" under an hour, "1:05:07" from an hour on.
pub fn format_clock(ms: Ms) -> String {
    let total = ms / 1000;
    let (h, m, s) = (total / 3600, (total % 3600) / 60, total % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

pub fn render(t: &Transcript, format: ExportFormat, opts: &ExportOptions) -> AppResult<Vec<u8>> {
    match format {
        ExportFormat::Json => json::render(t),
        ExportFormat::Txt => Ok(text::render_txt(t, opts).into_bytes()),
        ExportFormat::Md => Ok(text::render_md(t, opts).into_bytes()),
        ExportFormat::Srt => Ok(subtitles::render_srt(t, opts).into_bytes()),
        ExportFormat::Vtt => Ok(subtitles::render_vtt(t, opts).into_bytes()),
        ExportFormat::Docx => docx::render(t, opts),
    }
}

/// Writes each format once into `dir` as `<stem>.<ext>` (`<stem>.transcript.json`
/// for JSON), atomically, and returns the written paths. An existing file is
/// replaced only when this app wrote it for the same source and it has not
/// changed since; otherwise the export goes to `<stem> (2).<ext>`, and so on.
pub fn write_exports(
    t: &Transcript,
    formats: &[ExportFormat],
    dir: &Path,
    opts: &ExportOptions,
) -> AppResult<Vec<PathBuf>> {
    // Two jobs exporting into one folder must not pick the same free name or
    // lose each other's manifest entries; an export takes milliseconds.
    let _guard = EXPORT_LOCK.lock();
    fs::create_dir_all(dir)?;
    remove_stale_temps(dir);
    let stem = safe_stem(t);
    let owner = owner_key(t);
    let mut manifest = Manifest::load(dir);
    let mut written = Vec::new();
    let mut seen = HashSet::new();
    let result = (|| -> AppResult<()> {
        for &format in formats {
            if !seen.insert(format) {
                continue;
            }
            let bytes = render(t, format, opts)?;
            let target = choose_target(dir, &stem, format, &owner, &bytes, &manifest)?;
            write_atomic(dir, &target, &bytes)?;
            if let Some(name) = target.file_name() {
                manifest.files.insert(
                    name.to_string_lossy().into_owned(),
                    ManifestEntry { source: owner.clone(), sha256: sha256_hex(&bytes) },
                );
            }
            written.push(target);
        }
        Ok(())
    })();
    // Saved even when a later format failed, so the files already written
    // are still recognized as ours next time.
    if !written.is_empty() {
        manifest.prune(dir, &stem);
        manifest.save(dir);
    }
    result.map(|()| written)
}

static EXPORT_LOCK: Mutex<()> = Mutex::new(());
