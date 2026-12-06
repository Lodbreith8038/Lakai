use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum BrowserKind {
    Firefox,
    Chrome,
    Brave,
    Edge,
    Opera,
}

impl BrowserKind {
    pub fn as_yt_dlp_arg(&self) -> &'static str {
        match self {
            Self::Firefox => "firefox",
            Self::Chrome => "chrome",
            Self::Brave => "brave",
            Self::Edge => "edge",
            Self::Opera => "opera",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Firefox => "Firefox",
            Self::Chrome => "Chrome",
            Self::Brave => "Brave",
            Self::Edge => "Edge",
            Self::Opera => "Opera",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountInfo {
    pub browser: BrowserKind,
    pub authenticated: bool,
    pub account_label: Option<String>,
    pub channel_handle: Option<String>,
    pub blocked_by_browser_encryption: bool,
    pub message: String,
}
