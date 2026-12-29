package com.wiregrab.sniffer

import android.annotation.SuppressLint
import android.graphics.Color
import android.graphics.Typeface
import android.os.Build
import android.os.Bundle
import android.view.Gravity
import android.webkit.CookieManager
import android.webkit.JavascriptInterface
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.appcompat.app.AppCompatActivity
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import org.json.JSONObject

class SnifferBrowserActivity : AppCompatActivity() {
  companion object {
    private val BYKYO_BG = Color.parseColor("#0D0D0F")
    private val BYKYO_SURFACE = Color.parseColor("#151519")
  }

  private lateinit var webView: WebView
  private lateinit var pickerBtn: Button
  @Volatile
  private var currentPageUrl: String = ""
  private var pickerActive: Boolean = false
  private var isEn: Boolean = false

  private fun dp(value: Int): Int = (value * resources.displayMetrics.density).toInt()

  @SuppressLint("SetJavaScriptEnabled")
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge(
      statusBarStyle = SystemBarStyle.dark(BYKYO_SURFACE),
      navigationBarStyle = SystemBarStyle.dark(BYKYO_BG)
    )
    super.onCreate(savedInstanceState)

    window.decorView.setBackgroundColor(BYKYO_BG)
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
      window.isNavigationBarContrastEnforced = false
    }
    WindowCompat.getInsetsController(window, window.decorView).apply {
      isAppearanceLightStatusBars = false
      isAppearanceLightNavigationBars = false
    }

    val startUrl = intent.getStringExtra("url") ?: "https://www.google.com"
    val lang = intent.getStringExtra("lang") ?: "tr"
    isEn = lang == "en"
    pickerActive = intent.getBooleanExtra("pickerMode", false)
    currentPageUrl = startUrl

    val root = LinearLayout(this).apply {
      orientation = LinearLayout.VERTICAL
      setBackgroundColor(BYKYO_BG)
    }

    val topBar = LinearLayout(this).apply {
      orientation = LinearLayout.HORIZONTAL
      gravity = Gravity.CENTER_VERTICAL
      setPadding(dp(12), dp(10), dp(12), dp(10))
      setBackgroundColor(BYKYO_SURFACE)
    }

    val titleText = TextView(this).apply {
      text = if (isEn) "WireGrab Browser" else "WireGrab Tarayıcı"
      setTextColor(Color.parseColor("#F5F5F7"))
      setTypeface(null, Typeface.BOLD)
      textSize = 15f
      layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
    }

    pickerBtn = Button(this).apply {
      setTypeface(null, Typeface.BOLD)
      setPadding(22, 10, 22, 10)
      val lp = LinearLayout.LayoutParams(
        LinearLayout.LayoutParams.WRAP_CONTENT,
        LinearLayout.LayoutParams.WRAP_CONTENT
      )
      lp.marginEnd = 12
      layoutParams = lp
      setOnClickListener {
        pickerActive = !pickerActive
        updatePickerButtonStyle()
        applyPickerJs()
      }
    }
    updatePickerButtonStyle()

    val closeBtn = Button(this).apply {
      text = if (isEn) "Back" else "Liste"
      setBackgroundColor(Color.parseColor("#1E1E24"))
      setTextColor(Color.parseColor("#F5F5F7"))
      setTypeface(null, Typeface.BOLD)
      setPadding(22, 10, 22, 10)
      setOnClickListener { finish() }
    }

    topBar.addView(titleText)
    topBar.addView(pickerBtn)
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
      addJavascriptInterface(PickerJsBridge(), "WireGrabPicker")
      webChromeClient = WebChromeClient()
      webViewClient = object : WebViewClient() {
        override fun onPageStarted(view: WebView?, url: String?, favicon: android.graphics.Bitmap?) {
          if (!url.isNullOrBlank()) {
            currentPageUrl = url
          }
          super.onPageStarted(view, url, favicon)
        }

        override fun onPageFinished(view: WebView?, url: String?) {
          super.onPageFinished(view, url)
          applyPickerJs()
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

    ViewCompat.setOnApplyWindowInsetsListener(root) { view, windowInsets ->
      val bars = windowInsets.getInsets(
        WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
      )
      val ime = windowInsets.getInsets(WindowInsetsCompat.Type.ime())
      val bottomInset = maxOf(bars.bottom, ime.bottom)
      topBar.setPadding(dp(12), dp(10) + bars.top, dp(12), dp(10))
      view.setPadding(bars.left, 0, bars.right, bottomInset)
      WindowInsetsCompat.CONSUMED
    }
    ViewCompat.requestApplyInsets(root)

    webView.loadUrl(startUrl)
  }

  private fun updatePickerButtonStyle() {
    if (pickerActive) {
      pickerBtn.text = if (isEn) "🎯 Picker ON" else "🎯 Seçici AÇIK"
      pickerBtn.setBackgroundColor(Color.parseColor("#FFDD00"))
      pickerBtn.setTextColor(Color.parseColor("#0D0D0F"))
    } else {
      pickerBtn.text = if (isEn) "🎯 Picker" else "🎯 Seçici"
      pickerBtn.setBackgroundColor(Color.parseColor("#1E1E24"))
      pickerBtn.setTextColor(Color.parseColor("#FFDD00"))
    }
  }

  private fun applyPickerJs() {
    val flag = if (pickerActive) "true" else "false"
    val langCode = if (isEn) "en" else "tr"
    val js = """
      (function() {
        if (!window.__wgAndroidPickerInit) {
          window.__wgAndroidPickerInit = true;
          window.__wgAndroidPickerActive = false;
          function resolveUrl(raw) {
            if (!raw || typeof raw !== 'string') return null;
            var t = raw.trim();
            if (!t || t.indexOf('data:') === 0 || t.indexOf('blob:') === 0 || t.indexOf('javascript:') === 0) return null;
            try { return new URL(t, location.href).href; } catch (_) { return null; }
          }
          function extract(startEl) {
            var found = [], seen = {};
            function push(raw, mimeHint) {
              var u = resolveUrl(raw);
              if (u && !seen[u]) { seen[u] = true; found.push({ url: u, mimeHint: mimeHint }); }
            }
            function inspect(el) {
              if (!el || el.nodeType !== 1) return;
              var tag = el.tagName;
              if (tag === 'VIDEO') {
                push(el.currentSrc, 'video/mp4');
                push(el.getAttribute('src'), 'video/mp4');
                el.querySelectorAll('source').forEach(function(s){ push(s.getAttribute('src'), s.getAttribute('type') || 'video/mp4'); });
                if (!found.length) push(el.getAttribute('poster'), 'image/jpeg');
              } else if (tag === 'AUDIO') {
                push(el.currentSrc, 'audio/mpeg');
                push(el.getAttribute('src'), 'audio/mpeg');
              } else if (tag === 'IMG') {
                push(el.currentSrc, 'image/jpeg');
                push(el.getAttribute('src'), 'image/jpeg');
                push(el.getAttribute('data-src'), 'image/jpeg');
              } else if (tag === 'PICTURE') {
                el.querySelectorAll('img,source').forEach(inspect);
              } else {
                try {
                  var bg = getComputedStyle(el).backgroundImage;
                  if (bg && bg.indexOf('url(') !== -1) {
                    var m = bg.match(/url\(["']?([^"')]+)["']?\)/);
                    if (m && m[1]) push(m[1], 'image/jpeg');
                  }
                } catch (_) {}
              }
            }
            inspect(startEl);
            if (!found.length && startEl.querySelectorAll) {
              startEl.querySelectorAll('video,img,audio,picture,source').forEach(inspect);
            }
            var cur = startEl.parentElement, d = 0;
            while (cur && d < 5 && !found.length) {
              inspect(cur);
              if (!found.length && cur.querySelector) {
                var dm = cur.querySelector('video,img,audio');
                if (dm) inspect(dm);
              }
              cur = cur.parentElement; d++;
            }
            return found;
          }
          document.addEventListener('click', function(e) {
            if (!window.__wgAndroidPickerActive) return;
            e.preventDefault();
            e.stopPropagation();
            var items = extract(e.target);
            if (window.WireGrabPicker) {
              window.WireGrabPicker.onPicked(JSON.stringify(items), location.href, document.cookie || '', navigator.userAgent || '');
            }
          }, true);
        }
        window.__wgAndroidPickerActive = $flag;
        window.__wgAndroidPickerLang = '$langCode';
      })();
    """.trimIndent()
    webView.evaluateJavascript(js, null)
  }

  inner class PickerJsBridge {
    @JavascriptInterface
    fun onPicked(itemsJson: String, pageUrl: String, cookie: String, userAgent: String) {
      try {
        val arr = org.json.JSONArray(itemsJson)
        if (arr.length() == 0) {
          runOnUiThread {
            Toast.makeText(
              this@SnifferBrowserActivity,
              if (isEn) "No media found on this element" else "Bu öğede medya bulunamadı",
              Toast.LENGTH_SHORT
            ).show()
          }
          return
        }
        for (i in 0 until arr.length()) {
          val obj = arr.getJSONObject(i)
          val url = obj.optString("url", "")
          val mimeHint = obj.optString("mimeHint", "")
          if (url.isBlank()) continue

          val headersJson = JSONObject()
          if (userAgent.isNotBlank()) headersJson.put("User-Agent", userAgent)
          if (cookie.isNotBlank()) headersJson.put("Cookie", cookie)
          if (pageUrl.isNotBlank()) headersJson.put("Referer", pageUrl)

          val payload = JSONObject().apply {
            put("url", url)
            put("method", "GET")
            put("statusCode", 200)
            put("mimeType", if (mimeHint.isNotBlank()) mimeHint else JSONObject.NULL)
            put("contentLength", JSONObject.NULL)
            put("requestHeaders", headersJson)
            put("responseHeaders", JSONObject())
            put("pageUrl", pageUrl)
          }
          WireGrabNative.onNetworkEvent(payload.toString())
        }
        runOnUiThread {
          Toast.makeText(
            this@SnifferBrowserActivity,
            if (isEn) "✓ Added ${arr.length()} media to WireGrab" else "✓ ${arr.length()} medya listeye eklendi",
            Toast.LENGTH_SHORT
          ).show()
        }
      } catch (_: Throwable) {
      }
    }
  }

  override fun onDestroy() {
    webView.destroy()
    super.onDestroy()
  }
}
