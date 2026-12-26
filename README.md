<p align="center">
  <b>العربية</b> &nbsp;|&nbsp; <a href="./README.en.md">English</a>
</p>

<p align="center">
  <picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/hero-light.svg"><img src="assets/readme/hero-dark.svg" alt="أُنس | Uns — تطبيق قرآن كريم مجاني بدون إعلانات لويندوز وأندرويد وأندرويد TV" width="100%"></picture>
</p>

<p align="center">
  <a href="https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Setup-Windows-x64.exe"><picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/action-setup-light.svg"><img src="assets/readme/action-setup-dark.svg" alt="تحميل مثبت Windows الرسمي Uns-Setup-Windows-x64.exe" width="23%"></picture></a>
  <a href="https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Portable-Windows-x64.zip"><picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/action-portable-light.svg"><img src="assets/readme/action-portable-dark.svg" alt="تحميل النسخة المحمولة Uns-Portable-Windows-x64.zip" width="23%"></picture></a>
  <a href="https://github.com/TITNsenpai/uns/releases/tag/v2.6.0"><picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/action-apk-light.svg"><img src="assets/readme/action-apk-dark.svg" alt="تحميل نسخ Android المنفصلة Mobile و Tablet و TV" width="23%"></picture></a>
  <a href="https://github.com/TITNsenpai/uns/releases/download/v2.6.0/SHA256SUMS.txt"><picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/action-guide-light.svg"><img src="assets/readme/action-guide-dark.svg" alt="ملف التحقق SHA256SUMS.txt للإصدار v2.6.0" width="23%"></picture></a>
</p>

<div dir="rtl">

# أُنس | Uns (v2.6.0 — منصات منفصلة)

رفيق قرآني متكامل مجاني ١٠٠٪ ومفتوح المصدر **بلا أي إعلانات أو تتبع** — الآن **بنسخة مستقلة منفصلة لكل منصة** (صفر دمج أو تداخل بين الواجهات): **Windows Desktop (Setup + Portable)**، **Linux Desktop (AppImage + DEB عبر Tauri v2)**، **Android للموبايل**، **Android للتابلت**، و**Android TV**.

</div>

<p align="center">
  <img src="docs/screenshots/windows-home.png" alt="الواجهة الرئيسية لبرنامج أُنس - Liquid Glass v2.3" width="900" />
</p>

<p align="center">
  <picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/pipeline-light.svg"><img src="assets/readme/pipeline-dark.svg" alt="معمارية تطبيق أُنس عبر المنصات" width="100%"></picture>
</p>

<p align="center">
  <picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/metrics-light.svg"><img src="assets/readme/metrics-dark.svg" alt="مواصفات أُنس الفعلية: 440+ قارئ، 12 صوت طبيعة حقيقي، 136 خلفية بدون علامات مائية، 0 إعلانات" width="100%"></picture>
</p>

<div dir="rtl">

## التحميل المباشر (الإصدار v2.6.0 — 5 منصات منفصلة)

- **Windows 10/11 Setup (`Uns-Setup-Windows-x64.exe`):** [تحميل مباشر](https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Setup-Windows-x64.exe)
- **Windows Portable (`Uns-Portable-Windows-x64.zip`):** [تحميل مباشر](https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Portable-Windows-x64.zip)
- **Linux Desktop (`Tauri v2 + WebKit2GTK 4.1`):**
  - [Uns-Linux-x86_64.AppImage](https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Linux-x86_64.AppImage) (مباشر مع `chmod +x`)
  - [Uns-Linux-amd64.deb](https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Linux-amd64.deb) (Ubuntu / Debian)
- **Android — ٣ نسخ منفصلة وموقّعة رسميًا (Kotlin Compose):**
  - **الموبايل (`com.uns.quran.mobile`):** [Uns-Android-Mobile.apk](https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Android-Mobile.apk) — شريط سفلي، قارئ عالي التباين، ومصحف 3D بصفحة واحدة.
  - **التابلت (`com.uns.quran.tablet`):** [Uns-Android-Tablet.apk](https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Android-Tablet.apk) — Split-Pane ومصحف 3D بصفحتين.
  - **التلفاز (`com.uns.quran.tv`):** [Uns-Android-TV.apk](https://github.com/TITNsenpai/uns/releases/download/v2.6.0/Uns-Android-TV.apk) — Leanback 10-Foot UI بالريموت فقط.
- **التحقق والدليل المصوّر:** [`SHA256SUMS.txt`](https://github.com/TITNsenpai/uns/releases/download/v2.6.0/SHA256SUMS.txt) • صفحة الإصدار [`v2.6.0`](https://github.com/TITNsenpai/uns/releases/tag/v2.6.0) • الدليل المصور [`docs/index.html`](docs/index.html) • دليل الاختبار [`docs/TESTING.md`](docs/TESTING.md).

> **الجديد في `v2.6.0` (Liquid Glass — Tahoe 26 + Quranify.pro):** تصميم زجاجي سميك وسلس بدون خطوط بيضاء داخلية أو خلفيات معتمة عبر جميع المنصات الـ 5 (DirectX 11 في Windows، وWebGL2 في Linux، وAGSL + `Haze` في Android Mobile/Tablet/TV)، مع دمج **مصدر `Quranify.pro` (`media.quranify.pro`) — 93 مصحفًا وقارئًا** كمصدر مباشر للقراء الجدد/التلاوات الإضافية وكمصدر احتياطي تلقائي عبر جميع المنصات (مثل 104 سور لعمر هشام العربي و15 سورة لعبد الرحمن مسعد و112 سورة لإسلام صبحي).
> **تحديث `v2.5.1` العاجل (إذاعة القرآن الكريم FM):** إصلاح بث إذاعة القرآن الكريم من القاهرة على جميع المنصات الـ 5 بإضافة ٤ مصادر HTTPS مباشرة ومؤمّنة، وإلغاء `?t=` الذي كان يعلّق مشغّل Windows في Buffering، وترقية تحويل Radiojar من `http://` إلى `https://` على Android وLinux مع الحفاظ على منع الاتصالات غير المشفّرة (`usesCleartextTraffic="false"`)، وإضافة مهلة تبديل تلقائي (Failover) عند تعلّق أي مصدر.
> **أبرز ما في `v2.5.0`:** تطبيقات Android الثلاثة (**Mobile / Tablet / TV**) مبنية أصليًا بـ **Kotlin + Jetpack Compose** (`Haze` Liquid Glass + `Media3` + `androidx.tv.material3`، بحجم `~57 MB`)، وتفعيل **Rust backend كامل لـ Linux (`linux/src-tauri/`)** مع نفس المصادر الصوتية وحزم GStreamer، وإصلاحات شاملة لـ Windows PC (قائمة أنواع قراءة القارئ، `880×600`، التفسير، بطاقات المشاركة، والأذكار والورد والحفظ).

## معاينة المنصات والمصحف ثلاثي الأبعاد

</div>

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/mushaf-3d.png" alt="المصحف العتيق ثلاثي الأبعاد" width="420" /><br />
      <b>المصحف العتيق 3D (٦٠٤ صفحة بتقليب حقيقي وإضاءة هادئة)</b>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/android-tv.png" alt="واجهة أُنس على Android TV" width="420" /><br />
      <b>واجهة Android TV عن بُعد مع شريط الريموت وإذاعة القاهرة</b>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/android-mobile.png" alt="أُنس على هاتف Android" width="240" /><br />
      <b>Android للموبايل (شريط تنقل سفلي واستجابة كاملة)</b>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/android-tablet-3d.png" alt="أُنس 3D على التابلت" width="420" /><br />
      <b>Android للتابلت مع المصحف العتيق 3D المفتوح</b>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/help-faq.png" alt="صفحة المساعدة والأسئلة الشائعة" width="420" /><br />
      <b>نافذة المساعدة، الأوفلاين والأونلاين، ودليل التثبيت</b>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/windows-installer.png" alt="المثبت الرسمي لبرنامج أُنس" width="420" /><br />
      <b>المثبت التفاعلي على Windows بواجهة Liquid Glass</b>
    </td>
  </tr>
</table>

<div dir="rtl">

## أبرز المميزات

- **تخطيطات متكيفة أصيلة لكل جهاز (Device-Native Adaptive Layouts):** تقسيم UI مخصص للموبايل (`<= 600dp` بشريط سفلي 5 تبويبات ومشغّل مصغّر)، وللتابلت (`Split-Pane` وقائمة جانبية)، ولـ Android TV (`10-Foot Leanback UI` بهوامش Overscan وتحكم ريموت `D-Pad`)، ولـ Windows Desktop (Direct3D11 + Direct2D).
- **المصحف العتيق ثلاثي الأبعاد (3D Vintage Mushaf):** غلاف جلدي مذهّب، خامة ورق عتيق بـ ٣ درجات إضاءة، تنقل فوري بالسور (١١٤) والأجزاء (٣٠) والصفحات (٦٠٤)، وتشغيل أي آية بلمسة واحدة.
- **مصحف عثماني كامل أوفلاين + تزامن VAD ذكي + ٤٤٠+ قارئًا:** خط `AmiriQuran` مع التفسير والبحث الفوري، ومحرك تتبع صوتي (VAD 40ms + أوزان التجويد والمدود) عند غياب ملف التوقيت.
- **١٢ صوت طبيعة حقيقيًا (تسجيلات ميدانية نقية ١٠٠٪):** مطر هادئ على الأوراق، مطر على الزجاج، مطر غزير، أمواج البحر، جدول ونهر، شلال، قطرات ندى، رياح، عصافير الفجر، غابة، رعد بعيد، ومدفأة — بدون أي توليد برمجي.
- **١٣٦ خلفية بدون علامات مائية (٨٤ فيديو سينمائيًا + ٥٢ صورة HD):** مع تبديل تلقائي مستقر ورفع خلفيات خاصة من جهازك.
- **إشعارات تحديث داخل التطبيق + Dynamic Island + الختمة والحفظ ومواقيت الصلاة:** تفحص إصدارات GitHub الرسمية عبر جميع المنصات، ومدعومة بأزرار شاشة القفل (SMTC)، وإذاعة القرآن الكريم من القاهرة.

## الأوفلاين والأونلاين

- **يعمل أوفلاين ١٠٠٪:** نص المصحف العثماني كاملًا، المصحف 3D، البحث، خطة الختمة، العلامات، مواقيت الصلاة، الثيمات، الـ ١٢ صوت طبيعة، والخلفيات المدمجة، وأي سورة أو تفسير محمّل مسبقًا.
- **يحتاج إنترنت:** البث المباشر لتلاوات القرّاء وإذاعة القرآن الكريم من القاهرة، وجلب توقيتات الكلمات وتنزيل السور/التفسير وفحص التحديثات لأول مرة.

## البناء والتشغيل من المصدر

</div>

### Windows (Rust Native + Installer)
```powershell
cargo test --manifest-path src-tauri/Cargo.toml --offline
cargo build --manifest-path src-tauri/Cargo.toml --release --offline

cd installer
..\node_modules\.bin\tauri.cmd build --no-bundle
cd ..

.\installer\src-tauri\target\release\uns-setup.exe --pack .\uns-setup.exe .\src-tauri\target\release\uns.exe .\src
```

### Android (3 نسخ منفصلة: Mobile / Tablet / TV)
```powershell
# نسخ اختبار debug-signed
.\android\build_all_apks.ps1 -DebugSign

# نسخ الإصدار الرسمية release-signed
$env:UNS_KEYSTORE_PASS = "<your-keystore-password>"
.\android\build_all_apks.ps1
```

### Linux Desktop (Tauri v2 + WebKit2GTK 4.1)
```bash
node linux/prepare_dist.mjs
cd linux && ../node_modules/.bin/tauri build --bundles deb,appimage
```

### الاختبار على جهاز فعلي (`callstack/agent-device`)
راجع [`docs/TESTING.md`](docs/TESTING.md) للتثبيت والتشغيل عبر `adb` و`agent-device` قبل النشر.

## هيكل المشروع

```text
uns/
├── src/                  # الواجهة المشتركة (HTML/CSS/JS + 3D Mushaf + Android TV D-Pad)
├── src-tauri/            # نواة Rust لنظام Windows (Direct3D11/Direct2D + Audio + Sync + Island)
├── installer/            # المثبّت ومزيل التثبيت المستقل (uns-setup.exe)
├── android-native/       # نسخ Android الأصلية (Kotlin Compose + Haze + Media3 + TV Material 3)
├── linux/                # نسخة Linux المستقلة (Tauri v2 + Rust backend كامل + catalog.rs المشترك)
├── android/              # مشروع Android WebView القديم (مرجع / متوافق مع v2.4.0)
├── docs/                 # بوابة التحميل والدليل المصوّر (docs/index.html) ولقطات الشاشة
├── assets/readme/        # كروت SVG المتحركة (Dark + Light)
├── repo-cards.json       # إعدادات توليد الكروت عبر repo-style-kit
├── README.en.md          # النسخة الإنجليزية الكاملة
└── LICENSE               # رخصة MIT
```

<details>
<summary><sub><b>دعم استمرار تطوير أُنس (اختياري)</b></sub></summary>

<p align="center">
  <picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/support-light.svg"><img src="assets/readme/support-dark.svg" alt="وسائل دعم تطوير أُنس الاختيارية" width="100%"></picture>
</p>

| الوسيلة | الشبكة | الرقم / الرابط / العنوان |
| :--- | :--- | :--- |
| **Vodafone Cash** | `Egypt` | `01023662469` |
| **InstaPay** | `Egypt` | [ipn.eg/S/titn.mw1/instapay/261qia](https://ipn.eg/S/titn.mw1/instapay/261qia) |
| **USDT** | `BEP20` | `0xc06a83bdc96a836441de5bd10a61937e120c2e6e` |
| **ETH** | `Ethereum` | `0xc06a83bdc96a836441de5bd10a61937e120c2e6e` |
| **BTC** | `Bitcoin` | `bc1pmzuefw2z5jx9xmmnu696tmtfr4nu9yvvedsvtasfd78wj35m3r8sg8f3ds` |

</details>

<p align="center">
  <picture><source media="(prefers-color-scheme: light)" srcset="assets/readme/footer-light.svg"><img src="assets/readme/footer-dark.svg" alt="تذييل صفحة أُنس — رخصة MIT" width="100%"></picture>
</p>
