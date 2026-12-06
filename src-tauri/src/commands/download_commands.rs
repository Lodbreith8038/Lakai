use chrono::Utc;
use tauri::{AppHandle, State};

use crate::app_state::AppState;
use crate::errors::ErrorReport;
use crate::models::{
    BrowserKind, DownloadOptions, DownloadSummary, SessionState, TrackItem,
};

#[tauri::command]
pub async fn check_recoverable_session(
    state: State<'_, AppState>,
) -> Result<Option<SessionState>, ErrorReport> {
    state
        .state_repo
        .load_recoverable_session()
        .map_err(|e| e.to_report("Recuperación de sesión"))
}

#[tauri::command]
pub async fn start_playlist_download(
    app: AppHandle,
    playlist_title: String,
    playlist_url: String,
    browser: BrowserKind,
    cookies_file: Option<String>,
    options: DownloadOptions,
    tracks: Vec<TrackItem>,
    duplicates_skipped: usize,
    state: State<'_, AppState>,
) -> Result<DownloadSummary, ErrorReport> {
    let session = SessionState {
        active_session: true,
        paused: false,
        sleep_inhibited: true,
        playlist_title,
        playlist_url,
        browser,
        cookies_file,
        options,
        all_tracks: tracks,
        duplicates_skipped,
        downloaded_ids: Vec::new(),
        downloaded_keys: Vec::new(),
        in_progress_track_id: None,
        failed_tracks: Vec::new(),
        completed_successfully: false,
        last_updated: Utc::now().to_rfc3339(),
    };

    state
        .download
        .run_session(&app, session, false)
        .await
        .map_err(|e| e.to_report("Descarga de playlist"))
}

#[tauri::command]
pub async fn resume_saved_session(
    app: AppHandle,
    retry_failed_only: bool,
    state: State<'_, AppState>,
) -> Result<DownloadSummary, ErrorReport> {
    let session = state
        .state_repo
        .load_recoverable_session()
        .map_err(|e| e.to_report("Carga de sesión"))?
        .ok_or_else(|| {
            crate::errors::LakaiError::Unhandled("No hay ninguna sesión guardada para reanudar.".to_string())
                .to_report("Reanudar descarga")
        })?;

    state
        .download
        .run_session(&app, session, retry_failed_only)
        .await
        .map_err(|e| e.to_report("Reanudar descarga"))
}

#[tauri::command]
pub async fn pause_download(state: State<'_, AppState>) -> Result<(), ErrorReport> {
    state.download.request_pause();
    Ok(())
}

#[tauri::command]
pub async fn discard_saved_session(state: State<'_, AppState>) -> Result<(), ErrorReport> {
    state
        .state_repo
        .clear_session()
        .map_err(|e| e.to_report("Limpiar sesión"))
}
