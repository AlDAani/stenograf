use super::{opts, opts_en, sample, seg, transcript};
use crate::core::export::docx::{DOCX_MARK_KEY, DOCX_MARK_VALUE};
use crate::core::export::render;
use crate::core::types::ExportFormat;

/// Entry names of a zip archive via its end-of-central-directory record.
fn zip_entry_names(bytes: &[u8]) -> Vec<String> {
    let u16_at = |i: usize| u16::from_le_bytes([bytes[i], bytes[i + 1]]) as usize;
    let u32_at = |i: usize| {
        u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]) as usize
    };
    let eocd = (0..=bytes.len() - 22)
        .rev()
        .find(|&i| bytes[i..i + 4] == [0x50, 0x4b, 0x05, 0x06])
        .expect("end of central directory");
    let count = u16_at(eocd + 10);
    let mut p = u32_at(eocd + 16);
    let mut names = Vec::new();
    for _ in 0..count {
        assert_eq!(bytes[p..p + 4], [0x50, 0x4b, 0x01, 0x02], "central directory entry");
        let (name_len, extra_len, comment_len) = (u16_at(p + 28), u16_at(p + 30), u16_at(p + 32));
        names.push(String::from_utf8_lossy(&bytes[p + 46..p + 46 + name_len]).into_owned());
        p += 46 + name_len + extra_len + comment_len;
    }
    names
}

fn paragraph_texts(bytes: &[u8]) -> Vec<String> {
    let doc = docx_rs::read_docx(bytes).expect("docx parses");
    doc.document
        .children
        .iter()
        .filter_map(|c| match c {
            docx_rs::DocumentChild::Paragraph(p) => Some(p.raw_text()),
            _ => None,
        })
        .collect()
}

#[test]
fn docx_is_a_valid_package() {
    let bytes = render(&sample(), ExportFormat::Docx, &opts(true)).expect("docx");
    assert_eq!(&bytes[..4], b"PK\x03\x04");
    let names = zip_entry_names(&bytes);
    for required in ["[Content_Types].xml", "_rels/.rels", "word/document.xml", "word/styles.xml"] {
        assert!(names.iter().any(|n| n == required), "{required} missing in {names:?}");
    }
    let texts = paragraph_texts(&bytes);
    assert_eq!(texts[0], "Лекция 3: React & <JSX>.mp4");
    assert_eq!(texts[1], "Длительность: 1:02:08 · Модель: gigaam-v4 · Дата: 21.12.2025");
    assert!(texts[2].starts_with("[00:00] Ну вот, смотрите"));
    assert_eq!(texts.last().map(String::as_str), Some("[1:02:05] Финал: final words < > & -->"));
    let doc = docx_rs::read_docx(&bytes).expect("docx parses");
    assert_eq!(
        doc.doc_props.custom.properties.get(DOCX_MARK_KEY).map(String::as_str),
        Some(DOCX_MARK_VALUE)
    );
}

#[test]
fn docx_header_follows_the_locale() {
    let bytes = render(&sample(), ExportFormat::Docx, &opts_en(false)).expect("docx");
    assert_eq!(
        paragraph_texts(&bytes)[1],
        "Duration: 1:02:08 · Model: gigaam-v4 · Date: 21 Dec 2025"
    );
}

#[test]
fn docx_without_timestamps_drops_control_chars() {
    let t = transcript(vec![seg(0, 1_000, "текст\u{0007} с\tтабом")]);
    let bytes = render(&t, ExportFormat::Docx, &opts(false)).expect("docx");
    assert_eq!(paragraph_texts(&bytes).last().map(String::as_str), Some("текст с табом"));
}

#[test]
fn empty_docx_has_only_the_header() {
    let docx = render(&transcript(vec![]), ExportFormat::Docx, &opts(true)).expect("docx");
    assert_eq!(paragraph_texts(&docx).len(), 2);
}
