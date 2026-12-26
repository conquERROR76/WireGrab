package com.wiregrab.sniffer

import android.annotation.SuppressLint
import android.graphics.Color
import android.os.Bundle
import android.view.Gravity
import android.webkit.CookieManager
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import org.json.JSONObject

class SnifferBrowserActivity : AppCompatActivity() {
  private lateinit var webView: WebView
  @Volatile
  private var currentPageUrl: String = ""

  @SuppressLint("SetJavaScriptEnabled")
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)

    val startUrl = intent.getStringExtra("url") ?: "https://example.com"
    currentPageUrl = startUrl

    val root = LinearLayout(this).apply {
      orientation = LinearLayout.VERTICAL
      setBackgroundColor(Color.parseColor("#0B0F17"))
    }

    val topBar = LinearLayout(this).apply {
      orientation = LinearLayout.HORIZONTAL
      gravity = Gravity.CENTER_VERTICAL
      setPadding(24, 32, 24, 20)
      setBackgroundColor(Color.parseColor("#131A26"))
    }

    val titleText = TextView(this).apply {
      text = "WireGrab Canlı Dinleme"
      setTextColor(Color.WHITE)
      textSize = 15f
      layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
    }

    val closeBtn = Button(this).apply {
      text = "Listeye Dön"
      setOnClickListener { finish() }
    }

    topBar.addView(titleText)
    topBar.addView(closeBtn)

    webView = WebView(this).apply {
      layoutParams = LinearLayout.LayoutParams(
        LinearLayout.LayoutParams.MATCH_PARENT,
        0,
        1f
      )
      settings.javaScriptEnabled = true
      settings.domStorageEnabled = true
      settings.mediaPlaybackRequiresUserGesture = false
      settings.mixedContentMode = WebSettings.MIXED_CONTENT_COMPATIBILITY_MODE
      webChromeClient = WebChromeClient()
      webViewClient = object : WebViewClient() {
        override fun onPageStarted(view: WebView?, url: String?, favicon: android.graphics.Bitmap?) {
          if (!url.isNullOrBlank()) {
            currentPageUrl = url
          }
          super.onPageStarted(view, url, favicon)
        }

        override fun shouldInterceptRequest(
          view: WebView?,
          request: WebResourceRequest?
        ): WebResourceResponse? {
          if (request != null) {
            try {
              val reqUrl = request.url.toString()
              val headersJson = JSONObject()
              request.requestHeaders?.forEach { (k, v) ->
                headersJson.put(k, v)
              }
              val cookie = CookieManager.getInstance().getCookie(reqUrl)
              if (!cookie.isNullOrBlank()) {
                headersJson.put("Cookie", cookie)
              }

              val payload = JSONObject().apply {
                put("url", reqUrl)
                put("method", request.method ?: "GET")
                put("statusCode", 200)
                put("mimeType", JSONObject.NULL)
                put("contentLength", JSONObject.NULL)
                put("requestHeaders", headersJson)
                put("responseHeaders", JSONObject())
                put("pageUrl", currentPageUrl)
              }

              WireGrabNative.onNetworkEvent(payload.toString())
            } catch (_: Throwable) {
            }
          }
          return super.shouldInterceptRequest(view, request)
        }
      }
    }

    root.addView(topBar)
    root.addView(webView)
    setContentView(root)

    webView.loadUrl(startUrl)
  }

  override fun onDestroy() {
    webView.destroy()
    super.onDestroy()
  }
}
