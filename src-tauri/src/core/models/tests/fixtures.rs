use std::sync::{Arc, Mutex};

use sha2::{Digest, Sha256};

use crate::core::types::{DownloadProgress, ModelInfo};

use super::super::ModelStore;

pub(super) type Events = Arc<Mutex<Vec<DownloadProgress>>>;

pub(super) fn body(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i * 31 % 251) as u8).collect()
}

pub(super) fn sha_hex(data: &[u8]) -> String {
    hex::encode(Sha256::digest(data))
}

pub(super) fn fake_info(url: String, data: &[u8]) -> ModelInfo {
    ModelInfo {
        id: "fake".into(),
        name: "Fake".into(),
        languages: vec![],
        file_name: "fake.gguf".into(),
        url,
        sha256: sha_hex(data),
        size_bytes: data.len() as u64,
        recommended: false,
    }
}

pub(super) fn store() -> (tempfile::TempDir, ModelStore) {
    let tmp = tempfile::tempdir().expect("tempdir");
    let store = ModelStore::new(tmp.path().join("models")).expect("store");
    (tmp, store)
}

pub(super) fn recorder() -> (Events, impl Fn(DownloadProgress) + Send + Sync) {
    let events: Events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    (events, move |p| sink.lock().expect("lock").push(p))
}
