use std::process::ExitCode;
use std::time::Duration;

use stenograf_lib::core::cancel::CancelFlag;
use stenograf_lib::core::engine::Engine;
use stenograf_lib::core::error::AppError;
use stenograf_lib::core::export::{self, speaker_label, ExportOptions};
use stenograf_lib::core::i18n::{Locale, MeetingReport};
use stenograf_lib::core::meeting::{transcribe_meeting, MeetingOutput};
use stenograf_lib::core::types::{now_secs, Segment, Transcript};

use crate::args::MeetingArgs;
use crate::commands::{find_model, open_store, CliResult, Failure};
use crate::exports::{export_into, Claimed};
use crate::output::{format_duration, speed_factor};
use crate::progress::ProgressLine;

/// One line per speaker turn: consecutive segments of one speaker are joined.
pub fn transcript_lines(segments: &[Segment], locale: Locale) -> Vec<String> {
    let mut lines: Vec<(Option<&str>, u64, String)> = Vec::new();
    for s in segments {
        match lines.last_mut() {
            Some((speaker, _, text)) if *speaker == s.speaker.as_deref() => {
                text.push(' ');
                text.push_str(s.text.trim());
            }
            _ => lines.push((s.speaker.as_deref(), s.start_ms, s.text.trim().to_string())),
        }
    }
    lines
        .into_iter()
        .map(|(speaker, start, text)| {
            let label = speaker.map(|s| speaker_label(s, locale)).unwrap_or_default();
            format!("[{}] {label}: {text}", export::format_clock(start))
        })
        .collect()
}

fn to_transcript(args: &MeetingArgs, model_id: &str, out: MeetingOutput) -> Transcript {
    let title = args
        .dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| args.dir.to_string_lossy().into_owned());
    Transcript {
        id: uuid::Uuid::new_v4().to_string(),
        source_path: args.dir.to_string_lossy().into_owned(),
        title,
        duration_ms: out.duration_ms,
        model_id: model_id.to_string(),
        language: String::new(),
        created_at: now_secs(),
        processing_seconds: out.processing_seconds,
        segments: out.segments,
        edited: false,
        source_size: 0,
        source_mtime: 0,
    }
}

pub fn run(args: MeetingArgs, locale: Locale) -> CliResult {
    let m = &locale.messages().cli;
    let info = find_model(&args.model, m)?;
    let store = open_store(args.models_dir.clone(), m)?;
    if !store.is_installed(&info) {
        return Err(Failure::App {
            error: AppError::ModelMissing(info.id.clone()),
            hint: Some((m.download_hint)(&info.id)),
        });
    }
    let model_path = store.path_of(&info);
    println!("{}", (m.meeting_header)(&info.name, &args.dir.display().to_string()));

    let mut line = ProgressLine::new();
    let mut engine = Engine::new();
    let output = transcribe_meeting(
        &args.dir,
        &mut engine,
        &info,
        &model_path,
        args.diarize_model.as_deref(),
        &CancelFlag::new(),
        &mut |f| line.update(m.stages.recognize, f, ""),
    )?;
    line.finish();

    let report = MeetingReport {
        audio: &export::format_clock(output.duration_ms),
        recognition: &format_duration(
            Duration::from_secs_f64(output.processing_seconds.max(0.0)),
            &m.units,
        ),
        speed: &speed_factor(output.duration_ms, output.processing_seconds),
        segments: output.segments.len(),
        speakers_on_call: output.speakers_on_call,
        echo_dropped: output.echo_dropped,
    };
    let report = (m.meeting_report)(&report);
    let transcript = to_transcript(&args, &info.id, output);
    println!();
    for l in transcript_lines(&transcript.segments, locale) {
        println!("{l}");
    }
    println!();
    println!("{report}");

    let opts = ExportOptions { timestamps_in_text: args.timestamps, remove_fillers: false, locale };
    let dir = args.out.clone().unwrap_or_else(|| args.dir.clone());
    let exported = export_into(&transcript, &args.formats, &dir, &opts, &mut Claimed::default())?;
    for path in exported.paths {
        println!("  → {}", path.display());
    }
    Ok(ExitCode::SUCCESS)
}
