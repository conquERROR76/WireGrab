use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use wiregrab_core::{
    CaptureFilter, CapturedMedia, DownloadOptions, DownloadTask, HlsInspectResult, RawNetworkEvent,
};

use crate::AppState;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformInfo {
    pub os: String,
    pub version: String,
    pub is_mobile: bool,
    pub download_dir: String,
    pub sniffer_engine: String,
    pub preview_base_url: String,
    pub bridge_port: u16,
    pub ffmpeg_available: bool,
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

    let download_dir = state
        .download_dir
        .read()
        .await
        .to_string_lossy()
        .to_string();

    Ok(PlatformInfo {
        os,
        version: env!("CARGO_PKG_VERSION").to_string(),
        is_mobile,
        download_dir,
        sniffer_engine,
        preview_base_url,
        bridge_port: crate::bridge::BRIDGE_PORT,
        ffmpeg_available: state.ffmpeg_available,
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
pub async fn inspect_hls_stream(
    state: State<'_, Arc<AppState>>,
    media_id: String,
) -> Result<HlsInspectResult, String> {
    let media = state
        .store
        .get_capture(&media_id)
        .await
        .ok_or_else(|| "Yakalanan medya bulunamadı".to_string())?;

    state
        .downloader
        .inspect_hls(&media)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn start_download(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    media_id: String,
    options: Option<DownloadOptions>,
) -> Result<String, String> {
    let media = state
        .store
        .get_capture(&media_id)
        .await
        .ok_or_else(|| "Yakalanan medya bulunamadı".to_string())?;

    let downloader = state.downloader.clone();
    let store = state.store.clone();
    let output_dir = state.download_dir.read().await.clone();
    let app_handle = app.clone();
    let opts = options.unwrap_or_default();

    tauri::async_runtime::spawn(async move {
        let cb: wiregrab_core::ProgressCallback = Arc::new(move |task: DownloadTask| {
            let _ = app_handle.emit("download-progress", &task);
        });
        let _ = downloader
            .download_media_with_options(media, output_dir, store, opts, Some(cb))
            .await;
    });

    Ok("İndirme başlatıldı".to_string())
}

#[tauri::command]
pub async fn start_batch_download(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    media_ids: Vec<String>,
) -> Result<usize, String> {
    let output_dir = state.download_dir.read().await.clone();
    let mut started = 0usize;

    for media_id in media_ids {
        if let Some(media) = state.store.get_capture(&media_id).await {
            let downloader = state.downloader.clone();
            let store = state.store.clone();
            let out = output_dir.clone();
            let app_handle = app.clone();
            tauri::async_runtime::spawn(async move {
                let cb: wiregrab_core::ProgressCallback = Arc::new(move |task: DownloadTask| {
                    let _ = app_handle.emit("download-progress", &task);
                });
                let _ = downloader
                    .download_media_with_options(
                        media,
                        out,
                        store,
                        DownloadOptions::default(),
                        Some(cb),
                    )
                    .await;
            });
            started += 1;
        }
    }

    Ok(started)
}

#[tauri::command]
pub async fn cancel_download(
    state: State<'_, Arc<AppState>>,
    task_id: String,
) -> Result<bool, String> {
    Ok(state.downloader.cancel_download(&task_id).await)
}

#[tauri::command]
pub async fn pause_download(
    state: State<'_, Arc<AppState>>,
    task_id: String,
) -> Result<bool, String> {
    Ok(state.downloader.pause_download(&task_id).await)
}

#[tauri::command]
pub async fn resume_or_retry_download(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    task_id: String,
) -> Result<String, String> {
    let task = state
        .store
        .get_download(&task_id)
        .await
        .ok_or_else(|| "İndirme görevi bulunamadı".to_string())?;

    let downloader = state.downloader.clone();
    let store = state.store.clone();
    let app_handle = app.clone();

    tauri::async_runtime::spawn(async move {
        let cb: wiregrab_core::ProgressCallback = Arc::new(move |t: DownloadTask| {
            let _ = app_handle.emit("download-progress", &t);
        });
        let _ = downloader
            .resume_or_retry_download(task, store, Some(cb))
            .await;
    });

    Ok("İndirme devam ettiriliyor".to_string())
}

#[tauri::command]
pub async fn remove_download(
    state: State<'_, Arc<AppState>>,
    task_id: String,
) -> Result<(), String> {
    let _ = state.downloader.cancel_download(&task_id).await;
    state.store.remove_download(&task_id).await;
    Ok(())
}

#[tauri::command]
pub async fn clear_finished_downloads(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    state.store.clear_finished_downloads().await;
    Ok(())
}

#[tauri::command]
pub async fn mux_media_pair(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    video_media_id: String,
    audio_media_id: String,
    custom_filename: Option<String>,
) -> Result<String, String> {
    #[cfg(not(target_os = "android"))]
    {
        let video = state
            .store
            .get_capture(&video_media_id)
            .await
            .ok_or_else(|| "Video medyası bulunamadı".to_string())?;
        let audio = state
            .store
            .get_capture(&audio_media_id)
            .await
            .ok_or_else(|| "Ses medyası bulunamadı".to_string())?;

        let downloader = state.downloader.clone();
        let store = state.store.clone();
        let output_dir = state.download_dir.read().await.clone();
        let app_handle = app.clone();

        tauri::async_runtime::spawn(async move {
            let cb: wiregrab_core::ProgressCallback = Arc::new(move |t: DownloadTask| {
                let _ = app_handle.emit("download-progress", &t);
            });
            let _ = downloader
                .mux_video_audio_media(video, audio, output_dir, custom_filename, store, Some(cb))
                .await;
        });

        return Ok("Video + Ses birleştirme başlatıldı".to_string());
    }

    #[cfg(target_os = "android")]
    {
        let _ = (&app, &state, video_media_id, audio_media_id, custom_filename);
        Err("FFmpeg birleştirme yalnızca masaüstü sürümde desteklenir.".into())
    }
}

#[tauri::command]
pub async fn set_download_dir(
    state: State<'_, Arc<AppState>>,
    path: String,
) -> Result<String, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("Geçerli bir klasör yolu girin.".into());
    }
    let pb = PathBuf::from(trimmed);
    tokio::fs::create_dir_all(&pb)
        .await
        .map_err(|e| format!("Klasör oluşturulamadı: {e}"))?;

    *state.download_dir.write().await = pb.clone();
    state.save_settings().await;
    Ok(pb.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn choose_download_dir(state: State<'_, Arc<AppState>>) -> Result<Option<String>, String> {
    #[cfg(windows)]
    {
        let current = state.download_dir.read().await.to_string_lossy().to_string();
        let selected = tokio::task::spawn_blocking(move || {
            let script = format!(
                "Add-Type -AssemblyName System.Windows.Forms; \
                 $dlg = New-Object System.Windows.Forms.FolderBrowserDialog; \
                 $dlg.Description = 'WireGrab'; \
                 $dlg.SelectedPath = '{}'; \
                 if ($dlg.ShowDialog() -eq 'OK') {{ Write-Output $dlg.SelectedPath }}",
                current.replace('\'', "''")
            );
            let output = std::process::Command::new("powershell")
                .args(["-NoProfile", "-STA", "-Command", &script])
                .output()
                .ok()?;
            let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if text.is_empty() {
                None
            } else {
                Some(text)
            }
        })
        .await
        .map_err(|e| e.to_string())?;

        if let Some(dir) = selected {
            let pb = PathBuf::from(&dir);
            let _ = tokio::fs::create_dir_all(&pb).await;
            *state.download_dir.write().await = pb;
            state.save_settings().await;
            return Ok(Some(dir));
        }
        return Ok(None);
    }

    #[cfg(not(windows))]
    {
        let _ = state;
        Ok(None)
    }
}

#[tauri::command]
pub async fn reveal_in_folder(path: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new("explorer")
            .arg(format!("/select,{}", path))
            .spawn()
            .map_err(|e| format!("Klasör açılamadı: {e}"))?;
        return Ok(());
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Ok(())
    }
}

#[tauri::command]
pub async fn open_file(path: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &path])
            .spawn()
            .map_err(|e| format!("Dosya açılamadı: {e}"))?;
        return Ok(());
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Ok(())
    }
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
