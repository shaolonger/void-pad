//! VoidPad Desktop Application
//!
//! Tauri-based desktop application for VoidPad secure notebook.

mod commands;

use commands::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::default().build())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::get_session_state,
            commands::create_vault,
            commands::open_vault,
            commands::unlock_vault,
            commands::lock_vault,
            commands::close_vault,
            commands::update_activity,
            commands::check_auto_lock,
        ])
        .setup(|app| {
            if cfg!(debug_assertions) {
                log::info!("VoidPad Desktop starting in debug mode");
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
