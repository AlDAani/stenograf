//! SRT and VTT: UTF-8 without BOM, at most two lines of 42 characters and
//! 7 s per cue (common broadcast limits).

mod cues;
mod wrap;

use super::prepare::prepare_segments;
use super::speakers::labeled_segments;
use super::ExportOptions;
use crate::core::types::{Ms, Transcript};

use cues::build_cues;
#[cfg(test)]
pub(super) use wrap::wrap;

pub(super) const CUE_LINE_CHARS: usize = 42;
pub(super) const CUE_MAX_CHARS: usize = CUE_LINE_CHARS * 2;
pub(super) const CUE_MAX_MS: Ms = 7_000;
/// Duration given to a segment whose end is not after its start.
const CUE_FALLBACK_MS: Ms = 1_000;

#[derive(Debug, Clone, PartialEq)]
struct Cue {
    start_ms: Ms,
    end_ms: Ms,
    lines: Vec<String>,
}

pub(super) fn render_srt(t: &Transcript, opts: &ExportOptions) -> String {
    let mut out = String::new();
    for (i, c) in
        build_cues(&labeled_segments(prepare_segments(t, opts), opts.locale)).iter().enumerate()
    {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(&format!(
            "{}\n{} --> {}\n",
            i + 1,
            format_cue_time(c.start_ms, ','),
            format_cue_time(c.end_ms, ',')
        ));
        for line in &c.lines {
            // "-->" inside the text would read as a timing line.
            out.push_str(&line.replace("-->", "→"));
            out.push('\n');
        }
    }
    out
}

pub(super) fn render_vtt(t: &Transcript, opts: &ExportOptions) -> String {
    let mut out = String::from("WEBVTT\n");
    for c in build_cues(&labeled_segments(prepare_segments(t, opts), opts.locale)) {
        out.push_str(&format!(
            "\n{} --> {}\n",
            format_cue_time(c.start_ms, '.'),
            format_cue_time(c.end_ms, '.')
        ));
        for line in &c.lines {
            out.push_str(&vtt_escape(line));
            out.push('\n');
        }
    }
    out
}

/// "HH:MM:SS,mmm" for SRT (`sep = ','`), "HH:MM:SS.mmm" for VTT (`sep = '.'`).
pub(super) fn format_cue_time(ms: Ms, sep: char) -> String {
    let (h, m, s, milli) = (ms / 3_600_000, (ms / 60_000) % 60, (ms / 1000) % 60, ms % 1000);
    format!("{h:02}:{m:02}:{s:02}{sep}{milli:03}")
}

fn vtt_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
