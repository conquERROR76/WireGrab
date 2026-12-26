<div align="center">

![WireGrab Banner](docs/images/banner.jpg)

# WireGrab

**Ağ Trafiği (DevTools Network) Tabanlı Medya Yakalayıcı & İndirici — Windows PC & Android**  
*Network Media Sniffer & Downloader — Windows PC & Android*

[![bykyo](https://img.shields.io/badge/bykyo-Brand%20Theme-FFDD00?style=flat-square&labelColor=0D0D0F)](https://buymeacoffee.com/bykyo)
[![Rust](https://img.shields.io/badge/Rust-1.80%2B-FFDD00?style=flat-square&logo=rust&logoColor=FFDD00&labelColor=0D0D0F)](https://www.rust-lang.org/)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-FFDD00?style=flat-square&logo=tauri&logoColor=FFDD00&labelColor=0D0D0F)](https://v2.tauri.app/)
[![Windows](https://img.shields.io/badge/Windows-Portable%20%26%20Setup-F5F5F7?style=flat-square&logo=windows&logoColor=FFDD00&labelColor=0D0D0F)](https://github.com/conquERROR76/WireGrab/releases/latest)
[![Android](https://img.shields.io/badge/Android-ARM64%20APK-F5F5F7?style=flat-square&logo=android&logoColor=FFDD00&labelColor=0D0D0F)](https://github.com/conquERROR76/WireGrab/releases/latest)
[![Languages](https://img.shields.io/badge/Dil%20%2F%20Lang-TR%20%7C%20EN-FFDD00?style=flat-square&labelColor=0D0D0F)](#-english-summary)
[![License: MIT](https://img.shields.io/badge/License-MIT-F5F5F7?style=flat-square&labelColor=0D0D0F)](LICENSE)

[![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-Destek%20Ol%20%2F%20Support-FFDD00?style=for-the-badge&logo=buy-me-a-coffee&logoColor=0D0D0F)](https://buymeacoffee.com/bykyo)
[![Öneri / Geri Bildirim](https://img.shields.io/badge/GitHub-%C3%96neri%20%2F%20Feedback-0D0D0F?style=for-the-badge&logo=github&logoColor=FFDD00)](https://github.com/conquERROR76/WireGrab/issues/new)

[İndir (Releases)](https://github.com/conquERROR76/WireGrab/releases) • [Özellikler](#-özellikler) • [Mimari](#-mimari) • [English](#-english-summary) • [Derleme](#-kaynak-koddan-derleme)

</div>

---

## 🎯 Nedir?

**WireGrab**, tarayıcıda `F12` → `Network` sekmesini açıp medya/dosya isteklerini elle ayıklama, yeni sekmede açma ve indirme sürecini **tamamen otomatikleştiren**, **Rust + Tauri v2** ile geliştirilmiş çapraz platform (Windows & Android) bir uygulamadır.

- **bykyo Marka Teması:** `#0D0D0F` koyu zemin, `#F5F5F7` kırık beyaz tipografi ve `#FFDD00` vurgu sarısı.
- **Çift Dil (TR / EN):** Varsayılan **Türkçe** açılır; üst çubuktaki **TR / EN** anahtarıyla anında eksiksiz İngilizceye geçer.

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
- **🌐 Çift Dil Desteği (TR / EN)**
  - Uygulama içi tek tıkla **Türkçe** ve **İngilizce** geçişi (tercih kaydedilir).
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

## 🌍 English Summary

**WireGrab** is a cross-platform (**Windows & Android**) network media sniffer & downloader built with **Rust + Tauri v2**. Instead of manually inspecting DevTools `F12` → `Network` requests, WireGrab intercepts live media traffic, filters out trackers/ads, and downloads videos, audio, images, documents, and **HLS (`.m3u8`)** streams with original session headers (`Referer`, `User-Agent`, `Cookie`).

- **Real-time Sniffing:** Embedded WebView2 (`ICoreWebView2_2`) on Windows & native Kotlin `shouldInterceptRequest` + JNI on Android.
- **Pure Rust Core (`wiregrab-core`):** Smart media classification, deduplication, direct URL probing, and pure-Rust HLS downloader (auto `.mp4` remux with `ffmpeg` on desktop).
- **Bilingual UI (TR / EN):** Starts in Turkish by default with a seamless one-click **TR / EN** language toggle.
- **Downloads:** Get the Portable EXE, NSIS Installer, or signed Android ARM64 APK from **[Releases](https://github.com/conquERROR76/WireGrab/releases)**.

---

## 🏗 Mimari

```mermaid
flowchart LR
    UI["Responsive UI (TR / EN)\nbykyo Theme (#0D0D0F • #FFDD00)"] <--> IPC["Tauri v2 IPC & Events"]
    IPC <--> CORE["wiregrab-core (Saf Rust)\nSınıflandırıcı • Depo • HLS & HTTP İndirici"]
    WIN["Windows WebView2 Sniffer\n(ICoreWebView2_2)"] --> CORE
    AND["Android WebView Sniffer\n(shouldInterceptRequest + JNI)"] --> CORE
```

- `crates/wiregrab-core`: PC ve Android arasında %100 paylaşılan saf Rust motoru (`models`, `classifier`, `hls`, `downloader`, `store`).
- `src-tauri`: Tauri v2 uygulama kabuğu, Windows WebView2 COM yakalayıcısı, Android JNI köprüsü ve Kotlin `SnifferBrowserActivity`.
- `ui`: Masaüstü ve mobil ekranlara uyumlu, bykyo renklerinde çift dilli (TR / EN) arayüz.

---

## 🛠 Kaynak Koddan Derleme

### Gereksinimler
- **Rust** (`rustup` + `cargo`)
- **Node.js** & **pnpm**
- *(Android için)* **Android SDK / NDK** ve `aarch64-linux-android` Rust hedefi

### Windows (Portable EXE & NSIS Setup)
```powershell
pnpm install
pnpm exec tauri build --no-bundle        # Portable: target\release\wiregrab.exe
pnpm exec tauri build --bundles nsis     # Setup: target\release\bundle\nsis\WireGrab_0.1.0_x64-setup.exe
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
