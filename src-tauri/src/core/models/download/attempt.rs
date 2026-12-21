use crate::core::error::AppError;

/// Why one HTTP attempt stopped.
pub(super) enum Attempt {
    /// Transient: try again after a pause, resuming from the part file.
    Retry(String),
    Fatal(AppError),
}

impl Attempt {
    pub(super) fn into_app(self) -> AppError {
        match self {
            Attempt::Retry(msg) => AppError::Download(msg),
            Attempt::Fatal(e) => e,
        }
    }
}

impl From<std::io::Error> for Attempt {
    fn from(e: std::io::Error) -> Self {
        Attempt::Fatal(AppError::Io(e))
    }
}
