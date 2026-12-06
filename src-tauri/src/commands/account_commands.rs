use std::path::PathBuf;
use tauri::State;

use crate::app_state::AppState;
use crate::errors::ErrorReport;
use crate::models::{AccountInfo, BrowserKind};

#[tauri::command]
pub async fn inspect_browser_account(
    browser: BrowserKind,
    cookies_file: Option<String>,
    state: State<'_, AppState>,
) -> Result<AccountInfo, ErrorReport> {
    let browser_svc = state.browser.clone();
    let cookie_path = cookies_file.map(PathBuf::from);
    tokio::task::spawn_blocking(move || {
        browser_svc.inspect_browser_account(&browser, cookie_path.as_deref())
    })
    .await
    .map_err(|e| {
        crate::errors::LakaiError::Unhandled(format!("Error en hilo de navegador: {e}"))
            .to_report("Verificación de cuenta")
    })?
    .map_err(|e| e.to_report("Verificación de cuenta"))
}
