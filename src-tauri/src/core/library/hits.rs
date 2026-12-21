use super::index::Entry;
use super::store::read_transcript;
use super::Library;
use crate::core::types::SearchHit;

impl Library {
    /// Hits carry the original segment text, read from disk only for the
    /// transcripts that matched.
    pub(super) fn push_hits(&self, entry: &Entry, indices: &[usize], hits: &mut Vec<SearchHit>) {
        let id = &entry.summary.id;
        let transcript = match read_transcript(&self.path_of(id), id) {
            Ok(t) => t,
            Err(e) => {
                log::warn!("library: transcript {id} vanished during search: {e}");
                return;
            }
        };
        for &i in indices {
            let hit = match transcript.segments.get(i) {
                Some(seg) => SearchHit {
                    transcript_id: id.clone(),
                    title: transcript.title.clone(),
                    segment_index: i,
                    start_ms: seg.start_ms,
                    text: seg.text.clone(),
                },
                None if i == 0 && transcript.segments.is_empty() => SearchHit {
                    transcript_id: id.clone(),
                    title: transcript.title.clone(),
                    segment_index: 0,
                    start_ms: 0,
                    text: String::new(),
                },
                // Changed since it was indexed; the next search re-indexes it.
                None => continue,
            };
            hits.push(hit);
        }
    }
}
