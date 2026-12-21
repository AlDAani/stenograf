use super::header::{metadata_line, title_line};
use super::paragraphs::paragraphs;
use super::prepare::prepare_segments;
use super::speakers::speaker_label;
use super::{format_clock, ExportOptions};
use crate::core::types::Transcript;

pub(super) fn render_txt(t: &Transcript, opts: &ExportOptions) -> String {
    let mut out = title_line(t, opts.locale);
    out.push('\n');
    for p in paragraphs(&prepare_segments(t, opts)) {
        out.push('\n');
        if opts.timestamps_in_text {
            out.push_str(&format!("[{}] ", format_clock(p.start_ms)));
        }
        if let Some(speaker) = &p.speaker {
            out.push_str(&format!("{}: ", speaker_label(speaker, opts.locale)));
        }
        out.push_str(&p.text);
        out.push('\n');
    }
    out
}

pub(super) fn render_md(t: &Transcript, opts: &ExportOptions) -> String {
    let mut out = format!(
        "# {}\n\n{}\n",
        md_escape_inline(&title_line(t, opts.locale)),
        md_escape_block_start(&md_escape_inline(&metadata_line(t, opts.locale)))
    );
    for p in paragraphs(&prepare_segments(t, opts)) {
        out.push('\n');
        let mut text = md_escape_inline(&p.text);
        if let Some(speaker) = &p.speaker {
            text =
                format!("**{}:** {text}", md_escape_inline(&speaker_label(speaker, opts.locale)));
        }
        if opts.timestamps_in_text {
            out.push_str(&format!("**[{}]** {text}", format_clock(p.start_ms)));
        } else {
            out.push_str(&md_escape_block_start(&text));
        }
        out.push('\n');
    }
    out
}

/// Escapes what starts inline Markdown ("__init__", "*args", code spans,
/// links, "<div>") so a viewer shows the words as spoken. In CommonMark a
/// backslash before ASCII punctuation always renders as the character itself.
fn md_escape_inline(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Escapes what would turn a paragraph into a heading, quote, list, rule or
/// fence. Expects text that already went through [`md_escape_inline`].
fn md_escape_block_start(text: &str) -> String {
    if text.starts_with(['#', '-', '+', '=', '|', '~']) {
        return format!("\\{text}");
    }
    // An ordered list marker is 1-9 digits, '.' or ')', then a space or the
    // line end: "1. пункт" is one, "3.5 миллиона" is not.
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    let rest = &text[digits..];
    if (1..=9).contains(&digits)
        && rest.starts_with(['.', ')'])
        && (rest.len() == 1 || rest[1..].starts_with(' '))
    {
        return format!("{}\\{rest}", &text[..digits]);
    }
    text.to_string()
}
