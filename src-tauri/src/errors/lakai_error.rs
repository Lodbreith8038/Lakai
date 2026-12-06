use serde::{Deserialize, Serialize};
use thiserror::Error;

/// URL del repositorio oficial en GitHub para reportes de errores.
pub const GITHUB_REPO_URL: &str = "https://github.com/Lodbreith8038/Lakai";

/// Categorías de error mostradas en pantalla y en la lista automática de fallos.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCategory {
    Network,
    CorruptedFile,
    UnexpectedShutdown,
    VideoUnavailable,
    BrowserBlocked,
    DiskSpace,
    Dependency,
    Unhandled,
}

impl ErrorCategory {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Network => "Error de Wi-Fi / Red",
            Self::CorruptedFile => "Archivo corrompido",
            Self::UnexpectedShutdown => "PC apagada / Corte inesperado",
            Self::VideoUnavailable => "Video no disponible en YouTube",
            Self::BrowserBlocked => "Bloqueo de cookies en navegador",
            Self::DiskSpace => "Espacio en disco insuficiente",
            Self::Dependency => "Error de dependencia",
            Self::Unhandled => "Error no controlado (Reportar en repo)",
        }
    }
}

/// DTO serializable enviado al frontend para cualquier excepción controlada o inesperada.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorReport {
    pub category: ErrorCategory,
    pub category_label: String,
    pub title: String,
    pub message: String,
    pub technical_detail: String,
    pub reportable: bool,
    pub issue_url: Option<String>,
}

/// Jerarquía tipada de excepciones de dominio (estilo POO).
#[derive(Debug, Error)]
pub enum LakaiError {
    #[error("Error de red / Wi-Fi: {0}")]
    Network(String),

    #[error("Archivo o binario corrompido: {0}")]
    CorruptedFile(String),

    #[error("Corte inesperado o apagado de PC: {0}")]
    UnexpectedShutdown(String),

    #[error("Video privado o eliminado: {0}")]
    VideoUnavailable(String),

    #[error("El navegador bloqueó el acceso a cookies: {0}")]
    BrowserBlocked(String),

    #[error("Espacio en disco insuficiente: {0}")]
    DiskSpace(String),

    #[error("Error con dependencias del sistema: {0}")]
    Dependency(String),

    #[error("Error de entrada/salida: {0}")]
    Io(#[from] std::io::Error),

    #[error("Excepción no controlada: {0}")]
    Unhandled(String),
}

impl LakaiError {
    pub fn category(&self) -> ErrorCategory {
        match self {
            Self::Network(_) => ErrorCategory::Network,
            Self::CorruptedFile(_) => ErrorCategory::CorruptedFile,
            Self::UnexpectedShutdown(_) => ErrorCategory::UnexpectedShutdown,
            Self::VideoUnavailable(_) => ErrorCategory::VideoUnavailable,
            Self::BrowserBlocked(_) => ErrorCategory::BrowserBlocked,
            Self::DiskSpace(_) => ErrorCategory::DiskSpace,
            Self::Dependency(_) => ErrorCategory::Dependency,
            Self::Io(_) | Self::Unhandled(_) => ErrorCategory::Unhandled,
        }
    }

    /// Determina si el error amerita botón directo para reportarlo en GitHub.
    pub fn is_reportable(&self) -> bool {
        matches!(
            self.category(),
            ErrorCategory::Unhandled | ErrorCategory::Dependency | ErrorCategory::CorruptedFile
        )
    }

    /// Construye un reporte legible para el usuario con enlace pre-llenado a GitHub Issues.
    pub fn to_report(&self, context: &str) -> ErrorReport {
        let category = self.category();
        let reportable = self.is_reportable();
        let technical_detail = format!("[{context}] {self}");

        let message = match &category {
            ErrorCategory::Network => {
                "No se pudo conectar por un fallo temporal de Wi-Fi o internet. Puedes reintentar cuando vuelva la conexión.".to_string()
            }
            ErrorCategory::CorruptedFile => {
                "El archivo descargado o binario quedó incompleto o dañado. Se recomienda reintentar o reparar la dependencia.".to_string()
            }
            ErrorCategory::UnexpectedShutdown => {
                "La descarga anterior se interrumpió porque la computadora se apagó o cerró inesperadamente.".to_string()
            }
            ErrorCategory::VideoUnavailable => {
                "Esta canción fue eliminada o marcada como privada por su autor en YouTube.".to_string()
            }
            ErrorCategory::BrowserBlocked => {
                "Windows o el navegador bloqueó la lectura directa de cookies (App-Bound Encryption). Prueba cerrarlo por completo o usar Firefox / inicio de sesión alternativo.".to_string()
            }
            ErrorCategory::DiskSpace => {
                "El disco alcanzó el límite reservado de 100 MB libres.".to_string()
            }
            ErrorCategory::Dependency => {
                "No se pudo verificar o descargar una herramienta requerida (ffmpeg, yt-dlp o deno).".to_string()
            }
            ErrorCategory::Unhandled => {
                "Ocurrió un error inesperado que lakai no pudo controlar automáticamente. Por favor publícalo en el repositorio para corregirlo.".to_string()
            }
        };

        let issue_url = if reportable {
            Some(Self::build_github_issue_url(
                category.label(),
                context,
                &technical_detail,
            ))
        } else {
            None
        };

        ErrorReport {
            category_label: category.label().to_string(),
            category,
            title: format!("Error en {context}"),
            message,
            technical_detail,
            reportable,
            issue_url,
        }
    }

    pub fn build_github_issue_url(title_prefix: &str, context: &str, detail: &str) -> String {
        let title = format!("[Bug] {title_prefix} en {context}");
        let body = format!(
            "### Descripción del problema\nOcurrió un error en lakai v{} ({}).\n\n### Contexto\n`{}`\n\n### Detalle técnico (sin datos privados)\n```\n{}\n```",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            context,
            detail
        );
        format!(
            "{}/issues/new?title={}&body={}",
            GITHUB_REPO_URL.trim_end_matches('/'),
            urlencoding::encode(&title),
            urlencoding::encode(&body)
        )
    }

    /// Clasifica mensajes de error crudos provenientes de yt-dlp / red.
    pub fn classify_yt_dlp_error(raw: &str) -> Self {
        let lower = raw.to_lowercase();
        if lower.contains("could not copy")
            || lower.contains("dpapi")
            || lower.contains("app-bound")
            || lower.contains("permission denied") && lower.contains("cookie")
        {
            Self::BrowserBlocked(raw.to_string())
        } else if lower.contains("failed to resolve")
            || lower.contains("timed out")
            || lower.contains("connection")
            || lower.contains("network")
            || lower.contains("ssl")
            || lower.contains("reset by peer")
            || lower.contains("temporary failure")
        {
            Self::Network(raw.to_string())
        } else if lower.contains("video unavailable")
            || lower.contains("private video")
            || lower.contains("deleted")
            || lower.contains("copyright")
            || lower.contains("not available")
        {
            Self::VideoUnavailable(raw.to_string())
        } else if lower.contains("corrupt") || lower.contains("invalid data") || lower.contains("moov atom") {
            Self::CorruptedFile(raw.to_string())
        } else {
            Self::Unhandled(raw.to_string())
        }
    }
}
