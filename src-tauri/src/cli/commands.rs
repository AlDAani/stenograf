use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use stenograf_lib::core::cancel::CancelFlag;
use stenograf_lib::core::error::AppError;
use stenograf_lib::core::i18n::{CliMessages, Locale};
use stenograf_lib::core::models::{self, ModelStore};
use stenograf_lib::core::types::{DownloadProgress, ModelInfo};

use crate::output::{format_bytes, format_duration};
use crate::progress::ProgressLine;

/// Same identifier as `tauri.conf.json`, so the CLI and the app share models.
pub const APP_IDENTIFIER: &str = "app.stenograf.desktop";

pub enum Failure {
    App { error: AppError, hint: Option<String> },
    Message { text: String, hint: Option<String> },
}

impl From<AppError> for Failure {
    fn from(error: AppError) -> Self {
        Failure::App { error, hint: None }
    }
}

pub type CliResult = Result<ExitCode, Failure>;

/// Tauri's `app_data_dir()` without Tauri. macOS: ~/Library/Application
/// Support/<id>; Windows: %APPDATA%\<id>; Linux: $XDG_DATA_HOME/<id> or
/// ~/.local/share/<id>.
pub fn app_data_dir() -> Option<PathBuf> {
    let env_dir = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(target_os = "macos") {
        env_dir("HOME").map(|h| h.join("Library").join("Application Support"))
    } else if cfg!(windows) {
        env_dir("APPDATA")
    } else {
        env_dir("XDG_DATA_HOME")
            .filter(|p| p.is_absolute())
            .or_else(|| env_dir("HOME").map(|h| h.join(".local").join("share")))
    };
    base.map(|b| b.join(APP_IDENTIFIER))
}

pub fn open_store(models_dir: Option<PathBuf>, m: &CliMessages) -> Result<ModelStore, Failure> {
    let Some(dir) = models_dir.or_else(|| app_data_dir().map(|d| d.join("models"))) else {
        return Err(Failure::Message { text: m.no_app_data_dir.into(), hint: None });
    };
    Ok(ModelStore::new(dir)?)
}

pub fn find_model(id: &str, m: &CliMessages) -> Result<ModelInfo, Failure> {
    models::find(id).ok_or_else(|| {
        let ids: Vec<String> = models::catalog().into_iter().map(|m| m.id).collect();
        Failure::Message {
            text: (m.unknown_model)(id),
            hint: Some((m.available_models)(&ids.join(", "))),
        }
    })
}

pub fn models(models_dir: Option<PathBuf>, locale: Locale) -> CliResult {
    let m = &locale.messages().cli;
    let store = open_store(models_dir, m)?;
    println!("{}", (m.models_dir)(&store.dir().display().to_string()));
    for state in store.states() {
        let info = &state.info;
        let installed = if state.installed { m.installed } else { m.not_installed };
        let mark = if info.recommended { format!("  {}", m.recommended) } else { String::new() };
        println!(
            "  {:<24} {:<24} {:>10}  {installed}{mark}",
            info.id,
            info.name,
            format_bytes(info.size_bytes, &m.units),
        );
    }
    Ok(ExitCode::SUCCESS)
}

pub fn download(id: &str, models_dir: Option<PathBuf>, locale: Locale) -> CliResult {
    let m = &locale.messages().cli;
    let info = find_model(id, m)?;
    let store = open_store(models_dir, m)?;
    if store.is_installed(&info) {
        println!(
            "{}",
            (m.already_installed)(&info.name, &store.path_of(&info).display().to_string())
        );
        return Ok(ExitCode::SUCCESS);
    }
    println!("{}", (m.downloading)(&info.name, &format_bytes(info.size_bytes, &m.units)));

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| AppError::Other(format!("network runtime: {e}")))?;
    let line = parking_lot::Mutex::new(ProgressLine::new());
    let cancel = CancelFlag::new();
    let on_progress = |p: DownloadProgress| {
        let mut line = line.lock();
        match p.stage.as_str() {
            "downloading" => {
                let total = p.total_bytes.max(1);
                let detail = (m.download_detail)(
                    &format_bytes(p.received_bytes, &m.units),
                    &format_bytes(p.total_bytes, &m.units),
                    &format_bytes(p.speed_bps.max(0.0) as u64, &m.units),
                );
                line.update(m.stages.download, p.received_bytes as f32 / total as f32, &detail);
            }
            "verifying" => line.update(m.stages.verify, 1.0, ""),
            _ => {}
        }
    };
    let started = Instant::now();
    let result = runtime.block_on(store.download(&info, &cancel, &on_progress));
    line.lock().finish();
    let path = result?;
    let took = format_duration(started.elapsed(), &m.units);
    println!("{}", (m.downloaded)(&took, &path.display().to_string()));
    Ok(ExitCode::SUCCESS)
}
