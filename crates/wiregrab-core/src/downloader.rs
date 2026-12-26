use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::Utc;
use futures_util::StreamExt;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use thiserror::Error;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

use crate::classifier::sanitize_filename;
use crate::hls::{parse_m3u8, HlsPlaylist};
use crate::models::{CapturedMedia, DownloadStatus, DownloadTask, RawNetworkEvent};
use crate::store::CaptureStore;

#[derive(Debug, Error)]
pub enum DownloadError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("HLS error: {0}")]
    Hls(String),
    #[error("HTTP status {0}")]
    BadStatus(u16),
}

pub type ProgressCallback = Arc<dyn Fn(DownloadTask) + Send + Sync>;

/// Cross-platform async downloader supporting direct HTTP files and HLS streams.
#[derive(Clone)]
pub struct Downloader {
    client: reqwest::Client,
}

impl Default for Downloader {
    fn default() -> Self {
        Self::new()
    }
}

impl Downloader {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
            .build()
            .expect("failed to build reqwest client");
        Self { client }
    }

    /// Probes a direct URL using HEAD (falling back to GET headers) and returns a RawNetworkEvent.
    pub async fn probe_url(
        &self,
        url: &str,
        extra_headers: HashMap<String, String>,
    ) -> Result<RawNetworkEvent, DownloadError> {
        let headers = build_header_map(&extra_headers);
        let resp = match self.client.head(url).headers(headers.clone()).send().await {
            Ok(r) if r.status().is_success() => r,
            _ => self.client.get(url).headers(headers).send().await?,
        };

        let status = resp.status().as_u16();
        let mut resp_headers = HashMap::new();
        for (k, v) in resp.headers() {
            if let Ok(val) = v.to_str() {
                resp_headers.insert(k.to_string(), val.to_string());
            }
        }
        let mime = resp_headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
            .map(|(_, v)| v.clone());
        let content_length = resp.content_length();

        Ok(RawNetworkEvent {
            url: resp.url().to_string(),
            method: "GET".to_string(),
            status_code: Some(status),
            mime_type: mime,
            content_length,
            request_headers: extra_headers,
            response_headers: resp_headers,
            page_url: None,
        })
    }

    /// Starts downloading a captured media item into `output_dir`.
    pub async fn download_media(
        &self,
        media: CapturedMedia,
        output_dir: PathBuf,
        store: CaptureStore,
        on_progress: Option<ProgressCallback>,
    ) -> Result<DownloadTask, DownloadError> {
        tokio::fs::create_dir_all(&output_dir).await?;

        let is_hls = media.is_stream
            && (media.extension.as_deref() == Some("m3u8")
                || media.mime_type.contains("mpegurl")
                || media.url.to_ascii_lowercase().contains(".m3u8"));

        let target_filename = if is_hls {
            let stem = Path::new(&media.filename)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("wiregrab_stream");
            format!("{}.ts", sanitize_filename(stem))
        } else {
            sanitize_filename(&media.filename)
        };

        let save_path = unique_path(&output_dir, &target_filename);
        let task_id = Uuid::new_v4().to_string();

        let task = DownloadTask {
            id: task_id.clone(),
            media_id: media.id.clone(),
            url: media.url.clone(),
            filename: save_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(&target_filename)
                .to_string(),
            save_path: save_path.to_string_lossy().to_string(),
            status: DownloadStatus::Downloading,
            downloaded_bytes: 0,
            total_bytes: media.size_bytes,
            segments_done: None,
            segments_total: None,
            error: None,
            started_at: Utc::now(),
            finished_at: None,
        };

        store.upsert_download(task.clone()).await;
        if let Some(cb) = &on_progress {
            cb(task.clone());
        }

        let result = if is_hls {
            self.download_hls(&task_id, &media, &save_path, &store, on_progress.clone())
                .await
        } else {
            self.download_direct(&task_id, &media, &save_path, &store, on_progress.clone())
                .await
        };

        match result {
            Ok(final_path) => {
                let updated = store
                    .update_download(&task_id, |t| {
                        t.status = DownloadStatus::Completed;
                        t.save_path = final_path.to_string_lossy().to_string();
                        if let Some(name) = final_path.file_name().and_then(|s| s.to_str()) {
                            t.filename = name.to_string();
                        }
                        t.finished_at = Some(Utc::now());
                    })
                    .await
                    .unwrap_or(task);
                if let Some(cb) = &on_progress {
                    cb(updated.clone());
                }
                Ok(updated)
            }
            Err(err) => {
                let err_msg = err.to_string();
                let updated = store
                    .update_download(&task_id, |t| {
                        t.status = DownloadStatus::Failed;
                        t.error = Some(err_msg.clone());
                        t.finished_at = Some(Utc::now());
                    })
                    .await;
                if let (Some(cb), Some(u)) = (&on_progress, updated) {
                    cb(u);
                }
                Err(err)
            }
        }
    }

    async fn download_direct(
        &self,
        task_id: &str,
        media: &CapturedMedia,
        save_path: &Path,
        store: &CaptureStore,
        on_progress: Option<ProgressCallback>,
    ) -> Result<PathBuf, DownloadError> {
        let headers = build_header_map(&media.request_headers);
        let resp = self.client.get(&media.url).headers(headers).send().await?;
        if !resp.status().is_success() {
            return Err(DownloadError::BadStatus(resp.status().as_u16()));
        }

        let total = resp.content_length().or(media.size_bytes);
        let mut file = File::create(save_path).await?;
        let mut stream = resp.bytes_stream();
        let mut downloaded: u64 = 0;
        let mut last_emit: u64 = 0;

        while let Some(chunk) = stream.next().await {
            let bytes = chunk?;
            file.write_all(&bytes).await?;
            downloaded += bytes.len() as u64;

            if downloaded - last_emit >= 65_536 || total.map(|t| downloaded >= t).unwrap_or(false) {
                last_emit = downloaded;
                if let Some(u) = store
                    .update_download(task_id, |t| {
                        t.downloaded_bytes = downloaded;
                        t.total_bytes = total;
                    })
                    .await
                {
                    if let Some(cb) = &on_progress {
                        cb(u);
                    }
                }
            }
        }

        file.flush().await?;
        Ok(save_path.to_path_buf())
    }

    async fn download_hls(
        &self,
        task_id: &str,
        media: &CapturedMedia,
        save_path: &Path,
        store: &CaptureStore,
        on_progress: Option<ProgressCallback>,
    ) -> Result<PathBuf, DownloadError> {
        let headers = build_header_map(&media.request_headers);
        let playlist_text = self
            .client
            .get(&media.url)
            .headers(headers.clone())
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;

        let segments = match parse_m3u8(&media.url, &playlist_text).map_err(DownloadError::Hls)? {
            HlsPlaylist::Master { best_variant_url } => {
                let sub_text = self
                    .client
                    .get(&best_variant_url)
                    .headers(headers.clone())
                    .send()
                    .await?
                    .error_for_status()?
                    .text()
                    .await?;
                match parse_m3u8(&best_variant_url, &sub_text).map_err(DownloadError::Hls)? {
                    HlsPlaylist::Media { segment_urls } => segment_urls,
                    HlsPlaylist::Master { .. } => {
                        return Err(DownloadError::Hls("Nested master playlist unsupported".into()))
                    }
                }
            }
            HlsPlaylist::Media { segment_urls } => segment_urls,
        };

        let total_segments = segments.len();
        let mut file = File::create(save_path).await?;
        let mut downloaded: u64 = 0;

        for (idx, seg_url) in segments.iter().enumerate() {
            let bytes = self
                .client
                .get(seg_url)
                .headers(headers.clone())
                .send()
                .await?
                .error_for_status()?
                .bytes()
                .await?;

            file.write_all(&bytes).await?;
            downloaded += bytes.len() as u64;

            if let Some(u) = store
                .update_download(task_id, |t| {
                    t.downloaded_bytes = downloaded;
                    t.segments_done = Some(idx + 1);
                    t.segments_total = Some(total_segments);
                })
                .await
            {
                if let Some(cb) = &on_progress {
                    cb(u);
                }
            }
        }

        file.flush().await?;
        drop(file);

        // On desktop, optionally remux .ts -> .mp4 using ffmpeg if installed
        #[cfg(not(target_os = "android"))]
        if let Some(mp4_path) = try_remux_ts_to_mp4(save_path, task_id, store, on_progress).await {
            return Ok(mp4_path);
        }

        Ok(save_path.to_path_buf())
    }
}

#[cfg(not(target_os = "android"))]
async fn try_remux_ts_to_mp4(
    ts_path: &Path,
    task_id: &str,
    store: &CaptureStore,
    on_progress: Option<ProgressCallback>,
) -> Option<PathBuf> {
    if let Some(u) = store
        .update_download(task_id, |t| {
            t.status = DownloadStatus::Merging;
        })
        .await
    {
        if let Some(cb) = &on_progress {
            cb(u);
        }
    }

    let mp4_path = ts_path.with_extension("mp4");
    let status = tokio::process::Command::new("ffmpeg")
        .args([
            "-y",
            "-i",
            ts_path.to_str()?,
            "-c",
            "copy",
            "-bsf:a",
            "aac_adtstoasc",
            mp4_path.to_str()?,
        ])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .await
        .ok()?;

    if status.success() {
        let _ = tokio::fs::remove_file(ts_path).await;
        Some(mp4_path)
    } else {
        None
    }
}

fn build_header_map(headers: &HashMap<String, String>) -> HeaderMap {
    let mut map = HeaderMap::new();
    for (k, v) in headers {
        if let (Ok(name), Ok(val)) = (
            HeaderName::from_bytes(k.as_bytes()),
            HeaderValue::from_str(v),
        ) {
            map.insert(name, val);
        }
    }
    map
}

fn unique_path(dir: &Path, filename: &str) -> PathBuf {
    let candidate = dir.join(filename);
    if !candidate.exists() {
        return candidate;
    }

    let path = Path::new(filename);
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("wiregrab");
    let ext = path.extension().and_then(|s| s.to_str());

    for n in 1..10_000 {
        let next_name = match ext {
            Some(e) => format!("{stem}_{n}.{e}"),
            None => format!("{stem}_{n}"),
        };
        let next_path = dir.join(next_name);
        if !next_path.exists() {
            return next_path;
        }
    }
    dir.join(format!("{}_{}", Uuid::new_v4(), filename))
}
