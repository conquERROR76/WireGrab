<div align="center">

<img src="docs/images/banner.jpg" alt="WireGrab Banner" width="100%" />

# WireGrab.

**Ağ Trafiği (DevTools Network) Tabanlı Medya Yakalayıcı & İndirici — Windows PC & Android**<br />
*Network Media Sniffer & Downloader — Windows PC & Android*

[![Release](https://img.shields.io/badge/Release-v0.2.0-ffdd00?style=for-the-badge&labelColor=0d0d0f)](https://github.com/conquERROR76/WireGrab/releases)
[![bykyo](https://img.shields.io/badge/bykyo-Brand%20Theme-18181d?style=for-the-badge&labelColor=0d0d0f)](https://buymeacoffee.com/bykyo)
[![Language](https://img.shields.io/badge/Language-TR%20%7C%20EN-ffdd00?style=for-the-badge&labelColor=0d0d0f)](#-english-summary)
[![License](https://img.shields.io/badge/License-MIT-18181d?style=for-the-badge&labelColor=0d0d0f)](LICENSE)

[![Windows](https://img.shields.io/badge/Windows-Portable%20%26%20Setup-18181d?style=for-the-badge&logo=windows&logoColor=ffdd00&labelColor=0d0d0f)](https://github.com/conquERROR76/WireGrab/releases/latest)
[![Android](https://img.shields.io/badge/Android-ARM64%20APK-18181d?style=for-the-badge&logo=android&logoColor=ffdd00&labelColor=0d0d0f)](https://github.com/conquERROR76/WireGrab/releases/latest)
[![Rust + Tauri v2](https://img.shields.io/badge/Rust-Tauri%20v2-18181d?style=for-the-badge&logo=rust&logoColor=ffdd00&labelColor=0d0d0f)](#-mimari)

[![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-Destek%20Ol%20%2F%20Support-ffdd00?style=for-the-badge&logo=buy-me-a-coffee&logoColor=ffdd00&labelColor=18181d)](https://buymeacoffee.com/bykyo)
[![Öneri / Geri Bildirim](https://img.shields.io/badge/GitHub-%C3%96neri%20%2F%20Feedback-0d0d0f?style=for-the-badge&logo=github&logoColor=ffdd00&labelColor=18181d)](https://github.com/conquERROR76/WireGrab/issues/new)

[İndir (Releases)](https://github.com/conquERROR76/WireGrab/releases) · [Özellikler](#-özellikler) · [v0.2.0 Yenilikleri](#-v020-yenilikleri) · [Mimari](#-mimari) · [English](#-english-summary) · [Derleme](#-kaynak-koddan-derleme)

</div>

---

## 🎯 Nedir?

**WireGrab**, tarayıcıda `F12` → `Network` sekmesini açıp medya/dosya isteklerini elle ayıklama, yeni sekmede açma ve indirme sürecini **tamamen otomatikleştiren**, **Rust + Tauri v2** ile geliştirilmiş çapraz platform (Windows & Android) bir uygulamadır.

- **bykyo Marka Teması:** `#0D0D0F` koyu zemin, `#F5F5F7` kırık beyaz tipografi ve `#FFDD00` vurgu sarısı.
- **Çift Dil (TR / EN):** Varsayılan **Türkçe** açılır; üst çubuktaki **TR / EN** anahtarıyla anında eksiksiz İngilizceye geçer.

<div align="center">
  <img src="docs/images/showcase.jpg" alt="WireGrab v0.2.0 Gerçek Uygulama İçi Görünümü (Masaüstü & Mobil)" width="96%" />
</div>

---

## ✨ Özellikler

- **📡 Gerçek Zamanlı Ağ Trafiği Yakalama**
  - **Windows:** Gömülü **WebView2** (`ICoreWebView2_2::add_WebResourceResponseReceived`) + **Tarayıcı Seçici Modu** (sayfadaki video/görsele tıklayıp ekleme).
  - **Android:** Native Kotlin `WebViewClient.shouldInterceptRequest` + JNI köprüsü + **Paylaş Menüsü (Share Intent)** desteği.
  - **Chrome / Edge Eklenti Köprüsü (`browser-extension/`):** Kendi ana tarayıcınızdan `127.0.0.1:47621` yerel köprüsü üzerinden tek tıkla/otomatik medya aktarımı.
- **⚡ Gelişmiş Akış & İndirme Motoru (`wiregrab-core`)**
  - **Paralel HLS (`.m3u8`) İndirici:** 6 eşzamanlı iş parçacığı ile hızlı segment indirme, **Kalite (1080p/720p/480p) & Ses Kanalı Seçici**, saf Rust **AES-128 (`#EXT-X-KEY`)** şifre çözme ve PC'de `ffmpeg` ile otomatik `.mp4` birleştirme.
  - **Gerçek DASH (`.mpd`) İndirici:** XML manifest ayrıştırma (`SegmentTemplate`, `SegmentTimeline`, `SegmentList`), video + ses paralel indirme ve PC'de tek `.mp4` mux.
  - **Tam İndirme Kontrolü:** Eşzamanlı indirme kuyruğu (3 görev), **Duraklat / Devam Et (HTTP Range)**, **İptal / Yeniden Dene**, anlık hız (MB/s), tahmini kalan süre (ETA), kayıt klasörü seçici, **Aç / Klasörde Göster** ve kalıcı indirme geçmişi.
  - **FFmpeg Araçları (PC):** Seçilen ayrı **Video + Ses** öğelerini tek `.mp4` olarak birleştirme ve videolardan tek tıkla **MP3 / M4A ses çıkarma**.
- **🧠 Akıllı Sınıflandırma, Sıralama & Önizleme**
  - Video, Akış (HLS/DASH), Ses, Görsel ve Belge ayrımı; reklam/analitik/takip pikseli eleme.
  - **Sıralama & Filtreler:** Boyuta göre sıralama (Büyük → Küçük), minimum boyut filtresi, `.ts`/`.m4s` segment gizleme, **Toplu Seçim & Toplu İndirme**.
  - **Uygulama İçi Önizleme & Oynatıcı:** Video hover scrub, GIF kare dondurma, görsel hover büyütme, tam ekran **Modal Medya Oynatıcı**, indirme öncesi dosya adı düzenleme, **cURL olarak kopyala** (tüm başlıklarıyla) ve isteğe bağlı **Pano İzleyici**.

---

## 🆕 v0.2.0 Yenilikleri

- Paralel 6-worker HLS indirici, **HLS kalite & ses kanalı seçici** ve saf Rust **AES-128** şifre çözme
- Gerçek **DASH (`.mpd`)** manifest ayrıştırıcı & indirici
- **Duraklat / Devam Et (HTTP Range)**, **İptal**, **Yeniden Dene**, anlık hız (`MB/s`), tahmini süre (`ETA`) ve 3'lü eşzamanlı kuyruk
- Kayıt klasörü seçici, tamamlanan dosyalarda **Aç** / **Klasörde Göster** ve kalıcı JSON indirme geçmişi
- **Toplu Seçim & Toplu İndirme**, boyuta göre sıralama, minimum boyut filtresi ve `.ts`/`.m4s` segment gizleme
- FFmpeg ile **Video + Ses Birleştirme (Mux)** ve **Sadece Ses Çıkarma (MP3/M4A)**
- Uygulama içi **Modal Medya Oynatıcı**, indirme öncesi dosya adı düzenleme, **Copy as cURL** ve **Pano İzleyici**
- Masaüstü için **Chrome / Edge Eklenti Köprüsü (`127.0.0.1:47621`)** ve Android için **Paylaş Menüsü (Share Intent)**

---

## 📦 İndirme (Releases)

En güncel sürümleri **[Releases](https://github.com/conquERROR76/WireGrab/releases)** sayfasından indirebilirsiniz:

| Platform | Dosya | Açıklama |
| :--- | :--- | :--- |
| **Windows (x64) — Taşınabilir** | `WireGrab-Windows-x64.exe` | Kurulum gerektirmez, çift tıklayıp doğrudan çalıştırabilirsiniz. |
| **Windows (x64) — Kurulum** | `WireGrab-Setup-0.2.0-x64.exe` | NSIS kurulum sihirbazı (Başlat Menüsü ve Program Ekle/Kaldır kaydı oluşturur). |
| **Android (ARM64 APK)** | `WireGrab-Android-arm64.apk` | Gerçek telefonlar (`arm64-v8a`) için imzalı Android APK. |
| **Tarayıcı Köprüsü Eklentisi** | `WireGrab-Browser-Extension-v0.2.0.zip` | Chrome, Edge, Opera, Opera GX, Brave, Vivaldi, Arc, Firefox, Zen, LibreWolf, Floorp ve Waterfox için tek paket. |

---

## 🔌 Tarayıcı Köprüsü Eklentisi (Ne İşe Yarar & Nasıl Kurulur?)

### Ne işe yarar?
Üyelik veya oturum gerektiren sitelerde (eğitim platformları, sosyal medya, özel video siteleri vb.) WireGrab'in gömülü tarayıcısından **tekrar giriş yapmanıza gerek kalmaz**.

1. **WireGrab masaüstü uygulamasını açık tutun** (arka planda yalnızca kendi bilgisayarınızdan erişilen `127.0.0.1:47621` köprüsünü açar).
2. Her zaman kullandığınız tarayıcıda (Chrome, Opera GX, Zen, Firefox vb.) normal şekilde gezip videoyu veya sesi oynatın.
3. Eklenti, sayfadaki medya isteklerini (`.mp4`, `.m3u8`, `.mpd`, `.mp3` vb.) mevcut oturum başlıklarıyla birlikte anında WireGrab'in **Yakalananlar** listesine aktarır.

### Nasıl kurulur?

Önce **[Releases](https://github.com/conquERROR76/WireGrab/releases/latest)** sayfasından `WireGrab-Browser-Extension-v0.2.0.zip` dosyasını indirip bir klasöre çıkarın. İçinden iki klasör çıkacaktır: `chromium` ve `firefox`.

#### 1) Chrome, Edge, Opera, Opera GX, Brave, Vivaldi, Arc ve diğer Chromium tarayıcılar
1. Tarayıcının adres çubuğuna aşağıdakini yazıp `Enter`'a basın:
   - **Chrome:** `chrome://extensions`
   - **Edge:** `edge://extensions`
   - **Opera / Opera GX:** `opera://extensions`
   - **Brave:** `brave://extensions`
   - **Vivaldi:** `vivaldi://extensions`
2. Sağ üst köşeden **Geliştirici Modu (Developer Mode)** anahtarını açın.
3. **Paketlenmemiş öğe yükle (Load unpacked)** butonuna tıklayın ve çıkardığınız **`chromium`** klasörünü seçin.
4. Eklenti simgesine tıkladığınızda **`v0.2.0 • OK`** yazıyorsa köprü hazırdır.

#### 2) Firefox, Zen Browser, LibreWolf, Floorp, Waterfox ve diğer Gecko tarayıcılar
1. Adres çubuğuna `about:debugging#/runtime/this-firefox` yazıp `Enter`'a basın.
2. **Geçici Eklenti Yükle (Load Temporary Add-on...)** butonuna tıklayın.
3. Çıkardığınız **`firefox`** klasörünün içindeki **`manifest.json`** dosyasını seçin.
4. Eklenti araç çubuğuna eklenir; WireGrab açıkken **`v0.2.0 • OK`** durumunu gösterir. *(Not: Firefox'ta geçici eklentiler tarayıcı kapatılıp açıldığında tekrar yüklenir; kalıcı kurulum için `about:config` → `xpinstall.signatures.required = false` destekleyen sürümlerde `firefox` klasörü `.xpi` olarak paketlenebilir.)*

---

## 🌍 English Summary

**WireGrab** is a cross-platform (**Windows & Android**) network media sniffer & downloader built with **Rust + Tauri v2**. Instead of manually inspecting DevTools `F12` → `Network` requests, WireGrab intercepts live media traffic, filters out trackers/ads, and downloads videos, audio, images, documents, **HLS (`.m3u8`)** and **DASH (`.mpd`)** streams with original session headers (`Referer`, `User-Agent`, `Cookie`).

- **Real-time Sniffing:** Embedded WebView2 (`ICoreWebView2_2`) on Windows, native Kotlin `shouldInterceptRequest` + JNI + Android Share Intent, plus a **Chrome/Edge Extension Bridge** (`127.0.0.1:47621`).
- **Pure Rust Core (`wiregrab-core`):** Parallel 6-worker HLS downloader with quality/audio selector & AES-128 decryption, DASH (`.mpd`) downloader, HTTP Range pause/resume, speed/ETA, queue concurrency, persistent download history, and desktop FFmpeg mux/audio-extraction.
- **Bilingual UI (TR / EN):** Starts in Turkish by default with a seamless one-click **TR / EN** language toggle, sorting, min-size filter, batch download, modal media player, Copy as cURL, and optional clipboard monitor.
- **Downloads:** Get the Portable EXE, NSIS Installer, or signed Android ARM64 APK from **[Releases](https://github.com/conquERROR76/WireGrab/releases)**.

---

## 🏗 Mimari

```mermaid
flowchart LR
    UI["Responsive UI (TR / EN)\nbykyo Theme (#0D0D0F • #FFDD00)"] <--> IPC["Tauri v2 IPC & Events"]
    IPC <--> CORE["wiregrab-core (Saf Rust)\nSınıflandırıcı • Depo • Paralel HLS / DASH / HTTP"]
    WIN["Windows WebView2 Sniffer\n+ Browser Picker"] --> CORE
    AND["Android WebView Sniffer\n+ Share Intent (JNI)"] --> CORE
    EXT["Chrome/Edge Extension\n(127.0.0.1:47621 Bridge)"] --> CORE
```

- `crates/wiregrab-core`: PC ve Android arasında %100 paylaşılan saf Rust motoru (`models`, `classifier`, `hls`, `dash`, `downloader`, `store`).
- `src-tauri`: Tauri v2 uygulama kabuğu, Windows WebView2 COM yakalayıcısı, localhost eklenti köprüsü (`bridge`), Android JNI köprüsü ve Kotlin `MainActivity` / `SnifferBrowserActivity`.
- `browser-extension`: Chrome & Edge (Manifest V3) yerel köprü eklentisi.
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
pnpm exec tauri build --bundles nsis     # Setup: target\release\bundle\nsis\WireGrab_0.2.0_x64-setup.exe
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

---

## Marka ve Logo Hakları

Bu projenin kaynak kodu `MIT` lisansı kapsamındadır; ancak **`WireGrab`** ve **`bykyo.`** marka adları, logoları, resmi uygulama ikonları ve banner görselleri bu açık kaynak lisansının **dışındadır** (tüm hakları saklıdır — bykyo.). Ayrıntılar için [BRAND_NOTICE.md](BRAND_NOTICE.md) ve [TRADEMARKS.md](TRADEMARKS.md) dosyalarına bakın.


---

## Sorumluluk Reddi / Disclaimer

> [!WARNING]
> **TR — Sorumluluk Reddi:** Bu yazılım [MIT Lisansı](LICENSE) kapsamında **"OLDUĞU GİBİ" (AS IS)**, açık veya zımni herhangi bir garanti verilmeksizin sunulur. Kurulum, yapılandırma ve kullanım tamamen kullanıcının kendi sorumluluğundadır; geliştirici olası donanım/yazılım sorunları, sistem değişiklikleri, veri kaybı veya diğer zararlardan sorumlu tutulamaz.
>
> **EN — Disclaimer:** This software is provided **"AS IS"**, without warranty of any kind, express or implied, under the [MIT License](LICENSE). Use at your own risk; the author assumes no liability for any hardware/software issues, system changes, data loss, or damages arising from its use.
