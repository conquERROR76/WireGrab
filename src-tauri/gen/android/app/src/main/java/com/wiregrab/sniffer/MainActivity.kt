package com.wiregrab.sniffer

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }

  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    webView.addJavascriptInterface(AndroidBridge(), "WireGrabAndroid")
  }

  inner class AndroidBridge {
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
