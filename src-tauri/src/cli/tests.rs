use std::ffi::OsString;
use std::path::{Path, PathBuf};

use stenograf_lib::core::export::ExportOptions;
use stenograf_lib::core::i18n::Locale;
use stenograf_lib::core::types::{ExportFormat, Segment, Transcript};

use crate::args::{parse, take_lang, ArgError, Command};
use crate::commands::{app_data_dir, APP_IDENTIFIER};
use crate::exports::{export_into, Claimed};
use crate::inputs::{natural_cmp, output_dir, relative_dir, InputFile};
use crate::output::{format_bytes, speed_factor};
use crate::progress::ProgressLine;

fn os(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

#[test]
fn no_args_or_help_flag_is_help() {
    assert_eq!(parse(vec![]), Ok(Command::Help));
    assert_eq!(parse(os(&["transcribe", "--help"])), Ok(Command::Help));
}

#[test]
fn transcribe_defaults() {
    let Ok(Command::Transcribe(t)) = parse(os(&["transcribe", "a.mp4", "dir"])) else {
        panic!("expected transcribe");
    };
    assert_eq!(t.inputs, vec![PathBuf::from("a.mp4"), PathBuf::from("dir")]);
    assert_eq!(t.model, "gigaam-v4");
    assert_eq!(t.formats, vec![ExportFormat::Txt]);
    assert_eq!(t.language, "auto");
    assert!(t.timestamps);
    assert!(!t.remove_fillers);
    assert_eq!(t.out, None);
}

#[test]
fn transcribe_accepts_both_option_spellings() {
    let Ok(Command::Transcribe(t)) = parse(os(&[
        "transcribe",
        "--model=whisper-large-v3-turbo",
        "a.mp4",
        "--out",
        "/tmp/o",
        "--format",
        "txt, SRT,srt,.vtt",
        "--language=en",
        "--no-timestamps",
        "--remove-fillers",
        "--",
        "--weird.mp4",
    ])) else {
        panic!("expected transcribe");
    };
    assert_eq!(t.model, "whisper-large-v3-turbo");
    assert_eq!(t.out, Some(PathBuf::from("/tmp/o")));
    assert_eq!(t.formats, vec![ExportFormat::Txt, ExportFormat::Srt, ExportFormat::Vtt]);
    assert_eq!(t.language, "en");
    assert!(!t.timestamps);
    assert!(t.remove_fillers);
    assert_eq!(t.inputs, vec![PathBuf::from("a.mp4"), PathBuf::from("--weird.mp4")]);
}

#[test]
fn bad_arguments_are_typed_errors() {
    assert_eq!(parse(os(&["transcribe"])), Err(ArgError::NoInputs));
    assert_eq!(
        parse(os(&["transcribe", "a.mp4", "--format", "pdf"])),
        Err(ArgError::UnknownFormat("pdf".into()))
    );
    assert_eq!(
        parse(os(&["transcribe", "a.mp4", "--out"])),
        Err(ArgError::MissingValue("out".into()))
    );
    assert_eq!(
        parse(os(&["transcribe", "a.mp4", "--bogus"])),
        Err(ArgError::UnknownOption("--bogus".into()))
    );
    assert_eq!(
        parse(os(&["transcribe", "a.mp4", "--remove-fillers=1"])),
        Err(ArgError::TakesNoValue("remove-fillers".into()))
    );
    assert_eq!(parse(os(&["download"])), Err(ArgError::MissingModelId));
    assert_eq!(parse(os(&["frobnicate"])), Err(ArgError::UnknownCommand("frobnicate".into())));
}

#[test]
fn arg_errors_read_in_both_languages() {
    let error = ArgError::UnknownFormat("pdf".into());
    let en = error.message(&Locale::En.messages().cli.args);
    let ru = error.message(&Locale::Ru.messages().cli.args);
    assert!(en.starts_with("Unknown format: pdf"));
    assert!(ru.starts_with("Неизвестный формат: pdf"));
}

#[test]
fn models_and_download() {
    assert_eq!(
        parse(os(&["models", "--models-dir", "/m"])),
        Ok(Command::Models { models_dir: Some("/m".into()) })
    );
    assert_eq!(
        parse(os(&["download", "gigaam-v4"])),
        Ok(Command::Download { id: "gigaam-v4".into(), models_dir: None })
    );
}

#[test]
fn lang_is_taken_from_anywhere_before_double_dash() {
    let (lang, rest) =
        take_lang(os(&["--lang", "ru", "transcribe", "a.mp4", "--lang=EN"])).unwrap_or_default();
    assert_eq!(lang, Some(Locale::En));
    assert_eq!(rest, os(&["transcribe", "a.mp4"]));

    let (lang, rest) =
        take_lang(os(&["transcribe", "--language", "ru", "--", "--lang"])).unwrap_or_default();
    assert_eq!(lang, None);
    assert_eq!(rest, os(&["transcribe", "--language", "ru", "--", "--lang"]));
}

#[test]
fn unknown_or_missing_lang_is_an_error() {
    assert_eq!(take_lang(os(&["--lang", "de"])), Err(ArgError::UnknownLang("de".into())));
    assert_eq!(take_lang(os(&["models", "--lang"])), Err(ArgError::MissingValue("lang".into())));
}

#[test]
fn natural_order() {
    let mut v = vec!["10.mp4", "2.mp4", "1.mp4", "Урок 10", "урок 9", "a02", "a1"];
    v.sort_by(|a, b| natural_cmp(a, b));
    assert_eq!(v, vec!["1.mp4", "2.mp4", "10.mp4", "a1", "a02", "урок 9", "Урок 10"]);
}

#[test]
fn data_dir_ends_with_identifier() {
    if let Some(dir) = app_data_dir() {
        assert!(dir.ends_with(APP_IDENTIFIER));
        if cfg!(target_os = "macos") {
            assert!(dir.to_string_lossy().contains("Library/Application Support"));
        }
    }
}

#[test]
fn byte_units_follow_the_locale() {
    assert_eq!(format_bytes(5 * 1_048_576, &Locale::En.messages().cli.units), "5.0 MB");
    assert_eq!(format_bytes(3 * 1_073_741_824, &Locale::Ru.messages().cli.units), "3.00 ГБ");
}

#[test]
fn mirrors_subfolders_under_out() {
    let root = Path::new("/in");
    let nested = InputFile {
        path: PathBuf::from("/in/a/урок.wav"),
        rel_dir: relative_dir(Path::new("/in/a/урок.wav"), root),
    };
    let top = InputFile {
        path: PathBuf::from("/in/урок.wav"),
        rel_dir: relative_dir(Path::new("/in/урок.wav"), root),
    };
    assert_eq!(output_dir(&nested, Some(Path::new("/out"))), PathBuf::from("/out/a"));
    assert_eq!(output_dir(&top, Some(Path::new("/out"))), PathBuf::from("/out"));
    assert_eq!(output_dir(&nested, None), PathBuf::from("/in/a"));
}

fn transcript(source: &str, text: &str) -> Transcript {
    Transcript {
        id: "t".into(),
        source_path: source.into(),
        title: Path::new(source)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        duration_ms: 2_000,
        model_id: "gigaam-v4".into(),
        language: "ru".into(),
        created_at: 0,
        processing_seconds: 1.0,
        segments: vec![Segment { speaker: None, start_ms: 0, end_ms: 2_000, text: text.into() }],
        edited: false,
        source_size: 0,
        source_mtime: 0,
    }
}

fn opts() -> ExportOptions {
    ExportOptions { timestamps_in_text: false, remove_fillers: false, locale: Locale::Ru }
}

fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| !n.starts_with('.'))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

#[test]
fn same_stem_in_one_run_never_overwrites() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let formats = [ExportFormat::Txt, ExportFormat::Docx, ExportFormat::Json];
    let first = transcript("/src/урок.wav", "первый");
    let second = transcript("/src/урок.flac", "второй");
    // Same title too: TXT/MD ownership by title cannot tell them apart.
    let mut third = transcript("/other/урок.wav", "третий");
    third.title = first.title.clone();

    let mut claimed = Claimed::default();
    let a = export_into(&first, &formats, dir.path(), &opts(), &mut claimed).unwrap();
    let b = export_into(&second, &formats, dir.path(), &opts(), &mut claimed).unwrap();
    let c = export_into(&third, &formats, dir.path(), &opts(), &mut claimed).unwrap();
    assert!(!a.renamed && b.renamed && c.renamed);
    assert_eq!(
        names(dir.path()),
        vec![
            "урок (2).docx",
            "урок (2).transcript.json",
            "урок (2).txt",
            "урок (3).docx",
            "урок (3).transcript.json",
            "урок (3).txt",
            "урок.docx",
            "урок.transcript.json",
            "урок.txt",
        ]
    );
    let read = |n: &str| std::fs::read_to_string(dir.path().join(n)).unwrap_or_default();
    assert!(read("урок.txt").contains("первый"));
    assert!(read("урок (2).txt").contains("второй"));
    assert!(read("урок (3).txt").contains("третий"));
}

#[test]
fn a_later_run_replaces_its_own_results_in_place() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let formats = [ExportFormat::Txt, ExportFormat::Json];
    let t = transcript("/src/урок.wav", "текст");
    export_into(&t, &formats, dir.path(), &opts(), &mut Claimed::default()).unwrap();
    let again = export_into(&t, &formats, dir.path(), &opts(), &mut Claimed::default()).unwrap();
    assert!(!again.renamed);
    assert_eq!(names(dir.path()), vec!["урок.transcript.json", "урок.txt"]);
}

#[test]
fn progress_line_pads_instead_of_escape_sequences() {
    let mut line = ProgressLine::new();
    line.tty = true;
    line.update("загрузка", 0.5, "длинная подробность");
    line.update("звук", 0.6, "");
    assert_eq!(line.drawn_width, "  звук: 60%".chars().count());
    line.finish();
    assert_eq!(line.drawn_width, 0);
}

#[test]
fn speed() {
    assert_eq!(speed_factor(60_000, 2.0), "×30.0");
    assert_eq!(speed_factor(60_000, 0.0), "×—");
}

#[test]
fn meeting_takes_one_folder_and_its_options() {
    let Ok(Command::Meeting(a)) =
        parse(os(&["meeting", "call", "--diarize-model", "s.gguf", "--format", "txt,srt"]))
    else {
        panic!("not a meeting");
    };
    assert_eq!(a.dir, std::path::PathBuf::from("call"));
    assert_eq!(a.diarize_model, Some("s.gguf".into()));
    assert_eq!(a.formats, vec![ExportFormat::Txt, ExportFormat::Srt]);
    assert_eq!(parse(os(&["meeting"])), Err(ArgError::NoInputs));
    assert_eq!(parse(os(&["meeting", "a", "b"])), Err(ArgError::ExtraArgument("b".into())));
}

#[test]
fn meeting_lines_join_one_speakers_turn() {
    let s = |start, speaker: &str, text: &str| Segment {
        start_ms: start,
        end_ms: start + 1_000,
        text: text.into(),
        speaker: Some(speaker.into()),
    };
    let lines = crate::meeting::transcript_lines(
        &[s(0, "me", "Привет."), s(1_000, "me", "Как дела?"), s(3_000, "them", "Хорошо.")],
        Locale::En,
    );
    assert_eq!(lines, vec!["[00:00] Me: Привет. Как дела?", "[00:03] Other side: Хорошо."]);
}
