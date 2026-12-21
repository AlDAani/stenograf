use crate::core::types::{Ms, Segment};

// Recognisers emit a short segment at every breath, so a pause alone must not
// start a paragraph, or live speech turns into one-word paragraphs. A new
// paragraph starts after a PAUSE once the paragraph holds MIN of speech and
// its last sentence is finished, after a SILENCE regardless, at the first
// finished sentence after SPAN, and is forced after MAX.
const PARAGRAPH_PAUSE_MS: Ms = 2_000;
const PARAGRAPH_MIN_MS: Ms = 20_000;
const PARAGRAPH_SILENCE_MS: Ms = 8_000;
const PARAGRAPH_SPAN_MS: Ms = 45_000;
const PARAGRAPH_MAX_MS: Ms = 90_000;

pub(super) struct Paragraph {
    pub start_ms: Ms,
    pub text: String,
    pub speaker: Option<String>,
}

/// "…важно." or "…так?»" ends a sentence.
pub(super) fn ends_sentence(text: &str) -> bool {
    text.trim_end_matches(|c: char| c.is_whitespace() || matches!(c, '»' | '"' | '”' | ')' | ']'))
        .ends_with(['.', '!', '?', '…'])
}

pub(super) fn paragraphs(segments: &[Segment]) -> Vec<Paragraph> {
    let mut out: Vec<Paragraph> = Vec::new();
    let mut last_end: Ms = 0;
    for s in segments {
        let continues = out.last().is_some_and(|p| {
            if p.speaker != s.speaker {
                return false;
            }
            let pause = s.start_ms.saturating_sub(last_end);
            let span = s.start_ms.saturating_sub(p.start_ms);
            let finished = ends_sentence(&p.text);
            let breaks = pause >= PARAGRAPH_SILENCE_MS
                || (pause >= PARAGRAPH_PAUSE_MS && span >= PARAGRAPH_MIN_MS && finished)
                || (span >= PARAGRAPH_SPAN_MS && finished)
                || span >= PARAGRAPH_MAX_MS;
            !breaks
        });
        match out.last_mut() {
            Some(p) if continues => {
                p.text.push(' ');
                p.text.push_str(&s.text);
            }
            _ => out.push(Paragraph {
                start_ms: s.start_ms,
                text: s.text.clone(),
                speaker: s.speaker.clone(),
            }),
        }
        last_end = last_end.max(s.end_ms);
    }
    out
}
