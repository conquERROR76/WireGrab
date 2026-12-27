package com.wiregrab.sniffer

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
  private var mainWebView: WebView? = null
  private var pendingSharedUrl: String? = null

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    extractSharedUrl(intent)?.let { pendingSharedUrl = it }
  }

  override fun onNewIntent(intent: Intent) {
    super.onNewIntent(intent)
    setIntent(intent)
    extractSharedUrl(intent)?.let { url ->
      pendingSharedUrl = url
      dispatchSharedUrlToJs(url)
    }
  }

  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    mainWebView = webView
    webView.addJavascriptInterface(AndroidBridge(), "WireGrabAndroid")
  }

  private fun extractSharedUrl(intent: Intent?): String? {
    if (intent?.action == Intent.ACTION_SEND && intent.type == "text/plain") {
      val sharedText = intent.getStringExtra(Intent.EXTRA_TEXT)?.trim() ?: return null
      val regex = Regex("""https?://\S+""")
      return regex.find(sharedText)?.value ?: sharedText
    }
    return null
  }

  private fun dispatchSharedUrlToJs(url: String) {
    val safe = url.replace("\\", "\\\\").replace("'", "\\'")
    runOnUiThread {
      mainWebView?.evaluateJavascript(
        "window.__wiregrabReceiveSharedUrl && window.__wiregrabReceiveSharedUrl('$safe');",
        null
      )
    }
  }

  inner class AndroidBridge {
    @JavascriptInterface
    fun consumePendingSharedUrl(): String {
      val url = pendingSharedUrl ?: ""
      pendingSharedUrl = null
      return url
    }

    @JavascriptInterface
    fun openBrowser(url: String, lang: String = "tr", pickerMode: Boolean = false) {
      runOnUiThread {
        val intent = Intent(this@MainActivity, SnifferBrowserActivity::class.java)
        intent.putExtra("url", url)
        intent.putExtra("lang", lang)
        intent.putExtra("pickerMode", pickerMode)
        startActivity(intent)
      }
    }

    @JavascriptInterface
    fun openExternalUrl(url: String) {
      runOnUiThread {
        val intent = Intent(Intent.ACTION_VIEW, Uri.parse(url))
        startActivity(intent)
      }
    }
  }
}
