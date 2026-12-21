use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant, UNIX_EPOCH};

use stenograf_lib::core::audio;
use stenograf_lib::core::cancel::CancelFlag;
use stenograf_lib::core::engine::{Engine, EngineProgress};
use stenograf_lib::core::error::{AppError, AppResult};
use stenograf_lib::core::export::{self, ExportOptions};
use stenograf_lib::core::i18n::{CliMessages, FileReport, Locale, RunSummary};
use stenograf_lib::core::types::{now_secs, ModelInfo, Transcript};

use crate::args::TranscribeArgs;
use crate::commands::{find_model, open_store, CliResult, Failure};
use crate::exports::{export_into, Claimed};
use crate::inputs::{collect_inputs, output_dir, InputFile, InputProblem};
use crate::output::{format_duration, speed_factor};
use crate::progress::ProgressLine;

struct FileStats {
    audio_ms: u64,
    processing_seconds: f64,
}

struct Run<'a> {
    info: &'a ModelInfo,
    model_path: &'a Path,
    args: &'a TranscribeArgs,
    opts: ExportOptions,
    m: &'a CliMessages,
    cancel: CancelFlag,
    engine: Engine,
    line: ProgressLine,
    claimed: Claimed,
}

fn file_size_mtime(path: &Path) -> (u64, u64) {
    let Ok(meta) = std::fs::metadata(path) else {
        return (0, 0);
    };
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    (meta.len(), mtime)
}

fn problem_text(problem: &InputProblem, m: &CliMessages) -> String {
    match problem {
        InputProblem::EmptyFolder(p) => (m.empty_folder)(&p.display().to_string()),
        InputProblem::NotFound(p) => (m.file_not_found)(&p.display().to_string()),
    }
}

impl Run<'_> {
    fn transcribe_one(&mut self, input: &InputFile) -> AppResult<FileStats> {
        let m = self.m;
        let file = input.path.as_path();
        let (size, mtime) = file_size_mtime(file);

        let line = &mut self.line;
        let pcm =
            audio::decode_file(file, &self.cancel, &mut |f| line.update(m.stages.decode, f, ""))?;
        let audio_ms = pcm.duration_ms();
        line.finish();

        let output = self.engine.transcribe(
            self.info,
            self.model_path,
            &pcm,
            &self.args.language,
            &self.cancel,
            &mut |p: EngineProgress| line.update(m.stages.recognize, p.fraction, ""),
        )?;
        line.finish();
        drop(pcm);

        let title = file
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| file.to_string_lossy().into_owned());
        let transcript = Transcript {
            id: uuid::Uuid::new_v4().to_string(),
            source_path: file.to_string_lossy().into_owned(),
            title,
            duration_ms: audio_ms,
            model_id: self.info.id.clone(),
            language: output.language,
            created_at: now_secs(),
            processing_seconds: output.processing_seconds,
            segments: output.segments,
            edited: false,
            source_size: size,
            source_mtime: mtime,
        };

        let out_dir = output_dir(input, self.args.out.as_deref());
        let exported =
            export_into(&transcript, &self.args.formats, &out_dir, &self.opts, &mut self.claimed)?;

        let words = transcript.segments.iter().map(|s| s.text.split_whitespace().count()).sum();
        let recognition = Duration::from_secs_f64(output.processing_seconds.max(0.0));
        println!(
            "{}",
            (m.file_report)(&FileReport {
                audio: &export::format_clock(audio_ms),
                recognition: &format_duration(recognition, &m.units),
                speed: &speed_factor(audio_ms, output.processing_seconds),
                words,
            })
        );
        if exported.renamed {
            println!("{}", m.renamed);
        }
        for path in exported.paths {
            println!("  → {}", path.display());
        }
        Ok(FileStats { audio_ms, processing_seconds: output.processing_seconds })
    }
}

pub fn run(args: TranscribeArgs, locale: Locale) -> CliResult {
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

    let (files, problems) = collect_inputs(&args.inputs);
    for p in &problems {
        eprintln!("{}", (m.skipped)(&problem_text(p, m)));
    }
    if files.is_empty() {
        return Err(Failure::Message { text: m.no_media.into(), hint: None });
    }
    if let Some(out) = &args.out {
        std::fs::create_dir_all(out).map_err(AppError::from)?;
    }

    let mut run = Run {
        info: &info,
        model_path: &model_path,
        args: &args,
        opts: ExportOptions {
            timestamps_in_text: args.timestamps,
            remove_fillers: args.remove_fillers,
            locale,
        },
        m,
        cancel: CancelFlag::new(),
        engine: Engine::new(),
        line: ProgressLine::new(),
        claimed: Claimed::default(),
    };
    let started = Instant::now();
    let (mut done, mut failed) = (0usize, problems.len());
    let (mut audio_ms, mut recognition_s) = (0u64, 0.0f64);

    println!("{}", (m.run_header)(&info.name, files.len()));
    for (i, file) in files.iter().enumerate() {
        let name =
            file.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        println!("[{}/{}] {}", i + 1, files.len(), name);
        match run.transcribe_one(file) {
            Ok(stats) => {
                done += 1;
                audio_ms += stats.audio_ms;
                recognition_s += stats.processing_seconds;
            }
            Err(e) => {
                run.line.finish();
                eprintln!("  {}", (m.error)(&e.localized(locale)));
                failed += 1;
            }
        }
    }

    let wall = started.elapsed();
    println!();
    println!(
        "{}",
        (m.summary)(&RunSummary {
            done,
            failed,
            audio: &export::format_clock(audio_ms),
            recognition: &format_duration(Duration::from_secs_f64(recognition_s), &m.units),
            recognition_speed: &speed_factor(audio_ms, recognition_s),
            total: &format_duration(wall, &m.units),
            total_speed: &speed_factor(audio_ms, wall.as_secs_f64()),
        })
    );
    Ok(if failed == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}
