<p align="center">
  <a href="./README.md">العربية</a> &nbsp;|&nbsp; <b>English</b>
</p>

<p align="center">
  <picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/hero-light.svg"><img src="assets/readme/hero-dark.svg" alt="Uns Quran App — free, open-source, ad-free Quran companion for Windows, Android, and Android TV" width="100%"></picture>
</p>

<p align="center">
  <a href="https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Setup-Windows-x64.exe"><picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/action-setup-light.svg"><img src="assets/readme/action-setup-dark.svg" alt="Download Windows Setup EXE" width="23%"></picture></a>
  <a href="https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Portable-Windows-x64.zip"><picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/action-portable-light.svg"><img src="assets/readme/action-portable-dark.svg" alt="Download Windows Portable ZIP" width="23%"></picture></a>
  <a href="https://github.com/TITNsenpai/uns/releases/tag/v2.6.0"><picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/action-apk-light.svg"><img src="assets/readme/action-apk-dark.svg" alt="Download separate Android Mobile, Tablet and TV APKs" width="23%"></picture></a>
  <a href="https://github.com/TITNsenpai/uns/releases/download/v2.6.0/SHA256SUMS.txt"><picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/action-guide-light.svg"><img src="assets/readme/action-guide-dark.svg" alt="Release v2.6.0 SHA256SUMS" width="23%"></picture></a>
</p>

# Uns (أُنس) — v2.6.0 (Separate Platform Builds)

Free, open-source, **100% ad-free** Quran companion with an interactive **Liquid Glass UI** — now shipped with **dedicated, isolated builds for every platform** (zero cross-platform CSS/layout collisions): **Windows Desktop (Setup & Portable)**, **Linux Desktop (AppImage & DEB via Tauri v2)**, **Android Phone**, **Android Tablet**, and **Android TV**.

<p align="center">
  <img src="docs/screenshots/windows-home.png" alt="Uns Windows desktop home interface with Liquid Glass" width="900" />
</p>

<p align="center">
  <picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/pipeline-light.svg"><img src="assets/readme/pipeline-dark.svg" alt="Uns cross-platform architecture pipeline" width="100%"></picture>
</p>

<p align="center">
  <picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/metrics-light.svg"><img src="assets/readme/metrics-dark.svg" alt="Uns verified metrics: 440+ reciters, 12 real ambience recordings, 136 watermark-free backgrounds, 0 ads" width="100%"></picture>
</p>

## Direct Downloads (v2.6.0 — 5 Separate Platforms)

- **Windows 10/11 Setup (`Uns-Setup-Windows-x64.exe`):** [Direct Download](https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Setup-Windows-x64.exe)
- **Windows Portable (`Uns-Portable-Windows-x64.zip`):** [Direct Download](https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Portable-Windows-x64.zip)
- **Linux Desktop (`Tauri v2 + WebKit2GTK 4.1`):**
  - [Uns-Linux-x86_64.AppImage](https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Linux-x86_64.AppImage) (`chmod +x` and run)
  - [Uns-Linux-amd64.deb](https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Linux-amd64.deb) (Ubuntu / Debian)
- **Android — 3 Separate Signed APKs (Native Kotlin Compose):**
  - **Mobile (`com.uns.quran.mobile`):** [Uns-Android-Mobile.apk](https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Android-Mobile.apk) — bottom nav, high-contrast reader, single-leaf 3D Mushaf.
  - **Tablet (`com.uns.quran.tablet`):** [Uns-Android-Tablet.apk](https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Android-Tablet.apk) — split-pane reader, two-page 3D Mushaf spread.
  - **Android TV (`com.uns.quran.tv`):** [Uns-Android-TV.apk](https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Android-TV.apk) — 10-Foot Leanback UI, D-Pad only.
- **Checksums, Visual Guide & Real-Device Testing:** [`SHA256SUMS.txt`](https://github.com/TITNsenpai/uns/releases/download/v2.6.0/SHA256SUMS.txt) • [Release `v2.6.0`](https://github.com/TITNsenpai/uns/releases/tag/v2.6.0) • [`docs/index.html`](docs/index.html) • [`docs/TESTING.md`](docs/TESTING.md).

> **What's New in `v2.6.0` (Thick Seamless Liquid Glass — Tahoe 26 + Quranify.pro):** Unified thick seamless Tahoe 26 Liquid Glass with zero inner white outlines or opaque overlays across all 5 platforms (Windows DirectX 11, Linux WebGL2, Android Mobile/Tablet/TV AGSL + `Haze`), plus integrated **`Quranify.pro` (`media.quranify.pro`) — 93 reciter/moshaf entries** bundled as both standalone reciters/extra surahs (e.g., 104 surahs for Omar Hisham, 15 for Abdul Rahman Mossad, 112 for Islam Sobhi) and automatic backup audio mirrors across every platform.
> **`v2.5.1` Hotfix (Cairo Quran Radio / FM):** Restores live Cairo Holy Quran Radio across all 5 platforms with 4 verified pure-HTTPS streams, removes the `?t=` query param that hung WinRT `MediaPlayer` in buffering, upgrades Radiojar's `http://` 302 redirect to `https://` on Android & Linux while keeping `usesCleartextTraffic="false"`, and adds connect/stall failover timeouts plus smoother buffering stop/error handling.
> **What's New in `v2.5.0`:** All three Android apps (**Mobile / Tablet / TV**) are rebuilt natively with **Kotlin + Jetpack Compose** (`Haze` Liquid Glass + `Media3` + `androidx.tv.material3`, `~57 MB`), **Linux Desktop (`linux/src-tauri/`)** ships a full Tauri v2 Rust backend with GStreamer support and shared audio mirrors, and **Windows PC** adds end-to-end layout/popover fixes plus Adhkar, Daily Streak/Wird goals, `1080×1080 PNG` Ayah Share Cards, Colored Bookmarks, and Hifz progressive hiding + mic comparison.

## Platform Preview

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/mushaf-3d.png" alt="3D Vintage Mushaf with realistic page turns" width="420" /><br />
      <b>3D Vintage Mushaf (604 pages, leather &amp; paper)</b>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/android-tv.png" alt="Uns Android TV 10-foot interface" width="420" /><br />
      <b>Android TV 10-Foot UI + D-Pad + Cairo Radio</b>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/android-mobile.png" alt="Uns Android mobile UI" width="240" /><br />
      <b>Android Phone (bottom nav + mini player)</b>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/android-tablet-3d.png" alt="Uns Android tablet with 3D Mushaf" width="420" /><br />
      <b>Android Tablet with open 3D Mushaf</b>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/help-faq.png" alt="Help and FAQ dialog" width="420" /><br />
      <b>Built-in Help, Offline Guide &amp; FAQ</b>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/windows-installer.png" alt="Uns Windows Liquid Glass installer" width="420" /><br />
      <b>Custom Windows Liquid Glass Installer</b>
    </td>
  </tr>
</table>

## Key Features

- **Device-Native Adaptive Layouts:** Dedicated UX for phone (`<= 600dp`), tablet (`Split-Pane`), Android TV (`10-Foot Leanback UI` with overscan margins & `D-Pad`), and Windows Desktop (`Direct3D11 + Direct2D`).
- **3D Vintage Mushaf:** Leather-bound gilded cover, aged paper lighting presets, instant navigation across all 114 surahs / 30 juz / 604 pages, and tap-to-play verses.
- **Offline Uthmani Quran + VAD Word Sync + 440+ Reciters:** `AmiriQuran` typography, search, tafsir, and a 40ms Voice Activity Detection fallback when timed word files are unavailable.
- **12 Real Nature Ambience Recordings:** Pure field recordings (gentle rain on leaves, rain on glass, ocean waves, stream, waterfall, wind, dawn birds, forest, distant thunder, fireplace) — zero synthesized noise.
- **136 Watermark-Free Backgrounds:** 84 cinematic videos + 52 HD photos, auto-rotation, and custom photo/video uploads.
- **In-App Update Notifier + Dynamic Island + Khatma, Hifz & Prayer Times:** Checks official GitHub releases across every platform, with SMTC media controls and Cairo Quran Radio.

## Offline vs. Online

- **100% Offline:** Full Uthmani Quran text, 3D Mushaf, search, Khatma tracker, bookmarks, prayer times, themes, all 12 real ambience tracks, bundled backgrounds, and previously downloaded surahs/tafsir.
- **Requires Internet:** Streaming reciters & Cairo Quran Radio, initial download of word timings / surahs / tafsir, and checking GitHub for new releases.

## Build from Source

### Windows (Rust Native + Installer)
```powershell
cargo test --manifest-path src-tauri/Cargo.toml --offline
cargo build --manifest-path src-tauri/Cargo.toml --release --offline

cd installer
..\node_modules\.bin\tauri.cmd build --no-bundle
cd ..

.\installer\src-tauri\target\release\uns-setup.exe --pack .\uns-setup.exe .\src-tauri\target\release\uns.exe .\src
```

### Android (3 Separate APKs: Mobile / Tablet / TV)
```powershell
# Debug-signed test builds
.\android\build_all_apks.ps1 -DebugSign

# Official release-signed builds
$env:UNS_KEYSTORE_PASS = "<your-keystore-password>"
.\android\build_all_apks.ps1
```

### Linux Desktop (Tauri v2 + WebKit2GTK 4.1)
```bash
node linux/prepare_dist.mjs
cd linux && ../node_modules/.bin/tauri build --bundles deb,appimage
```

### Real-Device Testing (`callstack/agent-device`)
See [`docs/TESTING.md`](docs/TESTING.md) for testing each separate APK on real phones, tablets, and Android TV via `adb` and `agent-device`.

## Repository Structure

```text
uns/
├── src/                  # Shared UI (HTML/CSS/JS + 3D Mushaf + Android TV D-Pad)
├── src-tauri/            # Windows Rust core (Direct3D11/Direct2D + Audio + Sync + Island)
├── installer/            # Standalone Liquid Glass installer/uninstaller (uns-setup.exe)
├── android-native/       # Native Android apps (Kotlin Compose + Haze + Media3 + TV Material 3)
├── linux/                # Standalone Linux Desktop (Tauri v2 + full Rust backend + shared catalog.rs)
├── android/              # Legacy Android WebView shell (v2.4.0 compatibility)
├── docs/                 # Download portal (docs/index.html) & real screenshots
├── assets/readme/        # Self-contained animated SVG cards (Dark + Light)
├── repo-cards.json       # Card generator config (repo-style-kit)
├── README.md             # Arabic documentation (default)
└── LICENSE               # MIT License
```

<details>
<summary><sub>Support continued development of Uns (optional)</sub></summary>

<p align="center">
  <picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/support-light.svg"><img src="assets/readme/support-dark.svg" alt="Optional support methods for Uns" width="100%"></picture>
</p>

| Method | Network | Copy / Link |
| :--- | :--- | :--- |
| **Vodafone Cash** | `Egypt` | `01023662469` |
| **InstaPay** | `Egypt` | [ipn.eg/S/titn.mw1/instapay/261qia](https://ipn.eg/S/titn.mw1/instapay/261qia) |
| **USDT** | `BEP20` | `0xc06a83bdc96a836441de5bd10a61937e120c2e6e` |
| **ETH** | `Ethereum` | `0xc06a83bdc96a836441de5bd10a61937e120c2e6e` |
| **BTC** | `Bitcoin` | `bc1pmzuefw2z5jx9xmmnu696tmtfr4nu9yvvedsvtasfd78wj35m3r8sg8f3ds` |

</details>

<p align="center">
  <picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/footer-light.svg"><img src="assets/readme/footer-dark.svg" alt="Uns footer — MIT License" width="100%"></picture>
</p>
