use tauri::{AppHandle, State};

use crate::app_state::AppState;
use crate::errors::ErrorReport;
use crate::models::DependencyCheckResult;

#[tauri::command]
pub async fn check_dependencies(
    state: State<'_, AppState>,
) -> Result<DependencyCheckResult, ErrorReport> {
    Ok(state.dependencies.check_all())
}

#[tauri::command]
pub async fn install_missing_dependencies(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DependencyCheckResult, ErrorReport> {
    state
        .dependencies
        .install_missing_or_corrupted(&app)
        .await
        .map_err(|e| e.to_report("Instalación de dependencias"))
}
