use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;

use chrono::Utc;
use futures_util::stream::{self, StreamExt};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, RANGE};
use thiserror::Error;
use tokio::fs::{File, OpenOptions};
use tokio::io::AsyncWriteExt;
use tokio::sync::{Mutex, Semaphore};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::classifier::sanitize_filename;
use crate::dash::{parse_mpd, DashTrackPlan};
use crate::hls::{decrypt_aes128_cbc, parse_m3u8, sequence_to_iv, HlsPlaylist, HlsSegment};
use crate::models::{
    CapturedMedia, DownloadOptions, DownloadStatus, DownloadTask, HlsInspectResult, RawNetworkEvent,
};
use crate::store::CaptureStore;

const DEFAULT_MAX_CONCURRENT_DOWNLOADS: usize = 3;
const HLS_SEGMENT_CONCURRENCY: usize = 6;

#[derive(Debug, Error)]
pub enum DownloadError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("HLS error: {0}")]
    Hls(String),
    #[error("DASH error: {0}")]
    Dash(String),
    #[error("FFmpeg error: {0}")]
    Ffmpeg(String),
    #[error("HTTP status {0}")]
    BadStatus(u16),
    #[error("Download cancelled")]
    Cancelled,
    #[error("Download paused")]
    Paused,
}

pub type ProgressCallback = Arc<dyn Fn(DownloadTask) + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StopReason {
    Cancel,
    Pause,
}

struct ActiveControl {
    token: CancellationToken,
    reason: Arc<Mutex<Option<StopReason>>>,
}

/// Cross-platform async downloader supporting direct HTTP (with Range resume),
/// parallel HLS (with quality selection & AES-128), DASH (.mpd), and FFmpeg mux/extract.
#[derive(Clone)]
pub struct Downloader {
    client: reqwest::Client,
    queue_semaphore: Arc<Semaphore>,
    controls: Arc<Mutex<HashMap<String, ActiveControl>>>,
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
        Self {
            client,
            queue_semaphore: Arc::new(Semaphore::new(DEFAULT_MAX_CONCURRENT_DOWNLOADS)),
            controls: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Signals an active/queued download to cancel.
    pub async fn cancel_download(&self, task_id: &str) -> bool {
        let map = self.controls.lock().await;
        if let Some(ctrl) = map.get(task_id) {
            *ctrl.reason.lock().await = Some(StopReason::Cancel);
            ctrl.token.cancel();
            return true;
        }
        false
    }

    /// Signals an active download to pause (preserving partial file for HTTP Range resume).
    pub async fn pause_download(&self, task_id: &str) -> bool {
        let map = self.controls.lock().await;
        if let Some(ctrl) = map.get(task_id) {
            *ctrl.reason.lock().await = Some(StopReason::Pause);
            ctrl.token.cancel();
            return true;
        }
        false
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

    /// Inspects an HLS `.m3u8` URL to list quality variants, audio tracks, and encryption info.
    pub async fn inspect_hls(
        &self,
        media: &CapturedMedia,
    ) -> Result<HlsInspectResult, DownloadError> {
        let headers = build_header_map(&media.request_headers);
        let text = self
            .client
            .get(&media.url)
            .headers(headers)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;

        match parse_m3u8(&media.url, &text).map_err(DownloadError::Hls)? {
            HlsPlaylist::Master {
                variants,
                audio_tracks,
                ..
            } => Ok(HlsInspectResult {
                is_master: true,
                variants,
                audio_tracks,
                segment_count: None,
                is_encrypted: false,
            }),
            HlsPlaylist::Media {
                segments,
                is_encrypted,
                ..
            } => Ok(HlsInspectResult {
                is_master: false,
                variants: Vec::new(),
                audio_tracks: Vec::new(),
                segment_count: Some(segments.len()),
                is_encrypted,
            }),
        }
    }

    /// Starts downloading a captured media item into `output_dir` with optional customization.
    pub async fn download_media_with_options(
        &self,
        media: CapturedMedia,
        output_dir: PathBuf,
        store: CaptureStore,
        options: DownloadOptions,
        on_progress: Option<ProgressCallback>,
    ) -> Result<DownloadTask, DownloadError> {
        tokio::fs::create_dir_all(&output_dir).await?;

        let is_hls = is_hls_media(&media);
        let is_dash = is_dash_media(&media);

        let base_name = options
            .custom_filename
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&media.filename);

        let target_filename = if is_hls {
            let stem = Path::new(base_name)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("wiregrab_stream");
            format!("{}.ts", sanitize_filename(stem))
        } else if is_dash {
            let stem = Path::new(base_name)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("wiregrab_dash");
            format!("{}.mp4", sanitize_filename(stem))
        } else {
            sanitize_filename(base_name)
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
            status: DownloadStatus::Queued,
            downloaded_bytes: 0,
            total_bytes: media.size_bytes,
            segments_done: None,
            segments_total: None,
            speed_bytes_per_sec: None,
            eta_seconds: None,
            can_resume: !is_hls && !is_dash,
            request_headers: media.request_headers.clone(),
            is_stream: media.is_stream,
            extension: media.extension.clone(),
            mime_type: media.mime_type.clone(),
            options: options.clone(),
            error: None,
            started_at: Utc::now(),
            finished_at: None,
        };

        store.upsert_download(task.clone()).await;
        if let Some(cb) = &on_progress {
            cb(task.clone());
        }

        self.execute_task(task, media, save_path, store, options, false, on_progress)
            .await
    }

    /// Backwards-compatible wrapper with default options.
    pub async fn download_media(
        &self,
        media: CapturedMedia,
        output_dir: PathBuf,
        store: CaptureStore,
        on_progress: Option<ProgressCallback>,
    ) -> Result<DownloadTask, DownloadError> {
        self.download_media_with_options(
            media,
            output_dir,
            store,
            DownloadOptions::default(),
            on_progress,
        )
        .await
    }

    /// Resumes a paused direct HTTP download or retries a failed/cancelled download.
    pub async fn resume_or_retry_download(
        &self,
        task: DownloadTask,
        store: CaptureStore,
        on_progress: Option<ProgressCallback>,
    ) -> Result<DownloadTask, DownloadError> {
        let save_path = PathBuf::from(&task.save_path);
        if let Some(parent) = save_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let media = CapturedMedia {
            id: task.media_id.clone(),
            url: task.url.clone(),
            filename: task.filename.clone(),
            extension: task.extension.clone(),
            category: if task.is_stream {
                crate::models::MediaCategory::Stream
            } else {
                crate::models::MediaCategory::Video
            },
            mime_type: task.mime_type.clone(),
            size_bytes: task.total_bytes,
            status_code: Some(200),
            is_stream: task.is_stream,
            request_headers: task.request_headers.clone(),
            page_url: None,
            captured_at: task.started_at,
        };

        let is_resume = task.status == DownloadStatus::Paused
            && task.can_resume
            && save_path.exists()
            && !is_hls_media(&media)
            && !is_dash_media(&media);

        let updated = store
            .update_download(&task.id, |t| {
                t.status = DownloadStatus::Queued;
                t.error = None;
                t.finished_at = None;
                if !is_resume {
                    t.downloaded_bytes = 0;
                    t.segments_done = None;
                }
            })
            .await
            .unwrap_or(task.clone());

        if let Some(cb) = &on_progress {
            cb(updated.clone());
        }

        let opts = updated.options.clone();
        self.execute_task(updated, media, save_path, store, opts, is_resume, on_progress)
            .await
    }

    /// Downloads two captured items (video + audio) and muxes them into a single MP4 via FFmpeg (desktop).
    #[cfg(not(target_os = "android"))]
    pub async fn mux_video_audio_media(
        &self,
        video_media: CapturedMedia,
        audio_media: CapturedMedia,
        output_dir: PathBuf,
        custom_filename: Option<String>,
        store: CaptureStore,
        on_progress: Option<ProgressCallback>,
    ) -> Result<DownloadTask, DownloadError> {
        tokio::fs::create_dir_all(&output_dir).await?;
        let base_stem = custom_filename
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .and_then(|s| Path::new(s).file_stem().and_then(|x| x.to_str()))
            .or_else(|| Path::new(&video_media.filename).file_stem().and_then(|s| s.to_str()))
            .unwrap_or("wiregrab_muxed");
        let final_name = format!("{}_muxed.mp4", sanitize_filename(base_stem));
        let final_path = unique_path(&output_dir, &final_name);

        let task_id = Uuid::new_v4().to_string();
        let task = DownloadTask {
            id: task_id.clone(),
            media_id: video_media.id.clone(),
            url: video_media.url.clone(),
            filename: final_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(&final_name)
                .to_string(),
            save_path: final_path.to_string_lossy().to_string(),
            status: DownloadStatus::Downloading,
            downloaded_bytes: 0,
            total_bytes: match (video_media.size_bytes, audio_media.size_bytes) {
                (Some(v), Some(a)) => Some(v + a),
                _ => None,
            },
            segments_done: Some(0),
            segments_total: Some(2),
            speed_bytes_per_sec: None,
            eta_seconds: None,
            can_resume: false,
            request_headers: video_media.request_headers.clone(),
            is_stream: false,
            extension: Some("mp4".to_string()),
            mime_type: "video/mp4".to_string(),
            options: DownloadOptions::default(),
            error: None,
            started_at: Utc::now(),
            finished_at: None,
        };
        store.upsert_download(task.clone()).await;
        if let Some(cb) = &on_progress {
            cb(task.clone());
        }

        let tmp_dir = output_dir.join(format!(".wg_mux_{}", &task_id[..8]));
        tokio::fs::create_dir_all(&tmp_dir).await?;
        let vid_tmp = tmp_dir.join("video_part.bin");
        let aud_tmp = tmp_dir.join("audio_part.bin");

        let token = CancellationToken::new();
        let res: Result<PathBuf, DownloadError> = async {
            let v_bytes = self
                .fetch_file_simple(&video_media.url, &video_media.request_headers, &vid_tmp, &token)
                .await?;
            if let Some(u) = store
                .update_download(&task_id, |t| {
                    t.downloaded_bytes = v_bytes;
                    t.segments_done = Some(1);
                })
                .await
            {
                if let Some(cb) = &on_progress {
                    cb(u);
                }
            }

            let a_bytes = self
                .fetch_file_simple(&audio_media.url, &audio_media.request_headers, &aud_tmp, &token)
                .await?;
            if let Some(u) = store
                .update_download(&task_id, |t| {
                    t.downloaded_bytes = v_bytes + a_bytes;
                    t.segments_done = Some(2);
                    t.status = DownloadStatus::Merging;
                })
                .await
            {
                if let Some(cb) = &on_progress {
                    cb(u);
                }
            }

            mux_files_ffmpeg(&vid_tmp, &aud_tmp, &final_path).await?;
            Ok(final_path.clone())
        }
        .await;

        let _ = tokio::fs::remove_dir_all(&tmp_dir).await;

        match res {
            Ok(path) => {
                let updated = store
                    .update_download(&task_id, |t| {
                        t.status = DownloadStatus::Completed;
                        t.save_path = path.to_string_lossy().to_string();
                        t.finished_at = Some(Utc::now());
                    })
                    .await
                    .unwrap_or(task);
                store.persist_history().await;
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
                store.persist_history().await;
                if let (Some(cb), Some(u)) = (&on_progress, updated) {
                    cb(u);
                }
                Err(err)
            }
        }
    }

    async fn execute_task(
        &self,
        task: DownloadTask,
        media: CapturedMedia,
        save_path: PathBuf,
        store: CaptureStore,
        options: DownloadOptions,
        is_resume: bool,
        on_progress: Option<ProgressCallback>,
    ) -> Result<DownloadTask, DownloadError> {
        let task_id = task.id.clone();
        let token = CancellationToken::new();
        let reason = Arc::new(Mutex::new(None));

        {
            let mut map = self.controls.lock().await;
            map.insert(
                task_id.clone(),
                ActiveControl {
                    token: token.clone(),
                    reason: reason.clone(),
                },
            );
        }

        // Wait for a download queue slot (respecting cancellation while queued)
        let permit = tokio::select! {
            _ = token.cancelled() => {
                self.controls.lock().await.remove(&task_id);
                return self.finalize_stopped(&task_id, &reason, &store, on_progress).await;
            }
            p = self.queue_semaphore.clone().acquire_owned() => {
                p.map_err(|_| DownloadError::Cancelled)?
            }
        };

        if let Some(u) = store
            .update_download(&task_id, |t| {
                t.status = DownloadStatus::Downloading;
            })
            .await
        {
            if let Some(cb) = &on_progress {
                cb(u);
            }
        }

        let is_hls = is_hls_media(&media);
        let is_dash = is_dash_media(&media);

        let result = if is_hls {
            self.download_hls(
                &task_id,
                &media,
                &save_path,
                &options,
                &store,
                &token,
                on_progress.clone(),
            )
            .await
        } else if is_dash {
            self.download_dash(
                &task_id,
                &media,
                &save_path,
                &store,
                &token,
                on_progress.clone(),
            )
            .await
        } else {
            self.download_direct(
                &task_id,
                &media,
                &save_path,
                is_resume,
                &store,
                &token,
                on_progress.clone(),
            )
            .await
        };

        drop(permit);
        self.controls.lock().await.remove(&task_id);

        // Optional desktop audio extraction (MP3 / M4A)
        #[cfg(not(target_os = "android"))]
        let result = match result {
            Ok(downloaded_path) if options.extract_audio => {
                let fmt = options.audio_format.as_deref().unwrap_or("mp3");
                if let Some(u) = store
                    .update_download(&task_id, |t| {
                        t.status = DownloadStatus::Merging;
                        t.speed_bytes_per_sec = None;
                        t.eta_seconds = None;
                    })
                    .await
                {
                    if let Some(cb) = &on_progress {
                        cb(u);
                    }
                }
                extract_audio_ffmpeg(&downloaded_path, fmt).await
            }
            other => other,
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
                        t.speed_bytes_per_sec = None;
                        t.eta_seconds = Some(0);
                        t.finished_at = Some(Utc::now());
                    })
                    .await
                    .unwrap_or(task);
                store.persist_history().await;
                if let Some(cb) = &on_progress {
                    cb(updated.clone());
                }
                Ok(updated)
            }
            Err(DownloadError::Cancelled) | Err(DownloadError::Paused) => {
                self.finalize_stopped(&task_id, &reason, &store, on_progress)
                    .await
            }
            Err(err) => {
                if token.is_cancelled() {
                    return self
                        .finalize_stopped(&task_id, &reason, &store, on_progress)
                        .await;
                }
                let err_msg = err.to_string();
                let updated = store
                    .update_download(&task_id, |t| {
                        t.status = DownloadStatus::Failed;
                        t.error = Some(err_msg.clone());
                        t.speed_bytes_per_sec = None;
                        t.eta_seconds = None;
                        t.finished_at = Some(Utc::now());
                    })
                    .await;
                store.persist_history().await;
                if let (Some(cb), Some(u)) = (&on_progress, updated) {
                    cb(u);
                }
                Err(err)
            }
        }
    }

    async fn finalize_stopped(
        &self,
        task_id: &str,
        reason: &Arc<Mutex<Option<StopReason>>>,
        store: &CaptureStore,
        on_progress: Option<ProgressCallback>,
    ) -> Result<DownloadTask, DownloadError> {
        let stop = reason.lock().await.unwrap_or(StopReason::Cancel);
        let new_status = match stop {
            StopReason::Pause => DownloadStatus::Paused,
            StopReason::Cancel => DownloadStatus::Cancelled,
        };
        let updated = store
            .update_download(task_id, |t| {
                t.status = new_status.clone();
                t.speed_bytes_per_sec = None;
                t.eta_seconds = None;
                if new_status == DownloadStatus::Cancelled {
                    t.finished_at = Some(Utc::now());
                }
            })
            .await;
        store.persist_history().await;
        if let (Some(cb), Some(u)) = (&on_progress, updated) {
            cb(u);
        }
        match stop {
            StopReason::Pause => Err(DownloadError::Paused),
            StopReason::Cancel => Err(DownloadError::Cancelled),
        }
    }

    async fn download_direct(
        &self,
        task_id: &str,
        media: &CapturedMedia,
        save_path: &Path,
        is_resume: bool,
        store: &CaptureStore,
        token: &CancellationToken,
        on_progress: Option<ProgressCallback>,
    ) -> Result<PathBuf, DownloadError> {
        let mut headers = build_header_map(&media.request_headers);
        let existing_len = if is_resume && save_path.exists() {
            tokio::fs::metadata(save_path)
                .await
                .map(|m| m.len())
                .unwrap_or(0)
        } else {
            0
        };

        if existing_len > 0 {
            if let Ok(val) = HeaderValue::from_str(&format!("bytes={existing_len}-")) {
                headers.insert(RANGE, val);
            }
        }

        let resp = tokio::select! {
            _ = token.cancelled() => return Err(DownloadError::Cancelled),
            r = self.client.get(&media.url).headers(headers).send() => r?,
        };

        let status = resp.status().as_u16();
        if !resp.status().is_success() {
            return Err(DownloadError::BadStatus(status));
        }

        let actually_resumed = existing_len > 0 && status == 206;
        let start_offset = if actually_resumed { existing_len } else { 0 };
        let total = resp
            .content_length()
            .map(|c| c + start_offset)
            .or(media.size_bytes);

        let mut file = if actually_resumed {
            OpenOptions::new().append(true).open(save_path).await?
        } else {
            File::create(save_path).await?
        };

        let mut stream = resp.bytes_stream();
        let mut downloaded: u64 = start_offset;
        let mut last_emit_bytes: u64 = start_offset;
        let mut last_emit_time = Instant::now();
        let mut session_bytes: u64 = 0;
        let session_start = Instant::now();

        loop {
            let next_chunk = tokio::select! {
                _ = token.cancelled() => {
                    let _ = file.flush().await;
                    return Err(DownloadError::Cancelled);
                }
                c = stream.next() => c,
            };

            let Some(chunk) = next_chunk else {
                break;
            };
            let bytes = chunk?;
            file.write_all(&bytes).await?;
            let n = bytes.len() as u64;
            downloaded += n;
            session_bytes += n;

            let elapsed_since_emit = last_emit_time.elapsed().as_millis();
            if downloaded - last_emit_bytes >= 65_536
                || elapsed_since_emit >= 250
                || total.map(|t| downloaded >= t).unwrap_or(false)
            {
                last_emit_bytes = downloaded;
                last_emit_time = Instant::now();

                let total_elapsed = session_start.elapsed().as_secs_f64().max(0.05);
                let speed = (session_bytes as f64 / total_elapsed) as u64;
                let eta = total.and_then(|t| {
                    if speed > 0 && t > downloaded {
                        Some((t - downloaded) / speed)
                    } else {
                        None
                    }
                });

                if let Some(u) = store
                    .update_download(task_id, |t| {
                        t.downloaded_bytes = downloaded;
                        t.total_bytes = total;
                        t.speed_bytes_per_sec = Some(speed);
                        t.eta_seconds = eta;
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
        options: &DownloadOptions,
        store: &CaptureStore,
        token: &CancellationToken,
        on_progress: Option<ProgressCallback>,
    ) -> Result<PathBuf, DownloadError> {
        let headers = build_header_map(&media.request_headers);

        // Determine target playlist URL (either user-selected variant or main URL)
        let target_playlist_url = options.variant_url.as_deref().unwrap_or(&media.url);

        let playlist_text = tokio::select! {
            _ = token.cancelled() => return Err(DownloadError::Cancelled),
            r = self.fetch_text(target_playlist_url, &headers) => r?,
        };

        let (init_map_url, segments) = match parse_m3u8(target_playlist_url, &playlist_text)
            .map_err(DownloadError::Hls)?
        {
            HlsPlaylist::Master {
                best_variant_url, ..
            } => {
                let sub_text = tokio::select! {
                    _ = token.cancelled() => return Err(DownloadError::Cancelled),
                    r = self.fetch_text(&best_variant_url, &headers) => r?,
                };
                match parse_m3u8(&best_variant_url, &sub_text).map_err(DownloadError::Hls)? {
                    HlsPlaylist::Media {
                        init_map_url,
                        segments,
                        ..
                    } => (init_map_url, segments),
                    HlsPlaylist::Master { .. } => {
                        return Err(DownloadError::Hls(
                            "Nested master playlist unsupported".into(),
                        ))
                    }
                }
            }
            HlsPlaylist::Media {
                init_map_url,
                segments,
                ..
            } => (init_map_url, segments),
        };

        // Download video/main HLS segments in parallel
        self.download_hls_segments_parallel(
            task_id,
            init_map_url.as_deref(),
            &segments,
            &headers,
            save_path,
            store,
            token,
            on_progress.clone(),
        )
        .await?;

        // If user selected a separate audio playlist (from #EXT-X-MEDIA), download & mux it on desktop
        #[cfg(not(target_os = "android"))]
        if let Some(audio_playlist_url) = options.audio_url.as_deref().filter(|s| !s.is_empty()) {
            let audio_text = self.fetch_text(audio_playlist_url, &headers).await?;
            if let Ok(HlsPlaylist::Media {
                init_map_url: a_init,
                segments: a_segs,
                ..
            }) = parse_m3u8(audio_playlist_url, &audio_text)
            {
                let audio_tmp = save_path.with_extension("wg_audio.ts");
                self.download_hls_segments_parallel(
                    task_id,
                    a_init.as_deref(),
                    &a_segs,
                    &headers,
                    &audio_tmp,
                    store,
                    token,
                    on_progress.clone(),
                )
                .await?;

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

                let mp4_path = save_path.with_extension("mp4");
                if mux_files_ffmpeg(save_path, &audio_tmp, &mp4_path)
                    .await
                    .is_ok()
                {
                    let _ = tokio::fs::remove_file(save_path).await;
                    let _ = tokio::fs::remove_file(&audio_tmp).await;
                    return Ok(mp4_path);
                }
                let _ = tokio::fs::remove_file(&audio_tmp).await;
            }
        }

        // On desktop, optionally remux .ts -> .mp4 using ffmpeg if installed
        #[cfg(not(target_os = "android"))]
        if let Some(mp4_path) = try_remux_ts_to_mp4(save_path, task_id, store, on_progress).await {
            return Ok(mp4_path);
        }

        Ok(save_path.to_path_buf())
    }

    #[allow(clippy::too_many_arguments)]
    async fn download_hls_segments_parallel(
        &self,
        task_id: &str,
        init_map_url: Option<&str>,
        segments: &[HlsSegment],
        headers: &HeaderMap,
        save_path: &Path,
        store: &CaptureStore,
        token: &CancellationToken,
        on_progress: Option<ProgressCallback>,
    ) -> Result<(), DownloadError> {
        let total_segments = segments.len();
        let key_cache: Arc<Mutex<HashMap<String, Vec<u8>>>> = Arc::new(Mutex::new(HashMap::new()));
        let done_count = Arc::new(AtomicUsize::new(0));
        let downloaded_bytes = Arc::new(AtomicU64::new(0));
        let start_time = Instant::now();

        let init_bytes = if let Some(init_url) = init_map_url {
            let b = self.fetch_bytes(init_url, headers).await?;
            downloaded_bytes.fetch_add(b.len() as u64, Ordering::Relaxed);
            Some(b)
        } else {
            None
        };

        let client = self.client.clone();
        let headers_arc = Arc::new(headers.clone());
        let store_clone = store.clone();
        let task_id_owned = task_id.to_string();

        let indexed_segments: Vec<(usize, HlsSegment)> =
            segments.iter().cloned().enumerate().collect();

        let mut results: Vec<(usize, Vec<u8>)> = Vec::with_capacity(total_segments);

        let mut futs = stream::iter(indexed_segments)
            .map(|(idx, seg)| {
                let client = client.clone();
                let headers = headers_arc.clone();
                let key_cache = key_cache.clone();
                let done_count = done_count.clone();
                let downloaded_bytes = downloaded_bytes.clone();
                let store = store_clone.clone();
                let on_progress = on_progress.clone();
                let task_id = task_id_owned.clone();
                let token = token.clone();

                async move {
                    if token.is_cancelled() {
                        return Err(DownloadError::Cancelled);
                    }
                    let raw = tokio::select! {
                        _ = token.cancelled() => return Err(DownloadError::Cancelled),
                        r = async {
                            client
                                .get(&seg.url)
                                .headers((*headers).clone())
                                .send()
                                .await?
                                .error_for_status()?
                                .bytes()
                                .await
                        } => r?,
                    };

                    let final_bytes = if let Some(key_info) = &seg.key {
                        if key_info.method == "AES-128" {
                            let key_bytes = {
                                let cached = key_cache.lock().await.get(&key_info.uri).cloned();
                                if let Some(k) = cached {
                                    k
                                } else {
                                    let fetched = client
                                        .get(&key_info.uri)
                                        .headers((*headers).clone())
                                        .send()
                                        .await?
                                        .error_for_status()?
                                        .bytes()
                                        .await?
                                        .to_vec();
                                    key_cache
                                        .lock()
                                        .await
                                        .insert(key_info.uri.clone(), fetched.clone());
                                    fetched
                                }
                            };
                            let iv = key_info.iv.unwrap_or_else(|| sequence_to_iv(seg.sequence));
                            decrypt_aes128_cbc(&raw, &key_bytes, iv).map_err(DownloadError::Hls)?
                        } else {
                            raw.to_vec()
                        }
                    } else {
                        raw.to_vec()
                    };

                    let done = done_count.fetch_add(1, Ordering::Relaxed) + 1;
                    let total_dl =
                        downloaded_bytes.fetch_add(final_bytes.len() as u64, Ordering::Relaxed)
                            + final_bytes.len() as u64;

                    let elapsed = start_time.elapsed().as_secs_f64().max(0.05);
                    let speed = (total_dl as f64 / elapsed) as u64;
                    let eta = if done > 0 && done < total_segments {
                        let secs_per_seg = elapsed / done as f64;
                        Some(((total_segments - done) as f64 * secs_per_seg) as u64)
                    } else {
                        Some(0)
                    };

                    if let Some(u) = store
                        .update_download(&task_id, |t| {
                            t.downloaded_bytes = total_dl;
                            t.segments_done = Some(done);
                            t.segments_total = Some(total_segments);
                            t.speed_bytes_per_sec = Some(speed);
                            t.eta_seconds = eta;
                        })
                        .await
                    {
                        if let Some(cb) = &on_progress {
                            cb(u);
                        }
                    }

                    Ok((idx, final_bytes))
                }
            })
            .buffer_unordered(HLS_SEGMENT_CONCURRENCY);

        while let Some(res) = futs.next().await {
            results.push(res?);
        }

        // Sort segments back into exact playlist order and write to file
        results.sort_by_key(|(idx, _)| *idx);
        let mut file = File::create(save_path).await?;
        if let Some(init) = init_bytes {
            file.write_all(&init).await?;
        }
        for (_, chunk) in results {
            file.write_all(&chunk).await?;
        }
        file.flush().await?;
        Ok(())
    }

    async fn download_dash(
        &self,
        task_id: &str,
        media: &CapturedMedia,
        save_path: &Path,
        store: &CaptureStore,
        token: &CancellationToken,
        on_progress: Option<ProgressCallback>,
    ) -> Result<PathBuf, DownloadError> {
        let headers = build_header_map(&media.request_headers);
        let xml_body = tokio::select! {
            _ = token.cancelled() => return Err(DownloadError::Cancelled),
            r = self.fetch_text(&media.url, &headers) => r?,
        };

        let plan = parse_mpd(&media.url, &xml_body).map_err(DownloadError::Dash)?;

        let total_segments = plan
            .video
            .as_ref()
            .map(|v| v.segment_urls.len())
            .unwrap_or(0)
            + plan
                .audio
                .as_ref()
                .map(|a| a.segment_urls.len())
                .unwrap_or(0);

        let done_counter = Arc::new(AtomicUsize::new(0));
        let bytes_counter = Arc::new(AtomicU64::new(0));
        let start_time = Instant::now();

        match (plan.video, plan.audio) {
            (Some(vid), Some(aud)) => {
                let vid_tmp = save_path.with_extension("wg_vid.m4s");
                let aud_tmp = save_path.with_extension("wg_aud.m4s");

                self.download_dash_track(
                    task_id,
                    &vid,
                    &headers,
                    &vid_tmp,
                    total_segments,
                    &done_counter,
                    &bytes_counter,
                    start_time,
                    store,
                    token,
                    on_progress.clone(),
                )
                .await?;

                self.download_dash_track(
                    task_id,
                    &aud,
                    &headers,
                    &aud_tmp,
                    total_segments,
                    &done_counter,
                    &bytes_counter,
                    start_time,
                    store,
                    token,
                    on_progress.clone(),
                )
                .await?;

                #[cfg(not(target_os = "android"))]
                {
                    if let Some(u) = store
                        .update_download(task_id, |t| {
                            t.status = DownloadStatus::Merging;
                            t.speed_bytes_per_sec = None;
                            t.eta_seconds = None;
                        })
                        .await
                    {
                        if let Some(cb) = &on_progress {
                            cb(u);
                        }
                    }

                    if mux_files_ffmpeg(&vid_tmp, &aud_tmp, save_path)
                        .await
                        .is_ok()
                    {
                        let _ = tokio::fs::remove_file(&vid_tmp).await;
                        let _ = tokio::fs::remove_file(&aud_tmp).await;
                        return Ok(save_path.to_path_buf());
                    }
                }

                // Fallback (Android or no ffmpeg): keep video track at save_path
                let _ = tokio::fs::rename(&vid_tmp, save_path).await;
                let _ = tokio::fs::remove_file(&aud_tmp).await;
                Ok(save_path.to_path_buf())
            }
            (Some(track), None) | (None, Some(track)) => {
                self.download_dash_track(
                    task_id,
                    &track,
                    &headers,
                    save_path,
                    total_segments,
                    &done_counter,
                    &bytes_counter,
                    start_time,
                    store,
                    token,
                    on_progress,
                )
                .await?;
                Ok(save_path.to_path_buf())
            }
            (None, None) => Err(DownloadError::Dash("No tracks found in MPD".into())),
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn download_dash_track(
        &self,
        task_id: &str,
        track: &DashTrackPlan,
        headers: &HeaderMap,
        dest_path: &Path,
        total_segments: usize,
        done_counter: &Arc<AtomicUsize>,
        bytes_counter: &Arc<AtomicU64>,
        start_time: Instant,
        store: &CaptureStore,
        token: &CancellationToken,
        on_progress: Option<ProgressCallback>,
    ) -> Result<(), DownloadError> {
        let init_bytes = if let Some(init_url) = &track.init_url {
            let b = self.fetch_bytes(init_url, headers).await?;
            bytes_counter.fetch_add(b.len() as u64, Ordering::Relaxed);
            Some(b)
        } else {
            None
        };

        let client = self.client.clone();
        let headers_arc = Arc::new(headers.clone());
        let indexed: Vec<(usize, String)> =
            track.segment_urls.iter().cloned().enumerate().collect();

        let mut results: Vec<(usize, Vec<u8>)> = Vec::with_capacity(indexed.len());
        let mut futs = stream::iter(indexed)
            .map(|(idx, seg_url)| {
                let client = client.clone();
                let headers = headers_arc.clone();
                let done_counter = done_counter.clone();
                let bytes_counter = bytes_counter.clone();
                let store = store.clone();
                let on_progress = on_progress.clone();
                let task_id = task_id.to_string();
                let token = token.clone();

                async move {
                    if token.is_cancelled() {
                        return Err(DownloadError::Cancelled);
                    }
                    let raw = tokio::select! {
                        _ = token.cancelled() => return Err(DownloadError::Cancelled),
                        r = async {
                            client
                                .get(&seg_url)
                                .headers((*headers).clone())
                                .send()
                                .await?
                                .error_for_status()?
                                .bytes()
                                .await
                        } => r?,
                    };

                    let done = done_counter.fetch_add(1, Ordering::Relaxed) + 1;
                    let total_dl = bytes_counter.fetch_add(raw.len() as u64, Ordering::Relaxed)
                        + raw.len() as u64;
                    let elapsed = start_time.elapsed().as_secs_f64().max(0.05);
                    let speed = (total_dl as f64 / elapsed) as u64;
                    let eta = if done > 0 && done < total_segments {
                        Some(((total_segments - done) as f64 * (elapsed / done as f64)) as u64)
                    } else {
                        Some(0)
                    };

                    if let Some(u) = store
                        .update_download(&task_id, |t| {
                            t.downloaded_bytes = total_dl;
                            t.segments_done = Some(done);
                            t.segments_total = Some(total_segments);
                            t.speed_bytes_per_sec = Some(speed);
                            t.eta_seconds = eta;
                        })
                        .await
                    {
                        if let Some(cb) = &on_progress {
                            cb(u);
                        }
                    }

                    Ok((idx, raw.to_vec()))
                }
            })
            .buffer_unordered(HLS_SEGMENT_CONCURRENCY);

        while let Some(res) = futs.next().await {
            results.push(res?);
        }

        results.sort_by_key(|(idx, _)| *idx);
        let mut file = File::create(dest_path).await?;
        if let Some(init) = init_bytes {
            file.write_all(&init).await?;
        }
        for (_, chunk) in results {
            file.write_all(&chunk).await?;
        }
        file.flush().await?;
        Ok(())
    }

    async fn fetch_text(&self, url: &str, headers: &HeaderMap) -> Result<String, DownloadError> {
        let text = self
            .client
            .get(url)
            .headers(headers.clone())
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;
        Ok(text)
    }

    async fn fetch_bytes(&self, url: &str, headers: &HeaderMap) -> Result<Vec<u8>, DownloadError> {
        let bytes = self
            .client
            .get(url)
            .headers(headers.clone())
            .send()
            .await?
            .error_for_status()?
            .bytes()
            .await?;
        Ok(bytes.to_vec())
    }

    #[cfg(not(target_os = "android"))]
    async fn fetch_file_simple(
        &self,
        url: &str,
        req_headers: &HashMap<String, String>,
        dest: &Path,
        token: &CancellationToken,
    ) -> Result<u64, DownloadError> {
        let headers = build_header_map(req_headers);
        let resp = tokio::select! {
            _ = token.cancelled() => return Err(DownloadError::Cancelled),
            r = self.client.get(url).headers(headers).send() => r?,
        };
        if !resp.status().is_success() {
            return Err(DownloadError::BadStatus(resp.status().as_u16()));
        }
        let mut file = File::create(dest).await?;
        let mut stream = resp.bytes_stream();
        let mut total = 0u64;
        while let Some(chunk) = stream.next().await {
            let b = chunk?;
            file.write_all(&b).await?;
            total += b.len() as u64;
        }
        file.flush().await?;
        Ok(total)
    }
}

fn is_hls_media(media: &CapturedMedia) -> bool {
    media.is_stream
        && (media.extension.as_deref() == Some("m3u8")
            || media.mime_type.contains("mpegurl")
            || media.url.to_ascii_lowercase().contains(".m3u8"))
}

fn is_dash_media(media: &CapturedMedia) -> bool {
    media.is_stream
        && (media.extension.as_deref() == Some("mpd")
            || media.mime_type.contains("dash+xml")
            || media.url.to_ascii_lowercase().contains(".mpd"))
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
            t.speed_bytes_per_sec = None;
            t.eta_seconds = None;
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

#[cfg(not(target_os = "android"))]
async fn mux_files_ffmpeg(
    video_path: &Path,
    audio_path: &Path,
    out_path: &Path,
) -> Result<(), DownloadError> {
    let status = tokio::process::Command::new("ffmpeg")
        .args([
            "-y",
            "-i",
            video_path.to_str().unwrap_or_default(),
            "-i",
            audio_path.to_str().unwrap_or_default(),
            "-c",
            "copy",
            "-movflags",
            "+faststart",
            out_path.to_str().unwrap_or_default(),
        ])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .await
        .map_err(|e| DownloadError::Ffmpeg(format!("FFmpeg başlatılamadı (kurulu mu?): {e}")))?;

    if status.success() {
        Ok(())
    } else {
        Err(DownloadError::Ffmpeg(
            "FFmpeg video + ses birleştirme başarısız oldu".into(),
        ))
    }
}

#[cfg(not(target_os = "android"))]
async fn extract_audio_ffmpeg(input_path: &Path, format: &str) -> Result<PathBuf, DownloadError> {
    let ext = if format.eq_ignore_ascii_case("m4a") {
        "m4a"
    } else {
        "mp3"
    };
    let out_path = input_path.with_extension(ext);
    let mut cmd = tokio::process::Command::new("ffmpeg");
    cmd.args(["-y", "-i", input_path.to_str().unwrap_or_default(), "-vn"]);
    if ext == "mp3" {
        cmd.args(["-c:a", "libmp3lame", "-q:a", "2"]);
    } else {
        cmd.args(["-c:a", "aac", "-b:a", "192k"]);
    }
    cmd.arg(out_path.to_str().unwrap_or_default())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());

    let status = cmd
        .status()
        .await
        .map_err(|e| DownloadError::Ffmpeg(format!("FFmpeg başlatılamadı (kurulu mu?): {e}")))?;

    if status.success() {
        if out_path != input_path {
            let _ = tokio::fs::remove_file(input_path).await;
        }
        Ok(out_path)
    } else {
        Err(DownloadError::Ffmpeg("Ses çıkarma başarısız oldu".into()))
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
