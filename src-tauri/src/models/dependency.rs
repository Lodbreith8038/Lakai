use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DependencyKind {
    Ffmpeg,
    YtDlp,
    Deno,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DependencyStatus {
    Ok,
    Missing,
    Corrupted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DependencyInfo {
    pub kind: DependencyKind,
    pub name: String,
    pub description: String,
    pub status: DependencyStatus,
    pub path: Option<String>,
    pub estimated_mb: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DependencyCheckResult {
    pub all_ready: bool,
    pub items: Vec<DependencyInfo>,
    pub estimated_seconds: u32,
    pub permission_notice: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DependencyProgressEvent {
    pub kind: DependencyKind,
    pub name: String,
    pub status_text: String,
    pub percent: u8,
    pub finished: bool,
}
