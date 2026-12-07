pub mod app_state;
pub mod commands;
pub mod errors;
pub mod models;
pub mod services;

use app_state::AppState;
use commands::{
    account_commands, dependency_commands, download_commands, playlist_commands, system_commands,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_state = AppState::new();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            dependency_commands::check_dependencies,
            dependency_commands::install_missing_dependencies,
            account_commands::detect_default_browser,
            account_commands::inspect_browser_account,
            account_commands::open_integrated_login,
            account_commands::capture_integrated_cookies,
            playlist_commands::analyze_playlist,
            playlist_commands::inspect_disk_space,
            download_commands::check_recoverable_session,
            download_commands::start_playlist_download,
            download_commands::resume_saved_session,
            download_commands::pause_download,
            download_commands::discard_saved_session,
            system_commands::get_default_music_folder,
            system_commands::open_folder_in_explorer,
            system_commands::open_external_url,
            system_commands::release_sleep_lock,
        ])
        .run(tauri::generate_context!())
        .expect("Error al iniciar la aplicación lakai");
}
