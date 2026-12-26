use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use tokio::sync::mpsc::UnboundedSender;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2HttpRequestHeaders, ICoreWebView2HttpResponseHeaders,
    ICoreWebView2WebResourceResponseReceivedEventArgs, ICoreWebView2_2,
};
use webview2_com::WebResourceResponseReceivedEventHandler;
use windows_core::{Interface, BOOL, PWSTR};
use wiregrab_core::RawNetworkEvent;

const BROWSER_WINDOW_LABEL: &str = "wiregrab-browser";

/// Opens (or navigates) a dedicated WebView2 browser window and hooks
/// `WebResourceResponseReceived` to capture all live network traffic.
pub fn open_and_attach(
    app: &AppHandle,
    target_url: &str,
    tx: UnboundedSender<RawNetworkEvent>,
) -> Result<(), String> {
    let parsed_url: url::Url = target_url
        .parse()
        .map_err(|e| format!("Geçersiz URL: {e}"))?;

    if let Some(existing) = app.get_webview_window(BROWSER_WINDOW_LABEL) {
        let _ = existing.navigate(parsed_url);
        let _ = existing.set_focus();
        return Ok(());
    }

    let browser = WebviewWindowBuilder::new(
        app,
        BROWSER_WINDOW_LABEL,
        WebviewUrl::External(parsed_url),
    )
    .title("WireGrab Browser — Canlı Ağ Dinleme Aktif")
    .inner_size(1100.0, 720.0)
    .build()
    .map_err(|e| format!("Tarayıcı penceresi açılamadı: {e}"))?;

    let current_page = Arc::new(Mutex::new(Some(target_url.to_string())));

    browser
        .with_webview(move |platform_webview| unsafe {
            let controller = platform_webview.controller();
            let Ok(webview) = controller.CoreWebView2() else {
                return;
            };
            let Ok(webview2) = webview.cast::<ICoreWebView2_2>() else {
                return;
            };

            let tx_clone = tx.clone();
            let page_clone = current_page.clone();

            let handler = WebResourceResponseReceivedEventHandler::create(Box::new(
                move |sender, args: Option<ICoreWebView2WebResourceResponseReceivedEventArgs>| {
                    let Some(args) = args else {
                        return Ok(());
                    };

                    // Track top-level page URL if available
                    if let Some(wv) = sender {
                        let mut src = PWSTR::null();
                        if wv.Source(&mut src).is_ok() && !src.is_null() {
                            if let Ok(s) = src.to_string() {
                                if let Ok(mut guard) = page_clone.lock() {
                                    *guard = Some(s);
                                }
                            }
                        }
                    }

                    let Ok(request) = args.Request() else {
                        return Ok(());
                    };
                    let Ok(response) = args.Response() else {
                        return Ok(());
                    };

                    let mut uri_ptr = PWSTR::null();
                    let url = if request.Uri(&mut uri_ptr).is_ok() && !uri_ptr.is_null() {
                        uri_ptr.to_string().unwrap_or_default()
                    } else {
                        return Ok(());
                    };

                    let mut method_ptr = PWSTR::null();
                    let method = if request.Method(&mut method_ptr).is_ok() && !method_ptr.is_null() {
                        method_ptr.to_string().unwrap_or_else(|_| "GET".to_string())
                    } else {
                        "GET".to_string()
                    };

                    let mut status_code: i32 = 0;
                    let status = if response.StatusCode(&mut status_code).is_ok() {
                        Some(status_code as u16)
                    } else {
                        None
                    };

                    let request_headers = request
                        .Headers()
                        .map(|h| extract_request_headers(&h))
                        .unwrap_or_default();

                    let response_headers = response
                        .Headers()
                        .map(|h| extract_response_headers(&h))
                        .unwrap_or_default();

                    let mime_type = response_headers
                        .iter()
                        .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
                        .map(|(_, v)| v.clone());

                    let content_length = response_headers
                        .iter()
                        .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
                        .and_then(|(_, v)| v.trim().parse::<u64>().ok());

                    let page_url = page_clone.lock().ok().and_then(|g| g.clone());

                    let _ = tx_clone.send(RawNetworkEvent {
                        url,
                        method,
                        status_code: status,
                        mime_type,
                        content_length,
                        request_headers,
                        response_headers,
                        page_url,
                    });

                    Ok(())
                },
            ));

            let mut token = 0i64;
            let _ = webview2.add_WebResourceResponseReceived(&handler, &mut token);
        })
        .map_err(|e| format!("WebView2 dinleyicisi bağlanamadı: {e}"))?;

    Ok(())
}

pub fn close_browser(app: &AppHandle) {
    if let Some(win) = app.get_webview_window(BROWSER_WINDOW_LABEL) {
        let _ = win.close();
    }
}

unsafe fn extract_request_headers(
    headers: &ICoreWebView2HttpRequestHeaders,
) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Ok(iter) = headers.GetIterator() else {
        return map;
    };
    loop {
        let mut has_current = BOOL(0);
        if iter.HasCurrentHeader(&mut has_current).is_err() || !has_current.as_bool() {
            break;
        }
        let mut name = PWSTR::null();
        let mut value = PWSTR::null();
        if iter.GetCurrentHeader(&mut name, &mut value).is_ok() {
            if let (Ok(k), Ok(v)) = (name.to_string(), value.to_string()) {
                map.insert(k, v);
            }
        }
        let mut moved = BOOL(0);
        if iter.MoveNext(&mut moved).is_err() || !moved.as_bool() {
            break;
        }
    }
    map
}

unsafe fn extract_response_headers(
    headers: &ICoreWebView2HttpResponseHeaders,
) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Ok(iter) = headers.GetIterator() else {
        return map;
    };
    loop {
        let mut has_current = BOOL(0);
        if iter.HasCurrentHeader(&mut has_current).is_err() || !has_current.as_bool() {
            break;
        }
        let mut name = PWSTR::null();
        let mut value = PWSTR::null();
        if iter.GetCurrentHeader(&mut name, &mut value).is_ok() {
            if let (Ok(k), Ok(v)) = (name.to_string(), value.to_string()) {
                map.insert(k, v);
            }
        }
        let mut moved = BOOL(0);
        if iter.MoveNext(&mut moved).is_err() || !moved.as_bool() {
            break;
        }
    }
    map
}
