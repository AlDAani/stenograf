use serde::Serialize;

use super::i18n::Locale;
use super::types::{ErrorCode, ErrorInfo};

/// Errors carry a stable code and an untranslated detail. `Display` is for
/// logs; people see `localized` (CLI) or the UI's translation of `info`.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("decode: {0}")]
    Decode(String),
    #[error("unsupported audio: {0}")]
    UnsupportedAudio(String),
    #[error("no audio track")]
    NoAudioTrack,
    #[error("source file missing: {0}")]
    SourceMissing(String),
    #[error("model not installed: {0}")]
    ModelMissing(String),
    #[error("engine: {0}")]
    Engine(String),
    #[error("download: {0}")]
    Download(String),
    #[error("checksum mismatch")]
    Checksum,
    #[error("canceled")]
    Canceled,
    #[error("not found: {0}")]
    NotFound(String),
    #[error("export: {0}")]
    Export(String),
    #[error("{0}")]
    Other(String),
}

impl AppError {
    pub fn code(&self) -> ErrorCode {
        match self {
            AppError::Io(_) => ErrorCode::Io,
            AppError::Decode(_) => ErrorCode::Decode,
            AppError::UnsupportedAudio(_) => ErrorCode::UnsupportedAudio,
            AppError::NoAudioTrack => ErrorCode::NoAudioTrack,
            AppError::SourceMissing(_) => ErrorCode::SourceMissing,
            AppError::ModelMissing(_) => ErrorCode::ModelMissing,
            AppError::Engine(_) => ErrorCode::Engine,
            AppError::Download(_) => ErrorCode::Download,
            AppError::Checksum => ErrorCode::Checksum,
            AppError::Canceled => ErrorCode::Canceled,
            AppError::NotFound(_) => ErrorCode::NotFound,
            AppError::Export(_) => ErrorCode::Export,
            AppError::Other(_) => ErrorCode::Other,
        }
    }

    pub fn detail(&self) -> Option<String> {
        match self {
            AppError::Io(e) => Some(e.to_string()),
            AppError::Decode(s)
            | AppError::UnsupportedAudio(s)
            | AppError::SourceMissing(s)
            | AppError::ModelMissing(s)
            | AppError::Engine(s)
            | AppError::Download(s)
            | AppError::NotFound(s)
            | AppError::Export(s)
            | AppError::Other(s) => Some(s.clone()).filter(|s| !s.is_empty()),
            AppError::NoAudioTrack | AppError::Checksum | AppError::Canceled => None,
        }
    }

    pub fn info(&self) -> ErrorInfo {
        ErrorInfo { code: self.code(), detail: self.detail() }
    }

    pub fn localized(&self, locale: Locale) -> String {
        super::i18n::describe_error(&self.info(), locale)
    }
}

impl Serialize for AppError {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.info().serialize(s)
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        AppError::Other(e.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
