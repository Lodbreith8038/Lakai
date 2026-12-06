use serde::{Deserialize, Serialize};

use crate::errors::ErrorCategory;
use crate::models::{BrowserKind, TrackItem};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AudioBitrate {
    #[serde(rename = "320")]
    Kbps320,
    #[serde(rename = "192")]
    Kbps192,
    #[serde(rename = "128")]
    Kbps128,
}

impl AudioBitrate {
    pub fn as_yt_dlp_quality(&self) -> &'static str {
        match self {
            Self::Kbps320 => "320K",
            Self::Kbps192 => "192K",
            Self::Kbps128 => "128K",
        }
    }

    pub fn avg_bytes_per_track(&self) -> u64 {
        match self {
            Self::Kbps320 => 7_200_000,
            Self::Kbps192 => 4_300_000,
            Self::Kbps128 => 2_900_000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadOptions {
    /// La casilla principal de audio siempre es obligatoria.
    pub include_audio: bool,
    pub bitrate: AudioBitrate,
    pub include_cover: bool,
    pub include_lyrics: bool,
    pub include_metadata: bool,
    pub skip_duplicates: bool,
    pub skip_long_mixes: bool,
    pub destination_dir: String,
    pub allow_partial_until_margin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskSpaceReport {
    pub drive_label: String,
    pub free_bytes: u64,
    pub reserved_margin_bytes: u64,
    pub usable_bytes: u64,
    pub estimated_required_bytes: u64,
    pub fits_completely: bool,
    pub estimated_fitting_tracks: usize,
    pub total_tracks: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedTrack {
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub url: String,
    pub category: ErrorCategory,
    pub category_label: String,
    pub error_message: String,
    pub technical_detail: String,
    pub reportable: bool,
    pub issue_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionState {
    pub active_session: bool,
    pub paused: bool,
    pub sleep_inhibited: bool,
    pub playlist_title: String,
    pub playlist_url: String,
    pub browser: BrowserKind,
    pub cookies_file: Option<String>,
    pub options: DownloadOptions,
    pub all_tracks: Vec<TrackItem>,
    pub duplicates_skipped: usize,
    pub downloaded_ids: Vec<String>,
    pub downloaded_keys: Vec<String>,
    pub in_progress_track_id: Option<String>,
    pub failed_tracks: Vec<FailedTrack>,
    pub completed_successfully: bool,
    pub last_updated: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgressEvent {
    pub state: String,
    pub completed_count: usize,
    pub total_count: usize,
    pub failed_count: usize,
    pub percent: f32,
    pub current_title: Option<String>,
    pub current_artist: Option<String>,
    pub current_cover_url: Option<String>,
    pub current_has_lyrics: bool,
    pub free_bytes_remaining: u64,
    pub sleep_inhibited: bool,
    pub status_text: String,
    pub failed_tracks: Vec<FailedTrack>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadSummary {
    pub saved_count: usize,
    pub duplicates_skipped: usize,
    pub failed_count: usize,
    pub destination_dir: String,
    pub bytes_used_estimate: u64,
    pub stopped_due_to_disk_margin: bool,
}
