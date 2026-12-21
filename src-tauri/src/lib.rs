//! Стенограф: the Tauri-free `core` (shared with `stenograf-cli`) and the
//! desktop `app` layer.

pub mod core;

mod app;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    app::run()
}
