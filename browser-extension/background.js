const api = typeof browser !== "undefined" ? browser : chrome;
const BRIDGE_URL = "http://127.0.0.1:47621";
const MEDIA_EXT_RE = /\.(mp4|webm|mkv|mov|m3u8|mpd|mp3|m4a|wav|ogg|aac|flac|opus|pdf|zip)(\?|$)/i;
const MEDIA_MIME_PREFIXES = [
  "video/",
  "audio/",
  "application/vnd.apple.mpegurl",
  "application/x-mpegurl",
  "application/dash+xml",
];

let autoForward = true;
const recentHeaders = new Map();

api.storage.local.get({ autoForward: true }, (res) => {
  autoForward = Boolean(res?.autoForward ?? true);
});

api.storage.onChanged.addListener((changes) => {
  if (changes.autoForward) {
    autoForward = Boolean(changes.autoForward.newValue);
  }
});

const reqExtra = ["requestHeaders"];
if (typeof browser === "undefined") {
  reqExtra.push("extraHeaders");
}

try {
  api.webRequest.onBeforeSendHeaders.addListener(
    (details) => {
      if (!autoForward || details.url.startsWith(BRIDGE_URL)) return;
      const hdrs = {};
      for (const h of details.requestHeaders || []) {
        const k = h.name.toLowerCase();
        if (["referer", "user-agent", "origin", "cookie", "authorization"].includes(k) && h.value) {
          hdrs[h.name] = h.value;
        }
      }
      recentHeaders.set(details.requestId, hdrs);
      if (recentHeaders.size > 400) {
        const firstKey = recentHeaders.keys().next().value;
        recentHeaders.delete(firstKey);
      }
    },
    { urls: ["<all_urls>"] },
    reqExtra
  );
} catch (_) {
  api.webRequest.onBeforeSendHeaders.addListener(
    (details) => {
      if (!autoForward || details.url.startsWith(BRIDGE_URL)) return;
      const hdrs = {};
      for (const h of details.requestHeaders || []) {
        const k = h.name.toLowerCase();
        if (["referer", "user-agent", "origin", "cookie", "authorization"].includes(k) && h.value) {
          hdrs[h.name] = h.value;
        }
      }
      recentHeaders.set(details.requestId, hdrs);
    },
    { urls: ["<all_urls>"] },
    ["requestHeaders"]
  );
}

api.webRequest.onHeadersReceived.addListener(
  (details) => {
    if (!autoForward || details.url.startsWith(BRIDGE_URL)) return;
    if (details.statusCode >= 400) return;

    let mimeType = "";
    let contentLength = null;
    for (const h of details.responseHeaders || []) {
      const k = h.name.toLowerCase();
      if (k === "content-type" && h.value) mimeType = h.value.split(";")[0].trim().toLowerCase();
      if (k === "content-length" && h.value) {
        const n = Number(h.value);
        if (Number.isFinite(n)) contentLength = n;
      }
    }

    const isMediaMime = MEDIA_MIME_PREFIXES.some((p) => mimeType.startsWith(p));
    const isMediaExt = MEDIA_EXT_RE.test(details.url);
    if (!isMediaMime && !isMediaExt) return;

    const reqHeaders = recentHeaders.get(details.requestId) || {};
    recentHeaders.delete(details.requestId);

    fetch(`${BRIDGE_URL}/ingest`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        url: details.url,
        mimeType: mimeType || null,
        contentLength,
        requestHeaders: reqHeaders,
        pageUrl: details.initiator || details.originUrl || details.documentUrl || null,
      }),
    }).catch(() => {});
  },
  { urls: ["<all_urls>"] },
  ["responseHeaders"]
);
