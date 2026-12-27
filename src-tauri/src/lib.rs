mod commands;
mod preview;
#[cfg(target_os = "android")]
mod sniffer_android;
#[cfg(windows)]
mod sniffer_win;

use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, RunEvent, WindowEvent};
use tokio::sync::mpsc;
use wiregrab_core::{CaptureStore, Downloader, RawNetworkEvent};

use crate::preview::PreviewCache;

/// Shared application state accessible from all Tauri commands and sniffers.
pub struct AppState {
    pub store: CaptureStore,
    pub downloader: Downloader,
    pub preview_cache: Arc<PreviewCache>,
    pub event_tx: mpsc::UnboundedSender<RawNetworkEvent>,
    pub download_dir: PathBuf,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let store = CaptureStore::new();
    let downloader = Downloader::new();
    let preview_cache = Arc::new(PreviewCache::new());
    let (event_tx, mut event_rx) = mpsc::unbounded_channel::<RawNetworkEvent>();

    let store_for_loop = store.clone();
    let store_for_proto = store.clone();
    let cache_for_proto = preview_cache.clone();
    let cache_for_window = preview_cache.clone();
    let cache_for_exit = preview_cache.clone();

    let app = tauri::Builder::default()
        .register_asynchronous_uri_scheme_protocol("wgpreview", move |_ctx, request, responder| {
            let store = store_for_proto.clone();
            let cache = cache_for_proto.clone();
            tauri::async_runtime::spawn(async move {
                let response = preview::handle_preview_request(store, cache, request).await;
                responder.respond(response);
            });
        })
        .on_window_event(move |window, event| {
            if window.label() == "main" {
                if let WindowEvent::Destroyed = event {
                    cache_for_window.cleanup_on_exit();
                }
            }
        })
        .setup(move |app| {
            let download_dir = resolve_download_dir(app.handle());
            let _ = std::fs::create_dir_all(&download_dir);

            let preview_base = app
                .path()
                .cache_dir()
                .unwrap_or_else(|_| std::env::temp_dir());
            preview_cache.init_dir(preview_base);

            app.manage(Arc::new(AppState {
                store: store.clone(),
                downloader: downloader.clone(),
                preview_cache: preview_cache.clone(),
                event_tx: event_tx.clone(),
                download_dir,
            }));

            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                while let Some(raw_event) = event_rx.recv().await {
                    if let Some(captured) = store_for_loop.ingest(raw_event).await {
                        let _ = handle.emit("media-captured", &captured);
                    }
                }
            });

            #[cfg(target_os = "android")]
            sniffer_android::register_global_sender(event_tx.clone());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::open_browser_session,
            commands::open_browser_picker_mode,
            commands::close_browser_session,
            commands::probe_media_url,
            commands::ingest_network_event,
            commands::list_captures,
            commands::clear_captures,
            commands::start_download,
            commands::list_downloads,
            commands::get_platform_info,
            commands::open_external_url,
        ])
        .build(tauri::generate_context!())
        .expect("error while building WireGrab");

    app.run(move |_app_handle, event| {
        if let RunEvent::Exit = event {
            cache_for_exit.cleanup_on_exit();
        }
    });
}

fn resolve_download_dir(app: &AppHandle) -> PathBuf {
    if let Ok(dir) = app.path().download_dir() {
        return dir.join("WireGrab");
    }
    if let Ok(dir) = app.path().app_data_dir() {
        return dir.join("downloads");
    }
    PathBuf::from("WireGrabDownloads")
}
