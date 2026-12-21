use std::cmp::Ordering;
use std::iter::Peekable;
use std::path::{Component, Path, PathBuf};
use std::str::Chars;

/// Folders Windows keeps at the root of every drive; they also show up on a
/// Windows-formatted USB stick on macOS. The recycle bin holds deleted media
/// under names like "$R1A2B3C.mp4".
const SYSTEM_FOLDERS: [&str; 3] = ["$recycle.bin", "recycler", "system volume information"];

/// Folders are walked recursively for files `is_media` accepts, skipping
/// hidden entries; files named directly are kept as they are. The result is
/// absolute, naturally sorted and de-duplicated.
pub(super) fn expand_paths(paths: &[PathBuf], is_media: &dyn Fn(&Path) -> bool) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for input in paths {
        let input = std::path::absolute(input).unwrap_or_else(|_| input.clone());
        let meta = match std::fs::metadata(&input) {
            Ok(m) => m,
            Err(e) => {
                log::warn!("queue: skipping {}: {e}", input.display());
                continue;
            }
        };
        if meta.is_file() {
            out.push(input);
        } else if meta.is_dir() {
            walk_folder(&input, is_media, &mut out);
        }
    }
    out.sort_by(|a, b| natural_path_cmp(a, b));
    out.dedup();
    out
}

fn walk_folder(root: &Path, is_media: &dyn Fn(&Path) -> bool, out: &mut Vec<PathBuf>) {
    let walker = walkdir::WalkDir::new(root)
        .follow_links(true)
        .into_iter()
        .filter_entry(|e| e.depth() == 0 || !is_skipped_entry(e));
    for entry in walker {
        match entry {
            Ok(e) if e.file_type().is_file() && is_media(e.path()) => out.push(e.into_path()),
            Ok(_) => {}
            Err(e) => log::warn!("queue: cannot read part of {}: {e}", root.display()),
        }
    }
}

/// Dot names cover ".git" and the "._clip.mp4" resource forks macOS leaves on exFAT drives.
fn is_hidden_name(path: &Path) -> bool {
    let Some(name) = path.file_name() else {
        return false;
    };
    let name = name.to_string_lossy();
    name.starts_with('.') || SYSTEM_FOLDERS.contains(&name.to_lowercase().as_str())
}

fn is_skipped_entry(entry: &walkdir::DirEntry) -> bool {
    is_hidden_name(entry.path()) || has_hidden_attribute(entry)
}

#[cfg(windows)]
fn has_hidden_attribute(entry: &walkdir::DirEntry) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
    const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;
    entry
        .metadata()
        .map(|m| m.file_attributes() & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM) != 0)
        .unwrap_or(false)
}

#[cfg(not(windows))]
fn has_hidden_attribute(_entry: &walkdir::DirEntry) -> bool {
    false
}

/// The order Finder and Explorer use: case-insensitive, digit runs compared
/// as numbers of any length ("2" < "10", "file2" < "File10").
pub(super) fn natural_cmp(a: &str, b: &str) -> Ordering {
    let mut ai = a.chars().peekable();
    let mut bi = b.chars().peekable();
    loop {
        let ord = match (ai.peek().copied(), bi.peek().copied()) {
            (None, None) => break,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                compare_numbers(&take_digits(&mut ai), &take_digits(&mut bi))
            }
            (Some(x), Some(y)) => {
                ai.next();
                bi.next();
                x.to_lowercase().cmp(y.to_lowercase())
            }
        };
        if ord != Ordering::Equal {
            return ord;
        }
    }
    // Equal ignoring case: the exact text keeps the order stable.
    a.cmp(b)
}

/// Compared as text so no length overflows; "1" sorts before "01".
fn compare_numbers(a: &str, b: &str) -> Ordering {
    let ta = a.trim_start_matches('0');
    let tb = b.trim_start_matches('0');
    ta.len().cmp(&tb.len()).then_with(|| ta.cmp(tb)).then_with(|| a.len().cmp(&b.len()))
}

fn take_digits(it: &mut Peekable<Chars<'_>>) -> String {
    let mut out = String::new();
    while let Some(c) = it.peek().copied().filter(|c| c.is_ascii_digit()) {
        out.push(c);
        it.next();
    }
    out
}

pub(super) fn natural_path_cmp(a: &Path, b: &Path) -> Ordering {
    let mut ca = a.components();
    let mut cb = b.components();
    loop {
        match (ca.next(), cb.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) => {
                let ord = natural_cmp(&component_text(x), &component_text(y));
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

fn component_text(c: Component<'_>) -> String {
    c.as_os_str().to_string_lossy().into_owned()
}
