//! Strings the core itself shows: export documents, the CLI and native
//! dialogs. The UI has its own dictionaries in `src/i18n`.

mod cli;
mod en;
mod ru;

pub use cli::{
    CliArgMessages, CliMessages, CliStages, CliUnits, FileReport, MeetingReport, RunSummary,
};

use super::types::{ErrorCode, ErrorInfo, UiLanguage};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    En,
    Ru,
}

impl Locale {
    pub fn resolve(setting: UiLanguage) -> Locale {
        match setting {
            UiLanguage::Ru => Locale::Ru,
            UiLanguage::En => Locale::En,
            UiLanguage::System => Self::from_tag(&sys_locale::get_locale().unwrap_or_default()),
        }
    }

    /// "ru", "ru-RU", "ru_RU.UTF-8" -> Ru; anything else -> En.
    pub fn from_tag(tag: &str) -> Locale {
        if tag.to_ascii_lowercase().starts_with("ru") {
            Locale::Ru
        } else {
            Locale::En
        }
    }

    pub fn messages(self) -> &'static Messages {
        match self {
            Locale::En => &en::MESSAGES,
            Locale::Ru => &ru::MESSAGES,
        }
    }
}

/// Every locale is one `Messages` value, so a missing string fails to compile.
pub struct Messages {
    pub export: ExportMessages,
    pub errors: ErrorMessages,
    pub startup_failed_title: &'static str,
    pub startup_failed_body: &'static str,
    pub cli: CliMessages,
}

pub struct ExportMessages {
    pub duration: &'static str,
    pub model: &'static str,
    pub date: &'static str,
    pub untitled: &'static str,
    pub format_date: fn(year: i64, month: u32, day: u32) -> String,
    pub speaker_me: &'static str,
    pub speaker_them: &'static str,
    pub speaker_n: fn(n: u32) -> String,
}

pub struct ErrorMessages {
    pub io: &'static str,
    pub decode: &'static str,
    pub unsupported_audio: &'static str,
    pub no_audio_track: &'static str,
    pub source_missing: &'static str,
    pub model_missing: &'static str,
    pub engine: &'static str,
    pub download: &'static str,
    pub checksum: &'static str,
    pub canceled: &'static str,
    pub not_found: &'static str,
    pub export: &'static str,
    pub other: &'static str,
}

pub fn describe_error(info: &ErrorInfo, locale: Locale) -> String {
    let e = &locale.messages().errors;
    let base = match info.code {
        ErrorCode::Io => e.io,
        ErrorCode::Decode => e.decode,
        ErrorCode::UnsupportedAudio => e.unsupported_audio,
        ErrorCode::NoAudioTrack => e.no_audio_track,
        ErrorCode::SourceMissing => e.source_missing,
        ErrorCode::ModelMissing => e.model_missing,
        ErrorCode::Engine => e.engine,
        ErrorCode::Download => e.download,
        ErrorCode::Checksum => e.checksum,
        ErrorCode::Canceled => e.canceled,
        ErrorCode::NotFound => e.not_found,
        ErrorCode::Export => e.export,
        ErrorCode::Other => e.other,
    };
    match &info.detail {
        Some(d) => format!("{base}: {d}"),
        None => base.to_string(),
    }
}
