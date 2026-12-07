use std::path::PathBuf;
use tauri::{AppHandle, State};

use crate::app_state::AppState;
use crate::errors::{ErrorReport, LakaiError};
use crate::models::{AccountInfo, BrowserKind};

#[tauri::command]
pub async fn detect_default_browser(state: State<'_, AppState>) -> Result<BrowserKind, ErrorReport> {
    Ok(state.browser.detect_default_browser())
}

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
        LakaiError::Unhandled(format!("Error en hilo de navegador: {e}"))
            .to_report("Verificación de cuenta")
    })?
    .map_err(|e| e.to_report("Verificación de cuenta"))
}

#[tauri::command]
pub async fn open_integrated_login(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), ErrorReport> {
    state
        .browser
        .open_integrated_login(&app)
        .map_err(|e| e.to_report("Inicio de sesión integrado"))
}

#[tauri::command]
pub async fn capture_integrated_cookies(
    app: AppHandle,
    browser: BrowserKind,
    state: State<'_, AppState>,
) -> Result<(String, AccountInfo), ErrorReport> {
    let browser_svc = state.browser.clone();
    let app_clone = app.clone();
    // Ejecutamos en spawn_blocking para evitar deadlock de WebView2 en Windows al consultar cookies.
    let cookies_path = tokio::task::spawn_blocking(move || {
        browser_svc.capture_integrated_cookies(&app_clone)
    })
    .await
    .map_err(|e| {
        LakaiError::Unhandled(format!("Error capturando cookies WebView: {e}"))
            .to_report("Captura de sesión")
    })?
    .map_err(|e| e.to_report("Captura de sesión"))?;

    let browser_svc2 = state.browser.clone();
    let p = PathBuf::from(&cookies_path);
    let info = tokio::task::spawn_blocking(move || {
        browser_svc2.inspect_browser_account(&browser, Some(&p))
    })
    .await
    .map_err(|e| {
        LakaiError::Unhandled(format!("Error verificando cuenta capturada: {e}"))
            .to_report("Verificación de cuenta")
    })?
    .map_err(|e| e.to_report("Verificación de cuenta"))?;

    Ok((cookies_path, info))
}
