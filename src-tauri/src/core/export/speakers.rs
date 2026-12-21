use crate::core::i18n::Locale;
use crate::core::types::Segment;

/// "me" -> "Me", "them" -> "Other side", "them:2" -> "Speaker 2"; an unknown
/// tag is shown as is.
pub fn speaker_label(speaker: &str, locale: Locale) -> String {
    let m = &locale.messages().export;
    match speaker {
        "me" => m.speaker_me.to_string(),
        "them" => m.speaker_them.to_string(),
        other => match other.strip_prefix("them:").and_then(|n| n.parse::<u32>().ok()) {
            Some(n) => (m.speaker_n)(n),
            None => other.to_string(),
        },
    }
}

/// The label goes into the text before cueing, so line limits account for it;
/// a long segment's later cues carry no label.
pub(super) fn labeled_segments(segments: Vec<Segment>, locale: Locale) -> Vec<Segment> {
    segments
        .into_iter()
        .map(|s| match &s.speaker {
            Some(speaker) => {
                Segment { text: format!("{}: {}", speaker_label(speaker, locale), s.text), ..s }
            }
            None => s,
        })
        .collect()
}
