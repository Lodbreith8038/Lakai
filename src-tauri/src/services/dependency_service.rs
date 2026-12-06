use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use futures_util::StreamExt;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};

use crate::errors::LakaiError;
use crate::models::{
    DependencyCheckResult, DependencyInfo, DependencyKind, DependencyProgressEvent,
    DependencyStatus,
};

const YT_DLP_WIN_URL: &str =
    "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe";
const YT_DLP_SHA256_URL: &str =
    "https://github.com/yt-dlp/yt-dlp/releases/latest/download/SHA2-256SUMS";
const FFMPEG_WIN_ZIP_URL: &str =
    "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip";
const DENO_WIN_ZIP_URL: &str =
    "https://github.com/denoland/deno/releases/latest/download/deno-x86_64-pc-windows-msvc.zip";

const MIN_BINARY_BYTES: u64 = 100 * 1024;

/// Servicio encargado de detectar, validar integridad (anti-corrupción) e instalar
/// únicamente las dependencias faltantes sin instalar copias de Python.
#[derive(Clone)]
pub struct DependencyService {
    bin_dir: PathBuf,
    http: reqwest::Client,
}

impl DependencyService {
    pub fn new() -> Self {
        let local_base = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("lakai")
            .join("bin");
        let http = reqwest::Client::builder()
            .user_agent("lakai/0.1.0 (https://github.com/lakai)")
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());

        Self {
            bin_dir: local_base,
            http,
        }
    }

    pub fn bin_dir(&self) -> &Path {
        &self.bin_dir
    }

    /// Revisa primero el PATH del sistema y luego `%LOCALAPPDATA%\lakai\bin`.
    pub fn resolve_binary(&self, kind: &DependencyKind) -> Option<PathBuf> {
        let exe_name = Self::executable_name(kind);
        let local_candidate = self.bin_dir.join(exe_name);
        if local_candidate.exists() {
            return Some(local_candidate);
        }

        if let Ok(path_var) = std::env::var("PATH") {
            for dir in std::env::split_paths(&path_var) {
                let candidate = dir.join(exe_name);
                if candidate.exists() {
                    return Some(candidate);
                }
            }
        }
        None
    }

    pub fn executable_name(kind: &DependencyKind) -> &'static str {
        if cfg!(windows) {
            match kind {
                DependencyKind::Ffmpeg => "ffmpeg.exe",
                DependencyKind::YtDlp => "yt-dlp.exe",
                DependencyKind::Deno => "deno.exe",
            }
        } else {
            match kind {
                DependencyKind::Ffmpeg => "ffmpeg",
                DependencyKind::YtDlp => "yt-dlp",
                DependencyKind::Deno => "deno",
            }
        }
    }

    /// Verifica existencia y salud real del binario (tamaño mínimo + ejecución `--version`).
    pub fn check_single(&self, kind: DependencyKind) -> DependencyInfo {
        let (name, description, estimated_mb) = match kind {
            DependencyKind::Ffmpeg => (
                "FFmpeg",
                "Procesa el audio a MP3 e incrusta la carátula y etiquetas.",
                35,
            ),
            DependencyKind::YtDlp => (
                "yt-dlp",
                "Conecta con YouTube Music, lee playlists y descarga el mejor audio.",
                18,
            ),
            DependencyKind::Deno => (
                "Deno JS",
                "Intérprete JavaScript necesario para validar pistas protegidas de YouTube.",
                42,
            ),
        };

        let resolved = self.resolve_binary(&kind);
        let status = match &resolved {
            None => DependencyStatus::Missing,
            Some(path) => {
                if Self::verify_binary_integrity(&kind, path) {
                    DependencyStatus::Ok
                } else {
                    DependencyStatus::Corrupted
                }
            }
        };

        DependencyInfo {
            kind,
            name: name.to_string(),
            description: description.to_string(),
            status,
            path: resolved.map(|p| p.display().to_string()),
            estimated_mb,
        }
    }

    fn verify_binary_integrity(kind: &DependencyKind, path: &Path) -> bool {
        let Ok(meta) = fs::metadata(path) else {
            return false;
        };
        if meta.len() < MIN_BINARY_BYTES {
            return false;
        }

        let version_arg = match kind {
            DependencyKind::Ffmpeg => "-version",
            DependencyKind::YtDlp | DependencyKind::Deno => "--version",
        };

        let mut cmd = Command::new(path);
        cmd.arg(version_arg);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        matches!(cmd.output(), Ok(out) if out.status.success())
    }

    pub fn check_all(&self) -> DependencyCheckResult {
        let items = vec![
            self.check_single(DependencyKind::Ffmpeg),
            self.check_single(DependencyKind::YtDlp),
            self.check_single(DependencyKind::Deno),
        ];

        let missing_or_corrupt: Vec<&DependencyInfo> = items
            .iter()
            .filter(|d| d.status != DependencyStatus::Ok)
            .collect();

        let total_mb: u32 = missing_or_corrupt.iter().map(|d| d.estimated_mb).sum();
        let estimated_seconds = if total_mb == 0 {
            0
        } else {
            (total_mb / 2).max(12)
        };

        DependencyCheckResult {
            all_ready: missing_or_corrupt.is_empty(),
            items,
            estimated_seconds,
            permission_notice: "Si Windows o tu Firewall solicita permisos durante la descarga o ejecución, acéptalos para evitar errores. lakai no instalará copias extra de Python.".to_string(),
        }
    }

    /// Descarga o repara únicamente las dependencias faltantes o corrompidas.
    pub async fn install_missing_or_corrupted(
        &self,
        app: &AppHandle,
    ) -> Result<DependencyCheckResult, LakaiError> {
        if !cfg!(windows) {
            // En entornos no Windows devolvemos el diagnóstico actual sin intentar bajar .exe.
            return Ok(self.check_all());
        }

        fs::create_dir_all(&self.bin_dir)?;
        let current = self.check_all();
        if current.all_ready {
            return Ok(current);
        }

        for item in current.items {
            if item.status == DependencyStatus::Ok {
                continue;
            }
            match item.kind {
                DependencyKind::YtDlp => self.install_yt_dlp(app).await?,
                DependencyKind::Deno => self.install_deno(app).await?,
                DependencyKind::Ffmpeg => self.install_ffmpeg(app).await?,
            }
        }

        let after = self.check_all();
        if !after.all_ready {
            let broken: Vec<String> = after
                .items
                .iter()
                .filter(|d| d.status != DependencyStatus::Ok)
                .map(|d| d.name.clone())
                .collect();
            return Err(LakaiError::Dependency(format!(
                "Tras instalar, estas dependencias siguen fallando o corrompidas: {}",
                broken.join(", ")
            )));
        }

        Ok(after)
    }

    fn emit_progress(app: &AppHandle, kind: DependencyKind, name: &str, text: &str, percent: u8, finished: bool) {
        let _ = app.emit(
            "dependency-progress",
            DependencyProgressEvent {
                kind,
                name: name.to_string(),
                status_text: text.to_string(),
                percent,
                finished,
            },
        );
    }

    async fn download_to_file(
        &self,
        url: &str,
        dest: &Path,
        app: &AppHandle,
        kind: DependencyKind,
        label: &str,
    ) -> Result<(), LakaiError> {
        let resp = self
            .http
            .get(url)
            .send()
            .await
            .map_err(|e| LakaiError::Network(format!("No se pudo descargar {label}: {e}")))?;

        if !resp.status().is_success() {
            return Err(LakaiError::Dependency(format!(
                "El servidor oficial devolvió HTTP {} para {label}",
                resp.status()
            )));
        }

        let total = resp.content_length().unwrap_or(0);
        let tmp_path = dest.with_extension("part");
        let mut file = fs::File::create(&tmp_path)?;
        let mut downloaded: u64 = 0;
        let mut stream = resp.bytes_stream();
        let mut last_pct: u8 = 0;

        while let Some(chunk) = stream.next().await {
            let bytes = chunk
                .map_err(|e| LakaiError::Network(format!("Corte de red descargando {label}: {e}")))?;
            file.write_all(&bytes)?;
            downloaded += bytes.len() as u64;
            if total > 0 {
                let pct = ((downloaded * 100) / total).min(99) as u8;
                if pct >= last_pct + 4 {
                    last_pct = pct;
                    Self::emit_progress(
                        app,
                        kind.clone(),
                        label,
                        &format!("Descargando {label} ({pct}%)..."),
                        pct,
                        false,
                    );
                }
            }
        }
        file.flush()?;
        drop(file);

        if dest.exists() {
            let _ = fs::remove_file(dest);
        }
        fs::rename(&tmp_path, dest)?;
        Ok(())
    }

    async fn install_yt_dlp(&self, app: &AppHandle) -> Result<(), LakaiError> {
        let dest = self.bin_dir.join("yt-dlp.exe");
        Self::emit_progress(app, DependencyKind::YtDlp, "yt-dlp", "Descargando yt-dlp.exe oficial...", 5, false);
        self.download_to_file(YT_DLP_WIN_URL, &dest, app, DependencyKind::YtDlp, "yt-dlp")
            .await?;

        // Validación SHA-256 oficial si está accesible.
        if let Ok(resp) = self.http.get(YT_DLP_SHA256_URL).send().await {
            if let Ok(sums) = resp.text().await {
                if let Some(expected) = sums
                    .lines()
                    .find(|l| l.ends_with(" yt-dlp.exe") || l.contains("yt-dlp.exe"))
                    .and_then(|l| l.split_whitespace().next())
                {
                    let actual = Self::compute_sha256(&dest)?;
                    if !actual.eq_ignore_ascii_case(expected.trim()) {
                        let _ = fs::remove_file(&dest);
                        return Err(LakaiError::CorruptedFile(
                            "El hash SHA-256 de yt-dlp.exe no coincide con el oficial.".to_string(),
                        ));
                    }
                }
            }
        }

        if !Self::verify_binary_integrity(&DependencyKind::YtDlp, &dest) {
            return Err(LakaiError::CorruptedFile(
                "yt-dlp.exe no superó la prueba de ejecución (--version).".to_string(),
            ));
        }
        Self::emit_progress(app, DependencyKind::YtDlp, "yt-dlp", "yt-dlp verificado", 100, true);
        Ok(())
    }

    async fn install_deno(&self, app: &AppHandle) -> Result<(), LakaiError> {
        let zip_path = self.bin_dir.join("deno.zip");
        let dest = self.bin_dir.join("deno.exe");
        Self::emit_progress(app, DependencyKind::Deno, "Deno JS", "Descargando Deno JS...", 5, false);
        self.download_to_file(DENO_WIN_ZIP_URL, &zip_path, app, DependencyKind::Deno, "Deno JS")
            .await?;

        Self::emit_progress(app, DependencyKind::Deno, "Deno JS", "Extrayendo deno.exe...", 95, false);
        Self::extract_file_from_zip(&zip_path, "deno.exe", &dest)?;
        let _ = fs::remove_file(&zip_path);

        if !Self::verify_binary_integrity(&DependencyKind::Deno, &dest) {
            return Err(LakaiError::CorruptedFile(
                "deno.exe quedó corrompido tras la extracción.".to_string(),
            ));
        }
        Self::emit_progress(app, DependencyKind::Deno, "Deno JS", "Deno JS verificado", 100, true);
        Ok(())
    }

    async fn install_ffmpeg(&self, app: &AppHandle) -> Result<(), LakaiError> {
        let zip_path = self.bin_dir.join("ffmpeg.zip");
        let dest = self.bin_dir.join("ffmpeg.exe");
        Self::emit_progress(app, DependencyKind::Ffmpeg, "FFmpeg", "Descargando FFmpeg oficial...", 5, false);
        self.download_to_file(FFMPEG_WIN_ZIP_URL, &zip_path, app, DependencyKind::Ffmpeg, "FFmpeg")
            .await?;

        Self::emit_progress(app, DependencyKind::Ffmpeg, "FFmpeg", "Extrayendo ffmpeg.exe...", 95, false);
        Self::extract_file_from_zip(&zip_path, "ffmpeg.exe", &dest)?;
        let _ = fs::remove_file(&zip_path);

        if !Self::verify_binary_integrity(&DependencyKind::Ffmpeg, &dest) {
            return Err(LakaiError::CorruptedFile(
                "ffmpeg.exe quedó corrompido tras la extracción.".to_string(),
            ));
        }
        Self::emit_progress(app, DependencyKind::Ffmpeg, "FFmpeg", "FFmpeg verificado", 100, true);
        Ok(())
    }

    fn extract_file_from_zip(zip_path: &Path, target_filename: &str, dest: &Path) -> Result<(), LakaiError> {
        let file = fs::File::open(zip_path)?;
        let mut archive = zip::ZipArchive::new(file)
            .map_err(|e| LakaiError::CorruptedFile(format!("Archivo ZIP dañado ({target_filename}): {e}")))?;

        for i in 0..archive.len() {
            let mut entry = archive
                .by_index(i)
                .map_err(|e| LakaiError::CorruptedFile(format!("Error leyendo entrada ZIP: {e}")))?;
            let name = entry.name().to_string();
            if name.ends_with(&format!("/{target_filename}")) || name == target_filename {
                let mut out = fs::File::create(dest)?;
                io::copy(&mut entry, &mut out)?;
                out.flush()?;
                return Ok(());
            }
        }

        Err(LakaiError::CorruptedFile(format!(
            "No se encontró {target_filename} dentro del archivo descargado."
        )))
    }

    fn compute_sha256(path: &Path) -> Result<String, LakaiError> {
        let bytes = fs::read(path)?;
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        Ok(hex::encode(hasher.finalize()))
    }
}
