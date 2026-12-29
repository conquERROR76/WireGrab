package com.wiregrab.sniffer

import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  companion object {
    private val BYKYO_BG = Color.parseColor("#0D0D0F")
  }

  private var mainWebView: WebView? = null
  private var pendingSharedUrl: String? = null

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge(
      statusBarStyle = SystemBarStyle.dark(BYKYO_BG),
      navigationBarStyle = SystemBarStyle.dark(BYKYO_BG)
    )
    super.onCreate(savedInstanceState)
    configureSystemBars()
    applySystemBarInsets()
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
    webView.setBackgroundColor(BYKYO_BG)
    webView.addJavascriptInterface(AndroidBridge(), "WireGrabAndroid")
    applySystemBarInsets()
  }

  private fun configureSystemBars() {
    window.decorView.setBackgroundColor(BYKYO_BG)
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
      window.isNavigationBarContrastEnforced = false
    }
    val controller = WindowCompat.getInsetsController(window, window.decorView)
    controller.isAppearanceLightStatusBars = false
    controller.isAppearanceLightNavigationBars = false
  }

  private fun applySystemBarInsets() {
    val contentView = findViewById<View>(android.R.id.content) ?: return
    contentView.setBackgroundColor(BYKYO_BG)
    ViewCompat.setOnApplyWindowInsetsListener(contentView) { view, windowInsets ->
      val bars = windowInsets.getInsets(
        WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
      )
      val ime = windowInsets.getInsets(WindowInsetsCompat.Type.ime())
      val bottomInset = maxOf(bars.bottom, ime.bottom)
      view.setPadding(bars.left, bars.top, bars.right, bottomInset)
      WindowInsetsCompat.CONSUMED
    }
    ViewCompat.requestApplyInsets(contentView)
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
