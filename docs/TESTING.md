# Testing Uns on Real Devices & Emulators (`callstack/agent-device`)

تم تجهيز وتركيب أداة الاختبار المفتوحة المصدر **[callstack/agent-device](https://github.com/callstack/agent-device)** (`v0.22.11`) محليًا على الجهاز لتجربة النسخ المنفصلة قبل أي نشر:

- **Mobile:** `com.uns.quran.mobile` (`Uns-Android-Mobile.apk`)
- **Tablet:** `com.uns.quran.tablet` (`Uns-Android-Tablet.apk`)
- **Android TV:** `com.uns.quran.tv` (`Uns-Android-TV.apk`)

## 1) على هاتف / تابلت / شاشة Android TV فعلية (USB أو Wi-Fi ADB)
1. فعّل **خيارات المطور (Developer Options)** و**تصحيح USB (USB Debugging)**.
2. وصّل الجهاز وتأكد أنه ظاهر:
   ```powershell
   adb devices -l
   agent-device doctor
   ```
3. ثبّت النسخة الخاصة بنفس الجهاز فقط:
   ```powershell
   # موبايل
   adb install -r Uns-Android-Mobile.apk
   agent-device open com.uns.quran.mobile --platform android

   # تابلت
   adb install -r Uns-Android-Tablet.apk
   agent-device open com.uns.quran.tablet --platform android

   # شاشة Android TV
   adb install -r Uns-Android-TV.apk
   agent-device open com.uns.quran.tv --platform android
   ```
4. خطوات الفحص السريع عبر `agent-device`:
   ```powershell
   agent-device snapshot -i
   agent-device screenshot ./check-home.png
   # اضغط عنصر عبر @ref الظاهر في snapshot
   agent-device press @e1 --settle
   agent-device back --settle
   agent-device close
   ```

## 2) بناء النسخ الثلاثة المنفصلة محليًا
- **نسخ اختبار (Debug-signed) بدون لمس مفتاح الإصدار:**
  ```powershell
  .\android\build_all_apks.ps1 -DebugSign
  ```
- **نسخ الإصدار الرسمية (Release-signed بمفتاح `uns-release.keystore`):**
  ```powershell
  $env:UNS_KEYSTORE_PASS = "<your-keystore-password>"
  .\android\build_all_apks.ps1
  ```

## 3) ملاحظة بخصوص المحاكي المحلي (Emulator)
- فحص `emulator-check.exe accel` على هذا الجهاز أظهر: `Android Emulator hypervisor driver is not installed on this machine`.
- لتشغيل محاكي Android محلي بدون هاتف حقيقي: فعّل `Android Emulator hypervisor driver (AEHD)` أو `Windows Hypervisor Platform` من Android Studio SDK Manager ثم أنشئ AVDs للموبايل والتابلت والتلفاز.
