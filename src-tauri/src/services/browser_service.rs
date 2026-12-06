use std::path::Path;
use std::process::Command;

use crate::errors::LakaiError;
use crate::models::{AccountInfo, BrowserKind};
use crate::services::DependencyService;

/// Servicio de autenticación de cuenta de YouTube leyendo cookies del navegador elegido.
#[derive(Clone)]
pub struct BrowserService {
    deps: DependencyService,
}

impl BrowserService {
    pub fn new(deps: DependencyService) -> Self {
        Self { deps }
    }

    /// Revisa las cookies del navegador seleccionado para confirmar si hay una sesión activa
    /// de YouTube / YouTube Music y extrae el identificador o canal visible.
    pub fn inspect_browser_account(
        &self,
        browser: &BrowserKind,
        cookies_file: Option<&Path>,
    ) -> Result<AccountInfo, LakaiError> {
        let yt_dlp = self
            .deps
            .resolve_binary(&crate::models::DependencyKind::YtDlp)
            .ok_or_else(|| {
                LakaiError::Dependency("yt-dlp no está disponible para leer cookies.".to_string())
            })?;

        let mut cmd = Command::new(yt_dlp);
        if let Some(file) = cookies_file {
            cmd.arg("--cookies").arg(file);
        } else {
            cmd.arg("--cookies-from-browser")
                .arg(browser.as_yt_dlp_arg());
        }

        // Consultamos rápidamente la primera pista de Me gusta (list=LM) para validar acceso privado.
        cmd.args([
            "--flat-playlist",
            "--playlist-items",
            "1",
            "--dump-single-json",
            "--no-warnings",
            "https://music.youtube.com/playlist?list=LM",
        ]);

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let output = cmd.output()?;
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        if !output.status.success() {
            let classified = LakaiError::classify_yt_dlp_error(&stderr);
            if matches!(classified, LakaiError::BrowserBlocked(_)) {
                return Ok(AccountInfo {
                    browser: browser.clone(),
                    authenticated: false,
                    account_label: None,
                    channel_handle: None,
                    blocked_by_browser_encryption: true,
                    message: format!(
                        "Windows bloqueó la lectura directa de cookies en {} (cifrado App-Bound). Ciérralo por completo, cambia a Firefox o selecciona un archivo cookies.txt.",
                        browser.display_name()
                    ),
                });
            }

            if matches!(classified, LakaiError::Network(_)) {
                return Err(classified);
            }

            return Ok(AccountInfo {
                browser: browser.clone(),
                authenticated: false,
                account_label: None,
                channel_handle: None,
                blocked_by_browser_encryption: false,
                message: format!(
                    "No se detectó una sesión activa de YouTube en {}. Inicia sesión en music.youtube.com, cierra el navegador y vuelve a intentar.",
                    browser.display_name()
                ),
            });
        }

        let json: serde_json::Value = serde_json::from_str(&stdout).unwrap_or_default();
        let entries_len = json
            .get("entries")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0);

        let channel_name = json
            .get("uploader")
            .or_else(|| json.get("channel"))
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let channel_handle = json
            .get("uploader_id")
            .or_else(|| json.get("channel_id"))
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let authenticated = entries_len > 0 || json.get("title").is_some();

        if !authenticated {
            return Ok(AccountInfo {
                browser: browser.clone(),
                authenticated: false,
                account_label: None,
                channel_handle: None,
                blocked_by_browser_encryption: false,
                message: format!(
                    "No encontramos tu lista privada de Me gusta en {}. Asegúrate de haber iniciado sesión con la cuenta correcta.",
                    browser.display_name()
                ),
            });
        }

        let label = channel_name
            .clone()
            .or_else(|| channel_handle.clone())
            .unwrap_or_else(|| format!("Sesión activa en {}", browser.display_name()));

        Ok(AccountInfo {
            browser: browser.clone(),
            authenticated: true,
            account_label: Some(label),
            channel_handle,
            blocked_by_browser_encryption: false,
            message: format!(
                "Sesión de YouTube verificada en {}.",
                browser.display_name()
            ),
        })
    }
}
