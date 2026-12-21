//! IPC commands. Each is `async` so it never runs on the UI thread; disk work
//! goes through [`blocking`]. Argument names match `src/lib/api.ts`.

mod export;
mod info;
mod library;
mod queue;
mod settings;

#[cfg(test)]
mod tests;

pub use export::*;
pub use info::*;
pub use library::*;
pub use queue::*;
pub use settings::*;

use crate::core::error::{AppError, AppResult};

pub async fn blocking<T, F>(f: F) -> AppResult<T>
where
    T: Send + 'static,
    F: FnOnce() -> AppResult<T> + Send + 'static,
{
    match tauri::async_runtime::spawn_blocking(f).await {
        Ok(result) => result,
        Err(e) => Err(AppError::Other(format!("blocking task: {e}"))),
    }
}
