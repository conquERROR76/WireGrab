use std::collections::HashMap;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// High-level media category for captured network resources.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaCategory {
    Video,
    Stream,
    Audio,
    Image,
    Document,
    Other,
}

impl MediaCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Video => "video",
            Self::Stream => "stream",
            Self::Audio => "audio",
            Self::Image => "image",
            Self::Document => "document",
            Self::Other => "other",
        }
    }
}

/// Raw network event emitted by a platform sniffer (WebView2 on Windows, WebView on Android).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawNetworkEvent {
    pub url: String,
    pub method: String,
    pub status_code: Option<u16>,
    pub mime_type: Option<String>,
    pub content_length: Option<u64>,
    #[serde(default)]
    pub request_headers: HashMap<String, String>,
    #[serde(default)]
    pub response_headers: HashMap<String, String>,
    pub page_url: Option<String>,
}

/// Filtered, categorized media item ready to display and download.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapturedMedia {
    pub id: String,
    pub url: String,
    pub filename: String,
    pub extension: Option<String>,
    pub category: MediaCategory,
    pub mime_type: String,
    pub size_bytes: Option<u64>,
    pub status_code: Option<u16>,
    pub is_stream: bool,
    pub request_headers: HashMap<String, String>,
    pub page_url: Option<String>,
    pub captured_at: DateTime<Utc>,
}

/// Download lifecycle state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadStatus {
    Queued,
    Downloading,
    Merging,
    Completed,
    Failed,
    Cancelled,
}

/// Live progress and metadata for an active or finished download.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadTask {
    pub id: String,
    pub media_id: String,
    pub url: String,
    pub filename: String,
    pub save_path: String,
    pub status: DownloadStatus,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub segments_done: Option<usize>,
    pub segments_total: Option<usize>,
    pub error: Option<String>,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

/// Filter options for listing captured media.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureFilter {
    pub category: Option<MediaCategory>,
    pub query: Option<String>,
    pub min_size_bytes: Option<u64>,
}
