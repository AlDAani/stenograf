use super::super::{CliArgMessages, CliMessages, CliStages, CliUnits};

const USAGE: &str = "\
Stenograf: transcribe video and audio to text.

Usage:
  stenograf-cli transcribe <files or folders...> [options]
  stenograf-cli models [--models-dir DIR]
  stenograf-cli download <model id> [--models-dir DIR]
  stenograf-cli meeting <folder with me.wav and them.wav> [options]

Transcribe options:
  --model ID          model (default: gigaam-v4)
  --out DIR           where to write the files (default: next to the source)
  --format LIST       txt,md,srt,vtt,docx,json (default: txt)
  --language CODE     auto or a language code: ru, en ... (default: auto)
  --no-timestamps     no timestamps in TXT and MD
  --remove-fillers    remove filler words
  --models-dir DIR    models folder (default: the app's own)

Meeting options: --model, --out, --format, --no-timestamps, --models-dir and
  --diarize-model PATH  speaker separation model for the call side

  --lang ru|en        language of this tool's messages
  -h, --help          this help
  -V, --version       version
";

pub const MESSAGES: CliMessages = CliMessages {
    usage: USAGE,
    help_hint: "Help: stenograf-cli --help",
    error: |e| format!("Error: {e}"),
    args: CliArgMessages {
        unknown_command: |c| format!("Unknown command: {c}"),
        unknown_option: |o| format!("Unknown option: {o}"),
        missing_value: |o| format!("--{o} needs a value"),
        takes_no_value: |o| format!("--{o} takes no value"),
        invalid_text: |o| format!("Invalid characters in --{o}"),
        extra_argument: |a| format!("Unexpected argument: {a}"),
        unknown_format: |f| {
            format!("Unknown format: {f} (available: txt, md, srt, vtt, docx, json)")
        },
        no_formats: "Give at least one format in --format",
        unknown_lang: |l| format!("Unknown language: {l} (available: ru, en)"),
        missing_model_id: "Give a model id: stenograf-cli download gigaam-v4",
        one_model_only: "Only one model can be downloaded at a time",
        no_inputs: "Give files or folders to transcribe",
    },
    units: CliUnits { megabytes: "MB", gigabytes: "GB", seconds: "s" },
    stages: CliStages {
        download: "downloading",
        verify: "verifying",
        decode: "audio",
        recognize: "recognition",
    },
    skipped: |p| format!("Skipped: {p}"),
    empty_folder: |p| format!("{p}: no video or audio in the folder"),
    file_not_found: |p| format!("{p}: file not found"),
    no_media: "No video or audio files to transcribe",
    models_dir: |d| format!("Models folder: {d}"),
    no_app_data_dir: "Cannot find the app data folder; pass --models-dir",
    unknown_model: |id| format!("Unknown model: {id}"),
    installed: "installed",
    not_installed: "not installed",
    recommended: "recommended",
    available_models: |ids| format!("Available: {ids}"),
    already_installed: |name, path| format!("{name} is already installed: {path}"),
    downloading: |name, size| format!("Downloading {name} ({size})"),
    download_detail: |got, total, speed| format!("{got} of {total}, {speed}/s"),
    downloaded: |time, path| format!("Done in {time}: {path}"),
    download_hint: |id| format!("Download it: stenograf-cli download {id}"),
    run_header: |model, files| format!("Model: {model}, files: {files}"),
    file_report: |r| {
        format!(
            "  {} of audio, recognized in {} ({}), words: {}",
            r.audio, r.recognition, r.speed, r.words
        )
    },
    renamed: "  The usual names belong to another file of this run; saved with a number",
    summary: |s| {
        format!(
            "Done: {}, failed: {}. Audio {}, recognition {} ({}), total {} ({}).",
            s.done, s.failed, s.audio, s.recognition, s.recognition_speed, s.total, s.total_speed
        )
    },
    meeting_header: |model, dir| format!("Model: {model}, meeting: {dir}"),
    meeting_report: |r| {
        format!(
            "{} of audio, recognized in {} ({}). Lines: {}, speakers on the call: {}, echo lines dropped: {}.",
            r.audio, r.recognition, r.speed, r.segments, r.speakers_on_call, r.echo_dropped
        )
    },
};
