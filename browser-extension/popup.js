const BRIDGE_URL = "http://127.0.0.1:47621";
const statusPill = document.getElementById("statusPill");
const autoToggle = document.getElementById("autoToggle");
const infoText = document.getElementById("infoText");

chrome.storage.local.get({ autoForward: true }, (res) => {
  autoToggle.checked = Boolean(res.autoForward);
});

autoToggle.addEventListener("change", () => {
  chrome.storage.local.set({ autoForward: autoToggle.checked });
});

async function checkBridge() {
  try {
    const res = await fetch(`${BRIDGE_URL}/status`);
    const data = await res.json();
    statusPill.textContent = `v${data.version} • OK`;
    statusPill.className = "pill ok";
    infoText.textContent = `Yakalanan: ${data.captures} • İndirme: ${data.downloads}`;
  } catch (_) {
    statusPill.textContent = "Offline";
    statusPill.className = "pill err";
    infoText.textContent = "WireGrab masaüstü uygulamasını açın (127.0.0.1:47621).";
  }
}

document.getElementById("checkBtn").addEventListener("click", checkBridge);
checkBridge();
