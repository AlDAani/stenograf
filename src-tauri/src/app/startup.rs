use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

use crate::core::error::AppError;
use crate::core::i18n::Locale;
use crate::core::settings;
use crate::core::types::{Settings, UiLanguage};

pub fn init_logging() {
    let env =
        env_logger::Env::default().default_filter_or("warn,stenograf_lib=info,stenograf=info");
    let _ = env_logger::Builder::from_env(env).format_timestamp_millis().try_init();
    // Routes transcribe.cpp and ggml diagnostics through `log`, under the same filter.
    transcribe_cpp::init_logging();
}

/// Read without `settings::load`, which may rename or rewrite a broken file.
fn saved_language(app: &AppHandle) -> UiLanguage {
    app.path()
        .app_data_dir()
        .ok()
        .and_then(|dir| std::fs::read(settings::default_path(&dir)).ok())
        .and_then(|bytes| serde_json::from_slice::<Settings>(&bytes).ok())
        .map(|s| s.ui_language)
        .unwrap_or_default()
}

pub fn fail_startup(app: &AppHandle, error: &AppError) {
    log::error!("startup failed: {error}");
    eprintln!("startup failed: {error}");
    for window in app.webview_windows().values() {
        let _ = window.hide();
    }
    let locale = Locale::resolve(saved_language(app));
    let messages = locale.messages();
    let handle = app.clone();
    // Non-blocking: setup runs on the main thread, and a blocking dialog
    // would wait on the event loop it holds up.
    app.dialog()
        .message(format!("{}\n\n{}", messages.startup_failed_body, error.localized(locale)))
        .title(messages.startup_failed_title)
        .kind(MessageDialogKind::Error)
        .show(move |_| handle.exit(1));
}
