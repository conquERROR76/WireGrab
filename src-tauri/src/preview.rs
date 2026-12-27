use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::Duration;

use futures_util::StreamExt;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use tauri::http::{header, Response, StatusCode};
use tokio::io::AsyncWriteExt;
use tokio::sync::{Mutex, Notify};
use wiregrab_core::{CaptureStore, CapturedMedia, MediaCategory};

const MAX_IMAGE_PREVIEW_BYTES: u64 = 15 * 1024 * 1024; // 15 MB
const MAX_VIDEO_PREVIEW_BYTES: u64 = 35 * 1024 * 1024; // 35 MB

#[derive(Debug, Clone)]
pub struct CachedPreview {
    pub path: PathBuf,
    pub mime_type: String,
}

/// Manages temporary on-disk media previews for the current session.
/// All cached files are deleted when captures are cleared or when the app exits.
pub struct PreviewCache {
    dir: RwLock<PathBuf>,
    client: reqwest::Client,
    entries: Mutex<HashMap<String, CachedPreview>>,
    inflight: Mutex<HashMap<String, Arc<Notify>>>,
}

impl PreviewCache {
    pub fn new() -> Self {
        let dir = std::env::temp_dir().join("wiregrab-previews");

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(25))
            .connect_timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::limited(8))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());

        Self {
            dir: RwLock::new(dir),
            client,
            entries: Mutex::new(HashMap::new()),
            inflight: Mutex::new(HashMap::new()),
        }
    }

    /// Initializes the session preview directory (platform-appropriate cache/temp dir)
    /// and clears any leftover files from a previous crashed run.
    pub fn init_dir(&self, base_dir: PathBuf) {
        let dir = base_dir.join("wiregrab-previews");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(mut guard) = self.dir.write() {
            *guard = dir;
        }
    }

    fn current_dir(&self) -> PathBuf {
        self.dir
            .read()
            .map(|g| g.clone())
            .unwrap_or_else(|_| std::env::temp_dir().join("wiregrab-previews"))
    }

    /// Removes all cached preview files during runtime (e.g. when user clicks Clear).
    pub async fn clear(&self) {
        self.entries.lock().await.clear();
        let dir = self.current_dir();
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
    }

    /// Removes the entire temporary preview directory on app exit.
    pub fn cleanup_on_exit(&self) {
        let dir = self.current_dir();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Returns a cached preview file for `media`, fetching it once with original headers if needed.
    pub async fn get_or_fetch(&self, media: &CapturedMedia) -> Result<CachedPreview, String> {
        loop {
            if let Some(cached) = self.entries.lock().await.get(&media.id).cloned() {
                if cached.path.exists() {
                    return Ok(cached);
                }
            }

            let wait_notify = {
                let mut inflight = self.inflight.lock().await;
                if let Some(existing) = inflight.get(&media.id) {
                    Some(existing.clone())
                } else {
                    inflight.insert(media.id.clone(), Arc::new(Notify::new()));
                    None
                }
            };

            if let Some(notify) = wait_notify {
                notify.notified().await;
                continue;
            }

            let fetch_result = self.fetch_to_disk(media).await;

            if let Ok(ref cached) = fetch_result {
                self.entries
                    .lock()
                    .await
                    .insert(media.id.clone(), cached.clone());
            }

            if let Some(notify) = self.inflight.lock().await.remove(&media.id) {
                notify.notify_waiters();
            }

            return fetch_result;
        }
    }

    async fn fetch_to_disk(&self, media: &CapturedMedia) -> Result<CachedPreview, String> {
        let max_bytes = match media.category {
            MediaCategory::Video => MAX_VIDEO_PREVIEW_BYTES,
            MediaCategory::Image => MAX_IMAGE_PREVIEW_BYTES,
            _ => return Err("Önizleme yalnızca video ve görseller için desteklenir".into()),
        };

        let mut headers = HeaderMap::new();
        let mut has_ua = false;
        for (k, v) in &media.request_headers {
            let lower = k.to_ascii_lowercase();
            // Skip hop-by-hop, range, and encoding headers so reqwest fetches cleanly
            if matches!(
                lower.as_str(),
                "host"
                    | "range"
                    | "content-length"
                    | "connection"
                    | "accept-encoding"
                    | "if-none-match"
                    | "if-modified-since"
            ) {
                continue;
            }
            if lower == "user-agent" {
                has_ua = true;
            }
            if let (Ok(name), Ok(val)) = (
                HeaderName::from_bytes(k.as_bytes()),
                HeaderValue::from_str(v),
            ) {
                headers.insert(name, val);
            }
        }
        if !has_ua {
            headers.insert(
                reqwest::header::USER_AGENT,
                HeaderValue::from_static(
                    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
                ),
            );
        }
        if !headers.contains_key(reqwest::header::REFERER) {
            if let Some(ref page_url) = media.page_url {
                if let Ok(val) = HeaderValue::from_str(page_url) {
                    headers.insert(reqwest::header::REFERER, val);
                }
            }
        }

        let resp = self
            .client
            .get(&media.url)
            .headers(headers)
            .send()
            .await
            .map_err(|e| format!("Önizleme indirilemedi: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!("HTTP {}", resp.status()));
        }

        if let Some(len) = resp.content_length() {
            if len > max_bytes {
                return Err("Önizleme boyut limitini aşıyor".into());
            }
        }

        let content_type = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.split(';').next().unwrap_or(s).trim().to_string())
            .filter(|s| !s.is_empty() && s != "application/octet-stream")
            .unwrap_or_else(|| media.mime_type.clone());

        let ext = media
            .extension
            .as_deref()
            .filter(|e| e.chars().all(|c| c.is_ascii_alphanumeric()))
            .unwrap_or("bin");

        let dir = self.current_dir();
        let _ = std::fs::create_dir_all(&dir);
        let safe_id: String = media
            .id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        let file_path = dir.join(format!("{safe_id}.{ext}"));
        let tmp_path = dir.join(format!("{safe_id}.{ext}.part"));

        let mut file = tokio::fs::File::create(&tmp_path)
            .await
            .map_err(|e| format!("Geçici dosya oluşturulamadı: {e}"))?;

        let mut stream = resp.bytes_stream();
        let mut written: u64 = 0;

        while let Some(chunk) = stream.next().await {
            let bytes = chunk.map_err(|e| format!("Akış hatası: {e}"))?;
            written += bytes.len() as u64;
            if written > max_bytes {
                drop(file);
                let _ = tokio::fs::remove_file(&tmp_path).await;
                return Err("Önizleme boyut limitini aşıyor".into());
            }
            file.write_all(&bytes)
                .await
                .map_err(|e| format!("Yazma hatası: {e}"))?;
        }

        file.flush()
            .await
            .map_err(|e| format!("Dosya kapatılamadı: {e}"))?;
        drop(file);

        tokio::fs::rename(&tmp_path, &file_path)
            .await
            .map_err(|e| format!("Dosya taşınamadı: {e}"))?;

        Ok(CachedPreview {
            path: file_path,
            mime_type: content_type,
        })
    }
}

/// Handles `wgpreview://localhost/<media_id>` (and `http://wgpreview.localhost/<media_id>`)
/// with full HTTP Range (`206 Partial Content`) support for instant video scrubbing.
pub async fn handle_preview_request(
    store: CaptureStore,
    cache: Arc<PreviewCache>,
    request: tauri::http::Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    if request.method() == tauri::http::Method::OPTIONS {
        return Response::builder()
            .status(StatusCode::NO_CONTENT)
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .header(header::ACCESS_CONTROL_ALLOW_METHODS, "GET, HEAD, OPTIONS")
            .header(header::ACCESS_CONTROL_ALLOW_HEADERS, "Range, Content-Type")
            .body(Vec::new())
            .unwrap();
    }

    let media_id = request
        .uri()
        .path()
        .trim_start_matches('/')
        .split('/')
        .next()
        .unwrap_or("")
        .to_string();

    if media_id.is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "Missing media id");
    }

    let Some(media) = store.get_capture(&media_id).await else {
        return error_response(StatusCode::NOT_FOUND, "Media not found");
    };

    let cached = match cache.get_or_fetch(&media).await {
        Ok(c) => c,
        Err(err) => return error_response(StatusCode::BAD_GATEWAY, &err),
    };

    let range_header = request
        .headers()
        .get(header::RANGE)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    let is_head = request.method() == tauri::http::Method::HEAD;

    serve_file_with_range(&cached.path, &cached.mime_type, range_header.as_deref(), is_head)
}

fn serve_file_with_range(
    path: &PathBuf,
    mime_type: &str,
    range_header: Option<&str>,
    is_head: bool,
) -> Response<Vec<u8>> {
    let mut file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(_) => return error_response(StatusCode::NOT_FOUND, "Preview file missing"),
    };

    let total_len = match file.metadata() {
        Ok(m) => m.len(),
        Err(_) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, "Metadata error"),
    };

    if total_len == 0 {
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, mime_type)
            .header(header::CONTENT_LENGTH, "0")
            .header(header::ACCEPT_RANGES, "bytes")
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .body(Vec::new())
            .unwrap();
    }

    if let Some(range_str) = range_header {
        if let Some((start, end)) = parse_byte_range(range_str, total_len) {
            let chunk_len = (end - start + 1) as usize;
            let body = if is_head {
                Vec::new()
            } else {
                let mut buf = vec![0u8; chunk_len];
                if file.seek(SeekFrom::Start(start)).is_err() || file.read_exact(&mut buf).is_err() {
                    return error_response(StatusCode::INTERNAL_SERVER_ERROR, "Read error");
                }
                buf
            };

            return Response::builder()
                .status(StatusCode::PARTIAL_CONTENT)
                .header(header::CONTENT_TYPE, mime_type)
                .header(header::ACCEPT_RANGES, "bytes")
                .header(
                    header::CONTENT_RANGE,
                    format!("bytes {start}-{end}/{total_len}"),
                )
                .header(header::CONTENT_LENGTH, chunk_len.to_string())
                .header("X-WireGrab-File-Size", total_len.to_string())
                .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
                .header(
                    header::ACCESS_CONTROL_EXPOSE_HEADERS,
                    "X-WireGrab-File-Size, Content-Length, Content-Type",
                )
                .header(header::CACHE_CONTROL, "private, max-age=300")
                .body(body)
                .unwrap();
        }
    }

    let body = if is_head {
        Vec::new()
    } else {
        let mut buf = Vec::with_capacity(total_len as usize);
        if file.read_to_end(&mut buf).is_err() {
            return error_response(StatusCode::INTERNAL_SERVER_ERROR, "Read error");
        }
        buf
    };

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime_type)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, total_len.to_string())
        .header("X-WireGrab-File-Size", total_len.to_string())
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(
            header::ACCESS_CONTROL_EXPOSE_HEADERS,
            "X-WireGrab-File-Size, Content-Length, Content-Type",
        )
        .header(header::CACHE_CONTROL, "private, max-age=300")
        .body(body)
        .unwrap()
}

fn parse_byte_range(header_val: &str, total_len: u64) -> Option<(u64, u64)> {
    let spec = header_val.strip_prefix("bytes=")?.split(',').next()?.trim();
    let (start_str, end_str) = spec.split_once('-')?;

    if start_str.is_empty() {
        // Suffix range: bytes=-500
        let suffix: u64 = end_str.parse().ok()?;
        if suffix == 0 {
            return None;
        }
        let start = total_len.saturating_sub(suffix);
        return Some((start, total_len - 1));
    }

    let start: u64 = start_str.parse().ok()?;
    if start >= total_len {
        return None;
    }

    let end = if end_str.is_empty() {
        total_len - 1
    } else {
        end_str.parse::<u64>().ok()?.min(total_len - 1)
    };

    if end < start {
        return None;
    }
    Some((start, end))
}

fn error_response(status: StatusCode, msg: &str) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(msg.as_bytes().to_vec())
        .unwrap()
}
