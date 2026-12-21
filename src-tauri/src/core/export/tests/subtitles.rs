use super::{lesson, opts, render_str, sample, seg, transcript, without_fillers};
use crate::core::export::prepare::one_line;
use crate::core::export::subtitles::{
    format_cue_time, wrap, CUE_LINE_CHARS, CUE_MAX_CHARS, CUE_MAX_MS,
};
use crate::core::types::{ExportFormat, Ms};

type ParsedCue = (Ms, Ms, Vec<String>);

fn parse_time(s: &str, sep: char) -> Ms {
    let (hms, milli) = s.split_once(sep).expect("millis separator");
    assert_eq!(milli.len(), 3, "millis in {s}");
    let parts: Vec<&str> = hms.split(':').collect();
    assert_eq!(parts.len(), 3, "{s}");
    assert!(parts.iter().all(|p| p.len() >= 2 && p.bytes().all(|b| b.is_ascii_digit())), "{s}");
    let n = |x: &str| x.parse::<u64>().expect("number");
    assert!(n(parts[1]) < 60 && n(parts[2]) < 60, "{s}");
    ((n(parts[0]) * 60 + n(parts[1])) * 60 + n(parts[2])) * 1000 + n(milli)
}

fn parse_cues(body: &str, sep: char, numbered: bool) -> Vec<ParsedCue> {
    let mut out = Vec::new();
    for (i, block) in body.split("\n\n").filter(|b| !b.trim().is_empty()).enumerate() {
        let mut lines = block.lines();
        if numbered {
            assert_eq!(lines.next(), Some((i + 1).to_string().as_str()), "cue number");
        }
        let timing = lines.next().expect("timing line");
        let (a, b) = timing.split_once(" --> ").expect("arrow");
        let text: Vec<String> = lines.map(str::to_string).collect();
        out.push((parse_time(a, sep), parse_time(b, sep), text));
    }
    out
}

fn srt_cues(t: &crate::core::types::Transcript) -> Vec<ParsedCue> {
    parse_cues(&render_str(t, ExportFormat::Srt, &opts(false)), ',', true)
}

fn assert_valid_cues(cues: &[ParsedCue]) {
    let mut prev_end = 0;
    for (start, end, lines) in cues {
        assert!(start < end, "positive duration: {start}..{end}");
        assert!(*start >= prev_end, "no overlap: {start} < {prev_end}");
        assert!(!lines.is_empty() && lines.len() <= 2, "1-2 lines: {lines:?}");
        for l in lines {
            assert!(l.chars().count() <= CUE_LINE_CHARS, "line too long: {l:?}");
            assert!(!l.is_empty());
        }
        prev_end = *end;
    }
}

#[test]
fn cue_time_formats() {
    assert_eq!(format_cue_time(0, ','), "00:00:00,000");
    assert_eq!(format_cue_time(3_725_042, ','), "01:02:05,042");
    assert_eq!(format_cue_time(3_725_042, '.'), "01:02:05.042");
    assert_eq!(format_cue_time(100 * 3_600_000, '.'), "100:00:00.000");
}

#[test]
fn srt_is_valid_and_wrapped() {
    let out = render_str(&sample(), ExportFormat::Srt, &opts(false));
    assert!(!out.starts_with('\u{feff}'));
    assert!(out.starts_with("1\n00:00:00,000 --> 00:00:02,400\n"));
    let cues = parse_cues(&out, ',', true);
    assert_valid_cues(&cues);
    let long: Vec<_> = cues.iter().filter(|c| c.0 >= 7_500 && c.1 <= 19_000).collect();
    assert_eq!(long.len(), 2);
    assert_eq!(long[0].0, 7_500);
    assert_eq!(long[1].1, 19_000);
    for c in &long {
        assert!(c.1 - c.0 <= CUE_MAX_MS);
    }
    assert!(cues.iter().any(|c| c.2 == vec!["Первая строка вторая строка".to_string()]));
    let last = cues.last().expect("cue");
    assert_eq!((last.0, last.1), (3_725_000, 3_728_500));
    assert!(out.contains("\n01:02:05,000 --> 01:02:08,500\nФинал: final words < > & →\n"));
    assert_eq!(out.matches(" --> ").count(), cues.len());
}

#[test]
fn vtt_header_times_and_escaping() {
    let out = render_str(&sample(), ExportFormat::Vtt, &opts(false));
    let body = out.strip_prefix("WEBVTT\n").expect("header").trim_start_matches('\n');
    let cues = parse_cues(body, '.', false);
    assert_valid_cues(&cues);
    assert_eq!(cues.len(), srt_cues(&sample()).len());
    assert!(out
        .contains("\n01:02:05.000 --> 01:02:08.500\nФинал: final words &lt; &gt; &amp; --&gt;\n"));
}

#[test]
fn two_minute_segment_is_split_into_short_cues() {
    let sentence =
        "Градиентный спуск обновляет веса модели, gradient descent updates the weights step by step. ";
    let text = sentence.repeat(16);
    let cues = srt_cues(&transcript(vec![seg(10_000, 130_000, &text)]));
    assert_valid_cues(&cues);
    assert!(cues.len() >= 18, "{} cues", cues.len());
    assert_eq!(cues.first().map(|c| c.0), Some(10_000));
    assert_eq!(cues.last().map(|c| c.1), Some(130_000));
    for (start, end, lines) in &cues {
        assert!(end - start <= CUE_MAX_MS, "cue {start}..{end} too long");
        assert!(lines.join(" ").chars().count() <= CUE_MAX_CHARS);
    }
    let joined: Vec<String> = cues.iter().map(|c| c.2.join(" ")).collect();
    assert_eq!(joined.join(" "), one_line(&text));
}

#[test]
fn slow_speech_is_split_by_time_too() {
    let t =
        transcript(vec![seg(0, 30_000, "раз два три четыре пять шесть семь восемь девять десять")]);
    let cues = srt_cues(&t);
    assert_valid_cues(&cues);
    assert!(cues.len() >= 5);
    assert!(cues.iter().all(|c| c.1 - c.0 <= CUE_MAX_MS));
}

#[test]
fn overlapping_and_zero_length_segments_stay_monotonic() {
    let t = transcript(vec![
        seg(1_000, 4_000, "первый"),
        seg(3_000, 5_000, "второй перекрывает"),
        seg(5_000, 5_000, "нулевой"),
        seg(4_000, 4_500, "назад во времени"),
        seg(9_000, 10_000, "   "),
    ]);
    let cues = srt_cues(&t);
    assert_eq!(cues.len(), 4);
    assert_valid_cues(&cues);
}

#[test]
fn very_long_word_is_cut_to_fit_lines() {
    let url = format!("https://example.com/{}", "a".repeat(120));
    let cues = srt_cues(&transcript(vec![seg(0, 3_000, &format!("ссылка {url} тут"))]));
    assert_valid_cues(&cues);
}

#[test]
fn wrap_balances_two_lines() {
    let lines = wrap("Хук useEffect запускается после рендера, и это важно понимать");
    assert_eq!(lines.len(), 2);
    assert!(lines.iter().all(|l| l.chars().count() <= CUE_LINE_CHARS));
    let diff = lines[0].chars().count().abs_diff(lines[1].chars().count());
    assert!(diff <= 12, "{lines:?}");
    assert_eq!(wrap("коротко"), vec!["коротко".to_string()]);
}

#[test]
fn segment_of_only_fillers_yields_no_cue() {
    let t = lesson(
        "/a/lec.mp4",
        vec![
            seg(0, 1_000, "Эээ, текст"),
            seg(1_000, 1_500, "эээ"),
            seg(1_500, 3_000, "ну очень важно"),
            seg(3_000, 4_000, "Готово."),
            seg(4_000, 5_000, "Ну, дальше."),
        ],
    );
    let srt = render_str(&t, ExportFormat::Srt, &without_fillers());
    assert_eq!(parse_cues(&srt, ',', true).len(), 4);
}

#[test]
fn empty_transcript_renders_empty_subtitles() {
    let t = transcript(vec![]);
    assert_eq!(render_str(&t, ExportFormat::Srt, &opts(true)), "");
    assert_eq!(render_str(&t, ExportFormat::Vtt, &opts(true)), "WEBVTT\n");
}
