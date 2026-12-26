use std::collections::HashMap;
use chrono::Utc;
use url::Url;
use uuid::Uuid;

use crate::models::{CapturedMedia, MediaCategory, RawNetworkEvent};

/// Domains / URL fragments that are almost always telemetry, ads, or analytics noise.
const NOISE_URL_PATTERNS: &[&str] = &[
    "google-analytics.com",
    "googletagmanager.com",
    "doubleclick.net",
    "googlesyndication.com",
    "facebook.com/tr",
    "connect.facebook.net",
    "hotjar.com",
    "sentry.io",
    "segment.io",
    "mixpanel.com",
    "clarity.ms",
    "favicon.ico",
];

const NOISE_MIME_PREFIXES: &[&str] = &[
    "text/html",
    "text/css",
    "text/javascript",
    "application/javascript",
    "application/x-javascript",
    "application/json",
    "font/",
    "application/font",
    "application/wasm",
    "text/plain",
];

const STREAM_EXTENSIONS: &[&str] = &["m3u8", "mpd", "f4m", "ism"];
const VIDEO_EXTENSIONS: &[&str] = &["mp4", "webm", "mkv", "mov", "avi", "flv", "m4v", "ts", "m4s"];
const AUDIO_EXTENSIONS: &[&str] = &["mp3", "m4a", "wav", "ogg", "aac", "flac", "opus", "weba"];
const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "svg", "avif", "bmp"];
const DOCUMENT_EXTENSIONS: &[&str] = &["pdf", "zip", "rar", "7z", "epub", "docx", "xlsx", "pptx"];

/// Inspects a raw network event and returns `Some(CapturedMedia)` if it represents
/// a downloadable media/file resource, or `None` if it is noise.
pub fn classify_event(event: &RawNetworkEvent) -> Option<CapturedMedia> {
    let url_str = event.url.trim();
    if !url_str.starts_with("http://") && !url_str.starts_with("https://") {
        return None;
    }

    // Ignore failed HTTP responses when status code is known (allow 200, 206, 304)
    if let Some(code) = event.status_code {
        if code >= 400 {
            return None;
        }
    }

    let lower_url = url_str.to_ascii_lowercase();
    if NOISE_URL_PATTERNS.iter().any(|p| lower_url.contains(p)) {
        return None;
    }

    let parsed = Url::parse(url_str).ok()?;
    let raw_mime = resolve_mime(event);
    let clean_mime = raw_mime
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();

    let ext = extract_extension(&parsed);

    // Filter out obvious web asset noise unless extension explicitly indicates media/stream
    if !clean_mime.is_empty()
        && NOISE_MIME_PREFIXES.iter().any(|p| clean_mime.starts_with(p))
        && !is_known_media_ext(ext.as_deref())
    {
        return None;
    }

    let category = detect_category(&clean_mime, ext.as_deref())?;

    // Skip tiny tracking pixels (e.g., 1x1 gif/png < 2 KB)
    let size_bytes = resolve_content_length(event);
    if category == MediaCategory::Image {
        if let Some(sz) = size_bytes {
            if sz < 2048 {
                return None;
            }
        }
    }

    let is_stream = category == MediaCategory::Stream
        || matches!(ext.as_deref(), Some("m3u8" | "mpd"));

    let filename = build_filename(&parsed, ext.as_deref(), &clean_mime, &event.response_headers);

    // Keep only useful forwarding headers
    let mut forwarded = HashMap::new();
    for (k, v) in &event.request_headers {
        let lk = k.to_ascii_lowercase();
        if matches!(
            lk.as_str(),
            "referer" | "user-agent" | "cookie" | "origin" | "authorization" | "accept"
        ) {
            forwarded.insert(k.clone(), v.clone());
        }
    }
    if !forwarded.keys().any(|k| k.eq_ignore_ascii_case("referer")) {
        if let Some(page) = &event.page_url {
            forwarded.insert("Referer".to_string(), page.clone());
        }
    }

    Some(CapturedMedia {
        id: Uuid::new_v4().to_string(),
        url: url_str.to_string(),
        filename,
        extension: ext,
        category,
        mime_type: if clean_mime.is_empty() {
            "application/octet-stream".to_string()
        } else {
            clean_mime
        },
        size_bytes,
        status_code: event.status_code,
        is_stream,
        request_headers: forwarded,
        page_url: event.page_url.clone(),
        captured_at: Utc::now(),
    })
}

fn is_known_media_ext(ext: Option<&str>) -> bool {
    match ext {
        Some(e) => {
            STREAM_EXTENSIONS.contains(&e)
                || VIDEO_EXTENSIONS.contains(&e)
                || AUDIO_EXTENSIONS.contains(&e)
                || IMAGE_EXTENSIONS.contains(&e)
                || DOCUMENT_EXTENSIONS.contains(&e)
        }
        None => false,
    }
}

fn detect_category(mime: &str, ext: Option<&str>) -> Option<MediaCategory> {
    // 1. Stream manifests first (HLS / DASH)
    if mime.contains("mpegurl")
        || mime.contains("dash+xml")
        || matches!(ext, Some(e) if STREAM_EXTENSIONS.contains(&e))
    {
        return Some(MediaCategory::Stream);
    }

    // 2. Video
    if mime.starts_with("video/") || matches!(ext, Some(e) if VIDEO_EXTENSIONS.contains(&e)) {
        return Some(MediaCategory::Video);
    }

    // 3. Audio
    if mime.starts_with("audio/") || matches!(ext, Some(e) if AUDIO_EXTENSIONS.contains(&e)) {
        return Some(MediaCategory::Audio);
    }

    // 4. Image
    if mime.starts_with("image/") || matches!(ext, Some(e) if IMAGE_EXTENSIONS.contains(&e)) {
        return Some(MediaCategory::Image);
    }

    // 5. Document / Archive
    if mime == "application/pdf"
        || mime == "application/zip"
        || mime == "application/x-rar-compressed"
        || matches!(ext, Some(e) if DOCUMENT_EXTENSIONS.contains(&e))
    {
        return Some(MediaCategory::Document);
    }

    // 6. Generic binary downloads
    if mime == "application/octet-stream" {
        return Some(MediaCategory::Other);
    }

    None
}

fn resolve_mime(event: &RawNetworkEvent) -> String {
    if let Some(m) = &event.mime_type {
        if !m.trim().is_empty() {
            return m.clone();
        }
    }
    for (k, v) in &event.response_headers {
        if k.eq_ignore_ascii_case("content-type") {
            return v.clone();
        }
    }
    String::new()
}

fn resolve_content_length(event: &RawNetworkEvent) -> Option<u64> {
    if event.content_length.is_some() {
        return event.content_length;
    }
    for (k, v) in &event.response_headers {
        if k.eq_ignore_ascii_case("content-length") {
            if let Ok(n) = v.trim().parse::<u64>() {
                return Some(n);
            }
        }
    }
    None
}

fn extract_extension(url: &Url) -> Option<String> {
    let seg = url.path_segments()?.next_back()?;
    let dot_idx = seg.rfind('.')?;
    let ext = &seg[dot_idx + 1..];
    if ext.is_empty() || ext.len() > 8 || !ext.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    Some(ext.to_ascii_lowercase())
}

fn build_filename(
    url: &Url,
    ext: Option<&str>,
    mime: &str,
    response_headers: &HashMap<String, String>,
) -> String {
    // Try Content-Disposition filename first
    for (k, v) in response_headers {
        if k.eq_ignore_ascii_case("content-disposition") {
            if let Some(name) = parse_content_disposition_filename(v) {
                return sanitize_filename(&name);
            }
        }
    }

    // Otherwise use last URL path segment
    if let Some(mut segs) = url.path_segments() {
        if let Some(last) = segs.next_back() {
            let trimmed = last.trim();
            if !trimmed.is_empty() && trimmed != "/" {
                let mut name = sanitize_filename(trimmed);
                if ext.is_none() {
                    if let Some(inferred) = ext_from_mime(mime) {
                        name.push('.');
                        name.push_str(inferred);
                    }
                }
                return name;
            }
        }
    }

    let fallback_ext = ext
        .or_else(|| ext_from_mime(mime))
        .unwrap_or("bin");
    format!("wiregrab_{}.{}", &Uuid::new_v4().to_string()[..8], fallback_ext)
}

fn parse_content_disposition_filename(header: &str) -> Option<String> {
    for part in header.split(';') {
        let trimmed = part.trim();
        if let Some(rest) = trimmed.strip_prefix("filename=") {
            let unquoted = rest.trim().trim_matches('"').trim_matches('\'');
            if !unquoted.is_empty() {
                return Some(unquoted.to_string());
            }
        }
    }
    None
}

fn ext_from_mime(mime: &str) -> Option<&'static str> {
    match mime {
        "video/mp4" => Some("mp4"),
        "video/webm" => Some("webm"),
        "video/mp2t" => Some("ts"),
        "application/vnd.apple.mpegurl" | "application/x-mpegurl" => Some("m3u8"),
        "application/dash+xml" => Some("mpd"),
        "audio/mpeg" => Some("mp3"),
        "audio/mp4" | "audio/aac" => Some("m4a"),
        "audio/ogg" => Some("ogg"),
        "audio/wav" => Some("wav"),
        "image/png" => Some("png"),
        "image/jpeg" => Some("jpg"),
        "image/webp" => Some("webp"),
        "image/gif" => Some("gif"),
        "image/svg+xml" => Some("svg"),
        "application/pdf" => Some("pdf"),
        _ => None,
    }
}

pub fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0' => '_',
            _ => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        "wiregrab_file".to_string()
    } else if trimmed.len() > 140 {
        trimmed[..140].to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_event(url: &str, mime: Option<&str>, size: Option<u64>) -> RawNetworkEvent {
        RawNetworkEvent {
            url: url.to_string(),
            method: "GET".to_string(),
            status_code: Some(200),
            mime_type: mime.map(|s| s.to_string()),
            content_length: size,
            request_headers: HashMap::new(),
            response_headers: HashMap::new(),
            page_url: Some("https://example.com/watch".to_string()),
        }
    }

    #[test]
    fn classifies_mp4_video() {
        let ev = make_event("https://cdn.example.com/media/clip.mp4?token=123", Some("video/mp4"), Some(5_000_000));
        let item = classify_event(&ev).expect("should classify mp4");
        assert_eq!(item.category, MediaCategory::Video);
        assert_eq!(item.filename, "clip.mp4");
        assert!(!item.is_stream);
        assert_eq!(item.request_headers.get("Referer").map(|s| s.as_str()), Some("https://example.com/watch"));
    }

    #[test]
    fn classifies_hls_stream() {
        let ev = make_event("https://stream.example.com/live/master.m3u8", Some("application/vnd.apple.mpegurl"), None);
        let item = classify_event(&ev).expect("should classify m3u8");
        assert_eq!(item.category, MediaCategory::Stream);
        assert!(item.is_stream);
    }

    #[test]
    fn filters_out_js_and_trackers() {
        let js = make_event("https://cdn.example.com/app.js", Some("application/javascript"), Some(120_000));
        assert!(classify_event(&js).is_none());

        let tracker = make_event("https://www.google-analytics.com/g/collect?v=2", Some("image/gif"), Some(4096));
        assert!(classify_event(&tracker).is_none());

        let pixel = make_event("https://example.com/pixel.gif", Some("image/gif"), Some(43));
        assert!(classify_event(&pixel).is_none());
    }
}
