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
    Paused,
    Merging,
    Completed,
    Failed,
    Cancelled,
}

/// Optional parameters when starting a download.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadOptions {
    pub custom_filename: Option<String>,
    pub variant_url: Option<String>,
    pub audio_url: Option<String>,
    #[serde(default)]
    pub extract_audio: bool,
    pub audio_format: Option<String>,
}

/// A single HLS quality variant from a master playlist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HlsVariant {
    pub url: String,
    pub bandwidth: u64,
    pub resolution: Option<String>,
    pub codecs: Option<String>,
    pub audio_group: Option<String>,
    pub label: String,
}

/// An alternate HLS audio track (`#EXT-X-MEDIA:TYPE=AUDIO`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HlsAudioTrack {
    pub group_id: String,
    pub name: String,
    pub language: Option<String>,
    pub url: String,
    pub is_default: bool,
}

/// Detailed inspection result for an HLS stream.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HlsInspectResult {
    pub is_master: bool,
    pub variants: Vec<HlsVariant>,
    pub audio_tracks: Vec<HlsAudioTrack>,
    pub segment_count: Option<usize>,
    pub is_encrypted: bool,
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
    #[serde(default)]
    pub speed_bytes_per_sec: Option<u64>,
    #[serde(default)]
    pub eta_seconds: Option<u64>,
    #[serde(default)]
    pub can_resume: bool,
    #[serde(default)]
    pub request_headers: HashMap<String, String>,
    #[serde(default)]
    pub is_stream: bool,
    #[serde(default)]
    pub extension: Option<String>,
    #[serde(default)]
    pub mime_type: String,
    #[serde(default)]
    pub options: DownloadOptions,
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
    #[serde(default)]
    pub hide_segments: bool,
}
