const api = typeof browser !== "undefined" ? browser : chrome;
const BRIDGE_URL = "http://127.0.0.1:47621";

const TXT = {
  tr: {
    autoLabel: "Otomatik Yakalama",
    refresh: "Bağlantıyı Yenile",
    issue: "GitHub Öneri",
    offline: "Kapalı",
    offlineHint: "WireGrab masaüstü uygulamasını açın (127.0.0.1:47621).",
    stats: (c, d) => `Yakalanan: ${c} • İndirme: ${d}`,
    switchTo: "EN",
  },
  en: {
    autoLabel: "Auto Forward",
    refresh: "Refresh Connection",
    issue: "GitHub Feedback",
    offline: "Offline",
    offlineHint: "Open the WireGrab desktop app (127.0.0.1:47621).",
    stats: (c, d) => `Captured: ${c} • Downloads: ${d}`,
    switchTo: "TR",
  },
};

let lang = "tr";
const statusPill = document.getElementById("statusPill");
const autoToggle = document.getElementById("autoToggle");
const autoLabel = document.getElementById("autoLabel");
const checkBtn = document.getElementById("checkBtn");
const infoText = document.getElementById("infoText");
const langBtn = document.getElementById("langBtn");
const issueLink = document.getElementById("issueLink");

function applyLang() {
  const dict = TXT[lang] || TXT.tr;
  autoLabel.textContent = dict.autoLabel;
  checkBtn.textContent = dict.refresh;
  issueLink.textContent = dict.issue;
  langBtn.textContent = dict.switchTo;
  checkBridge();
}

api.storage.local.get({ autoForward: true, lang: "tr" }, (res) => {
  autoToggle.checked = Boolean(res?.autoForward ?? true);
  lang = res?.lang === "en" ? "en" : "tr";
  applyLang();
});

autoToggle.addEventListener("change", () => {
  api.storage.local.set({ autoForward: autoToggle.checked });
});

langBtn.addEventListener("click", () => {
  lang = lang === "tr" ? "en" : "tr";
  api.storage.local.set({ lang });
  applyLang();
});

async function checkBridge() {
  const dict = TXT[lang] || TXT.tr;
  try {
    const res = await fetch(`${BRIDGE_URL}/status`);
    const data = await res.json();
    statusPill.textContent = `v${data.version} • OK`;
    statusPill.className = "pill ok";
    infoText.textContent = dict.stats(data.captures, data.downloads);
  } catch (_) {
    statusPill.textContent = dict.offline;
    statusPill.className = "pill err";
    infoText.textContent = dict.offlineHint;
  }
}

checkBtn.addEventListener("click", checkBridge);
