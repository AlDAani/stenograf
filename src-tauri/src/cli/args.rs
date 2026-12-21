use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::path::PathBuf;

use stenograf_lib::core::i18n::{CliArgMessages, Locale};
use stenograf_lib::core::types::ExportFormat;

pub const DEFAULT_MODEL: &str = "gigaam-v4";

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Help,
    Version,
    Models { models_dir: Option<PathBuf> },
    Download { id: String, models_dir: Option<PathBuf> },
    Transcribe(TranscribeArgs),
    Meeting(MeetingArgs),
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeetingArgs {
    pub dir: PathBuf,
    pub model: String,
    pub diarize_model: Option<PathBuf>,
    pub out: Option<PathBuf>,
    pub formats: Vec<ExportFormat>,
    pub timestamps: bool,
    pub models_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TranscribeArgs {
    pub inputs: Vec<PathBuf>,
    pub model: String,
    pub out: Option<PathBuf>,
    pub formats: Vec<ExportFormat>,
    pub language: String,
    pub timestamps: bool,
    pub remove_fillers: bool,
    pub models_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArgError {
    UnknownCommand(String),
    UnknownOption(String),
    MissingValue(String),
    TakesNoValue(String),
    InvalidText(String),
    ExtraArgument(String),
    UnknownFormat(String),
    NoFormats,
    UnknownLang(String),
    MissingModelId,
    OneModelOnly,
    NoInputs,
}

impl ArgError {
    pub fn message(&self, m: &CliArgMessages) -> String {
        match self {
            ArgError::UnknownCommand(v) => (m.unknown_command)(v),
            ArgError::UnknownOption(v) => (m.unknown_option)(v),
            ArgError::MissingValue(v) => (m.missing_value)(v),
            ArgError::TakesNoValue(v) => (m.takes_no_value)(v),
            ArgError::InvalidText(v) => (m.invalid_text)(v),
            ArgError::ExtraArgument(v) => (m.extra_argument)(v),
            ArgError::UnknownFormat(v) => (m.unknown_format)(v),
            ArgError::NoFormats => m.no_formats.into(),
            ArgError::UnknownLang(v) => (m.unknown_lang)(v),
            ArgError::MissingModelId => m.missing_model_id.into(),
            ArgError::OneModelOnly => m.one_model_only.into(),
            ArgError::NoInputs => m.no_inputs.into(),
        }
    }
}

/// Removes `--lang X` / `--lang=X` from anywhere before `--`.
pub fn take_lang(args: Vec<OsString>) -> Result<(Option<Locale>, Vec<OsString>), ArgError> {
    let mut lang = None;
    let mut rest = Vec::with_capacity(args.len());
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        let value = match arg.to_str() {
            Some("--") => {
                rest.push(arg);
                rest.extend(iter.by_ref());
                break;
            }
            Some("--lang") => iter.next().ok_or_else(|| ArgError::MissingValue("lang".into()))?,
            Some(text) if text.starts_with("--lang=") => OsString::from(&text["--lang=".len()..]),
            _ => {
                rest.push(arg);
                continue;
            }
        };
        let text = value.to_string_lossy().trim().to_ascii_lowercase();
        lang = Some(match text.as_str() {
            "ru" => Locale::Ru,
            "en" => Locale::En,
            _ => return Err(ArgError::UnknownLang(text)),
        });
    }
    Ok((lang, rest))
}

/// LC_ALL, then LC_MESSAGES, then LANG, as POSIX orders them; "C" and "POSIX"
/// say nothing about the language, so the OS setting decides then.
pub fn env_locale() -> Locale {
    let from_env = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|v| !v.is_empty());
    match from_env {
        Some(tag) if !matches!(tag.as_str(), "C" | "POSIX") && !tag.starts_with("C.") => {
            Locale::from_tag(&tag)
        }
        _ => Locale::from_tag(&sys_locale::get_locale().unwrap_or_default()),
    }
}

#[derive(Debug, Default)]
struct Parsed {
    positional: Vec<OsString>,
    values: HashMap<&'static str, OsString>,
    flags: HashSet<&'static str>,
}

impl Parsed {
    fn path(&self, name: &str) -> Option<PathBuf> {
        self.values.get(name).map(PathBuf::from)
    }

    fn text(&self, name: &str) -> Result<Option<String>, ArgError> {
        match self.values.get(name) {
            None => Ok(None),
            Some(v) => v
                .to_str()
                .map(|s| Some(s.trim().to_string()))
                .ok_or_else(|| ArgError::InvalidText(name.into())),
        }
    }

    fn text_or(&self, name: &str, default: &str) -> Result<String, ArgError> {
        Ok(self.text(name)?.filter(|s| !s.is_empty()).unwrap_or_else(|| default.into()))
    }
}

fn split_args(
    args: Vec<OsString>,
    value_opts: &[&'static str],
    flag_opts: &[&'static str],
) -> Result<Parsed, ArgError> {
    let mut parsed = Parsed::default();
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        let Some(text) = arg.to_str() else {
            // Only a path can be non-UTF-8.
            parsed.positional.push(arg);
            continue;
        };
        if text == "--" {
            parsed.positional.extend(iter.by_ref());
            break;
        }
        let Some(option) = text.strip_prefix("--") else {
            if text.starts_with('-') && text.len() > 1 {
                return Err(ArgError::UnknownOption(text.into()));
            }
            parsed.positional.push(arg);
            continue;
        };
        let (name, inline) = match option.split_once('=') {
            Some((n, v)) => (n, Some(OsString::from(v))),
            None => (option, None),
        };
        if let Some(&known) = value_opts.iter().find(|o| **o == name) {
            let value = match inline {
                Some(v) => v,
                None => iter.next().ok_or_else(|| ArgError::MissingValue(name.into()))?,
            };
            parsed.values.insert(known, value);
        } else if let Some(&known) = flag_opts.iter().find(|o| **o == name) {
            if inline.is_some() {
                return Err(ArgError::TakesNoValue(name.into()));
            }
            parsed.flags.insert(known);
        } else {
            return Err(ArgError::UnknownOption(format!("--{name}")));
        }
    }
    Ok(parsed)
}

pub fn parse_formats(list: &str) -> Result<Vec<ExportFormat>, ArgError> {
    let mut formats = Vec::new();
    for item in list.split(',').map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()) {
        let format = match item.trim_start_matches('.') {
            "txt" => ExportFormat::Txt,
            "md" | "markdown" => ExportFormat::Md,
            "srt" => ExportFormat::Srt,
            "vtt" | "webvtt" => ExportFormat::Vtt,
            "docx" => ExportFormat::Docx,
            "json" => ExportFormat::Json,
            other => return Err(ArgError::UnknownFormat(other.into())),
        };
        if !formats.contains(&format) {
            formats.push(format);
        }
    }
    if formats.is_empty() {
        return Err(ArgError::NoFormats);
    }
    Ok(formats)
}

pub fn parse(args: Vec<OsString>) -> Result<Command, ArgError> {
    let mut args = args.into_iter();
    let Some(first) = args.next() else {
        return Ok(Command::Help);
    };
    let rest: Vec<OsString> = args.collect();
    let wants_help = rest.iter().any(|a| a == "-h" || a == "--help");
    match first.to_str().unwrap_or("") {
        "-h" | "--help" | "help" => Ok(Command::Help),
        "-V" | "--version" | "version" => Ok(Command::Version),
        _ if wants_help => Ok(Command::Help),
        "models" => {
            let p = split_args(rest, &["models-dir"], &[])?;
            if let Some(extra) = p.positional.first() {
                return Err(ArgError::ExtraArgument(extra.to_string_lossy().into_owned()));
            }
            Ok(Command::Models { models_dir: p.path("models-dir") })
        }
        "download" => {
            let p = split_args(rest, &["models-dir"], &[])?;
            let id = match p.positional.as_slice() {
                [id] => id.to_string_lossy().into_owned(),
                [] => return Err(ArgError::MissingModelId),
                _ => return Err(ArgError::OneModelOnly),
            };
            Ok(Command::Download { id, models_dir: p.path("models-dir") })
        }
        "transcribe" => parse_transcribe(rest),
        "meeting" => parse_meeting(rest),
        "" => Err(ArgError::UnknownCommand("?".into())),
        other => Err(ArgError::UnknownCommand(other.into())),
    }
}

fn parse_transcribe(rest: Vec<OsString>) -> Result<Command, ArgError> {
    let p = split_args(
        rest,
        &["model", "out", "format", "language", "models-dir"],
        &["no-timestamps", "remove-fillers"],
    )?;
    if p.positional.is_empty() {
        return Err(ArgError::NoInputs);
    }
    let formats = match p.text("format")? {
        Some(list) => parse_formats(&list)?,
        None => vec![ExportFormat::Txt],
    };
    Ok(Command::Transcribe(TranscribeArgs {
        inputs: p.positional.iter().map(PathBuf::from).collect(),
        model: p.text_or("model", DEFAULT_MODEL)?,
        out: p.path("out"),
        formats,
        language: p.text_or("language", "auto")?,
        timestamps: !p.flags.contains("no-timestamps"),
        remove_fillers: p.flags.contains("remove-fillers"),
        models_dir: p.path("models-dir"),
    }))
}

fn parse_meeting(rest: Vec<OsString>) -> Result<Command, ArgError> {
    let p = split_args(
        rest,
        &["model", "out", "format", "diarize-model", "models-dir"],
        &["no-timestamps"],
    )?;
    let dir = match p.positional.as_slice() {
        [dir] => PathBuf::from(dir),
        [] => return Err(ArgError::NoInputs),
        [_, extra, ..] => {
            return Err(ArgError::ExtraArgument(extra.to_string_lossy().into_owned()))
        }
    };
    let formats = match p.text("format")? {
        Some(list) => parse_formats(&list)?,
        None => vec![ExportFormat::Txt],
    };
    Ok(Command::Meeting(MeetingArgs {
        dir,
        model: p.text_or("model", DEFAULT_MODEL)?,
        diarize_model: p.path("diarize-model"),
        out: p.path("out"),
        formats,
        timestamps: !p.flags.contains("no-timestamps"),
        models_dir: p.path("models-dir"),
    }))
}
