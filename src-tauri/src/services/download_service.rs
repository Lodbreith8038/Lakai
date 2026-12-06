use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use chrono::Utc;
use serde_json::Value;
use tauri::{AppHandle, Emitter};

use crate::errors::LakaiError;
use crate::models::{
    BrowserKind, DependencyKind, DownloadProgressEvent, DownloadSummary,
    FailedTrack, PlaylistAnalysis, SessionState, TrackItem,
};
use crate::services::{
    DedupService, DependencyService, MetadataService, PowerService, StateService, StorageService,
};

/// Orquestador POO principal de análisis de playlists y descargas reanudables.
#[derive(Clone)]
pub struct DownloadService {
    deps: DependencyService,
    dedup: Arc<DedupService>,
    storage: StorageService,
    metadata: MetadataService,
    power: PowerService,
    state_repo: StateService,
    pause_requested: Arc<AtomicBool>,
    running_guard: Arc<Mutex<bool>>,
}

impl DownloadService {
    pub fn new(
        deps: DependencyService,
        power: PowerService,
        state_repo: StateService,
    ) -> Self {
        Self {
            deps,
            dedup: Arc::new(DedupService::new()),
            storage: StorageService::new(),
            metadata: MetadataService::new(),
            power,
            state_repo,
            pause_requested: Arc::new(AtomicBool::new(false)),
            running_guard: Arc::new(Mutex::new(false)),
        }
    }

    pub fn request_pause(&self) {
        self.pause_requested.store(true, Ordering::SeqCst);
    }

    /// Lee la playlist completa (sin descargar audio) y ejecuta deduplicación inteligente.
    pub fn analyze_playlist(
        &self,
        playlist_url: &str,
        browser: &BrowserKind,
        cookies_file: Option<&Path>,
        skip_duplicates: bool,
        skip_long_mixes: bool,
    ) -> Result<PlaylistAnalysis, LakaiError> {
        let yt_dlp = self
            .deps
            .resolve_binary(&DependencyKind::YtDlp)
            .ok_or_else(|| LakaiError::Dependency("yt-dlp no encontrado.".to_string()))?;

        let mut cmd = Command::new(yt_dlp);
        if let Some(file) = cookies_file {
            cmd.arg("--cookies").arg(file);
        } else {
            cmd.arg("--cookies-from-browser").arg(browser.as_yt_dlp_arg());
        }
        cmd.args([
            "--flat-playlist",
            "--dump-single-json",
            "--no-warnings",
            playlist_url,
        ]);

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let output = cmd.output()?;
        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr).to_string();
            return Err(LakaiError::classify_yt_dlp_error(&err));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let json: Value = serde_json::from_str(&stdout).map_err(|e| {
            LakaiError::Unhandled(format!("Respuesta JSON inválida al leer playlist: {e}"))
        })?;

        let playlist_title = json
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("Playlist")
            .to_string();
        let entries = json
            .get("entries")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        Ok(self.dedup.analyze_entries(
            playlist_title,
            playlist_url.to_string(),
            &entries,
            skip_duplicates,
            skip_long_mixes,
        ))
    }

    /// Inicia una nueva descarga o reanuda una sesión existente.
    pub async fn run_session(
        &self,
        app: &AppHandle,
        mut session: SessionState,
        retry_failed_only: bool,
    ) -> Result<DownloadSummary, LakaiError> {
        {
            let mut guard = self
                .running_guard
                .lock()
                .map_err(|_| LakaiError::Unhandled("Error bloqueando estado de descarga".to_string()))?;
            if *guard {
                return Err(LakaiError::Unhandled(
                    "Ya hay una descarga en ejecución.".to_string(),
                ));
            }
            *guard = true;
        }

        self.pause_requested.store(false, Ordering::SeqCst);
        self.power.inhibit_sleep();
        session.active_session = true;
        session.paused = false;
        session.sleep_inhibited = true;

        let result = self
            .execute_loop(app, &mut session, retry_failed_only)
            .await;

        self.power.release_sleep();
        session.sleep_inhibited = false;
        let _ = self.state_repo.save_atomic(&mut session);

        if let Ok(mut guard) = self.running_guard.lock() {
            *guard = false;
        }

        result
    }

    async fn execute_loop(
        &self,
        app: &AppHandle,
        session: &mut SessionState,
        retry_failed_only: bool,
    ) -> Result<DownloadSummary, LakaiError> {
        let dest_dir = PathBuf::from(&session.options.destination_dir);
        fs::create_dir_all(&dest_dir)?;

        let done_ids: HashSet<String> = session.downloaded_ids.iter().cloned().collect();
        let queue: Vec<TrackItem> = if retry_failed_only {
            let failed_ids: HashSet<String> = session
                .failed_tracks
                .iter()
                .map(|f| f.video_id.clone())
                .collect();
            session.failed_tracks.clear();
            session
                .all_tracks
                .iter()
                .filter(|t| failed_ids.contains(&t.video_id))
                .cloned()
                .collect()
        } else {
            session
                .all_tracks
                .iter()
                .filter(|t| !done_ids.contains(&t.video_id))
                .cloned()
                .collect()
        };

        let total_count = session.all_tracks.len();
        let per_track_est = StorageService::estimate_bytes_per_track(&session.options);
        let mut stopped_due_to_disk_margin = false;

        for track in queue {
            if self.pause_requested.load(Ordering::SeqCst) {
                session.paused = true;
                session.in_progress_track_id = None;
                self.state_repo.save_atomic(session)?;
                self.emit_progress(
                    app,
                    "paused",
                    session,
                    None,
                    0,
                    "Descarga pausada. Al volver a abrir lakai continuarás aquí.",
                );
                return Ok(self.build_summary(session, per_track_est, false));
            }

            // Control de espacio en disco antes de cada pista respetando margen de 100 MB.
            let (has_space, free_bytes) = self
                .storage
                .has_space_for_next_track(&dest_dir, per_track_est)?;
            if !has_space {
                stopped_due_to_disk_margin = true;
                session.paused = true;
                session.in_progress_track_id = None;
                self.state_repo.save_atomic(session)?;
                self.emit_progress(
                    app,
                    "disk_limit",
                    session,
                    None,
                    free_bytes,
                    "Se alcanzó el margen reservado de 100 MB libres en el disco.",
                );
                break;
            }

            // Marca pista en curso para detectar apagones bruscos si se corta la luz.
            session.in_progress_track_id = Some(track.video_id.clone());
            self.state_repo.save_atomic(session)?;
            self.emit_progress(
                app,
                "downloading",
                session,
                Some((&track, None, false)),
                free_bytes,
                &format!("Descargando {} - {}...", track.artist, track.title),
            );

            match self.process_single_track(&track, session, &dest_dir).await {
                Ok((cover_url, has_lyrics)) => {
                    session.in_progress_track_id = None;
                    session.downloaded_ids.push(track.video_id.clone());
                    session.downloaded_keys.push(track.norm_key.clone());
                    session
                        .failed_tracks
                        .retain(|f| f.video_id != track.video_id);
                    self.state_repo.save_atomic(session)?;

                    let (_, updated_free) = StorageService::resolve_free_space(&dest_dir)
                        .unwrap_or_else(|_| (String::new(), free_bytes));

                    self.emit_progress(
                        app,
                        "downloading",
                        session,
                        Some((&track, Some(cover_url), has_lyrics)),
                        updated_free,
                        &format!("Guardada: {} - {}", track.artist, track.title),
                    );
                }
                Err(err) => {
                    session.in_progress_track_id = None;
                    let report = err.to_report("Descarga de canción");
                    session.failed_tracks.push(FailedTrack {
                        video_id: track.video_id.clone(),
                        title: track.title.clone(),
                        artist: track.artist.clone(),
                        url: track.url.clone(),
                        category: report.category,
                        category_label: report.category_label,
                        error_message: report.message,
                        technical_detail: report.technical_detail,
                        reportable: report.reportable,
                        issue_url: report.issue_url,
                    });
                    self.state_repo.save_atomic(session)?;
                    self.emit_progress(
                        app,
                        "downloading",
                        session,
                        Some((&track, None, false)),
                        free_bytes,
                        &format!("Error con {} - {}", track.artist, track.title),
                    );
                }
            }
        }

        if !stopped_due_to_disk_margin && session.failed_tracks.is_empty() && session.downloaded_ids.len() >= total_count {
            session.active_session = false;
            session.paused = false;
            session.completed_successfully = true;
            session.last_updated = Utc::now().to_rfc3339();
            self.state_repo.save_atomic(session)?;
            self.emit_progress(
                app,
                "completed",
                session,
                None,
                0,
                "Descargas completadas con éxito.",
            );
        } else {
            self.emit_progress(
                app,
                "finished_with_errors",
                session,
                None,
                0,
                "Tanda finalizada con canciones pendientes en la lista de errores.",
            );
        }

        Ok(self.build_summary(session, per_track_est, stopped_due_to_disk_margin))
    }

    async fn process_single_track(
        &self,
        track: &TrackItem,
        session: &SessionState,
        dest_dir: &Path,
    ) -> Result<(String, bool), LakaiError> {
        let yt_dlp = self
            .deps
            .resolve_binary(&DependencyKind::YtDlp)
            .ok_or_else(|| LakaiError::Dependency("Falta yt-dlp.".to_string()))?;
        let ffmpeg = self
            .deps
            .resolve_binary(&DependencyKind::Ffmpeg)
            .ok_or_else(|| LakaiError::Dependency("Falta ffmpeg.".to_string()))?;
        let deno = self.deps.resolve_binary(&DependencyKind::Deno);

        let tmp_dir = dest_dir.join(".lakai_tmp");
        fs::create_dir_all(&tmp_dir)?;
        let out_template = tmp_dir.join(format!("{}.%(ext)s", track.video_id));

        let mut cmd = Command::new(yt_dlp);
        if let Some(cookies) = &session.cookies_file {
            cmd.arg("--cookies").arg(cookies);
        } else {
            cmd.arg("--cookies-from-browser")
                .arg(session.browser.as_yt_dlp_arg());
        }
        if let Some(ffmpeg_dir) = ffmpeg.parent() {
            cmd.arg("--ffmpeg-location").arg(ffmpeg_dir);
        }
        if let Some(deno_path) = deno {
            cmd.arg("--js-runtimes")
                .arg(format!("deno:{}", deno_path.display()));
        }

        cmd.args([
            "-f",
            "bestaudio/best",
            "--no-playlist",
            "--extract-audio",
            "--audio-format",
            "mp3",
            "--audio-quality",
            session.options.bitrate.as_yt_dlp_quality(),
            "--write-info-json",
            "--no-warnings",
            "-o",
        ])
        .arg(out_template)
        .arg(&track.url);

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let output = cmd.output()?;
        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr).to_string();
            return Err(LakaiError::classify_yt_dlp_error(&err));
        }

        let tmp_mp3 = tmp_dir.join(format!("{}.mp3", track.video_id));
        if !tmp_mp3.exists() || fs::metadata(&tmp_mp3)?.len() < 8 * 1024 {
            let _ = fs::remove_file(&tmp_mp3);
            return Err(LakaiError::CorruptedFile(
                "El archivo MP3 generado está vacío o incompleto.".to_string(),
            ));
        }

        let info_path = tmp_dir.join(format!("{}.info.json", track.video_id));
        let yt_info: Value = fs::read_to_string(&info_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let _ = fs::remove_file(&info_path);

        let meta = self
            .metadata
            .enrich_track(track, &yt_info, &session.options)
            .await;

        let cover_bytes = if session.options.include_cover {
            let fallback_thumb = yt_info
                .get("thumbnail")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            self.metadata
                .fetch_square_cover_jpeg(&meta.cover_url, fallback_thumb)
                .await
        } else {
            None
        };

        let safe_name = Self::sanitize_filename(&format!("{} - {}", meta.artist, meta.title));
        let final_mp3 = Self::unique_mp3_path(dest_dir, &safe_name);
        fs::rename(&tmp_mp3, &final_mp3)?;

        self.metadata.embed_into_mp3(
            &final_mp3,
            &meta,
            cover_bytes.as_deref(),
            &session.options,
        )?;

        let has_lyrics = !meta.plain_lyrics.is_empty() || !meta.synced_lyrics.is_empty();
        Ok((meta.cover_url, has_lyrics))
    }

    fn sanitize_filename(raw: &str) -> String {
        let cleaned: String = raw
            .chars()
            .filter(|c| !matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') && !c.is_control())
            .collect();
        let trimmed = cleaned.trim().trim_matches('.');
        let s: String = trimmed.chars().take(150).collect();
        if s.is_empty() {
            "Sin titulo".to_string()
        } else {
            s
        }
    }

    fn unique_mp3_path(dir: &Path, base: &str) -> PathBuf {
        let candidate = dir.join(format!("{base}.mp3"));
        if !candidate.exists() {
            return candidate;
        }
        let mut idx = 2usize;
        loop {
            let next = dir.join(format!("{base} ({idx}).mp3"));
            if !next.exists() {
                return next;
            }
            idx += 1;
        }
    }

    fn emit_progress(
        &self,
        app: &AppHandle,
        state_name: &str,
        session: &SessionState,
        current: Option<(&TrackItem, Option<String>, bool)>,
        free_bytes_remaining: u64,
        status_text: &str,
    ) {
        let total = session.all_tracks.len().max(1);
        let done = session.downloaded_ids.len();
        let pct = ((done as f32 / total as f32) * 100.0).min(100.0);

        let payload = DownloadProgressEvent {
            state: state_name.to_string(),
            completed_count: done,
            total_count: session.all_tracks.len(),
            failed_count: session.failed_tracks.len(),
            percent: pct,
            current_title: current.as_ref().map(|(t, _, _)| t.title.clone()),
            current_artist: current.as_ref().map(|(t, _, _)| t.artist.clone()),
            current_cover_url: current.as_ref().and_then(|(_, c, _)| c.clone()),
            current_has_lyrics: current.as_ref().map(|(_, _, l)| *l).unwrap_or(false),
            free_bytes_remaining,
            sleep_inhibited: session.sleep_inhibited,
            status_text: status_text.to_string(),
            failed_tracks: session.failed_tracks.clone(),
        };
        let _ = app.emit("download-progress", payload);
    }

    fn build_summary(
        &self,
        session: &SessionState,
        per_track_est: u64,
        stopped_due_to_disk_margin: bool,
    ) -> DownloadSummary {
        DownloadSummary {
            saved_count: session.downloaded_ids.len(),
            duplicates_skipped: session.duplicates_skipped,
            failed_count: session.failed_tracks.len(),
            destination_dir: session.options.destination_dir.clone(),
            bytes_used_estimate: (session.downloaded_ids.len() as u64).saturating_mul(per_track_est),
            stopped_due_to_disk_margin,
        }
    }
}
