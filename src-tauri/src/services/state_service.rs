use std::fs;
use std::path::PathBuf;

use chrono::Utc;

use crate::errors::{ErrorCategory, LakaiError};
use crate::models::{FailedTrack, SessionState};

/// Servicio de persistencia atómica de sesión.
/// Permite pausar y retomar descargas, y detectar apagados bruscos de la PC para añadir
/// la pista interrumpida a la lista automática de errores.
#[derive(Clone)]
pub struct StateService {
    state_path: PathBuf,
}

impl StateService {
    pub fn new() -> Self {
        let base = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("lakai");
        Self {
            state_path: base.join("session_state.json"),
        }
    }

    pub fn save_atomic(&self, state: &mut SessionState) -> Result<(), LakaiError> {
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        state.last_updated = Utc::now().to_rfc3339();
        let tmp = self.state_path.with_extension("json.tmp");
        let payload = serde_json::to_string_pretty(state)
            .map_err(|e| LakaiError::Unhandled(format!("Error serializando sesión: {e}")))?;
        fs::write(&tmp, payload)?;
        if self.state_path.exists() {
            let _ = fs::remove_file(&self.state_path);
        }
        fs::rename(&tmp, &self.state_path)?;
        Ok(())
    }

    /// Carga una sesión pendiente al iniciar la aplicación.
    /// Si había una pista `in_progress_track_id`, significa que la PC se apagó o cerró de golpe:
    /// la pasa automáticamente a `failed_tracks` con etiqueta `UnexpectedShutdown`.
    pub fn load_recoverable_session(&self) -> Result<Option<SessionState>, LakaiError> {
        if !self.state_path.exists() {
            return Ok(None);
        }
        let raw = fs::read_to_string(&self.state_path)?;
        let mut state: SessionState = serde_json::from_str(&raw).map_err(|e| {
            LakaiError::CorruptedFile(format!("Archivo de sesión anterior dañado: {e}"))
        })?;

        if !state.active_session || state.completed_successfully {
            return Ok(None);
        }

        if let Some(interrupted_id) = state.in_progress_track_id.take() {
            let already_listed = state
                .failed_tracks
                .iter()
                .any(|f| f.video_id == interrupted_id);

            if !already_listed {
                if let Some(track) = state
                    .all_tracks
                    .iter()
                    .find(|t| t.video_id == interrupted_id)
                {
                    let err = LakaiError::UnexpectedShutdown(
                        "La descarga de esta pista se cortó al apagarse o cerrarse la computadora."
                            .to_string(),
                    );
                    let report = err.to_report("Descarga en curso");
                    state.failed_tracks.push(FailedTrack {
                        video_id: track.video_id.clone(),
                        title: track.title.clone(),
                        artist: track.artist.clone(),
                        url: track.url.clone(),
                        category: ErrorCategory::UnexpectedShutdown,
                        category_label: ErrorCategory::UnexpectedShutdown.label().to_string(),
                        error_message: report.message,
                        technical_detail: report.technical_detail,
                        reportable: false,
                        issue_url: None,
                    });
                }
            }
            state.paused = true;
            state.sleep_inhibited = false;
            self.save_atomic(&mut state)?;
        }

        Ok(Some(state))
    }

    pub fn clear_session(&self) -> Result<(), LakaiError> {
        if self.state_path.exists() {
            fs::remove_file(&self.state_path)?;
        }
        Ok(())
    }
}
