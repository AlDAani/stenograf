mod caches;
mod listing;
mod search;
mod storage;

use std::fs;
use std::path::Path;

use super::Library;
use crate::core::types::{Ms, Segment, Transcript};

fn seg(start_ms: Ms, text: &str) -> Segment {
    Segment { start_ms, end_ms: start_ms + 1000, text: text.into(), speaker: None }
}

fn transcript(id: &str, title: &str, created_at: u64, texts: &[&str]) -> Transcript {
    Transcript {
        id: id.into(),
        source_path: format!("/media/{title}"),
        title: title.into(),
        duration_ms: 60_000,
        model_id: "gigaam-v4".into(),
        language: "ru".into(),
        created_at,
        processing_seconds: 1.5,
        segments: texts.iter().enumerate().map(|(i, t)| seg(i as u64 * 1000, t)).collect(),
        edited: false,
        source_size: 100,
        source_mtime: 200,
    }
}

fn lib() -> (tempfile::TempDir, Library) {
    let tmp = tempfile::tempdir().unwrap();
    let lib = Library::new(tmp.path().join("transcripts")).unwrap();
    (tmp, lib)
}

fn file_names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> =
        fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    v.sort();
    v
}

fn hit_ids(hits: &[crate::core::types::SearchHit]) -> Vec<(&str, usize)> {
    hits.iter().map(|h| (h.transcript_id.as_str(), h.segment_index)).collect()
}
