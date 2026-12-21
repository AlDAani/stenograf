use crate::core::types::{Transcript, TranscriptSummary};

pub(super) const PREVIEW_CHARS: usize = 200;

pub(super) fn summarize(t: &Transcript, id: &str) -> TranscriptSummary {
    TranscriptSummary {
        id: id.to_string(),
        source_path: t.source_path.clone(),
        title: t.title.clone(),
        duration_ms: t.duration_ms,
        model_id: t.model_id.clone(),
        language: t.language.clone(),
        created_at: t.created_at,
        word_count: t.segments.iter().map(|s| s.text.split_whitespace().count()).sum(),
        preview: preview(t.segments.iter().map(|s| s.text.as_str())),
    }
}

/// Words joined by single spaces, cut at a word boundary with "…".
pub(super) fn preview<'a>(texts: impl Iterator<Item = &'a str>) -> String {
    let mut out = String::new();
    let mut chars = 0usize;
    let mut cut = false;
    'outer: for text in texts {
        for word in text.split_whitespace() {
            let len = word.chars().count();
            let sep = usize::from(chars > 0);
            if chars + sep + len > PREVIEW_CHARS {
                if chars == 0 {
                    out.extend(word.chars().take(PREVIEW_CHARS));
                }
                cut = true;
                break 'outer;
            }
            if sep == 1 {
                out.push(' ');
            }
            out.push_str(word);
            chars += sep + len;
        }
    }
    if cut {
        out.push('…');
    }
    out
}
