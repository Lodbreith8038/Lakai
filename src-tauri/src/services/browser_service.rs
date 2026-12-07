use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::errors::LakaiError;
use crate::models::{AccountInfo, BrowserKind};
use crate::services::DependencyService;

/// Servicio de autenticación de cuenta de YouTube:
/// 1) Detecta el navegador predeterminado de Windows.
/// 2) Lee cookies del navegador elegido.
/// 3) Respaldo integrado WebView2 dentro de lakai para Chrome/Edge con App-Bound Encryption.
#[derive(Clone)]
pub struct BrowserService {
    deps: DependencyService,
    webview_cookies_path: PathBuf,
}

impl BrowserService {
    pub fn new(deps: DependencyService) -> Self {
        let base = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("lakai");
        Self {
            deps,
            webview_cookies_path: base.join("webview_cookies.txt"),
        }
    }

    pub fn webview_cookies_path(&self) -> &Path {
        &self.webview_cookies_path
    }

    /// Detecta el navegador predeterminado en Windows leyendo el registro UserChoice.
    pub fn detect_default_browser(&self) -> BrowserKind {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            let mut cmd = Command::new("reg");
            cmd.args([
                "query",
                r"HKCU\Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https\UserChoice",
                "/v",
                "ProgId",
            ]);
            cmd.creation_flags(CREATE_NO_WINDOW);
            if let Ok(out) = cmd.output() {
                if out.status.success() {
                    let text = String::from_utf8_lossy(&out.stdout).to_lowercase();
                    if text.contains("firefox") {
                        return BrowserKind::Firefox;
                    } else if text.contains("brave") {
                        return BrowserKind::Brave;
                    } else if text.contains("msedge") || text.contains("edge") {
                        return BrowserKind::Edge;
                    } else if text.contains("opera") {
                        return BrowserKind::Opera;
                    } else if text.contains("chrome") {
                        return BrowserKind::Chrome;
                    }
                }
            }
            return BrowserKind::Chrome;
        }
        #[cfg(not(windows))]
        {
            BrowserKind::Firefox
        }
    }

    /// Abre una ventana segura de Tauri WebView2 apuntando a YouTube Music para iniciar sesión
    /// sin depender de Chrome/Edge ni disparar alertas en Windows Defender.
    pub fn open_integrated_login(&self, app: &AppHandle) -> Result<(), LakaiError> {
        if let Some(existing) = app.get_webview_window("yt-login") {
            let _ = existing.show();
            let _ = existing.set_focus();
            return Ok(());
        }

        let target: url::Url = "https://music.youtube.com"
            .parse()
            .map_err(|e: url::ParseError| LakaiError::Unhandled(e.to_string()))?;

        WebviewWindowBuilder::new(app, "yt-login", WebviewUrl::External(target))
            .title("lakai · Inicia sesión en YouTube Music")
            .inner_size(940.0, 680.0)
            .center()
            .build()
            .map_err(|e| {
                LakaiError::Unhandled(format!("No se pudo abrir la ventana de inicio de sesión: {e}"))
            })?;

        Ok(())
    }

    /// Extrae las cookies de la ventana `yt-login` (WebView2), las guarda en formato Netscape
    /// y cierra la ventana de login para verificar la cuenta con yt-dlp.
    pub fn capture_integrated_cookies(&self, app: &AppHandle) -> Result<String, LakaiError> {
        let win = app.get_webview_window("yt-login").ok_or_else(|| {
            LakaiError::BrowserBlocked(
                "La ventana de inicio de sesión ya estaba cerrada. Ábrela de nuevo e inicia sesión."
                    .to_string(),
            )
        })?;

        let mut lines = vec!["# Netscape HTTP Cookie File".to_string()];
        let mut count = 0usize;

        let urls = [
            "https://music.youtube.com",
            "https://www.youtube.com",
            "https://accounts.google.com",
        ];

        let mut seen = std::collections::HashSet::new();
        for raw_url in urls {
            let Ok(parsed) = raw_url.parse::<url::Url>() else {
                continue;
            };
            let cookies = win.cookies_for_url(parsed).map_err(|e| {
                LakaiError::Unhandled(format!("No se pudieron leer cookies del WebView: {e}"))
            })?;

            for c in cookies {
                let domain = c.domain().unwrap_or("");
                if domain.is_empty() {
                    continue;
                }
                let path = c.path().unwrap_or("/");
                let name = c.name();
                let key = format!("{domain}|{path}|{name}");
                if !seen.insert(key) {
                    continue;
                }

                let include_subdomains = if domain.starts_with('.') { "TRUE" } else { "FALSE" };
                let secure = if c.secure().unwrap_or(false) { "TRUE" } else { "FALSE" };
                let expires = c
                    .expires_datetime()
                    .map(|dt| dt.unix_timestamp().max(0))
                    .unwrap_or(0);
                let value = c.value();

                lines.push(format!(
                    "{domain}\t{include_subdomains}\t{path}\t{secure}\t{expires}\t{name}\t{value}"
                ));
                count += 1;
            }
        }

        if count == 0 {
            return Err(LakaiError::BrowserBlocked(
                "Aún no hay cookies de sesión en la ventana. Inicia sesión en tu cuenta de Google primero."
                    .to_string(),
            ));
        }

        if let Some(parent) = self.webview_cookies_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&self.webview_cookies_path, lines.join("\n"))?;

        let _ = win.close();
        Ok(self.webview_cookies_path.display().to_string())
    }

    /// Revisa las cookies del navegador seleccionado (o del archivo `cookies_file`) para confirmar
    /// si hay una sesión activa de YouTube / YouTube Music y extrae el canal visible.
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
                        "Windows bloqueó la lectura directa de cookies en {} (cifrado App-Bound). Usa el botón 'Iniciar sesión aquí dentro de lakai' abajo para conectarte en segundos sin cambiar de navegador.",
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
                    "No se detectó una sesión activa de YouTube en {}. Inicia sesión en tu navegador (y ciérralo), o usa 'Iniciar sesión aquí dentro de lakai'.",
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
                    "No encontramos tu lista privada de Me gusta en {}. Asegúrate de iniciar sesión con tu cuenta correcta.",
                    browser.display_name()
                ),
            });
        }

        let source_label = if cookies_file.is_some() {
            "sesión integrada / cookies"
        } else {
            browser.display_name()
        };

        let label = channel_name
            .clone()
            .or_else(|| channel_handle.clone())
            .unwrap_or_else(|| format!("Sesión activa ({source_label})"));

        Ok(AccountInfo {
            browser: browser.clone(),
            authenticated: true,
            account_label: Some(label),
            channel_handle,
            blocked_by_browser_encryption: false,
            message: format!("Sesión de YouTube verificada ({source_label})."),
        })
    }
}
