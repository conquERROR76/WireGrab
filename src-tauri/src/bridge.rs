use std::collections::HashMap;
use serde::Deserialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::UnboundedSender;
use wiregrab_core::{CaptureStore, RawNetworkEvent};

pub const BRIDGE_PORT: u16 = 47621;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BridgeIngestPayload {
    url: String,
    #[serde(default)]
    mime_type: Option<String>,
    #[serde(default)]
    content_length: Option<u64>,
    #[serde(default)]
    request_headers: HashMap<String, String>,
    #[serde(default)]
    page_url: Option<String>,
}

/// Spawns a lightweight localhost HTTP bridge on 127.0.0.1:47621 for the Chrome/Edge browser extension.
pub fn spawn_bridge_server(event_tx: UnboundedSender<RawNetworkEvent>, store: CaptureStore) {
    tauri::async_runtime::spawn(async move {
        let addr = format!("127.0.0.1:{BRIDGE_PORT}");
        let Ok(listener) = TcpListener::bind(&addr).await else {
            return;
        };

        loop {
            let Ok((stream, _)) = listener.accept().await else {
                continue;
            };
            let tx = event_tx.clone();
            let st = store.clone();
            tauri::async_runtime::spawn(async move {
                let _ = handle_connection(stream, tx, st).await;
            });
        }
    });
}

async fn handle_connection(
    mut stream: TcpStream,
    event_tx: UnboundedSender<RawNetworkEvent>,
    store: CaptureStore,
) -> std::io::Result<()> {
    let mut raw = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];
    let mut header_end: Option<usize> = None;
    let mut content_length: usize = 0;

    loop {
        let n = stream.read(&mut tmp).await?;
        if n == 0 {
            break;
        }
        raw.extend_from_slice(&tmp[..n]);

        if header_end.is_none() {
            if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                header_end = Some(pos + 4);
                let hdr_str = String::from_utf8_lossy(&raw[..pos]);
                for line in hdr_str.lines() {
                    if let Some((k, v)) = line.split_once(':') {
                        if k.trim().eq_ignore_ascii_case("content-length") {
                            content_length = v.trim().parse::<usize>().unwrap_or(0);
                        }
                    }
                }
            }
        }

        if let Some(h_end) = header_end {
            if raw.len() >= h_end + content_length {
                break;
            }
        }
        if raw.len() > 512 * 1024 {
            break;
        }
    }

    if raw.is_empty() {
        return Ok(());
    }

    let req_str = String::from_utf8_lossy(&raw);
    let mut lines = req_str.lines();
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let path = parts.next().unwrap_or("/");

    if method.eq_ignore_ascii_case("OPTIONS") {
        write_response(&mut stream, "204 No Content", "").await?;
        return Ok(());
    }

    if method.eq_ignore_ascii_case("GET") && (path == "/health" || path == "/status") {
        let captures_count = store
            .list_captures(&wiregrab_core::CaptureFilter::default())
            .await
            .len();
        let downloads_count = store.list_downloads().await.len();
        let body = serde_json::json!({
            "ok": true,
            "app": "WireGrab",
            "version": env!("CARGO_PKG_VERSION"),
            "port": BRIDGE_PORT,
            "captures": captures_count,
            "downloads": downloads_count,
        })
        .to_string();
        write_response(&mut stream, "200 OK", &body).await?;
        return Ok(());
    }

    if method.eq_ignore_ascii_case("POST") && path == "/ingest" {
        let body_part = req_str
            .split_once("\r\n\r\n")
            .or_else(|| req_str.split_once("\n\n"))
            .map(|(_, b)| b.trim())
            .unwrap_or("");

        match serde_json::from_str::<BridgeIngestPayload>(body_part) {
            Ok(payload) if !payload.url.trim().is_empty() => {
                let raw = RawNetworkEvent {
                    url: payload.url,
                    method: "GET".to_string(),
                    status_code: Some(200),
                    mime_type: payload.mime_type,
                    content_length: payload.content_length,
                    request_headers: payload.request_headers,
                    response_headers: HashMap::new(),
                    page_url: payload.page_url,
                };
                let _ = event_tx.send(raw);
                write_response(&mut stream, "200 OK", r#"{"ok":true}"#).await?;
            }
            _ => {
                write_response(
                    &mut stream,
                    "400 Bad Request",
                    r#"{"ok":false,"error":"Invalid JSON payload"}"#,
                )
                .await?;
            }
        }
        return Ok(());
    }

    write_response(&mut stream, "404 Not Found", r#"{"ok":false,"error":"Not found"}"#).await
}

async fn write_response(stream: &mut TcpStream, status: &str, body: &str) -> std::io::Result<()> {
    let resp = format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: application/json; charset=utf-8\r\n\
         Content-Length: {}\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
         Access-Control-Allow-Headers: Content-Type\r\n\
         Connection: close\r\n\r\n\
         {body}",
        body.len()
    );
    stream.write_all(resp.as_bytes()).await?;
    stream.flush().await
}
