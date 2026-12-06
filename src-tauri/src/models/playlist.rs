use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackItem {
    pub video_id: String,
    pub url: String,
    pub raw_title: String,
    pub uploader: String,
    pub artist: String,
    pub title: String,
    pub duration_sec: Option<u64>,
    pub variant: String,
    pub norm_key: String,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateRecord {
    pub skipped_id: String,
    pub skipped_title: String,
    pub kept_id: Option<String>,
    pub kept_title: Option<String>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistAnalysis {
    pub playlist_title: String,
    pub playlist_url: String,
    pub total_found: usize,
    pub unique_count: usize,
    pub duplicates_skipped: usize,
    pub unavailable_count: usize,
    pub tracks: Vec<TrackItem>,
    pub duplicates_sample: Vec<DuplicateRecord>,
}
