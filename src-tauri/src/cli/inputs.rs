use std::cmp::Ordering;
use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

use stenograf_lib::core::audio;

/// A file and its folder relative to the folder the user named (empty for a
/// file named directly). With `--out`, results go to `<out>/<rel_dir>`, so
/// same-named files from different subfolders stay apart.
#[derive(Debug, Clone, PartialEq)]
pub struct InputFile {
    pub path: PathBuf,
    pub rel_dir: PathBuf,
}

#[derive(Debug, Clone, PartialEq)]
pub enum InputProblem {
    EmptyFolder(PathBuf),
    NotFound(PathBuf),
}

/// Digit runs compare by value ("2.mp4" < "10.mp4"); letters compare
/// case-insensitively, and exact case only breaks full ties.
pub fn natural_cmp(left: &str, right: &str) -> Ordering {
    let (mut a, mut b) = (left.chars().peekable(), right.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return left.cmp(right),
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let (da, db) = (take_digits(&mut a), take_digits(&mut b));
                let (ta, tb) = (da.trim_start_matches('0'), db.trim_start_matches('0'));
                let ord = ta
                    .len()
                    .cmp(&tb.len())
                    .then_with(|| ta.cmp(tb))
                    .then_with(|| da.len().cmp(&db.len()));
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            (Some(x), Some(y)) => {
                let ord = x.to_lowercase().cmp(y.to_lowercase());
                if ord != Ordering::Equal {
                    return ord;
                }
                a.next();
                b.next();
            }
        }
    }
}

fn take_digits(it: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
    let mut digits = String::new();
    while let Some(c) = it.peek().copied().filter(char::is_ascii_digit) {
        digits.push(c);
        it.next();
    }
    digits
}

fn path_cmp(a: &Path, b: &Path) -> Ordering {
    natural_cmp(&a.to_string_lossy(), &b.to_string_lossy())
}

/// Folders expand recursively to media files (macOS "._" files skipped);
/// files named directly are kept as given.
pub fn collect_inputs(inputs: &[PathBuf]) -> (Vec<InputFile>, Vec<InputProblem>) {
    let mut files = Vec::new();
    let mut problems = Vec::new();
    let mut seen = HashSet::new();
    for input in inputs {
        let input = std::path::absolute(input).unwrap_or_else(|_| input.clone());
        if input.is_dir() {
            let found = media_in(&input);
            if found.is_empty() {
                problems.push(InputProblem::EmptyFolder(input.clone()));
            }
            for f in found {
                if seen.insert(f.clone()) {
                    let rel_dir = relative_dir(&f, &input);
                    files.push(InputFile { path: f, rel_dir });
                }
            }
        } else if input.is_file() {
            if seen.insert(input.clone()) {
                files.push(InputFile { path: input, rel_dir: PathBuf::new() });
            }
        } else {
            problems.push(InputProblem::NotFound(input));
        }
    }
    (files, problems)
}

fn media_in(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = walkdir::WalkDir::new(dir)
        .follow_links(true)
        .into_iter()
        .filter_map(|entry| {
            entry.map_err(|err| log::warn!("skipped while walking a folder: {err}")).ok()
        })
        .filter(|e| e.file_type().is_file())
        .filter(|e| !e.file_name().to_string_lossy().starts_with("._"))
        .map(|e| e.into_path())
        .filter(|p| audio::is_media_file(p))
        .collect();
    found.sort_by(|a, b| path_cmp(a, b));
    found
}

/// Keeps only plain folder names, so the result can never leave `--out`.
pub fn relative_dir(file: &Path, root: &Path) -> PathBuf {
    file.parent()
        .and_then(|parent| parent.strip_prefix(root).ok())
        .map(|rel| {
            rel.components()
                .filter_map(|c| match c {
                    Component::Normal(name) => Some(name),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn output_dir(file: &InputFile, out: Option<&Path>) -> PathBuf {
    match (out, file.path.parent()) {
        (Some(out), _) => out.join(&file.rel_dir),
        (None, Some(parent)) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        (None, _) => PathBuf::from("."),
    }
}
