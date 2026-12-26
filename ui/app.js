const invoke = window.__TAURI__?.core?.invoke;
const listen = window.__TAURI__?.event?.listen;

const state = {
  captures: [],
  downloads: [],
  activeCategory: "",
  searchQuery: "",
  activeTab: "captures",
};

const els = {
  platformBadge: document.getElementById("platformBadge"),
  downloadDirText: document.getElementById("downloadDirText"),
  urlInput: document.getElementById("urlInput"),
  sniffBtn: document.getElementById("sniffBtn"),
  probeBtn: document.getElementById("probeBtn"),
  closeBrowserBtn: document.getElementById("closeBrowserBtn"),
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
};

function showToast(msg, isError = false) {
  els.statusToast.textContent = msg;
  els.statusToast.classList.toggle("error", isError);
  els.statusToast.classList.remove("hidden");
  clearTimeout(showToast._timer);
  showToast._timer = setTimeout(() => els.statusToast.classList.add("hidden"), 4500);
}

function formatBytes(bytes) {
  if (bytes == null || Number.isNaN(bytes)) return "Boyut bilinmiyor";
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

function renderCaptures() {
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
        <h3>${state.captures.length === 0 ? "Ağ trafiği bekleniyor" : "Filtreye uyan medya yok"}</h3>
        <p>${
          state.captures.length === 0
            ? "Yukarıya bir site linki yapıştırıp <strong>Canlı Yakala</strong>'ya tıklayın. Sayfada video oynattığınızda medya istekleri burada anlık olarak listelenir."
            : "Farklı bir kategori seçin veya arama kutusunu temizleyin."
        }</p>
      </div>`;
    return;
  }

  els.captureList.innerHTML = filtered
    .map(
      (item) => `
      <div class="media-card">
        <div class="media-info">
          <div class="media-title-row">
            <span class="cat-tag cat-${escapeHtml(item.category)}">${escapeHtml(item.category)}</span>
            <span class="media-name">${escapeHtml(item.filename)}</span>
          </div>
          <div class="media-url" title="${escapeHtml(item.url)}">${escapeHtml(item.url)}</div>
          <div class="media-meta">
            <span>${escapeHtml(item.mimeType)}</span>
            <span>${formatBytes(item.sizeBytes)}</span>
            ${item.statusCode ? `<span>HTTP ${item.statusCode}</span>` : ""}
          </div>
        </div>
        <div class="media-actions">
          <button class="btn btn-ghost btn-sm" data-copy="${escapeHtml(item.url)}">URL Kopyala</button>
          <button class="btn btn-primary btn-sm" data-download="${escapeHtml(item.id)}">İndir</button>
        </div>
      </div>`
    )
    .join("");
}

function renderDownloads() {
  els.downloadCount.textContent = state.downloads.length;

  if (state.downloads.length === 0) {
    els.downloadList.innerHTML = `
      <div class="empty-state">
        <div class="empty-icon">⬇️</div>
        <h3>Henüz indirme yok</h3>
        <p>Yakalanan bir medyanın yanındaki <strong>İndir</strong> butonuna tıklayarak tek tıkla indirebilirsiniz.</p>
      </div>`;
    return;
  }

  els.downloadList.innerHTML = state.downloads
    .map((task) => {
      let pct = 0;
      let progressLabel = formatBytes(task.downloadedBytes);
      if (task.segmentsTotal) {
        pct = Math.round(((task.segmentsDone || 0) / task.segmentsTotal) * 100);
        progressLabel = `Parça ${task.segmentsDone || 0}/${task.segmentsTotal} (${formatBytes(task.downloadedBytes)})`;
      } else if (task.totalBytes && task.totalBytes > 0) {
        pct = Math.min(100, Math.round((task.downloadedBytes / task.totalBytes) * 100));
        progressLabel = `${formatBytes(task.downloadedBytes)} / ${formatBytes(task.totalBytes)} (${pct}%)`;
      } else if (task.status === "completed") {
        pct = 100;
      }

      return `
      <div class="media-card">
        <div class="media-info">
          <div class="media-title-row">
            <span class="cat-tag cat-${task.status === "completed" ? "audio" : task.status === "failed" ? "image" : "video"}">${escapeHtml(task.status)}</span>
            <span class="media-name">${escapeHtml(task.filename)}</span>
          </div>
          <div class="media-meta">
            <span>${progressLabel}</span>
            <span>${escapeHtml(task.savePath)}</span>
          </div>
          ${task.error ? `<div class="media-meta" style="color:#f87171">${escapeHtml(task.error)}</div>` : ""}
          <div class="progress-wrap">
            <div class="progress-bar" style="width:${pct}%"></div>
          </div>
        </div>
      </div>`;
    })
    .join("");
}

async function init() {
  if (!invoke) {
    els.platformBadge.textContent = "Önizleme Modu (Tauri yok)";
    return;
  }

  try {
    const info = await invoke("get_platform_info");
    els.platformBadge.textContent = `${info.os.toUpperCase()} • ${info.snifferEngine}`;
    els.downloadDirText.textContent = info.downloadDir;
  } catch (e) {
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

els.sniffBtn.addEventListener("click", async () => {
  const url = els.urlInput.value.trim();
  if (!url) return showToast("Lütfen bir site adresi girin.", true);
  try {
    if (window.WireGrabAndroid?.openBrowser) {
      const target = /^https?:\/\//i.test(url) ? url : `https://${url}`;
      window.WireGrabAndroid.openBrowser(target);
      showToast(`Canlı yakalama başlatıldı: ${target}`);
      return;
    }
    const msg = await invoke("open_browser_session", { url });
    els.closeBrowserBtn.classList.remove("hidden");
    showToast(msg);
  } catch (e) {
    showToast(String(e), true);
  }
});

els.probeBtn.addEventListener("click", async () => {
  const url = els.urlInput.value.trim();
  if (!url) return showToast("Lütfen bir medya URL'si girin.", true);
  try {
    const item = await invoke("probe_media_url", { url });
    if (item) {
      showToast(`Medya yakalandı: ${item.filename}`);
    } else {
      showToast("Bu URL indirilebilir medya olarak algılanmadı.", true);
    }
  } catch (e) {
    showToast(String(e), true);
  }
});

els.closeBrowserBtn.addEventListener("click", async () => {
  await invoke("close_browser_session");
  els.closeBrowserBtn.classList.add("hidden");
  showToast("Tarayıcı oturumu kapatıldı.");
});

els.clearBtn.addEventListener("click", async () => {
  await invoke("clear_captures");
  state.captures = [];
  renderCaptures();
  showToast("Yakalanan liste temizlendi.");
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
    document.querySelectorAll(".tab").forEach((t) => t.classList.remove("active"));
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
    showToast("URL panoya kopyalandı.");
    return;
  }
  const dlBtn = e.target.closest("[data-download]");
  if (dlBtn) {
    try {
      await invoke("start_download", { mediaId: dlBtn.dataset.download });
      showToast("İndirme başlatıldı — İndirmeler sekmesinden takip edebilirsiniz.");
    } catch (err) {
      showToast(String(err), true);
    }
  }
});

els.urlInput.addEventListener("keydown", (e) => {
  if (e.key === "Enter") els.sniffBtn.click();
});

const SUPPORT_URLS = {
  bmc: "https://buymeacoffee.com/conquERROR76",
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
    showToast(`Bağlantı açılamadı: ${e}`, true);
  }
}

document.getElementById("bmcBtn")?.addEventListener("click", () => openExternal(SUPPORT_URLS.bmc));
document.getElementById("feedbackBtn")?.addEventListener("click", () => openExternal(SUPPORT_URLS.githubIssues));

init();
