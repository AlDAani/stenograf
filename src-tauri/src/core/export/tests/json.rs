use super::{opts, sample, transcript};
use crate::core::export::{render, ExportOptions};
use crate::core::i18n::Locale;
use crate::core::types::{ExportFormat, Transcript};

#[test]
fn json_roundtrips_and_ignores_options() {
    let t = sample();
    let o = ExportOptions { timestamps_in_text: true, remove_fillers: true, locale: Locale::En };
    let bytes = render(&t, ExportFormat::Json, &o).expect("json");
    let text = String::from_utf8(bytes.clone()).expect("utf-8");
    assert!(text.contains("\"sourcePath\"") && text.contains("\"startMs\"") && text.contains('\n'));
    let back: Transcript = serde_json::from_slice(&bytes).expect("parse");
    assert_eq!(back, t);
}

#[test]
fn empty_transcript_renders_json() {
    assert!(render(&transcript(vec![]), ExportFormat::Json, &opts(true)).is_ok());
}
