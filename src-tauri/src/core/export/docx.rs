use docx_rs::{Docx, LineSpacing, Paragraph, Run, RunFonts, Style, StyleType};

use super::dates::format_iso;
use super::header::{metadata_line, title_line};
use super::paragraphs::paragraphs;
use super::prepare::prepare_segments;
use super::speakers::speaker_label;
use super::{format_clock, ExportOptions};
use crate::core::error::{AppError, AppResult};
use crate::core::types::Transcript;

/// Custom document property that marks a DOCX written by this app.
pub(super) const DOCX_MARK_KEY: &str = "Generator";
pub(super) const DOCX_MARK_VALUE: &str = "Stenograf";

const GREY: &str = "7F7F7F";
const FONT: &str = "Calibri";
/// Sizes are in half-points.
const BODY_SIZE: usize = 22;
const HEADING_SIZE: usize = 32;
const META_SIZE: usize = 20;

pub(super) fn render(t: &Transcript, opts: &ExportOptions) -> AppResult<Vec<u8>> {
    let fonts = RunFonts::new().ascii(FONT).hi_ansi(FONT).cs(FONT).east_asia(FONT);
    let mut doc = Docx::new()
        .default_fonts(fonts)
        .default_size(BODY_SIZE)
        .add_style(
            Style::new("Heading1", StyleType::Paragraph)
                .name("heading 1")
                .bold()
                .size(HEADING_SIZE)
                .line_spacing(LineSpacing::new().after(120)),
        )
        .custom_property(DOCX_MARK_KEY, DOCX_MARK_VALUE)
        .add_paragraph(
            Paragraph::new()
                .style("Heading1")
                .add_run(Run::new().add_text(title_line(t, opts.locale))),
        )
        .add_paragraph(Paragraph::new().line_spacing(LineSpacing::new().after(240)).add_run(
            Run::new().add_text(metadata_line(t, opts.locale)).color(GREY).size(META_SIZE),
        ));
    if t.created_at > 0 {
        let iso = format_iso(t.created_at);
        doc = doc.created_at(&iso).updated_at(&iso);
    }
    for p in paragraphs(&prepare_segments(t, opts)) {
        let mut para = Paragraph::new().line_spacing(LineSpacing::new().after(160));
        if opts.timestamps_in_text {
            para = para.add_run(
                Run::new().add_text(format!("[{}] ", format_clock(p.start_ms))).color(GREY),
            );
        }
        if let Some(speaker) = &p.speaker {
            let label = format!("{}: ", speaker_label(speaker, opts.locale));
            para = para.add_run(Run::new().add_text(label).bold());
        }
        doc = doc.add_paragraph(para.add_run(Run::new().add_text(p.text)));
    }
    let mut buf = std::io::Cursor::new(Vec::new());
    doc.build().pack(&mut buf).map_err(|e| AppError::Export(format!("docx: {e}")))?;
    Ok(buf.into_inner())
}
