use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde::Deserialize;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use tokio::sync::mpsc::UnboundedSender;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2HttpRequestHeaders, ICoreWebView2HttpResponseHeaders,
    ICoreWebView2WebMessageReceivedEventArgs,
    ICoreWebView2WebResourceResponseReceivedEventArgs, ICoreWebView2_2,
};
use webview2_com::{
    ExecuteScriptCompletedHandler, WebMessageReceivedEventHandler,
    WebResourceResponseReceivedEventHandler,
};
use windows_core::{Interface, BOOL, HSTRING, PWSTR};
use wiregrab_core::RawNetworkEvent;

const BROWSER_WINDOW_LABEL: &str = "wiregrab-browser";

/// Self-contained bykyo-styled DOM media picker injected into the embedded browser.
/// Allows users to click any video, image, GIF, or audio on the page to force-add it to WireGrab.
const PICKER_BOOTSTRAP_JS: &str = r#"
(function() {
  if (window.__wiregrabPickerInit) return;
  window.__wiregrabPickerInit = true;
  window.__wiregrabPickerActive = false;
  window.__wiregrabPickerLang = 'tr';

  let bar = null;
  let highlight = null;
  let toast = null;
  let toastTimer = null;

  function ensureUI() {
    if (!highlight) {
      highlight = document.createElement('div');
      highlight.id = '__wg_highlight';
      highlight.style.cssText = 'position:fixed;pointer-events:none;z-index:2147483645;border:2px solid #FFDD00;background:rgba(255,221,0,0.12);border-radius:6px;display:none;transition:all 0.06s ease;box-shadow:0 0 0 1px rgba(13,13,15,0.8);';
      document.documentElement.appendChild(highlight);
    }
    if (!bar) {
      bar = document.createElement('div');
      bar.id = '__wg_picker_bar';
      bar.style.cssText = 'position:fixed;top:12px;left:50%;transform:translateX(-50%);z-index:2147483647;background:#0D0D0F;color:#F5F5F7;border:1.5px solid #FFDD00;border-radius:999px;padding:7px 14px;font:600 12px/1.3 -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,sans-serif;display:none;align-items:center;gap:10px;box-shadow:0 10px 28px rgba(0,0,0,0.55);';
      document.documentElement.appendChild(bar);
    }
    if (!toast) {
      toast = document.createElement('div');
      toast.id = '__wg_picker_toast';
      toast.style.cssText = 'position:fixed;bottom:18px;left:50%;transform:translateX(-50%);z-index:2147483647;background:#0D0D0F;color:#FFDD00;border:1.5px solid #FFDD00;border-radius:10px;padding:8px 16px;font:700 13px/1.3 -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,sans-serif;display:none;box-shadow:0 10px 28px rgba(0,0,0,0.6);';
      document.documentElement.appendChild(toast);
    }
  }

  function showToast(msg) {
    ensureUI();
    toast.textContent = msg;
    toast.style.display = 'block';
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { toast.style.display = 'none'; }, 2600);
  }

  function renderBar() {
    ensureUI();
    const isEn = window.__wiregrabPickerLang === 'en';
    bar.innerHTML = '';
    const dot = document.createElement('span');
    dot.textContent = '🎯';
    const label = document.createElement('span');
    label.textContent = isEn
      ? 'Browser Picker Active — Click any video or image to add it to WireGrab'
      : 'Tarayıcı Modu Aktif — Listeye eklemek istediğin video veya görsele tıkla';
    const closeBtn = document.createElement('button');
    closeBtn.textContent = isEn ? 'Close' : 'Kapat';
    closeBtn.style.cssText = 'background:#FFDD00;color:#0D0D0F;border:none;border-radius:999px;padding:4px 10px;font:700 11px sans-serif;cursor:pointer;';
    closeBtn.addEventListener('click', (e) => {
      e.preventDefault();
      e.stopPropagation();
      window.__wiregrabSetPicker(false, window.__wiregrabPickerLang);
    });
    bar.append(dot, label, closeBtn);
  }

  function resolveUrl(raw) {
    if (!raw || typeof raw !== 'string') return null;
    const t = raw.trim();
    if (!t || t.startsWith('data:') || t.startsWith('javascript:') || t.startsWith('blob:')) return null;
    try { return new URL(t, location.href).href; } catch (_) { return null; }
  }

  function extractFromElement(startEl) {
    const found = [];
    const seen = new Set();
    const push = (raw, mimeHint) => {
      const u = resolveUrl(raw);
      if (u && !seen.has(u)) {
        seen.add(u);
        found.push({ url: u, mimeHint });
      }
    };

    const inspect = (el) => {
      if (!el || el.nodeType !== 1) return;
      const tag = el.tagName;
      if (tag === 'VIDEO') {
        push(el.currentSrc, 'video/mp4');
        push(el.getAttribute('src'), 'video/mp4');
        el.querySelectorAll('source').forEach((s) => push(s.getAttribute('src'), s.getAttribute('type') || 'video/mp4'));
        if (found.length === 0) push(el.getAttribute('poster'), 'image/jpeg');
      } else if (tag === 'AUDIO') {
        push(el.currentSrc, 'audio/mpeg');
        push(el.getAttribute('src'), 'audio/mpeg');
        el.querySelectorAll('source').forEach((s) => push(s.getAttribute('src'), s.getAttribute('type') || 'audio/mpeg'));
      } else if (tag === 'IMG') {
        push(el.currentSrc, 'image/jpeg');
        push(el.getAttribute('src'), 'image/jpeg');
        push(el.getAttribute('data-src'), 'image/jpeg');
        push(el.getAttribute('data-original'), 'image/jpeg');
        const srcset = el.getAttribute('srcset');
        if (srcset) {
          const parts = srcset.split(',').map((p) => p.trim().split(/\s+/)[0]).filter(Boolean);
          if (parts.length) push(parts[parts.length - 1], 'image/jpeg');
        }
      } else if (tag === 'SOURCE') {
        push(el.getAttribute('src'), el.getAttribute('type') || 'video/mp4');
      } else if (tag === 'PICTURE') {
        el.querySelectorAll('img,source').forEach(inspect);
      } else {
        try {
          const bg = getComputedStyle(el).backgroundImage;
          if (bg && bg.includes('url(')) {
            const m = bg.match(/url\(["']?([^"')]+)["']?\)/);
            if (m && m[1]) push(m[1], 'image/jpeg');
          }
        } catch (_) {}
      }
    };

    // 1. Inspect clicked element and immediate media descendants
    inspect(startEl);
    if (found.length === 0 && startEl.querySelectorAll) {
      startEl.querySelectorAll('video, img, audio, picture, source').forEach(inspect);
    }
    // 2. Walk up ancestors (in case user clicked a video overlay / play button / wrapper)
    let cur = startEl.parentElement;
    let depth = 0;
    while (cur && depth < 5 && found.length === 0) {
      inspect(cur);
      if (found.length === 0 && cur.querySelectorAll) {
        const directMedia = cur.querySelector('video, img, audio');
        if (directMedia) inspect(directMedia);
      }
      cur = cur.parentElement;
      depth++;
    }
    return found;
  }

  document.addEventListener('mousemove', (e) => {
    if (!window.__wiregrabPickerActive) return;
    const target = e.target;
    if (!target || (bar && bar.contains(target))) {
      if (highlight) highlight.style.display = 'none';
      return;
    }
    ensureUI();
    const rect = target.getBoundingClientRect();
    highlight.style.left = rect.left + 'px';
    highlight.style.top = rect.top + 'px';
    highlight.style.width = rect.width + 'px';
    highlight.style.height = rect.height + 'px';
    highlight.style.display = 'block';
  }, true);

  document.addEventListener('click', (e) => {
    if (!window.__wiregrabPickerActive) return;
    if (bar && bar.contains(e.target)) return;
    e.preventDefault();
    e.stopPropagation();

    const items = extractFromElement(e.target);
    const isEn = window.__wiregrabPickerLang === 'en';
    if (items.length === 0) {
      showToast(isEn ? 'No direct media URL found on this element.' : 'Bu öğede doğrudan medya adresi bulunamadı.');
      return;
    }

    for (const it of items) {
      const msg = JSON.stringify({
        type: 'wiregrab-pick',
        url: it.url,
        mimeHint: it.mimeHint,
        pageUrl: location.href,
        cookie: document.cookie || '',
        userAgent: navigator.userAgent || ''
      });
      if (window.chrome && window.chrome.webview && window.chrome.webview.postMessage) {
        window.chrome.webview.postMessage(msg);
      }
    }
    showToast(isEn ? `✓ Added ${items.length} media item(s) to WireGrab!` : `✓ ${items.length} medya WireGrab listesine eklendi!`);
  }, true);

  window.__wiregrabSetPicker = function(enabled, lang) {
    window.__wiregrabPickerActive = !!enabled;
    if (lang) window.__wiregrabPickerLang = lang;
    ensureUI();
    renderBar();
    bar.style.display = window.__wiregrabPickerActive ? 'flex' : 'none';
    if (!window.__wiregrabPickerActive && highlight) {
      highlight.style.display = 'none';
    }
  };
})();
"#;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PickerWebMessage {
    #[serde(rename = "type")]
    msg_type: String,
    url: String,
    mime_hint: Option<String>,
    page_url: Option<String>,
    cookie: Option<String>,
    user_agent: Option<String>,
}

/// Opens (or navigates) a dedicated WebView2 browser window and hooks
/// `WebResourceResponseReceived` + `WebMessageReceived` for live sniffing & picker mode.
pub fn open_and_attach(
    app: &AppHandle,
    target_url: &str,
    tx: UnboundedSender<RawNetworkEvent>,
    picker_mode: bool,
    lang: &str,
) -> Result<(), String> {
    let parsed_url: url::Url = target_url
        .parse()
        .map_err(|e| format!("Geçersiz URL: {e}"))?;

    if let Some(existing) = app.get_webview_window(BROWSER_WINDOW_LABEL) {
        let _ = existing.navigate(parsed_url);
        let _ = existing.set_focus();
        set_picker_mode(app, picker_mode, lang);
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
    let lang_owned = lang.to_string();

    browser
        .with_webview(move |platform_webview| unsafe {
            let controller = platform_webview.controller();
            let Ok(webview) = controller.CoreWebView2() else {
                return;
            };
            let Ok(webview2) = webview.cast::<ICoreWebView2_2>() else {
                return;
            };

            // 1. Register picker bootstrap script for all future navigations
            let boot_script = if picker_mode {
                format!(
                    "{PICKER_BOOTSTRAP_JS}\nwindow.addEventListener('DOMContentLoaded',()=>window.__wiregrabSetPicker && window.__wiregrabSetPicker(true, '{lang_owned}'));"
                )
            } else {
                PICKER_BOOTSTRAP_JS.to_string()
            };
            let _ = webview2.AddScriptToExecuteOnDocumentCreated(&HSTRING::from(boot_script), None);

            // 2. Listen for picker clicks from injected JS via window.chrome.webview.postMessage
            let tx_pick = tx.clone();
            let msg_handler = WebMessageReceivedEventHandler::create(Box::new(
                move |_sender, args: Option<ICoreWebView2WebMessageReceivedEventArgs>| {
                    let Some(args) = args else {
                        return Ok(());
                    };
                    let mut raw_ptr = PWSTR::null();
                    if args.TryGetWebMessageAsString(&mut raw_ptr).is_ok() && !raw_ptr.is_null() {
                        if let Ok(json_str) = raw_ptr.to_string() {
                            if let Ok(parsed) = serde_json::from_str::<PickerWebMessage>(&json_str) {
                                if parsed.msg_type == "wiregrab-pick" {
                                    let mut req_headers = HashMap::new();
                                    if let Some(ref ua) = parsed.user_agent {
                                        if !ua.is_empty() {
                                            req_headers.insert("User-Agent".to_string(), ua.clone());
                                        }
                                    }
                                    if let Some(ref ck) = parsed.cookie {
                                        if !ck.is_empty() {
                                            req_headers.insert("Cookie".to_string(), ck.clone());
                                        }
                                    }
                                    if let Some(ref pg) = parsed.page_url {
                                        if !pg.is_empty() {
                                            req_headers.insert("Referer".to_string(), pg.clone());
                                        }
                                    }
                                    let _ = tx_pick.send(RawNetworkEvent {
                                        url: parsed.url,
                                        method: "GET".to_string(),
                                        status_code: Some(200),
                                        mime_type: parsed.mime_hint,
                                        content_length: None,
                                        request_headers: req_headers,
                                        response_headers: HashMap::new(),
                                        page_url: parsed.page_url,
                                    });
                                }
                            }
                        }
                    }
                    Ok(())
                },
            ));
            let mut msg_token = 0i64;
            let _ = webview2.add_WebMessageReceived(&msg_handler, &mut msg_token);

            // 3. Live network sniffer (ICoreWebView2_2::WebResourceResponseReceived)
            let tx_clone = tx.clone();
            let page_clone = current_page.clone();

            let handler = WebResourceResponseReceivedEventHandler::create(Box::new(
                move |sender, args: Option<ICoreWebView2WebResourceResponseReceivedEventArgs>| {
                    let Some(args) = args else {
                        return Ok(());
                    };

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

/// Activates or deactivates interactive DOM Picker Mode inside an already-open browser window.
pub fn set_picker_mode(app: &AppHandle, enabled: bool, lang: &str) -> bool {
    let Some(win) = app.get_webview_window(BROWSER_WINDOW_LABEL) else {
        return false;
    };
    let _ = win.set_focus();
    let flag = if enabled { "true" } else { "false" };
    let lang_safe = if lang == "en" { "en" } else { "tr" };
    let js = format!(
        "{PICKER_BOOTSTRAP_JS}\nif(window.__wiregrabSetPicker){{window.__wiregrabSetPicker({flag}, '{lang_safe}');}}"
    );
    let _ = win.with_webview(move |platform_webview| unsafe {
        if let Ok(webview) = platform_webview.controller().CoreWebView2() {
            let done = ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(())));
            let _ = webview.ExecuteScript(&HSTRING::from(js), &done);
        }
    });
    true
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
