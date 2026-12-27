use std::collections::HashMap;
use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use wiregrab_core::{CaptureFilter, CapturedMedia, DownloadTask, RawNetworkEvent};

use crate::AppState;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformInfo {
    pub os: String,
    pub is_mobile: bool,
    pub download_dir: String,
    pub sniffer_engine: String,
    pub preview_base_url: String,
}

#[tauri::command]
pub async fn get_platform_info(state: State<'_, Arc<AppState>>) -> Result<PlatformInfo, String> {
    let os = std::env::consts::OS.to_string();
    let is_mobile = cfg!(any(target_os = "android", target_os = "ios"));
    let sniffer_engine = if cfg!(windows) {
        "WebView2 (ICoreWebView2 Network)".to_string()
    } else if cfg!(target_os = "android") {
        "Android WebView (shouldInterceptRequest)".to_string()
    } else {
        "Direct Probe / WebView".to_string()
    };
    let preview_base_url = if cfg!(any(windows, target_os = "android")) {
        "http://wgpreview.localhost".to_string()
    } else {
        "wgpreview://localhost".to_string()
    };

    Ok(PlatformInfo {
        os,
        is_mobile,
        download_dir: state.download_dir.to_string_lossy().to_string(),
        sniffer_engine,
        preview_base_url,
    })
}

#[tauri::command]
pub async fn open_browser_session(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    url: String,
    picker_mode: Option<bool>,
    lang: Option<String>,
) -> Result<String, String> {
    let normalized = normalize_url(&url)?;
    let picker = picker_mode.unwrap_or(false);
    let lang_str = lang.as_deref().unwrap_or("tr");

    #[cfg(windows)]
    {
        crate::sniffer_win::open_and_attach(
            &app,
            &normalized,
            state.event_tx.clone(),
            picker,
            lang_str,
        )?;
        return Ok(format!("Canlı yakalama başlatıldı: {normalized}"));
    }

    #[cfg(target_os = "android")]
    {
        let _ = (&app, &state, picker, lang_str);
        return crate::sniffer_android::open_sniffer_webview(&normalized);
    }

    #[cfg(not(any(windows, target_os = "android")))]
    {
        let _ = (&app, &state, picker, lang_str);
        Err("Gömülü ağ dinleyici bu platformda henüz aktif değil; URL Probe modunu kullanın.".into())
    }
}

#[tauri::command]
pub async fn open_browser_picker_mode(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    url: Option<String>,
    lang: Option<String>,
) -> Result<String, String> {
    let lang_str = lang.as_deref().unwrap_or("tr");

    #[cfg(windows)]
    {
        if crate::sniffer_win::set_picker_mode(&app, true, lang_str) {
            return Ok("Tarayıcı seçici modu etkinleştirildi.".to_string());
        }
        let fallback_url = url
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("https://www.google.com");
        let normalized = normalize_url(fallback_url)?;
        crate::sniffer_win::open_and_attach(
            &app,
            &normalized,
            state.event_tx.clone(),
            true,
            lang_str,
        )?;
        return Ok(format!("Tarayıcı seçici modu açıldı: {normalized}"));
    }

    #[cfg(not(windows))]
    {
        let _ = (&app, &state, url, lang_str);
        Ok("Tarayıcı seçici modu".to_string())
    }
}

#[tauri::command]
pub async fn close_browser_session(app: AppHandle) -> Result<(), String> {
    #[cfg(windows)]
    {
        crate::sniffer_win::close_browser(&app);
    }
    #[cfg(not(windows))]
    {
        let _ = app;
    }
    Ok(())
}

#[tauri::command]
pub async fn probe_media_url(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    url: String,
) -> Result<Option<CapturedMedia>, String> {
    let normalized = normalize_url(&url)?;
    let raw = state
        .downloader
        .probe_url(&normalized, HashMap::new())
        .await
        .map_err(|e| e.to_string())?;

    let captured = state.store.ingest(raw).await;
    if let Some(ref item) = captured {
        let _ = app.emit("media-captured", item);
    }
    Ok(captured)
}

#[tauri::command]
pub async fn ingest_network_event(
    state: State<'_, Arc<AppState>>,
    event: RawNetworkEvent,
) -> Result<(), String> {
    state
        .event_tx
        .send(event)
        .map_err(|e| format!("Event channel closed: {e}"))
}

#[tauri::command]
pub async fn list_captures(
    state: State<'_, Arc<AppState>>,
    filter: Option<CaptureFilter>,
) -> Result<Vec<CapturedMedia>, String> {
    Ok(state
        .store
        .list_captures(&filter.unwrap_or_default())
        .await)
}

#[tauri::command]
pub async fn clear_captures(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    state.store.clear_captures().await;
    state.preview_cache.clear().await;
    Ok(())
}

#[tauri::command]
pub async fn start_download(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    media_id: String,
) -> Result<String, String> {
    let media = state
        .store
        .get_capture(&media_id)
        .await
        .ok_or_else(|| "Yakalanan medya bulunamadı".to_string())?;

    let downloader = state.downloader.clone();
    let store = state.store.clone();
    let output_dir = state.download_dir.clone();
    let app_handle = app.clone();

    tauri::async_runtime::spawn(async move {
        let cb: wiregrab_core::ProgressCallback = Arc::new(move |task: DownloadTask| {
            let _ = app_handle.emit("download-progress", &task);
        });
        let _ = downloader
            .download_media(media, output_dir, store, Some(cb))
            .await;
    });

    Ok("İndirme başlatıldı".to_string())
}

#[tauri::command]
pub async fn list_downloads(state: State<'_, Arc<AppState>>) -> Result<Vec<DownloadTask>, String> {
    Ok(state.store.list_downloads().await)
}

#[tauri::command]
pub async fn open_external_url(url: String) -> Result<(), String> {
    let normalized = normalize_url(&url)?;
    #[cfg(windows)]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &normalized])
            .spawn()
            .map_err(|e| format!("Bağlantı açılamadı: {e}"))?;
        return Ok(());
    }
    #[cfg(not(windows))]
    {
        let _ = normalized;
        Ok(())
    }
}

fn normalize_url(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Lütfen geçerli bir URL girin.".to_string());
    }
    let with_scheme = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    url::Url::parse(&with_scheme)
        .map(|u| u.to_string())
        .map_err(|e| format!("Geçersiz URL: {e}"))
}
