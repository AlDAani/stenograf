//! Desktop layer: shared state, IPC commands, queue events and updates.

mod activity;
mod commands;
mod downloads;
mod events;
mod recording;
mod startup;
mod state;

use tauri::Manager;

pub fn run() {
    startup::init_logging();

    let result = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            match state::init_state(app.handle()) {
                Ok(state) => {
                    log::info!("data folder: {}", state.data_dir.display());
                    app.manage(state);
                }
                // An Err from setup becomes a panic once the window is up.
                Err(e) => startup::fail_startup(app.handle(), &e),
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::get_settings,
            commands::save_settings,
            downloads::list_models,
            downloads::download_model,
            downloads::cancel_download,
            downloads::delete_model,
            commands::list_jobs,
            commands::add_paths,
            commands::start_queue,
            commands::pause_queue,
            commands::queue_running,
            commands::cancel_job,
            commands::retry_job,
            commands::remove_job,
            commands::clear_finished,
            commands::move_job,
            commands::list_transcripts,
            commands::get_transcript,
            commands::delete_transcript,
            commands::update_segment,
            commands::search,
            commands::export_transcript,
            commands::render_transcript,
            recording::start_recording,
            recording::stop_recording,
            recording::recording_state,
        ])
        .run(tauri::generate_context!());

    if let Err(e) = result {
        log::error!("cannot start: {e}");
        eprintln!("cannot start: {e}");
        std::process::exit(1);
    }
}
