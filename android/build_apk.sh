#!/usr/bin/env bash
set -euo pipefail

TARGET="${1:-mobile}"
SIGN_MODE="${2:-debug}" # debug | release
OUT_DIR="${3:-dist-android}"

case "$TARGET" in
  mobile) DEVICE_CLASS="phone";  IS_TV="false"; IS_ANDROID_APP="true";  APK_BASE="Uns-Android-Mobile" ;;
  tablet) DEVICE_CLASS="tablet"; IS_TV="false"; IS_ANDROID_APP="true";  APK_BASE="Uns-Android-Tablet" ;;
  tv)     DEVICE_CLASS="tv";     IS_TV="true";  IS_ANDROID_APP="false"; APK_BASE="Uns-Android-TV" ;;
  *) echo "Usage: $0 <mobile|tablet|tv> [debug|release] [out_dir]" >&2; exit 1 ;;
esac

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
ANDROID_DIR="$ROOT_DIR/android"
SDK_DIR="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
if [[ -z "$SDK_DIR" ]]; then
  echo "ANDROID_HOME or ANDROID_SDK_ROOT is required." >&2
  exit 1
fi
BT_DIR="$(ls -d "$SDK_DIR"/build-tools/35.* 2>/dev/null | sort -V | tail -n1 || true)"
if [[ -z "$BT_DIR" ]]; then
  BT_DIR="$(ls -d "$SDK_DIR"/build-tools/* | sort -V | tail -n1)"
fi
ANDROID_JAR="$(ls "$SDK_DIR"/platforms/android-35/android.jar 2>/dev/null || ls "$SDK_DIR"/platforms/android-*/android.jar | sort -V | tail -n1)"

BUILD_OUT="$ANDROID_DIR/build-sh/$TARGET"
rm -rf "$BUILD_OUT"
mkdir -p "$BUILD_OUT/res" "$BUILD_OUT/assets/www" "$BUILD_OUT/obj" "$BUILD_OUT/gen/com/uns/quran" "$BUILD_OUT/dex" "$OUT_DIR"

cp -r "$ANDROID_DIR"/res/mipmap-* "$BUILD_OUT/res/"
if [[ "$TARGET" == "tv" ]]; then
  mkdir -p "$BUILD_OUT/res/drawable"
  cp "$ANDROID_DIR/res/drawable/tv_banner.png" "$BUILD_OUT/res/drawable/"
fi

cat > "$BUILD_OUT/gen/com/uns/quran/BuildTarget.java" <<EOF
package com.uns.quran;
final class BuildTarget {
    static final String TARGET = "$TARGET";
    static final String DEVICE_CLASS = "$DEVICE_CLASS";
    static final boolean IS_TV = $IS_TV;
}
EOF

# Stage web assets excluding desktop videos, Windows notch, and other targets' CSS
python3 - "$ROOT_DIR/src" "$BUILD_OUT/assets/www" "$TARGET" "$DEVICE_CLASS" "$IS_TV" "$IS_ANDROID_APP" <<'PY'
import os, re, shutil, sys
src, dst, target, dc, is_tv, is_app = sys.argv[1:7]
for root, dirs, files in os.walk(src):
    for f in files:
        full = os.path.join(root, f)
        rel = os.path.relpath(full, src).replace("\\", "/")
        if rel.startswith("assets/backgrounds/videos/") and rel.endswith(".mp4"):
            continue
        if rel in ("notch.html", "css/notch.css", "js/notch.js", "css/responsive_tv.css"):
            continue
        if rel.startswith("css/targets/") and rel != f"css/targets/{target}.css":
            continue
        out = os.path.join(dst, rel)
        os.makedirs(os.path.dirname(out), exist_ok=True)
        shutil.copy2(full, out)

idx = os.path.join(dst, "index.html")
with open(idx, "r", encoding="utf-8") as fh:
    html = fh.read()
inject = (
    f'<script>'
    f'window.__UNS_TARGET__="{target}";'
    f'window.__UNS_ANDROID_APP__={is_app};'
    f'window.__UNS_ANDROID_TV__={is_tv};'
    f'document.documentElement.dataset.appTarget="{target}";'
    f'document.documentElement.dataset.deviceClass="{dc}";'
    f'document.documentElement.dataset.platform="{target}";'
    f'document.documentElement.classList.add("is-android-photo-only");'
    f'</script>\n    <link rel="stylesheet" href="css/targets/{target}.css" />'
)
new_html, count = re.subn(r'<link\s+rel="stylesheet"\s+href="css/responsive_tv\.css"\s*/?>', inject, html)
if count != 1:
    raise RuntimeError(f"Expected 1 responsive_tv.css link, replaced {count}")
with open(idx, "w", encoding="utf-8") as fh:
    fh.write(new_html)
PY

"$BT_DIR/aapt2" compile --dir "$BUILD_OUT/res" -o "$BUILD_OUT/compiled_res.zip"
"$BT_DIR/aapt2" link -o "$BUILD_OUT/unaligned.apk" -I "$ANDROID_JAR" \
  --manifest "$ANDROID_DIR/flavors/$TARGET/AndroidManifest.xml" \
  --java "$BUILD_OUT/gen" "$BUILD_OUT/compiled_res.zip" --auto-add-overlay

find "$BUILD_OUT/gen" "$ANDROID_DIR/src" -name "*.java" > "$BUILD_OUT/sources.txt"
javac --release 11 -encoding UTF-8 -classpath "$ANDROID_JAR" -d "$BUILD_OUT/obj" @"$BUILD_OUT/sources.txt"
find "$BUILD_OUT/obj" -name "*.class" > "$BUILD_OUT/classes.txt"
"$BT_DIR/d8" --min-api 24 --lib "$ANDROID_JAR" --output "$BUILD_OUT/dex" $(cat "$BUILD_OUT/classes.txt")

python3 - "$BUILD_OUT/unaligned.apk" "$BUILD_OUT/dex/classes.dex" "$BUILD_OUT/assets/www" <<'PY'
import os, sys, zipfile
apk_path, dex_path, www_dir = sys.argv[1:4]
no_comp = {".mp3", ".wav", ".ogg", ".jpg", ".jpeg", ".png", ".webp"}
with zipfile.ZipFile(apk_path, "a") as zf:
    zf.write(dex_path, "classes.dex", compress_type=zipfile.ZIP_DEFLATED)
    for root, _, files in os.walk(www_dir):
        for f in files:
            full = os.path.join(root, f)
            arc = "assets/www/" + os.path.relpath(full, www_dir).replace("\\", "/")
            ext = os.path.splitext(f)[1].lower()
            zf.write(full, arc, compress_type=(zipfile.ZIP_STORED if ext in no_comp else zipfile.ZIP_DEFLATED))
PY

"$BT_DIR/zipalign" -p -f 4 "$BUILD_OUT/unaligned.apk" "$BUILD_OUT/aligned.apk"

if [[ "$SIGN_MODE" == "release" && -n "${UNS_KEYSTORE_PATH:-}" && -n "${UNS_KEYSTORE_PASS:-}" ]]; then
  OUT_APK="$OUT_DIR/$APK_BASE.apk"
  KS="$UNS_KEYSTORE_PATH"
  ALIAS="uns"
  PASS="$UNS_KEYSTORE_PASS"
else
  OUT_APK="$OUT_DIR/$APK_BASE-debug.apk"
  KS="$HOME/.android/debug.keystore"
  ALIAS="androiddebugkey"
  PASS="android"
  mkdir -p "$HOME/.android"
  if [[ ! -f "$KS" ]]; then
    keytool -genkeypair -v -keystore "$KS" -alias "$ALIAS" -keyalg RSA -keysize 2048 -validity 10000 \
      -storepass "$PASS" -keypass "$PASS" -dname "CN=Android Debug,O=Android,C=US"
  fi
fi

"$BT_DIR/apksigner" sign --ks "$KS" --ks-key-alias "$ALIAS" \
  --ks-pass "pass:$PASS" --key-pass "pass:$PASS" --out "$OUT_APK" "$BUILD_OUT/aligned.apk"
"$BT_DIR/apksigner" verify --verbose "$OUT_APK" >/dev/null
"$BT_DIR/aapt2" dump badging "$OUT_APK" | head -n 3
echo "BUILT: $OUT_APK ($(du -h "$OUT_APK" | cut -f1))"
