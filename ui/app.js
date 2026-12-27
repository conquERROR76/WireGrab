const invoke = window.__TAURI__?.core?.invoke;
const listen = window.__TAURI__?.event?.listen;

const I18N = {
  tr: {
    pageTitle: "WireGrab — Ağ Trafiği Medya Yakalayıcı",
    starting: "Başlatılıyor...",
    previewMode: "Önizleme Modu (Tauri yok)",
    closeBrowser: "Tarayıcıyı Kapat",
    closeBrowserTitle: "Tarayıcı oturumunu kapat",
    browserMode: "🎯 Tarayıcı Modu",
    browserModeTitle: "Tarayıcıda videoya veya görsele tıklayarak listeye ekle",
    toastBrowserPickerOpened: "Tarayıcı Modu aktif — sayfada yakalamak istediğin video veya görsele tıkla.",
    clear: "Temizle",
    clearTitle: "Yakalanan listeyi temizle",
    urlPlaceholder: "Site veya medya linki yapıştırın (örn: https://example.com)...",
    liveCapture: "Canlı Yakala",
    probeUrl: "URL Tara",
    tabCaptures: "Yakalananlar",
    tabDownloads: "İndirmeler",
    catAll: "Tümü",
    catVideo: "Video",
    catStream: "Akış (HLS/DASH)",
    catAudio: "Ses",
    catImage: "Görsel",
    catDocument: "Belge",
    catOther: "Diğer",
    searchPlaceholder: "Dosya adı, URL veya MIME ara...",
    saveFolder: "Kayıt klasörü:",
    emptyCapturesTitle: "Ağ trafiği bekleniyor",
    emptyCapturesDesc:
      "Yukarıya bir site linki yapıştırıp <strong>Canlı Yakala</strong>'ya tıklayın. Sayfada video oynattığınızda medya istekleri burada anlık olarak listelenir.",
    emptyFilterTitle: "Filtreye uyan medya yok",
    emptyFilterDesc: "Farklı bir kategori seçin veya arama kutusunu temizleyin.",
    emptyDownloadsTitle: "Henüz indirme yok",
    emptyDownloadsDesc:
      "Yakalanan bir medyanın yanındaki <strong>İndir</strong> butonuna tıklayarak tek tıkla indirebilirsiniz.",
    copyUrl: "URL Kopyala",
    download: "İndir",
    unknownSize: "Boyut bilinmiyor",
    segmentProgress: (done, total, bytes) => `Parça ${done}/${total} (${bytes})`,
    statusQueued: "Sırada",
    statusDownloading: "İndiriliyor",
    statusRemuxing: "Birleştiriliyor",
    statusCompleted: "Tamamlandı",
    statusFailed: "Hata",
    toastEnterUrl: "Lütfen bir site adresi girin.",
    toastEnterMediaUrl: "Lütfen bir medya URL'si girin.",
    toastSniffStarted: (url) => `Canlı yakalama başlatıldı: ${url}`,
    toastMediaCaptured: (name) => `Medya yakalandı: ${name}`,
    toastNotMedia: "Bu URL indirilebilir medya olarak algılanmadı.",
    toastBrowserClosed: "Tarayıcı oturumu kapatıldı.",
    toastCleared: "Yakalanan liste temizlendi.",
    toastCopied: "URL panoya kopyalandı.",
    toastDownloadStarted: "İndirme başlatıldı — İndirmeler sekmesinden takip edebilirsiniz.",
    toastLinkError: (err) => `Bağlantı açılamadı: ${err}`,
    bmcTitle: "Geliştiriciye kahve ısmarla",
    feedbackBtn: "💡 Öneri / Geri Bildirim (GitHub)",
    feedbackTitle: "GitHub üzerinden öneri veya hata bildir",
  },
  en: {
    pageTitle: "WireGrab — Network Media Sniffer & Downloader",
    starting: "Starting...",
    previewMode: "Preview Mode (No Tauri)",
    closeBrowser: "Close Browser",
    closeBrowserTitle: "Close browser session",
    browserMode: "🎯 Browser Mode",
    browserModeTitle: "Click any video or image in the browser to add it to the list",
    toastBrowserPickerOpened: "Browser Mode active — click any video or image on the page to add it.",
    clear: "Clear",
    clearTitle: "Clear captured list",
    urlPlaceholder: "Paste a site or media link (e.g. https://example.com)...",
    liveCapture: "Live Capture",
    probeUrl: "Probe URL",
    tabCaptures: "Captures",
    tabDownloads: "Downloads",
    catAll: "All",
    catVideo: "Video",
    catStream: "Stream (HLS/DASH)",
    catAudio: "Audio",
    catImage: "Image",
    catDocument: "Document",
    catOther: "Other",
    searchPlaceholder: "Search filename, URL, or MIME...",
    saveFolder: "Save folder:",
    emptyCapturesTitle: "Waiting for network traffic",
    emptyCapturesDesc:
      "Paste a website URL above and click <strong>Live Capture</strong>. Media requests will appear here in real time as you play video or audio.",
    emptyFilterTitle: "No matching media",
    emptyFilterDesc: "Select a different category or clear the search box.",
    emptyDownloadsTitle: "No downloads yet",
    emptyDownloadsDesc:
      "Click <strong>Download</strong> next to any captured media item to save it in one click.",
    copyUrl: "Copy URL",
    download: "Download",
    unknownSize: "Unknown size",
    segmentProgress: (done, total, bytes) => `Segment ${done}/${total} (${bytes})`,
    statusQueued: "Queued",
    statusDownloading: "Downloading",
    statusRemuxing: "Remuxing",
    statusCompleted: "Completed",
    statusFailed: "Failed",
    toastEnterUrl: "Please enter a website URL.",
    toastEnterMediaUrl: "Please enter a media URL.",
    toastSniffStarted: (url) => `Live capture started: ${url}`,
    toastMediaCaptured: (name) => `Media captured: ${name}`,
    toastNotMedia: "This URL was not detected as downloadable media.",
    toastBrowserClosed: "Browser session closed.",
    toastCleared: "Captured list cleared.",
    toastCopied: "URL copied to clipboard.",
    toastDownloadStarted: "Download started — track progress in the Downloads tab.",
    toastLinkError: (err) => `Could not open link: ${err}`,
    bmcTitle: "Support the developer with a coffee",
    feedbackBtn: "💡 Feedback / Suggestions (GitHub)",
    feedbackTitle: "Submit a suggestion or bug report on GitHub",
  },
};

const savedLang = localStorage.getItem("wiregrab_lang");

const state = {
  lang: savedLang === "en" ? "en" : "tr",
  captures: [],
  downloads: [],
  activeCategory: "",
  searchQuery: "",
  activeTab: "captures",
  platformReady: false,
  previewBaseUrl: "",
};

const cardNodeCache = new Map();
const mediaMetaCache = new Map();

const els = {
  platformBadge: document.getElementById("platformBadge"),
  downloadDirText: document.getElementById("downloadDirText"),
  urlInput: document.getElementById("urlInput"),
  sniffBtn: document.getElementById("sniffBtn"),
  probeBtn: document.getElementById("probeBtn"),
  closeBrowserBtn: document.getElementById("closeBrowserBtn"),
  browserModeBtn: document.getElementById("browserModeBtn"),
  clearBtn: document.getElementById("clearBtn"),
  statusToast: document.getElementById("statusToast"),
  captureCount: document.getElementById("captureCount"),
  downloadCount: document.getElementById("downloadCount"),
  capturesView: document.getElementById("capturesView"),
  downloadsView: document.getElementById("downloadsView"),
  captureList: document.getElementById("captureList"),
  downloadList: document.getElementById("downloadList"),
  categoryPills: document.getElementById("categoryPills"),
  searchInput: document.getElementById("searchInput"),
  langTrBtn: document.getElementById("langTrBtn"),
  langEnBtn: document.getElementById("langEnBtn"),
  hoverPreviewPopover: document.getElementById("hoverPreviewPopover"),
  hoverPreviewImg: document.getElementById("hoverPreviewImg"),
  hoverPreviewCaption: document.getElementById("hoverPreviewCaption"),
};

function t(key, ...args) {
  const dict = I18N[state.lang] || I18N.tr;
  const val = dict[key] ?? I18N.tr[key] ?? key;
  return typeof val === "function" ? val(...args) : val;
}

function categoryLabel(cat) {
  const map = {
    video: "catVideo",
    stream: "catStream",
    audio: "catAudio",
    image: "catImage",
    document: "catDocument",
    other: "catOther",
  };
  return t(map[cat] || "catOther");
}

function statusLabel(status) {
  const map = {
    queued: "statusQueued",
    downloading: "statusDownloading",
    remuxing: "statusRemuxing",
    completed: "statusCompleted",
    failed: "statusFailed",
  };
  return t(map[status] || status);
}

function applyLanguage(lang) {
  state.lang = lang === "en" ? "en" : "tr";
  localStorage.setItem("wiregrab_lang", state.lang);
  document.documentElement.lang = state.lang;
  document.title = t("pageTitle");

  els.langTrBtn?.classList.toggle("active", state.lang === "tr");
  els.langEnBtn?.classList.toggle("active", state.lang === "en");

  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (key === "starting" && state.platformReady) return;
    el.textContent = t(key);
  });

  document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
    el.setAttribute("placeholder", t(el.getAttribute("data-i18n-placeholder")));
  });

  document.querySelectorAll("[data-i18n-title]").forEach((el) => {
    el.setAttribute("title", t(el.getAttribute("data-i18n-title")));
  });

  if (!invoke && !state.platformReady) {
    els.platformBadge.textContent = t("previewMode");
  }

  cardNodeCache.clear();
  renderCaptures();
  renderDownloads();
}

function showToast(msg, isError = false) {
  els.statusToast.textContent = msg;
  els.statusToast.classList.toggle("error", isError);
  els.statusToast.classList.remove("hidden");
  clearTimeout(showToast._timer);
  showToast._timer = setTimeout(() => els.statusToast.classList.add("hidden"), 4500);
}

function formatBytes(bytes) {
  if (bytes == null || Number.isNaN(bytes)) return t("unknownSize");
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB"];
  let val = bytes / 1024;
  let i = 0;
  while (val >= 1024 && i < units.length - 1) {
    val /= 1024;
    i++;
  }
  return `${val.toFixed(1)} ${units[i]}`;
}

function escapeHtml(str) {
  return String(str)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function getPreviewUrl(item) {
  if (state.previewBaseUrl) {
    return `${state.previewBaseUrl}/${encodeURIComponent(item.id)}`;
  }
  return item.url;
}

function isGifItem(item) {
  const mime = (item.mimeType || "").toLowerCase();
  const ext = (item.extension || "").toLowerCase();
  const name = (item.filename || "").toLowerCase();
  return mime === "image/gif" || ext === "gif" || name.endsWith(".gif");
}

function formatDuration(sec) {
  if (!Number.isFinite(sec) || sec < 0) return "0:00";
  const total = Math.floor(sec);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  const pad = (n) => String(n).padStart(2, "0");
  return h > 0 ? `${h}:${pad(m)}:${pad(s)}` : `${m}:${pad(s)}`;
}

function showHoverPopover(anchorEl, imgSrc, caption) {
  const pop = els.hoverPreviewPopover;
  if (!pop || !els.hoverPreviewImg) return;
  if (els.hoverPreviewImg.src !== imgSrc) {
    els.hoverPreviewImg.src = imgSrc;
  }
  if (els.hoverPreviewCaption) {
    els.hoverPreviewCaption.textContent = caption || "";
  }
  pop.classList.remove("hidden");

  const rect = anchorEl.getBoundingClientRect();
  const popWidth = 340;
  const popHeight = 280;
  let left = rect.right + 12;
  if (left + popWidth > window.innerWidth - 12) {
    left = Math.max(12, rect.left - popWidth - 12);
  }
  let top = rect.top - 20;
  if (top + popHeight > window.innerHeight - 12) {
    top = Math.max(12, window.innerHeight - popHeight - 12);
  }
  if (top < 12) top = 12;

  pop.style.left = `${left}px`;
  pop.style.top = `${top}px`;
}

function hideHoverPopover() {
  els.hoverPreviewPopover?.classList.add("hidden");
}

function getFormatLabel(item) {
  const ext = (item.extension || "").toUpperCase();
  if (ext) return ext;
  const mime = (item.mimeType || "").toLowerCase();
  if (mime.includes("mpegurl")) return "HLS";
  if (mime.includes("dash+xml")) return "DASH";
  const sub = mime.split("/")[1];
  if (sub) return sub.split(";")[0].split("+")[0].toUpperCase();
  return categoryLabel(item.category).toUpperCase();
}

function resolutionLabel(w, h, isVideo) {
  if (!w || !h) return null;
  if (!isVideo) return `${w}×${h}`;
  const minDim = Math.min(w, h);
  let tier = "";
  if (minDim >= 2160) tier = " 4K";
  else if (minDim >= 1440) tier = " 2K";
  else if (minDim >= 1080) tier = " 1080p";
  else if (minDim >= 720) tier = " 720p";
  else if (minDim >= 480) tier = " 480p";
  else if (minDim >= 360) tier = " 360p";
  return `${w}×${h}${tier}`;
}

function formatBitrate(sizeBytes, durationSec) {
  if (!sizeBytes || !durationSec || !Number.isFinite(durationSec) || durationSec <= 0.2) return null;
  const bps = (sizeBytes * 8) / durationSec;
  if (bps >= 1_000_000) return `~${(bps / 1_000_000).toFixed(2)} Mbps`;
  if (bps >= 1_000) return `~${Math.round(bps / 1_000)} kbps`;
  return `~${Math.round(bps)} bps`;
}

function renderMediaMeta(metaEl, item) {
  if (!metaEl) return;
  const extra = mediaMetaCache.get(item.id) || {};
  const parts = [];

  const fmt = getFormatLabel(item);
  parts.push({ text: fmt, strong: true });

  if (item.mimeType) {
    parts.push({ text: item.mimeType, strong: false });
  }

  const res = resolutionLabel(extra.width, extra.height, item.category === "video");
  if (res) {
    parts.push({ text: res, strong: true });
  }

  if (item.category === "video" && extra.duration && Number.isFinite(extra.duration) && extra.duration > 0) {
    parts.push({ text: formatDuration(extra.duration), strong: false });
  }

  const effectiveSize = extra.sizeBytes ?? item.sizeBytes;
  if (item.category === "video") {
    const br = formatBitrate(effectiveSize, extra.duration);
    if (br) {
      parts.push({ text: br, strong: true });
    }
  }

  parts.push({ text: formatBytes(effectiveSize), strong: effectiveSize != null });

  if (item.statusCode) {
    parts.push({ text: `HTTP ${item.statusCode}`, strong: false });
  }

  metaEl.innerHTML = parts
    .map(
      (p) =>
        `<span class="meta-item${p.strong ? " meta-item-strong" : ""}">${escapeHtml(p.text)}</span>`
    )
    .join(`<span class="meta-sep" aria-hidden="true"></span>`);
}

function updateItemExtraMeta(item, patch, metaEl) {
  const prev = mediaMetaCache.get(item.id) || {};
  const next = { ...prev, ...patch };
  mediaMetaCache.set(item.id, next);
  renderMediaMeta(metaEl, item);
}

async function probeCachedPreviewSize(item, previewUrl, metaEl) {
  if (item.sizeBytes != null || !state.previewBaseUrl) return;
  const existing = mediaMetaCache.get(item.id);
  if (existing && existing.sizeBytes != null) return;
  try {
    const resp = await fetch(previewUrl, { method: "HEAD" });
    const szHeader = resp.headers.get("X-WireGrab-File-Size") || resp.headers.get("Content-Length");
    const parsed = szHeader ? Number(szHeader) : NaN;
    if (Number.isFinite(parsed) && parsed > 0) {
      updateItemExtraMeta(item, { sizeBytes: parsed }, metaEl);
    }
  } catch (_) {}
}

function createThumbElement(item, metaEl) {
  const wrap = document.createElement("div");
  wrap.className = "media-thumb";

  if (item.category === "image" && isGifItem(item)) {
    const previewUrl = getPreviewUrl(item);
    wrap.classList.add("media-thumb-gif");

    const canvas = document.createElement("canvas");
    canvas.className = "thumb-gif-canvas";
    canvas.width = 120;
    canvas.height = 74;

    const animImg = document.createElement("img");
    animImg.className = "thumb-gif-anim";
    animImg.alt = "";
    animImg.loading = "lazy";

    const badge = document.createElement("span");
    badge.className = "thumb-badge";
    badge.textContent = "GIF";

    wrap.append(canvas, animImg, badge);

    // Capture first frame onto canvas so GIF stays paused until hovered
    const loader = new Image();
    loader.crossOrigin = "anonymous";
    loader.onload = () => {
      if (loader.naturalWidth > 0 && loader.naturalHeight > 0) {
        updateItemExtraMeta(item, { width: loader.naturalWidth, height: loader.naturalHeight }, metaEl);
      }
      probeCachedPreviewSize(item, previewUrl, metaEl);
      try {
        const ctx = canvas.getContext("2d");
        if (ctx && loader.naturalWidth > 0 && loader.naturalHeight > 0) {
          const scale = Math.max(canvas.width / loader.naturalWidth, canvas.height / loader.naturalHeight);
          const dw = loader.naturalWidth * scale;
          const dh = loader.naturalHeight * scale;
          const dx = (canvas.width - dw) / 2;
          const dy = (canvas.height - dh) / 2;
          ctx.clearRect(0, 0, canvas.width, canvas.height);
          ctx.drawImage(loader, dx, dy, dw, dh);
        }
      } catch (_) {
        animImg.src = previewUrl;
        wrap.classList.add("is-playing");
      }
    };
    loader.onerror = () => {
      wrap.innerHTML = `<div class="thumb-fallback">🎞️</div>`;
    };
    loader.src = previewUrl;

    wrap.addEventListener("mouseenter", () => {
      animImg.src = previewUrl;
      wrap.classList.add("is-playing");
      showHoverPopover(wrap, previewUrl, item.filename);
    });
    wrap.addEventListener("mouseleave", () => {
      wrap.classList.remove("is-playing");
      hideHoverPopover();
    });
    wrap.addEventListener("click", () => {
      const playing = wrap.classList.toggle("is-playing");
      if (playing) {
        animImg.src = previewUrl;
      }
    });

    return wrap;
  }

  if (item.category === "image") {
    const previewUrl = getPreviewUrl(item);
    const img = document.createElement("img");
    img.className = "thumb-img";
    img.src = previewUrl;
    img.loading = "lazy";
    img.alt = "";
    img.onload = () => {
      if (img.naturalWidth > 0 && img.naturalHeight > 0) {
        updateItemExtraMeta(item, { width: img.naturalWidth, height: img.naturalHeight }, metaEl);
      }
      probeCachedPreviewSize(item, previewUrl, metaEl);
    };
    img.onerror = () => {
      wrap.innerHTML = `<div class="thumb-fallback">🖼️</div>`;
    };
    wrap.appendChild(img);

    wrap.addEventListener("mouseenter", () => {
      if (img.complete && img.naturalWidth > 0) {
        showHoverPopover(wrap, previewUrl, item.filename);
      }
    });
    wrap.addEventListener("mouseleave", hideHoverPopover);
    return wrap;
  }

  if (item.category === "video") {
    const previewUrl = getPreviewUrl(item);
    wrap.classList.add("media-thumb-video");

    const video = document.createElement("video");
    video.className = "thumb-video";
    video.src = previewUrl;
    video.muted = true;
    video.playsInline = true;
    video.preload = "metadata";

    const badge = document.createElement("span");
    badge.className = "thumb-badge thumb-time";
    badge.textContent = "VIDEO";

    const track = document.createElement("div");
    track.className = "thumb-scrub-track";
    const bar = document.createElement("div");
    bar.className = "thumb-scrub-bar";
    track.appendChild(bar);

    wrap.append(video, badge, track);

    let totalDuration = 0;
    let pendingTime = null;
    let rafId = 0;

    video.addEventListener("loadedmetadata", () => {
      const patch = {};
      if (video.videoWidth > 0 && video.videoHeight > 0) {
        patch.width = video.videoWidth;
        patch.height = video.videoHeight;
      }
      if (Number.isFinite(video.duration) && video.duration > 0) {
        totalDuration = video.duration;
        patch.duration = totalDuration;
        badge.textContent = formatDuration(totalDuration);
        try {
          video.currentTime = Math.min(0.1, totalDuration * 0.05);
        } catch (_) {}
      }
      if (Object.keys(patch).length > 0) {
        updateItemExtraMeta(item, patch, metaEl);
      }
      probeCachedPreviewSize(item, previewUrl, metaEl);
    });

    video.addEventListener("error", () => {
      wrap.classList.remove("media-thumb-video");
      wrap.innerHTML = `<div class="thumb-fallback">🎬</div>`;
    });

    const scrubAtClientX = (clientX) => {
      if (!totalDuration || !Number.isFinite(video.duration)) return;
      const rect = wrap.getBoundingClientRect();
      if (rect.width <= 0) return;
      const ratio = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width));
      const target = ratio * totalDuration;

      wrap.classList.add("is-scrubbing");
      bar.style.width = `${(ratio * 100).toFixed(1)}%`;
      badge.textContent = `${formatDuration(target)} / ${formatDuration(totalDuration)}`;

      pendingTime = target;
      if (!rafId) {
        rafId = requestAnimationFrame(() => {
          rafId = 0;
          if (pendingTime != null && !video.seeking) {
            try {
              video.currentTime = pendingTime;
            } catch (_) {}
          }
        });
      }
    };

    wrap.addEventListener("mousemove", (e) => scrubAtClientX(e.clientX));
    wrap.addEventListener("mouseleave", () => {
      wrap.classList.remove("is-scrubbing");
      if (totalDuration > 0) {
        badge.textContent = formatDuration(totalDuration);
      }
    });
    wrap.addEventListener(
      "touchmove",
      (e) => {
        if (e.touches && e.touches[0]) {
          scrubAtClientX(e.touches[0].clientX);
        }
      },
      { passive: true }
    );
    wrap.addEventListener("touchend", () => {
      wrap.classList.remove("is-scrubbing");
      if (totalDuration > 0) {
        badge.textContent = formatDuration(totalDuration);
      }
    });

    return wrap;
  }

  const icons = {
    stream: "📡",
    audio: "🎵",
    document: "📄",
    other: "📦",
  };
  wrap.innerHTML = `<div class="thumb-fallback">${icons[item.category] || "📦"}</div>`;
  return wrap;
}

function createCaptureCardElement(item) {
  const card = document.createElement("div");
  card.className = "media-card";
  card.dataset.mediaId = item.id;

  const info = document.createElement("div");
  info.className = "media-info";
  info.innerHTML = `
    <div class="media-title-row">
      <span class="cat-tag cat-${escapeHtml(item.category)}">${escapeHtml(categoryLabel(item.category))}</span>
      <span class="media-name">${escapeHtml(item.filename)}</span>
    </div>
    <div class="media-url" title="${escapeHtml(item.url)}">${escapeHtml(item.url)}</div>
    <div class="media-meta"></div>
  `;

  const metaEl = info.querySelector(".media-meta");
  renderMediaMeta(metaEl, item);

  const thumb = createThumbElement(item, metaEl);

  const actions = document.createElement("div");
  actions.className = "media-actions";
  actions.innerHTML = `
    <button class="btn btn-ghost btn-sm" data-copy="${escapeHtml(item.url)}">${escapeHtml(t("copyUrl"))}</button>
    <button class="btn btn-primary btn-sm" data-download="${escapeHtml(item.id)}">${escapeHtml(t("download"))}</button>
  `;

  card.append(thumb, info, actions);
  return card;
}

function renderCaptures() {
  hideHoverPopover();
  const q = state.searchQuery.toLowerCase();
  const filtered = state.captures.filter((item) => {
    if (state.activeCategory && item.category !== state.activeCategory) return false;
    if (q) {
      return (
        item.filename.toLowerCase().includes(q) ||
        item.url.toLowerCase().includes(q) ||
        item.mimeType.toLowerCase().includes(q)
      );
    }
    return true;
  });

  els.captureCount.textContent = state.captures.length;

  if (filtered.length === 0) {
    els.captureList.innerHTML = `
      <div class="empty-state">
        <div class="empty-icon">📡</div>
        <h3>${state.captures.length === 0 ? t("emptyCapturesTitle") : t("emptyFilterTitle")}</h3>
        <p>${state.captures.length === 0 ? t("emptyCapturesDesc") : t("emptyFilterDesc")}</p>
      </div>`;
    return;
  }

  const fragment = document.createDocumentFragment();
  for (const item of filtered) {
    let card = cardNodeCache.get(item.id);
    if (!card) {
      card = createCaptureCardElement(item);
      cardNodeCache.set(item.id, card);
    }
    fragment.appendChild(card);
  }
  els.captureList.replaceChildren(fragment);
}

function renderDownloads() {
  els.downloadCount.textContent = state.downloads.length;

  if (state.downloads.length === 0) {
    els.downloadList.innerHTML = `
      <div class="empty-state">
        <div class="empty-icon">⬇️</div>
        <h3>${t("emptyDownloadsTitle")}</h3>
        <p>${t("emptyDownloadsDesc")}</p>
      </div>`;
    return;
  }

  els.downloadList.innerHTML = state.downloads
    .map((task) => {
      let pct = 0;
      let progressLabel = formatBytes(task.downloadedBytes);
      if (task.segmentsTotal) {
        pct = Math.round(((task.segmentsDone || 0) / task.segmentsTotal) * 100);
        progressLabel = t("segmentProgress", task.segmentsDone || 0, task.segmentsTotal, formatBytes(task.downloadedBytes));
      } else if (task.totalBytes && task.totalBytes > 0) {
        pct = Math.min(100, Math.round((task.downloadedBytes / task.totalBytes) * 100));
        progressLabel = `${formatBytes(task.downloadedBytes)} / ${formatBytes(task.totalBytes)} (${pct}%)`;
      } else if (task.status === "completed") {
        pct = 100;
      }

      const tagClass =
        task.status === "completed" ? "audio" : task.status === "failed" ? "failed" : "video";

      return `
      <div class="media-card">
        <div class="media-info">
          <div class="media-title-row">
            <span class="cat-tag cat-${tagClass}">${escapeHtml(statusLabel(task.status))}</span>
            <span class="media-name">${escapeHtml(task.filename)}</span>
          </div>
          <div class="media-meta">
            <span>${progressLabel}</span>
            <span>${escapeHtml(task.savePath)}</span>
          </div>
          ${task.error ? `<div class="media-meta" style="color:#FCA5A5">${escapeHtml(task.error)}</div>` : ""}
          <div class="progress-wrap">
            <div class="progress-bar" style="width:${pct}%"></div>
          </div>
        </div>
      </div>`;
    })
    .join("");
}

async function init() {
  applyLanguage(state.lang);

  if (!invoke) {
    els.platformBadge.textContent = t("previewMode");
    return;
  }

  try {
    const info = await invoke("get_platform_info");
    state.platformReady = true;
    state.previewBaseUrl = info.previewBaseUrl || "";
    els.platformBadge.textContent = `${info.os.toUpperCase()} • ${info.snifferEngine}`;
    els.downloadDirText.textContent = info.downloadDir;
  } catch (e) {
    state.platformReady = true;
    els.platformBadge.textContent = "WireGrab";
  }

  state.captures = await invoke("list_captures", { filter: null });
  state.downloads = await invoke("list_downloads");
  renderCaptures();
  renderDownloads();

  if (listen) {
    await listen("media-captured", (event) => {
      const item = event.payload;
      if (!state.captures.some((c) => c.id === item.id || c.url === item.url)) {
        state.captures.unshift(item);
        renderCaptures();
      }
    });

    await listen("download-progress", (event) => {
      const task = event.payload;
      const idx = state.downloads.findIndex((d) => d.id === task.id);
      if (idx >= 0) {
        state.downloads[idx] = task;
      } else {
        state.downloads.unshift(task);
      }
      renderDownloads();
    });
  }
}

els.langTrBtn?.addEventListener("click", () => applyLanguage("tr"));
els.langEnBtn?.addEventListener("click", () => applyLanguage("en"));

els.sniffBtn.addEventListener("click", async () => {
  const url = els.urlInput.value.trim();
  if (!url) return showToast(t("toastEnterUrl"), true);
  try {
    const target = /^https?:\/\//i.test(url) ? url : `https://${url}`;
    if (window.WireGrabAndroid?.openBrowser) {
      window.WireGrabAndroid.openBrowser(target, state.lang, false);
      showToast(t("toastSniffStarted", target));
      return;
    }
    await invoke("open_browser_session", { url: target, pickerMode: false, lang: state.lang });
    els.closeBrowserBtn.classList.remove("hidden");
    showToast(t("toastSniffStarted", target));
  } catch (e) {
    showToast(String(e), true);
  }
});

els.browserModeBtn?.addEventListener("click", async () => {
  const rawUrl = els.urlInput.value.trim();
  const target = rawUrl
    ? /^https?:\/\//i.test(rawUrl)
      ? rawUrl
      : `https://${rawUrl}`
    : "https://www.google.com";
  try {
    if (window.WireGrabAndroid?.openBrowser) {
      window.WireGrabAndroid.openBrowser(target, state.lang, true);
      showToast(t("toastBrowserPickerOpened"));
      return;
    }
    await invoke("open_browser_picker_mode", { url: rawUrl || null, lang: state.lang });
    els.closeBrowserBtn.classList.remove("hidden");
    showToast(t("toastBrowserPickerOpened"));
  } catch (e) {
    showToast(String(e), true);
  }
});

els.probeBtn.addEventListener("click", async () => {
  const url = els.urlInput.value.trim();
  if (!url) return showToast(t("toastEnterMediaUrl"), true);
  try {
    const item = await invoke("probe_media_url", { url });
    if (item) {
      showToast(t("toastMediaCaptured", item.filename));
    } else {
      showToast(t("toastNotMedia"), true);
    }
  } catch (e) {
    showToast(String(e), true);
  }
});

els.closeBrowserBtn.addEventListener("click", async () => {
  await invoke("close_browser_session");
  els.closeBrowserBtn.classList.add("hidden");
  showToast(t("toastBrowserClosed"));
});

els.clearBtn.addEventListener("click", async () => {
  await invoke("clear_captures");
  state.captures = [];
  cardNodeCache.clear();
  mediaMetaCache.clear();
  renderCaptures();
  showToast(t("toastCleared"));
});

els.categoryPills.addEventListener("click", (e) => {
  const btn = e.target.closest(".pill");
  if (!btn) return;
  els.categoryPills.querySelectorAll(".pill").forEach((p) => p.classList.remove("active"));
  btn.classList.add("active");
  state.activeCategory = btn.dataset.cat || "";
  renderCaptures();
});

els.searchInput.addEventListener("input", (e) => {
  state.searchQuery = e.target.value;
  renderCaptures();
});

document.querySelectorAll(".tab").forEach((tab) => {
  tab.addEventListener("click", () => {
    document.querySelectorAll(".tab").forEach((tEl) => tEl.classList.remove("active"));
    tab.classList.add("active");
    state.activeTab = tab.dataset.tab;
    els.capturesView.classList.toggle("hidden", state.activeTab !== "captures");
    els.downloadsView.classList.toggle("hidden", state.activeTab !== "downloads");
  });
});

els.captureList.addEventListener("click", async (e) => {
  const copyBtn = e.target.closest("[data-copy]");
  if (copyBtn) {
    await navigator.clipboard.writeText(copyBtn.dataset.copy);
    showToast(t("toastCopied"));
    return;
  }
  const dlBtn = e.target.closest("[data-download]");
  if (dlBtn) {
    try {
      await invoke("start_download", { mediaId: dlBtn.dataset.download });
      showToast(t("toastDownloadStarted"));
    } catch (err) {
      showToast(String(err), true);
    }
  }
});

els.urlInput.addEventListener("keydown", (e) => {
  if (e.key === "Enter") els.sniffBtn.click();
});

const SUPPORT_URLS = {
  bmc: "https://buymeacoffee.com/bykyo",
  githubIssues: "https://github.com/conquERROR76/WireGrab/issues/new",
};

async function openExternal(url) {
  try {
    if (window.WireGrabAndroid?.openExternalUrl) {
      window.WireGrabAndroid.openExternalUrl(url);
      return;
    }
    if (invoke) {
      await invoke("open_external_url", { url });
      return;
    }
    window.open(url, "_blank", "noopener,noreferrer");
  } catch (e) {
    showToast(t("toastLinkError", e), true);
  }
}

document.getElementById("bmcBtn")?.addEventListener("click", () => openExternal(SUPPORT_URLS.bmc));
document.getElementById("feedbackBtn")?.addEventListener("click", () => openExternal(SUPPORT_URLS.githubIssues));

init();
