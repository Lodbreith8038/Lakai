use std::path::PathBuf;
use tauri::State;

use crate::app_state::AppState;
use crate::errors::{ErrorReport, LakaiError};
use crate::models::{BrowserKind, DiskSpaceReport, DownloadOptions, PlaylistAnalysis};

#[tauri::command]
pub async fn analyze_playlist(
    playlist_url: String,
    browser: BrowserKind,
    cookies_file: Option<String>,
    skip_duplicates: bool,
    skip_long_mixes: bool,
    state: State<'_, AppState>,
) -> Result<PlaylistAnalysis, ErrorReport> {
    let download_svc = state.download.clone();
    let cookie_path = cookies_file.map(PathBuf::from);
    tokio::task::spawn_blocking(move || {
        download_svc.analyze_playlist(
            &playlist_url,
            &browser,
            cookie_path.as_deref(),
            skip_duplicates,
            skip_long_mixes,
        )
    })
    .await
    .map_err(|e| {
        LakaiError::Unhandled(format!("Error en hilo de análisis: {e}")).to_report("Análisis de playlist")
    })?
    .map_err(|e| e.to_report("Análisis de playlist"))
}

#[tauri::command]
pub async fn inspect_disk_space(
    total_tracks: usize,
    options: DownloadOptions,
    state: State<'_, AppState>,
) -> Result<DiskSpaceReport, ErrorReport> {
    state
        .storage
        .inspect_disk_space(total_tracks, &options)
        .map_err(|e| e.to_report("Verificación de espacio en disco"))
}
