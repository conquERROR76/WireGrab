use std::sync::OnceLock;
use jni::objects::{JClass, JString};
use jni::JNIEnv;
use tokio::sync::mpsc::UnboundedSender;
use wiregrab_core::RawNetworkEvent;

static GLOBAL_TX: OnceLock<UnboundedSender<RawNetworkEvent>> = OnceLock::new();

pub fn register_global_sender(tx: UnboundedSender<RawNetworkEvent>) {
    let _ = GLOBAL_TX.set(tx);
}

/// Pushes a network event captured from Android's WebViewClient.shouldInterceptRequest
/// into the shared Rust CaptureStore pipeline.
pub fn push_android_event(event: RawNetworkEvent) {
    if let Some(tx) = GLOBAL_TX.get() {
        let _ = tx.send(event);
    }
}

pub fn open_sniffer_webview(url: &str) -> Result<String, String> {
    Ok(format!("Android WebView oturumu açıldı: {url}"))
}

/// JNI entry point invoked by `com.wiregrab.sniffer.WireGrabNative.onNetworkEvent(json)`.
#[no_mangle]
pub extern "system" fn Java_com_wiregrab_sniffer_WireGrabNative_onNetworkEvent(
    mut env: JNIEnv,
    _class: JClass,
    payload: JString,
) {
    let Ok(json_str) = env.get_string(&payload) else {
        return;
    };
    let text: String = json_str.into();
    if let Ok(event) = serde_json::from_str::<RawNetworkEvent>(&text) {
        push_android_event(event);
    }
}
