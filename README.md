<div align="center">

![WireGrab Banner](docs/images/banner.jpg)

# WireGrab

**Ağ Trafiği (DevTools Network) Tabanlı Medya Yakalayıcı & İndirici — Windows PC & Android**

[![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8D8?logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![Windows](https://img.shields.io/badge/Windows-Portable%20EXE-0078D6?logo=windows&logoColor=white)](https://github.com/conquERROR76/WireGrab/releases/latest)
[![Android](https://img.shields.io/badge/Android-ARM64%20APK-3DDC84?logo=android&logoColor=white)](https://github.com/conquERROR76/WireGrab/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-Destek%20Ol-FFDD00?logo=buy-me-a-coffee&logoColor=black)](https://buymeacoffee.com/conquERROR76)
[![Öneri / Geri Bildirim](https://img.shields.io/badge/GitHub-%C3%96neri%20%2F%20Geri%20Bildirim-181717?logo=github&logoColor=white)](https://github.com/conquERROR76/WireGrab/issues/new)

[İndir (Releases)](https://github.com/conquERROR76/WireGrab/releases) • [Özellikler](#-özellikler) • [Mimari](#-mimari) • [Kaynak Koddan Derleme](#-kaynak-koddan-derleme)

</div>

---

## 🎯 Nedir?

**WireGrab**, tarayıcıda `F12` → `Network` sekmesini açıp medya/dosya isteklerini elle ayıklama, yeni sekmede açma ve indirme sürecini **tamamen otomatikleştiren**, **Rust + Tauri v2** ile geliştirilmiş çapraz platform (Windows & Android) bir uygulamadır.

<div align="center">
  <img src="docs/images/showcase.jpg" alt="WireGrab PC ve Android Arayüzü" width="90%" />
</div>

---

## ✨ Özellikler

- **📡 Gerçek Zamanlı Ağ Trafiği Yakalama**
  - **Windows:** Gömülü **WebView2** (`ICoreWebView2_2::add_WebResourceResponseReceived`) üzerinden sayfadaki tüm ağ yanıtlarını anlık dinler.
  - **Android:** Native Kotlin `WebViewClient.shouldInterceptRequest` + JNI köprüsü üzerinden canlı istekleri Rust çekirdeğine aktarır.
- **🧠 Akıllı Medya Sınıflandırma & Gürültü Filtreleme**
  - MIME tipi, uzantı ve boyuta göre otomatik kategorizasyon:
    - **Video:** `.mp4`, `.webm`, `.mkv`, `.mov`, `.ts`, `.m4s`
    - **Akış (Stream):** `.m3u8` (HLS), `.mpd` (DASH)
    - **Ses:** `.mp3`, `.m4a`, `.wav`, `.ogg`, `.aac`, `.flac`, `.opus`
    - **Görsel & Belge:** `.png`, `.jpg`, `.webp`, `.svg`, `.gif`, `.pdf`, `.zip`
  - Analitik, reklam, takipçi script'leri ve 1×1 takip piksellerini otomatik eler.
- **⚡ Tek Tıkla İndirme & Oturum Başlığı Aktarımı**
  - Orijinal isteğin `Referer`, `User-Agent`, `Cookie`, `Origin` başlıklarını otomatik korur.
  - **Saf Rust HLS (`.m3u8`) İndirici:** Master playlist içinden en yüksek kaliteli akışı seçip parçaları indirir; PC'de `ffmpeg` kuruluysa otomatik `.mp4` formatına birleştirir (remux).
- **🔍 Direkt URL Tarama (Probe)**
  - Tarayıcı açmadan doğrudan medya/akış linkini yapıştırıp analiz etme ve indirme.

---

## 📦 İndirme (Releases)

En güncel sürümleri **[Releases](https://github.com/conquERROR76/WireGrab/releases)** sayfasından indirebilirsiniz:

| Platform | Dosya | Açıklama |
| :--- | :--- | :--- |
| **Windows (x64) — Taşınabilir** | `WireGrab-Windows-x64.exe` | Kurulum gerektirmez, çift tıklayıp doğrudan çalıştırabilirsiniz. |
| **Windows (x64) — Kurulum** | `WireGrab-Setup-0.1.0-x64.exe` | NSIS kurulum sihirbazı (Başlat Menüsü ve Program Ekle/Kaldır kaydı oluşturur). |
| **Android (ARM64 APK)** | `WireGrab-Android-arm64.apk` | Gerçek telefonlar (`arm64-v8a`) için imzalı Android APK. |

---

## 🏗 Mimari

```mermaid
flowchart LR
    UI["Responsive UI\n(HTML / CSS / JS)"] <--> IPC["Tauri v2 IPC & Events"]
    IPC <--> CORE["wiregrab-core (Saf Rust)\nSınıflandırıcı • Depo • HLS & HTTP İndirici"]
    WIN["Windows WebView2 Sniffer\n(ICoreWebView2_2)"] --> CORE
    AND["Android WebView Sniffer\n(shouldInterceptRequest + JNI)"] --> CORE
```

- `crates/wiregrab-core`: PC ve Android arasında %100 paylaşılan saf Rust motoru (`models`, `classifier`, `hls`, `downloader`, `store`).
- `src-tauri`: Tauri v2 uygulama kabuğu, Windows WebView2 COM yakalayıcısı, Android JNI köprüsü ve Kotlin `SnifferBrowserActivity`.
- `ui`: Masaüstü ve mobil ekranlara uyumlu karanlık mod arayüz.

---

## 🛠 Kaynak Koddan Derleme

### Gereksinimler
- **Rust** (`rustup` + `cargo`)
- **Node.js** & **pnpm**
- *(Android için)* **Android SDK / NDK** ve `aarch64-linux-android` Rust hedefi

### Windows (Portable EXE)
```powershell
pnpm install
pnpm exec tauri build --no-bundle
# Çıktı: target\release\wiregrab.exe
```

### Android (ARM64 APK)
```powershell
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
$env:NDK_HOME = "$env:LOCALAPPDATA\Android\Sdk\ndk\27.2.12479018"
pnpm exec tauri android build --apk --target aarch64
```

### Testler
```powershell
cargo test -p wiregrab-core
```

---

## 📄 Lisans

Bu proje [MIT Lisansı](LICENSE) altında lisanslanmıştır.
