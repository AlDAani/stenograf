//! `export::write_exports` replaces any file it thinks it wrote earlier, and
//! cannot tell one transcript's DOCX from another's (TXT/MD only by the title
//! line). Within one run that would let `урок.flac` replace the results of
//! `урок.wav`, so every export of a run goes through `export_into`.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use stenograf_lib::core::error::{AppError, AppResult};
use stenograf_lib::core::export::{self, ExportOptions};
use stenograf_lib::core::types::{ExportFormat, Transcript};

/// Paths this run has written or reserved, compared case-insensitively
/// (macOS and Windows file systems usually are).
#[derive(Default)]
pub struct Claimed(HashSet<String>);

impl Claimed {
    fn key(path: &Path) -> String {
        path.to_string_lossy().to_lowercase()
    }

    fn contains(&self, path: &Path) -> bool {
        self.0.contains(&Self::key(path))
    }

    fn insert(&mut self, path: &Path) {
        self.0.insert(Self::key(path));
    }
}

pub struct Exported {
    pub paths: Vec<PathBuf>,
    /// The usual names belonged to another file of this run.
    pub renamed: bool,
}

fn export_suffix(format: ExportFormat) -> &'static str {
    match format {
        ExportFormat::Json => "transcript.json",
        other => other.extension(),
    }
}

/// The names `write_exports` may pick: `<stem>.<suffix>`, then
/// `<stem> (2).<suffix>` ... `<stem> (99).<suffix>`.
fn candidate_names<'a>(stem: &'a str, suffix: &'a str) -> impl Iterator<Item = String> + 'a {
    std::iter::once(format!("{stem}.{suffix}"))
        .chain((2..=99).map(move |n| format!("{stem} ({n}).{suffix}")))
}

struct Staging(PathBuf);

impl Staging {
    fn new(parent: &Path) -> AppResult<Self> {
        let dir = parent.join(format!(".stenograf-cli-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir(&dir)?;
        Ok(Self(dir))
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_dir_all(&self.0) {
            log::warn!("cannot remove staging folder {}: {e}", self.0.display());
        }
    }
}

fn is_free(path: &Path) -> bool {
    matches!(std::fs::symlink_metadata(path), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
}

/// Writes into an empty staging folder first to learn the exact names
/// `write_exports` picks. If none of the names it could choose in `dir` is
/// claimed, the normal `write_exports` runs there (keeping its handling of the
/// user's files and of earlier runs); otherwise the staged files move to the
/// first `<stem> (N).<ext>` that is free on disk and unclaimed.
pub fn export_into(
    t: &Transcript,
    formats: &[ExportFormat],
    dir: &Path,
    opts: &ExportOptions,
    claimed: &mut Claimed,
) -> AppResult<Exported> {
    std::fs::create_dir_all(dir)?;
    let staging = Staging::new(dir)?;
    let staged = export::write_exports(t, formats, &staging.0, opts)?;

    let mut parts = Vec::with_capacity(staged.len());
    for (path, &format) in staged.iter().zip(formats) {
        let suffix = export_suffix(format);
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let stem = name
            .strip_suffix(&format!(".{suffix}"))
            .ok_or_else(|| AppError::Export(format!("unexpected export name: {name}")))?
            .to_string();
        parts.push((suffix, stem));
    }

    let collides = parts.iter().any(|(suffix, stem)| {
        candidate_names(stem, suffix).any(|name| claimed.contains(&dir.join(name)))
    });

    let paths = if collides {
        let mut paths = Vec::with_capacity(parts.len());
        for ((suffix, stem), from) in parts.iter().zip(&staged) {
            let target = candidate_names(stem, suffix)
                .skip(1)
                .map(|name| dir.join(name))
                .find(|p| !claimed.contains(p) && is_free(p))
                .ok_or_else(|| {
                    AppError::Export(format!(
                        "no free name for {stem}.{suffix} in {}",
                        dir.display()
                    ))
                })?;
            std::fs::rename(from, &target)?;
            claimed.insert(&target);
            paths.push(target);
        }
        paths
    } else {
        let written = export::write_exports(t, formats, dir, opts)?;
        // Unreachable after the check above; a change in `write_exports`
        // naming must surface as an error, not a silent overwrite.
        if let Some(p) = written.iter().find(|p| claimed.contains(p)) {
            return Err(AppError::Export(format!("already written in this run: {}", p.display())));
        }
        for p in &written {
            claimed.insert(p);
        }
        written
    };
    // Reserve the usual names too, so a later file with the same stem never
    // takes them over.
    for (suffix, stem) in &parts {
        claimed.insert(&dir.join(format!("{stem}.{suffix}")));
    }
    Ok(Exported { paths, renamed: collides })
}
