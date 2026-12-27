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
    clipboardOff: "📋 Pano: Kapalı",
    clipboardOn: "📋 Pano: Aktif",
    clipboardTitle: "Panodaki medya linklerini otomatik izle",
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
    sortNewest: "En Yeni",
    sortSizeDesc: "Boyut (Büyük → Küçük)",
    sortSizeAsc: "Boyut (Küçük → Büyük)",
    sortNameAsc: "Ada Göre (A → Z)",
    minSizeAll: "Boyut: Tümü",
    hideSegments: "Parçaları Gizle",
    hideSegmentsTitle: ".ts ve .m4s parça dosyalarını gizle",
    searchPlaceholder: "Dosya adı, URL veya MIME ara...",
    saveFolder: "Kayıt klasörü:",
    changeFolder: "Klasör Değiştir",
    clearFinished: "Bitenleri Temizle",
    selectedCount: (n) => `${n} öğe seçili`,
    downloadSelected: "Seçilenleri İndir",
    clearSelection: "Seçimi Kaldır",
    muxPair: "🎬+🎵 Video + Ses Birleştir",
    emptyCapturesTitle: "Ağ trafiği bekleniyor",
    emptyCapturesDesc:
      "Yukarıya bir site linki yapıştırıp <strong>Canlı Yakala</strong>'ya tıklayın. Sayfada video oynattığınızda medya istekleri burada anlık olarak listelenir.",
    emptyFilterTitle: "Filtreye uyan medya yok",
    emptyFilterDesc: "Farklı bir kategori seçin veya arama kutusunu temizleyin.",
    emptyDownloadsTitle: "Henüz indirme yok",
    emptyDownloadsDesc:
      "Yakalanan bir medyanın yanındaki <strong>İndir</strong> butonuna tıklayarak tek tıkla indirebilirsiniz.",
    copyUrl: "URL",
    copyCurl: "cURL",
    download: "İndir",
    optionsBtn: "⚙️",
    optionsTitle: "Dosya adı / Kalite / Ses çıkarma seçenekleri",
    playPreview: "Oynat",
    pause: "Duraklat",
    resume: "Devam Et",
    retry: "Yeniden Dene",
    cancel: "İptal",
    openFile: "Aç",
    showInFolder: "Klasörde Göster",
    remove: "Sil",
    unknownSize: "Boyut bilinmiyor",
    segmentProgress: (done, total, bytes) => `Parça ${done}/${total} (${bytes})`,
    etaLabel: (sec) => {
      if (sec == null) return "";
      if (sec < 60) return `~${sec} sn`;
      const m = Math.floor(sec / 60);
      const s = sec % 60;
      return `~${m} dk ${s} sn`;
    },
    statusQueued: "Sırada",
    statusDownloading: "İndiriliyor",
    statusPaused: "Duraklatıldı",
    statusMerging: "Birleştiriliyor",
    statusCompleted: "Tamamlandı",
    statusFailed: "Hata",
    statusCancelled: "İptal",
    dlOptionsTitle: "İndirme Seçenekleri",
    filenameLabel: "Dosya Adı",
    qualityLabel: "Akış Kalitesi (HLS)",
    audioTrackLabel: "Ses Kanalı",
    audioTrackDefault: "Varsayılan (Gömülü)",
    extractAudioLabel: "Sadece Ses Çıkar (FFmpeg)",
    startDownloadBtn: "İndirmeyi Başlat",
    hlsLoading: "HLS varyantları taranıyor...",
    hlsEncryptedHint: "🔒 AES-128 şifreli akış — otomatik çözülecek",
    hlsDirectHint: (n) => `${n} parça (paralel 6 iş parçacığı ile indirilecek)`,
    toastEnterUrl: "Lütfen bir site adresi girin.",
    toastEnterMediaUrl: "Lütfen bir medya URL'si girin.",
    toastSniffStarted: (url) => `Canlı yakalama başlatıldı: ${url}`,
    toastMediaCaptured: (name) => `Medya yakalandı: ${name}`,
    toastNotMedia: "Bu URL indirilebilir medya olarak algılanmadı.",
    toastBrowserClosed: "Tarayıcı oturumu kapatıldı.",
    toastCleared: "Yakalanan liste temizlendi.",
    toastCopied: "URL panoya kopyalandı.",
    toastCurlCopied: "cURL komutu (tüm başlıklarla) panoya kopyalandı.",
    toastDownloadStarted: "İndirme başlatıldı — İndirmeler sekmesinden takip edebilirsiniz.",
    toastBatchStarted: (n) => `${n} öğe indirme kuyruğuna eklendi.`,
    toastMuxStarted: "Video + Ses birleştirme başlatıldı (FFmpeg).",
    toastFolderUpdated: (dir) => `Kayıt klasörü güncellendi: ${dir}`,
    toastClipboardEnabled: "Pano izleyici aktif — medya linki kopyaladığınızda otomatik taranacak.",
    toastClipboardDisabled: "Pano izleyici kapatıldı.",
    toastClipboardDetected: (url) => `Panodan medya linki yakalandı: ${url}`,
    toastSharedUrl: (url) => `Paylaşılan bağlantı alındı: ${url}`,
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
    clipboardOff: "📋 Clipboard: Off",
    clipboardOn: "📋 Clipboard: On",
    clipboardTitle: "Auto-watch clipboard for media links",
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
    sortNewest: "Newest",
    sortSizeDesc: "Size (Largest first)",
    sortSizeAsc: "Size (Smallest first)",
    sortNameAsc: "Name (A → Z)",
    minSizeAll: "Size: All",
    hideSegments: "Hide Segments",
    hideSegmentsTitle: "Hide .ts and .m4s chunk files",
    searchPlaceholder: "Search filename, URL, or MIME...",
    saveFolder: "Save folder:",
    changeFolder: "Change Folder",
    clearFinished: "Clear Finished",
    selectedCount: (n) => `${n} selected`,
    downloadSelected: "Download Selected",
    clearSelection: "Clear Selection",
    muxPair: "🎬+🎵 Mux Video + Audio",
    emptyCapturesTitle: "Waiting for network traffic",
    emptyCapturesDesc:
      "Paste a website URL above and click <strong>Live Capture</strong>. Media requests will appear here in real time as you play video or audio.",
    emptyFilterTitle: "No matching media",
    emptyFilterDesc: "Select a different category or clear the search box.",
    emptyDownloadsTitle: "No downloads yet",
    emptyDownloadsDesc:
      "Click <strong>Download</strong> next to any captured media item to save it in one click.",
    copyUrl: "URL",
    copyCurl: "cURL",
    download: "Download",
    optionsBtn: "⚙️",
    optionsTitle: "Filename / Quality / Audio extraction options",
    playPreview: "Play",
    pause: "Pause",
    resume: "Resume",
    retry: "Retry",
    cancel: "Cancel",
    openFile: "Open",
    showInFolder: "Show in Folder",
    remove: "Remove",
    unknownSize: "Unknown size",
    segmentProgress: (done, total, bytes) => `Segment ${done}/${total} (${bytes})`,
    etaLabel: (sec) => {
      if (sec == null) return "";
      if (sec < 60) return `~${sec}s`;
      const m = Math.floor(sec / 60);
      const s = sec % 60;
      return `~${m}m ${s}s`;
    },
    statusQueued: "Queued",
    statusDownloading: "Downloading",
    statusPaused: "Paused",
    statusMerging: "Merging",
    statusCompleted: "Completed",
    statusFailed: "Failed",
    statusCancelled: "Cancelled",
    dlOptionsTitle: "Download Options",
    filenameLabel: "Filename",
    qualityLabel: "Stream Quality (HLS)",
    audioTrackLabel: "Audio Track",
    audioTrackDefault: "Default (Embedded)",
    extractAudioLabel: "Extract Audio Only (FFmpeg)",
    startDownloadBtn: "Start Download",
    hlsLoading: "Inspecting HLS variants...",
    hlsEncryptedHint: "🔒 AES-128 encrypted stream — decrypted automatically",
    hlsDirectHint: (n) => `${n} segments (parallel 6-worker download)`,
    toastEnterUrl: "Please enter a website URL.",
    toastEnterMediaUrl: "Please enter a media URL.",
    toastSniffStarted: (url) => `Live capture started: ${url}`,
    toastMediaCaptured: (name) => `Media captured: ${name}`,
    toastNotMedia: "This URL was not detected as downloadable media.",
    toastBrowserClosed: "Browser session closed.",
    toastCleared: "Captured list cleared.",
    toastCopied: "URL copied to clipboard.",
    toastCurlCopied: "cURL command (with headers) copied to clipboard.",
    toastDownloadStarted: "Download started — track progress in the Downloads tab.",
    toastBatchStarted: (n) => `Queued ${n} items for download.`,
    toastMuxStarted: "Video + Audio muxing started (FFmpeg).",
    toastFolderUpdated: (dir) => `Save folder updated: ${dir}`,
    toastClipboardEnabled: "Clipboard monitor active — copied media links will be auto-probed.",
    toastClipboardDisabled: "Clipboard monitor turned off.",
    toastClipboardDetected: (url) => `Detected media link from clipboard: ${url}`,
    toastSharedUrl: (url) => `Received shared link: ${url}`,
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
  sortBy: "newest",
  minSizeBytes: 0,
  hideSegments: true,
  activeTab: "captures",
  platformReady: false,
  isMobile: false,
  ffmpegAvailable: false,
  previewBaseUrl: "",
  selectedIds: new Set(),
  clipboardMonitor: false,
  lastClipboardText: "",
  modalMedia: null,
};

const cardNodeCache = new Map();
const mediaMetaCache = new Map();

const els = {
  platformBadge: document.getElementById("platformBadge"),
  versionBadge: document.getElementById("versionBadge"),
  bridgeBadge: document.getElementById("bridgeBadge"),
  downloadDirText: document.getElementById("downloadDirText"),
  urlInput: document.getElementById("urlInput"),
  sniffBtn: document.getElementById("sniffBtn"),
  probeBtn: document.getElementById("probeBtn"),
  closeBrowserBtn: document.getElementById("closeBrowserBtn"),
  browserModeBtn: document.getElementById("browserModeBtn"),
  clipboardToggleBtn: document.getElementById("clipboardToggleBtn"),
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
  sortSelect: document.getElementById("sortSelect"),
  minSizeSelect: document.getElementById("minSizeSelect"),
  hideSegmentsCheck: document.getElementById("hideSegmentsCheck"),
  batchBar: document.getElementById("batchBar"),
  selectAllCheck: document.getElementById("selectAllCheck"),
  selectedCountText: document.getElementById("selectedCountText"),
  batchDownloadBtn: document.getElementById("batchDownloadBtn"),
  muxSelectedBtn: document.getElementById("muxSelectedBtn"),
  clearSelectionBtn: document.getElementById("clearSelectionBtn"),
  changeDirBtn: document.getElementById("changeDirBtn"),
  clearFinishedBtn: document.getElementById("clearFinishedBtn"),
  langTrBtn: document.getElementById("langTrBtn"),
  langEnBtn: document.getElementById("langEnBtn"),
  hoverPreviewPopover: document.getElementById("hoverPreviewPopover"),
  hoverPreviewImg: document.getElementById("hoverPreviewImg"),
  hoverPreviewCaption: document.getElementById("hoverPreviewCaption"),
  // Download options modal
  downloadModal: document.getElementById("downloadModal"),
  dlModalTitle: document.getElementById("dlModalTitle"),
  dlModalCloseBtn: document.getElementById("dlModalCloseBtn"),
  dlModalCancelBtn: document.getElementById("dlModalCancelBtn"),
  dlModalConfirmBtn: document.getElementById("dlModalConfirmBtn"),
  dlFilenameInput: document.getElementById("dlFilenameInput"),
  hlsOptionsWrap: document.getElementById("hlsOptionsWrap"),
  hlsVariantSelect: document.getElementById("hlsVariantSelect"),
  hlsMetaHint: document.getElementById("hlsMetaHint"),
  hlsAudioWrap: document.getElementById("hlsAudioWrap"),
  hlsAudioSelect: document.getElementById("hlsAudioSelect"),
  extractAudioWrap: document.getElementById("extractAudioWrap"),
  extractAudioCheck: document.getElementById("extractAudioCheck"),
  audioFormatSelect: document.getElementById("audioFormatSelect"),
  // Player modal
  playerModal: document.getElementById("playerModal"),
  playerModalTitle: document.getElementById("playerModalTitle"),
  playerModalCloseBtn: document.getElementById("playerModalCloseBtn"),
  playerModalBody: document.getElementById("playerModalBody"),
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
    paused: "statusPaused",
    merging: "statusMerging",
    remuxing: "statusMerging",
    completed: "statusCompleted",
    failed: "statusFailed",
    cancelled: "statusCancelled",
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
    if (key === "clipboardOff" || key === "clipboardOn") return;
    el.textContent = t(key);
  });

  document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
    el.setAttribute("placeholder", t(el.getAttribute("data-i18n-placeholder")));
  });

  document.querySelectorAll("[data-i18n-title]").forEach((el) => {
    el.setAttribute("title", t(el.getAttribute("data-i18n-title")));
  });

  updateClipboardButtonUi();

  if (!invoke && !state.platformReady) {
    els.platformBadge.textContent = t("previewMode");
  }

  cardNodeCache.clear();
  renderCaptures();
  renderDownloads();
}

function updateClipboardButtonUi() {
  if (!els.clipboardToggleBtn) return;
  els.clipboardToggleBtn.textContent = state.clipboardMonitor ? t("clipboardOn") : t("clipboardOff");
  els.clipboardToggleBtn.classList.toggle("btn-active-toggle", state.clipboardMonitor);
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

function formatSpeed(bps) {
  if (!bps || bps <= 0) return "";
  return `${formatBytes(bps)}/s`;
}

function escapeHtml(str) {
  return String(str)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function buildCurlCommand(item) {
  const quote = (s) => `'${String(s).replace(/'/g, "'\\''")}'`;
  const parts = [`curl -L ${quote(item.url)}`];
  const headers = item.requestHeaders || {};
  for (const [k, v] of Object.entries(headers)) {
    parts.push(`-H ${quote(`${k}: ${v}`)}`);
  }
  parts.push(`-o ${quote(item.filename || "download.bin")}`);
  return parts.join(" ");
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

function isHlsItem(item) {
  const mime = (item.mimeType || "").toLowerCase();
  const ext = (item.extension || "").toLowerCase();
  return item.isStream && (ext === "m3u8" || mime.includes("mpegurl") || item.url.toLowerCase().includes(".m3u8"));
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

  parts.push({ text: getFormatLabel(item), strong: true });
  if (item.mimeType) parts.push({ text: item.mimeType, strong: false });

  const res = resolutionLabel(extra.width, extra.height, item.category === "video");
  if (res) parts.push({ text: res, strong: true });

  if (item.category === "video" && extra.duration && Number.isFinite(extra.duration) && extra.duration > 0) {
    parts.push({ text: formatDuration(extra.duration), strong: false });
  }

  const effectiveSize = extra.sizeBytes ?? item.sizeBytes;
  if (item.category === "video") {
    const br = formatBitrate(effectiveSize, extra.duration);
    if (br) parts.push({ text: br, strong: true });
  }

  parts.push({ text: formatBytes(effectiveSize), strong: effectiveSize != null });

  if (item.statusCode) parts.push({ text: `HTTP ${item.statusCode}`, strong: false });

  metaEl.innerHTML = parts
    .map((p) => `<span class="meta-item${p.strong ? " meta-item-strong" : ""}">${escapeHtml(p.text)}</span>`)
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

function openPlayerModal(item) {
  const previewUrl = getPreviewUrl(item);
  els.playerModalTitle.textContent = item.filename || item.url;
  els.playerModalBody.innerHTML = "";

  if (item.category === "video") {
    const v = document.createElement("video");
    v.src = previewUrl;
    v.controls = true;
    v.autoplay = true;
    v.playsInline = true;
    els.playerModalBody.appendChild(v);
  } else if (item.category === "audio") {
    const a = document.createElement("audio");
    a.src = previewUrl;
    a.controls = true;
    a.autoplay = true;
    els.playerModalBody.appendChild(a);
  } else if (item.category === "image") {
    const img = document.createElement("img");
    img.src = previewUrl;
    img.alt = item.filename;
    els.playerModalBody.appendChild(img);
  } else {
    return;
  }

  els.playerModal.classList.remove("hidden");
}

function closePlayerModal() {
  els.playerModal.classList.add("hidden");
  els.playerModalBody.innerHTML = "";
}

async function openDownloadModal(item) {
  state.modalMedia = item;
  els.dlFilenameInput.value = item.filename || "";
  els.extractAudioCheck.checked = false;
  els.audioFormatSelect.classList.add("hidden");
  els.extractAudioWrap.classList.toggle(
    "hidden",
    state.isMobile || !state.ffmpegAvailable || !["video", "stream"].includes(item.category)
  );

  els.hlsOptionsWrap.classList.add("hidden");
  els.hlsAudioWrap.classList.add("hidden");
  els.hlsVariantSelect.innerHTML = "";
  els.hlsAudioSelect.innerHTML = "";
  els.hlsMetaHint.textContent = "";

  els.downloadModal.classList.remove("hidden");

  if (isHlsItem(item) && invoke) {
    els.hlsOptionsWrap.classList.remove("hidden");
    els.hlsMetaHint.textContent = t("hlsLoading");
    try {
      const info = await invoke("inspect_hls_stream", { mediaId: item.id });
      if (info.isMaster && info.variants.length > 0) {
        els.hlsVariantSelect.innerHTML = info.variants
          .map((v) => `<option value="${escapeHtml(v.url)}">${escapeHtml(v.label)}</option>`)
          .join("");
        els.hlsMetaHint.textContent = `${info.variants.length} kalite seçeneği bulundu`;
        if (info.audioTracks && info.audioTracks.length > 0) {
          els.hlsAudioWrap.classList.remove("hidden");
          els.hlsAudioSelect.innerHTML =
            `<option value="">${escapeHtml(t("audioTrackDefault"))}</option>` +
            info.audioTracks
              .map(
                (a) =>
                  `<option value="${escapeHtml(a.url)}">${escapeHtml(a.name)}${a.language ? ` (${escapeHtml(a.language)})` : ""}</option>`
              )
              .join("");
        }
      } else {
        els.hlsVariantSelect.innerHTML = `<option value="">Auto</option>`;
        els.hlsMetaHint.textContent = info.isEncrypted
          ? t("hlsEncryptedHint")
          : info.segmentCount
            ? t("hlsDirectHint", info.segmentCount)
            : "";
      }
    } catch (_) {
      els.hlsVariantSelect.innerHTML = `<option value="">Auto (En Yüksek)</option>`;
      els.hlsMetaHint.textContent = "";
    }
  }
}

function closeDownloadModal() {
  els.downloadModal.classList.add("hidden");
  state.modalMedia = null;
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
          ctx.clearRect(0, 0, canvas.width, canvas.height);
          ctx.drawImage(loader, (canvas.width - dw) / 2, (canvas.height - dh) / 2, dw, dh);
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
    wrap.addEventListener("click", () => openPlayerModal(item));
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
    wrap.addEventListener("click", () => openPlayerModal(item));
    wrap.style.cursor = "pointer";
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
      if (totalDuration > 0) badge.textContent = formatDuration(totalDuration);
    });
    wrap.addEventListener("click", () => openPlayerModal(item));
    return wrap;
  }

  const icons = { stream: "📡", audio: "🎵", document: "📄", other: "📦" };
  wrap.innerHTML = `<div class="thumb-fallback">${icons[item.category] || "📦"}</div>`;
  if (item.category === "audio") {
    wrap.style.cursor = "pointer";
    wrap.addEventListener("click", () => openPlayerModal(item));
  }
  return wrap;
}

function createCaptureCardElement(item) {
  const card = document.createElement("div");
  card.className = "media-card";
  card.dataset.mediaId = item.id;
  if (state.selectedIds.has(item.id)) card.classList.add("is-selected");

  const selectWrap = document.createElement("div");
  selectWrap.className = "media-select-wrap";
  const checkbox = document.createElement("input");
  checkbox.type = "checkbox";
  checkbox.className = "media-select-check";
  checkbox.dataset.selectId = item.id;
  checkbox.checked = state.selectedIds.has(item.id);
  selectWrap.appendChild(checkbox);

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
    <button class="btn btn-ghost btn-sm" data-curl="${escapeHtml(item.id)}" title="Copy as cURL">${escapeHtml(t("copyCurl"))}</button>
    <button class="btn btn-ghost btn-sm" data-copy="${escapeHtml(item.url)}">${escapeHtml(t("copyUrl"))}</button>
    <button class="btn btn-secondary btn-sm" data-options="${escapeHtml(item.id)}" title="${escapeHtml(t("optionsTitle"))}">${escapeHtml(t("optionsBtn"))}</button>
    <button class="btn btn-primary btn-sm" data-download="${escapeHtml(item.id)}">${escapeHtml(t("download"))}</button>
  `;

  card.append(selectWrap, thumb, info, actions);
  return card;
}

function getFilteredCaptures() {
  const q = state.searchQuery.toLowerCase();
  const list = state.captures.filter((item) => {
    if (state.activeCategory && item.category !== state.activeCategory) return false;
    if (state.hideSegments && (item.extension === "ts" || item.extension === "m4s")) return false;
    const effSize = mediaMetaCache.get(item.id)?.sizeBytes ?? item.sizeBytes ?? 0;
    if (state.minSizeBytes > 0 && effSize < state.minSizeBytes) return false;
    if (q) {
      return (
        item.filename.toLowerCase().includes(q) ||
        item.url.toLowerCase().includes(q) ||
        item.mimeType.toLowerCase().includes(q)
      );
    }
    return true;
  });

  if (state.sortBy === "size_desc") {
    list.sort((a, b) => {
      const sa = mediaMetaCache.get(a.id)?.sizeBytes ?? a.sizeBytes ?? -1;
      const sb = mediaMetaCache.get(b.id)?.sizeBytes ?? b.sizeBytes ?? -1;
      return sb - sa;
    });
  } else if (state.sortBy === "size_asc") {
    list.sort((a, b) => {
      const sa = mediaMetaCache.get(a.id)?.sizeBytes ?? a.sizeBytes ?? Number.MAX_SAFE_INTEGER;
      const sb = mediaMetaCache.get(b.id)?.sizeBytes ?? b.sizeBytes ?? Number.MAX_SAFE_INTEGER;
      return sa - sb;
    });
  } else if (state.sortBy === "name_asc") {
    list.sort((a, b) => a.filename.localeCompare(b.filename));
  }
  return list;
}

function updateBatchBar(filtered) {
  const count = state.selectedIds.size;
  els.batchBar.classList.toggle("hidden", count === 0);
  if (count === 0) return;

  els.selectedCountText.textContent = t("selectedCount", count);
  els.selectAllCheck.checked = filtered.length > 0 && filtered.every((x) => state.selectedIds.has(x.id));

  // Show Video+Audio Mux button if desktop + ffmpeg + exactly 2 items selected (one video/stream + one audio)
  const selectedItems = state.captures.filter((c) => state.selectedIds.has(c.id));
  const canMux =
    !state.isMobile &&
    state.ffmpegAvailable &&
    selectedItems.length === 2 &&
    selectedItems.some((x) => x.category === "video") &&
    selectedItems.some((x) => x.category === "audio");
  els.muxSelectedBtn.classList.toggle("hidden", !canMux);
}

function renderCaptures() {
  hideHoverPopover();
  const filtered = getFilteredCaptures();
  els.captureCount.textContent = state.captures.length;
  updateBatchBar(filtered);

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
    } else {
      const checked = state.selectedIds.has(item.id);
      card.classList.toggle("is-selected", checked);
      const cb = card.querySelector(".media-select-check");
      if (cb) cb.checked = checked;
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

      const speedStr = task.status === "downloading" ? formatSpeed(task.speedBytesPerSec) : "";
      const etaStr = task.status === "downloading" ? t("etaLabel", task.etaSeconds) : "";

      const tagClass =
        task.status === "completed"
          ? "audio"
          : task.status === "failed"
            ? "failed"
            : task.status === "paused"
              ? "paused"
              : task.status === "cancelled"
                ? "cancelled"
                : "video";

      const actionButtons = [];
      if (task.status === "downloading") {
        if (task.canResume) {
          actionButtons.push(`<button class="btn btn-secondary btn-sm" data-dl-pause="${escapeHtml(task.id)}">${escapeHtml(t("pause"))}</button>`);
        }
        actionButtons.push(`<button class="btn btn-danger btn-sm" data-dl-cancel="${escapeHtml(task.id)}">${escapeHtml(t("cancel"))}</button>`);
      } else if (task.status === "queued") {
        actionButtons.push(`<button class="btn btn-danger btn-sm" data-dl-cancel="${escapeHtml(task.id)}">${escapeHtml(t("cancel"))}</button>`);
      } else if (task.status === "paused") {
        actionButtons.push(`<button class="btn btn-primary btn-sm" data-dl-resume="${escapeHtml(task.id)}">${escapeHtml(t("resume"))}</button>`);
        actionButtons.push(`<button class="btn btn-ghost btn-sm" data-dl-remove="${escapeHtml(task.id)}">${escapeHtml(t("remove"))}</button>`);
      } else if (task.status === "failed" || task.status === "cancelled") {
        actionButtons.push(`<button class="btn btn-secondary btn-sm" data-dl-resume="${escapeHtml(task.id)}">${escapeHtml(t("retry"))}</button>`);
        actionButtons.push(`<button class="btn btn-ghost btn-sm" data-dl-remove="${escapeHtml(task.id)}">${escapeHtml(t("remove"))}</button>`);
      } else if (task.status === "completed") {
        if (!state.isMobile) {
          actionButtons.push(`<button class="btn btn-primary btn-sm" data-dl-open="${escapeHtml(task.savePath)}">${escapeHtml(t("openFile"))}</button>`);
          actionButtons.push(`<button class="btn btn-secondary btn-sm" data-dl-reveal="${escapeHtml(task.savePath)}">${escapeHtml(t("showInFolder"))}</button>`);
        }
        actionButtons.push(`<button class="btn btn-ghost btn-sm" data-dl-remove="${escapeHtml(task.id)}">${escapeHtml(t("remove"))}</button>`);
      }

      return `
      <div class="media-card">
        <div class="media-info">
          <div class="media-title-row">
            <span class="cat-tag cat-${tagClass}">${escapeHtml(statusLabel(task.status))}</span>
            <span class="media-name">${escapeHtml(task.filename)}</span>
          </div>
          <div class="media-meta">
            <span class="meta-item meta-item-strong">${escapeHtml(progressLabel)}</span>
            ${speedStr ? `<span class="meta-sep"></span><span class="meta-item meta-item-strong">${escapeHtml(speedStr)}</span>` : ""}
            ${etaStr ? `<span class="meta-sep"></span><span class="meta-item">${escapeHtml(etaStr)}</span>` : ""}
            <span class="meta-sep"></span>
            <span class="meta-item">${escapeHtml(task.savePath)}</span>
          </div>
          ${task.error ? `<div class="media-meta" style="color:#FCA5A5">${escapeHtml(task.error)}</div>` : ""}
          <div class="progress-wrap">
            <div class="progress-bar" style="width:${pct}%"></div>
          </div>
        </div>
        <div class="media-actions">${actionButtons.join("")}</div>
      </div>`;
    })
    .join("");
}

// Optional Clipboard Monitor (checks every 2s while enabled & window focused)
const CLIPBOARD_MEDIA_RE = /^https?:\/\/\S+\.(mp4|webm|mkv|mov|m3u8|mpd|mp3|m4a|wav|ogg|flac|pdf|zip)(\?\S*)?$/i;

async function pollClipboardOnce() {
  if (!state.clipboardMonitor || !document.hasFocus()) return;
  try {
    const text = (await navigator.clipboard.readText())?.trim();
    if (!text || text === state.lastClipboardText) return;
    state.lastClipboardText = text;
    if (CLIPBOARD_MEDIA_RE.test(text) && invoke) {
      showToast(t("toastClipboardDetected", text));
      await invoke("probe_media_url", { url: text });
    }
  } catch (_) {}
}

setInterval(pollClipboardOnce, 2200);

// Android Share Intent receiver
window.__wiregrabReceiveSharedUrl = async (url) => {
  if (!url) return;
  els.urlInput.value = url;
  showToast(t("toastSharedUrl", url));
  if (CLIPBOARD_MEDIA_RE.test(url) && invoke) {
    try {
      await invoke("probe_media_url", { url });
    } catch (_) {}
  }
};

async function init() {
  applyLanguage(state.lang);

  if (window.WireGrabAndroid?.consumePendingSharedUrl) {
    const shared = window.WireGrabAndroid.consumePendingSharedUrl();
    if (shared) window.__wiregrabReceiveSharedUrl(shared);
  }

  if (!invoke) {
    els.platformBadge.textContent = t("previewMode");
    return;
  }

  try {
    const info = await invoke("get_platform_info");
    state.platformReady = true;
    state.isMobile = Boolean(info.isMobile);
    state.ffmpegAvailable = Boolean(info.ffmpegAvailable);
    state.previewBaseUrl = info.previewBaseUrl || "";
    if (info.version && els.versionBadge) {
      els.versionBadge.textContent = `v${info.version}`;
    }
    els.platformBadge.textContent = `${info.os.toUpperCase()} • ${info.snifferEngine}`;
    els.downloadDirText.textContent = info.downloadDir;
    if (!state.isMobile && info.bridgePort && els.bridgeBadge) {
      els.bridgeBadge.textContent = `🔌 Bridge :${info.bridgePort}`;
      els.bridgeBadge.classList.remove("hidden");
    }
    if (state.isMobile && els.changeDirBtn) {
      els.changeDirBtn.classList.add("hidden");
    }
  } catch (_) {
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

els.clipboardToggleBtn?.addEventListener("click", () => {
  state.clipboardMonitor = !state.clipboardMonitor;
  updateClipboardButtonUi();
  showToast(state.clipboardMonitor ? t("toastClipboardEnabled") : t("toastClipboardDisabled"));
});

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
  state.selectedIds.clear();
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

els.sortSelect?.addEventListener("change", (e) => {
  state.sortBy = e.target.value;
  renderCaptures();
});

els.minSizeSelect?.addEventListener("change", (e) => {
  state.minSizeBytes = Number(e.target.value) || 0;
  renderCaptures();
});

els.hideSegmentsCheck?.addEventListener("change", (e) => {
  state.hideSegments = e.target.checked;
  renderCaptures();
});

els.selectAllCheck?.addEventListener("change", (e) => {
  const filtered = getFilteredCaptures();
  if (e.target.checked) {
    filtered.forEach((x) => state.selectedIds.add(x.id));
  } else {
    filtered.forEach((x) => state.selectedIds.delete(x.id));
  }
  renderCaptures();
});

els.clearSelectionBtn?.addEventListener("click", () => {
  state.selectedIds.clear();
  renderCaptures();
});

els.batchDownloadBtn?.addEventListener("click", async () => {
  const ids = Array.from(state.selectedIds);
  if (ids.length === 0 || !invoke) return;
  try {
    const count = await invoke("start_batch_download", { mediaIds: ids });
    state.selectedIds.clear();
    renderCaptures();
    showToast(t("toastBatchStarted", count));
  } catch (e) {
    showToast(String(e), true);
  }
});

els.muxSelectedBtn?.addEventListener("click", async () => {
  const selectedItems = state.captures.filter((c) => state.selectedIds.has(c.id));
  const video = selectedItems.find((x) => x.category === "video");
  const audio = selectedItems.find((x) => x.category === "audio");
  if (!video || !audio || !invoke) return;
  try {
    await invoke("mux_media_pair", {
      videoMediaId: video.id,
      audioMediaId: audio.id,
      customFilename: null,
    });
    state.selectedIds.clear();
    renderCaptures();
    showToast(t("toastMuxStarted"));
  } catch (e) {
    showToast(String(e), true);
  }
});

els.changeDirBtn?.addEventListener("click", async () => {
  if (!invoke) return;
  try {
    const picked = await invoke("choose_download_dir");
    if (picked) {
      els.downloadDirText.textContent = picked;
      showToast(t("toastFolderUpdated", picked));
    }
  } catch (e) {
    showToast(String(e), true);
  }
});

els.clearFinishedBtn?.addEventListener("click", async () => {
  if (!invoke) return;
  await invoke("clear_finished_downloads");
  state.downloads = await invoke("list_downloads");
  renderDownloads();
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

els.captureList.addEventListener("change", (e) => {
  const cb = e.target.closest(".media-select-check");
  if (!cb) return;
  const id = cb.dataset.selectId;
  if (cb.checked) state.selectedIds.add(id);
  else state.selectedIds.delete(id);
  renderCaptures();
});

els.captureList.addEventListener("click", async (e) => {
  const curlBtn = e.target.closest("[data-curl]");
  if (curlBtn) {
    const item = state.captures.find((c) => c.id === curlBtn.dataset.curl);
    if (item) {
      await navigator.clipboard.writeText(buildCurlCommand(item));
      showToast(t("toastCurlCopied"));
    }
    return;
  }

  const copyBtn = e.target.closest("[data-copy]");
  if (copyBtn) {
    await navigator.clipboard.writeText(copyBtn.dataset.copy);
    showToast(t("toastCopied"));
    return;
  }

  const optBtn = e.target.closest("[data-options]");
  if (optBtn) {
    const item = state.captures.find((c) => c.id === optBtn.dataset.options);
    if (item) openDownloadModal(item);
    return;
  }

  const dlBtn = e.target.closest("[data-download]");
  if (dlBtn) {
    const item = state.captures.find((c) => c.id === dlBtn.dataset.download);
    if (item && isHlsItem(item)) {
      openDownloadModal(item);
      return;
    }
    try {
      await invoke("start_download", { mediaId: dlBtn.dataset.download, options: null });
      showToast(t("toastDownloadStarted"));
    } catch (err) {
      showToast(String(err), true);
    }
  }
});

els.downloadList.addEventListener("click", async (e) => {
  if (!invoke) return;
  const pauseBtn = e.target.closest("[data-dl-pause]");
  if (pauseBtn) {
    await invoke("pause_download", { taskId: pauseBtn.dataset.dlPause });
    return;
  }
  const cancelBtn = e.target.closest("[data-dl-cancel]");
  if (cancelBtn) {
    await invoke("cancel_download", { taskId: cancelBtn.dataset.dlCancel });
    return;
  }
  const resumeBtn = e.target.closest("[data-dl-resume]");
  if (resumeBtn) {
    await invoke("resume_or_retry_download", { taskId: resumeBtn.dataset.dlResume });
    return;
  }
  const removeBtn = e.target.closest("[data-dl-remove]");
  if (removeBtn) {
    await invoke("remove_download", { taskId: removeBtn.dataset.dlRemove });
    state.downloads = await invoke("list_downloads");
    renderDownloads();
    return;
  }
  const openBtn = e.target.closest("[data-dl-open]");
  if (openBtn) {
    await invoke("open_file", { path: openBtn.dataset.dlOpen }).catch((err) => showToast(String(err), true));
    return;
  }
  const revealBtn = e.target.closest("[data-dl-reveal]");
  if (revealBtn) {
    await invoke("reveal_in_folder", { path: revealBtn.dataset.dlReveal }).catch((err) => showToast(String(err), true));
  }
});

// Modal events
els.extractAudioCheck?.addEventListener("change", (e) => {
  els.audioFormatSelect.classList.toggle("hidden", !e.target.checked);
});
els.dlModalCloseBtn?.addEventListener("click", closeDownloadModal);
els.dlModalCancelBtn?.addEventListener("click", closeDownloadModal);
els.downloadModal?.addEventListener("click", (e) => {
  if (e.target === els.downloadModal) closeDownloadModal();
});
els.dlModalConfirmBtn?.addEventListener("click", async () => {
  if (!state.modalMedia || !invoke) return;
  const opts = {
    customFilename: els.dlFilenameInput.value.trim() || null,
    variantUrl: els.hlsVariantSelect.value || null,
    audioUrl: els.hlsAudioSelect.value || null,
    extractAudio: Boolean(els.extractAudioCheck.checked),
    audioFormat: els.extractAudioCheck.checked ? els.audioFormatSelect.value : null,
  };
  const mediaId = state.modalMedia.id;
  closeDownloadModal();
  try {
    await invoke("start_download", { mediaId, options: opts });
    showToast(t("toastDownloadStarted"));
  } catch (err) {
    showToast(String(err), true);
  }
});

els.playerModalCloseBtn?.addEventListener("click", closePlayerModal);
els.playerModal?.addEventListener("click", (e) => {
  if (e.target === els.playerModal) closePlayerModal();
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
