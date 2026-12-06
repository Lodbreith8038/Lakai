use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::app_state::AppState;
use crate::errors::{ErrorReport, LakaiError};

#[tauri::command]
pub async fn get_default_music_folder() -> Result<String, ErrorReport> {
    let base = dirs::audio_dir()
        .or_else(dirs::download_dir)
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    Ok(base.join("lakai").display().to_string())
}

#[tauri::command]
pub async fn open_folder_in_explorer(
    app: AppHandle,
    path: String,
) -> Result<(), ErrorReport> {
    app.opener()
        .open_path(path, None::<&str>)
        .map_err(|e| {
            LakaiError::Unhandled(format!("No se pudo abrir la carpeta: {e}"))
                .to_report("Abrir carpeta")
        })
}

#[tauri::command]
pub async fn open_external_url(app: AppHandle, url: String) -> Result<(), ErrorReport> {
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| {
            LakaiError::Unhandled(format!("No se pudo abrir el enlace: {e}"))
                .to_report("Abrir enlace")
        })
}

#[tauri::command]
pub async fn release_sleep_lock(state: State<'_, AppState>) -> Result<(), ErrorReport> {
    state.power.release_sleep();
    Ok(())
}
