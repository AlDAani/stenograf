use super::paragraphs::ends_sentence;
use super::ExportOptions;
use crate::core::postprocess::{self, FillerContext};
use crate::core::types::{Segment, Transcript};

/// Control characters are dropped (invalid in XML, they break subtitle files)
/// and every run of whitespace, newlines included, becomes one space.
pub(super) fn one_line(text: &str) -> String {
    text.split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Segments as they go into a document: one line each, fillers removed when
/// asked, empty ones dropped.
///
/// A segment is a piece of continuous speech, so its start counts as a clause
/// start only for the first segment or after one that ended a sentence, and
/// its end counts as a clause end only for the last segment.
pub(super) fn prepare_segments(t: &Transcript, opts: &ExportOptions) -> Vec<Segment> {
    let lines: Vec<String> = t.segments.iter().map(|s| one_line(&s.text)).collect();
    let last_spoken = lines.iter().rposition(|l| !l.is_empty());
    let mut out = Vec::with_capacity(lines.len());
    let mut starts_clause = true;
    for (idx, (s, line)) in t.segments.iter().zip(lines).enumerate() {
        if line.is_empty() {
            continue;
        }
        let text = if opts.remove_fillers {
            let ctx = FillerContext { starts_clause, ends_clause: Some(idx) == last_spoken };
            one_line(&postprocess::remove_fillers_in(&line, ctx))
        } else {
            line.clone()
        };
        starts_clause = ends_sentence(&line);
        if !text.is_empty() {
            out.push(Segment {
                speaker: s.speaker.clone(),
                start_ms: s.start_ms,
                end_ms: s.end_ms,
                text,
            });
        }
    }
    out
}
