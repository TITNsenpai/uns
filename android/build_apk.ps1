param(
    [ValidateSet("mobile", "tablet", "tv")]
    [string]$Target = "mobile",
    [switch]$DebugSign,
    [string]$OutputDir = ""
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$AndroidDir = $PSScriptRoot
$Sdk = if ($env:ANDROID_HOME -and (Test-Path $env:ANDROID_HOME)) { $env:ANDROID_HOME } elseif ($env:ANDROID_SDK_ROOT -and (Test-Path $env:ANDROID_SDK_ROOT)) { $env:ANDROID_SDK_ROOT } else { Join-Path $env:LOCALAPPDATA "Android\Sdk" }
$BuildTools = Join-Path $Sdk "build-tools\35.0.1"
$AndroidJar = Join-Path $Sdk "platforms\android-35\android.jar"

$JdkBin = if ($env:JAVA_HOME -and (Test-Path (Join-Path $env:JAVA_HOME "bin\javac.exe"))) {
    Join-Path $env:JAVA_HOME "bin"
} else {
    "C:\Program Files\Java\jdk-21\bin"
}
$Javac = Join-Path $JdkBin "javac.exe"
$Keytool = Join-Path $JdkBin "keytool.exe"
$JarExe = Join-Path $JdkBin "jar.exe"
$Aapt2 = Join-Path $BuildTools "aapt2.exe"
$D8 = Join-Path $BuildTools "d8.bat"
$Zipalign = Join-Path $BuildTools "zipalign.exe"
$Apksigner = Join-Path $BuildTools "apksigner.bat"

foreach ($tool in @($Javac, $Keytool, $JarExe, $Aapt2, $D8, $Zipalign, $Apksigner, $AndroidJar)) {
    if (-not (Test-Path $tool)) {
        throw "Required Android/JDK tool missing: $tool"
    }
}

$FlavorManifest = Join-Path $AndroidDir "flavors\$Target\AndroidManifest.xml"
if (-not (Test-Path $FlavorManifest)) {
    throw "Missing flavor manifest: $FlavorManifest"
}

$DeviceClass = switch ($Target) {
    "mobile" { "phone" }
    "tablet" { "tablet" }
    "tv"     { "tv" }
}
$IsTvBool = if ($Target -eq "tv") { "true" } else { "false" }
$IsAndroidAppBool = if ($Target -eq "tv") { "false" } else { "true" }
$ApkBaseName = switch ($Target) {
    "mobile" { "Uns-Android-Mobile" }
    "tablet" { "Uns-Android-Tablet" }
    "tv"     { "Uns-Android-TV" }
}

$BuildOut = Join-Path $AndroidDir "build\$Target"
$ResStage = Join-Path $BuildOut "res"
$AssetsWww = Join-Path $BuildOut "assets\www"
$ObjDir = Join-Path $BuildOut "obj"
$GenDir = Join-Path $BuildOut "gen"
$DexDir = Join-Path $BuildOut "dex"

if (Test-Path $BuildOut) { Remove-Item $BuildOut -Recurse -Force }
New-Item -ItemType Directory -Path $ResStage, $AssetsWww, $ObjDir, $GenDir, $DexDir | Out-Null

# 1) Copy launcher mipmaps (and TV banner ONLY for tv flavor)
Copy-Item (Join-Path $AndroidDir "res\mipmap-*") $ResStage -Recurse -Force
if ($Target -eq "tv") {
    $TvDrawable = Join-Path $ResStage "drawable"
    New-Item -ItemType Directory -Path $TvDrawable -Force | Out-Null
    Copy-Item (Join-Path $AndroidDir "res\drawable\tv_banner.png") $TvDrawable -Force
}

# 2) Generate BuildTarget.java (compile-time target identity — zero runtime guessing)
$BtDir = Join-Path $GenDir "com\uns\quran"
New-Item -ItemType Directory -Path $BtDir -Force | Out-Null
$BtJava = @"
package com.uns.quran;

final class BuildTarget {
    static final String TARGET = "$Target";
    static final String DEVICE_CLASS = "$DeviceClass";
    static final boolean IS_TV = $IsTvBool;
}
"@
$Utf8NoBom = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText((Join-Path $BtDir "BuildTarget.java"), $BtJava, $Utf8NoBom)

# 3) Stage isolated web assets for this exact target:
#    - Exclude desktop 343 MB .mp4 loop videos
#    - Exclude Windows-only notch.html / notch.css / notch.js
#    - Exclude OTHER targets' CSS files & responsive_tv.css
$SrcWeb = Join-Path $Root "src"
Get-ChildItem -Path $SrcWeb -Recurse -File | ForEach-Object {
    $full = $_.FullName
    if ($full -like "*\assets\backgrounds\videos\*.mp4") { return }
    if ($full -like "*\notch.html" -or $full -like "*\notch.css" -or $full -like "*\notch.js") { return }
    if ($full -like "*\css\responsive_tv.css") { return }
    if ($full -like "*\css\targets\*" -and $full -notlike "*\css\targets\$Target.css") { return }

    $rel = $full.Substring($SrcWeb.Length).TrimStart('\')
    $dest = Join-Path $AssetsWww $rel
    $destParent = Split-Path -Parent $dest
    if (-not (Test-Path $destParent)) { New-Item -ItemType Directory -Path $destParent -Force | Out-Null }
    Copy-Item $full $dest -Force
}

# 4) Patch staged index.html: lock window.__UNS_TARGET__ before first paint & load ONLY target CSS
$IndexPath = Join-Path $AssetsWww "index.html"
$IndexHtml = Get-Content $IndexPath -Raw -Encoding UTF8
$TargetLockScript = @"
    <script>
      window.__UNS_TARGET__ = "$Target";
      window.__UNS_ANDROID_APP__ = $IsAndroidAppBool;
      window.__UNS_ANDROID_TV__ = $IsTvBool;
      document.documentElement.dataset.appTarget = "$Target";
      document.documentElement.dataset.deviceClass = "$DeviceClass";
      document.documentElement.dataset.platform = "$Target";
      document.documentElement.classList.add("is-android-photo-only");
    </script>
    <link rel="stylesheet" href="css/targets/$Target.css" />
"@
if ($IndexHtml -notmatch 'href="css/responsive_tv\.css"') {
    throw "Could not find css/responsive_tv.css link in src/index.html to replace with target stylesheet."
}
$PatchedHtml = $IndexHtml -replace '<link\s+rel="stylesheet"\s+href="css/responsive_tv\.css"\s*/?>', $TargetLockScript.TrimEnd()
[System.IO.File]::WriteAllText($IndexPath, $PatchedHtml, $Utf8NoBom)

# 5) Compile resources & link APK with aapt2
$CompiledResZip = Join-Path $BuildOut "compiled_res.zip"
& $Aapt2 compile --dir $ResStage -o $CompiledResZip
if ($LASTEXITCODE -ne 0) { throw "aapt2 compile failed for $Target" }

$UnalignedApk = Join-Path $BuildOut "unaligned.apk"
& $Aapt2 link -o $UnalignedApk -I $AndroidJar --manifest $FlavorManifest --java $GenDir $CompiledResZip --auto-add-overlay
if ($LASTEXITCODE -ne 0) { throw "aapt2 link failed for $Target" }

# 6) Compile Java (MainActivity + BuildTarget + R.java)
$JavaFiles = @(Get-ChildItem -Path $GenDir, (Join-Path $AndroidDir "src") -Recurse -Filter "*.java" | ForEach-Object { $_.FullName })
& $Javac --release 11 -encoding UTF-8 -classpath $AndroidJar -d $ObjDir @JavaFiles
if ($LASTEXITCODE -ne 0) { throw "javac failed for $Target" }

# 7) Dex via d8
$ClassFiles = @(Get-ChildItem -Path $ObjDir -Recurse -Filter "*.class" | ForEach-Object { $_.FullName })
& $D8 --min-api 24 --lib $AndroidJar --output $DexDir @ClassFiles
if ($LASTEXITCODE -ne 0) { throw "d8 failed for $Target" }

# 8) Insert classes.dex & assets/www/* with strict POSIX forward-slash ZIP paths
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$DexPath = Join-Path $DexDir "classes.dex"
$NoCompressExts = @(".mp3", ".wav", ".ogg", ".jpg", ".jpeg", ".png", ".webp")
$ZipArchive = [System.IO.Compression.ZipFile]::Open($UnalignedApk, [System.IO.Compression.ZipArchiveMode]::Update)
try {
    [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($ZipArchive, $DexPath, "classes.dex", [System.IO.Compression.CompressionLevel]::Optimal) | Out-Null
    Get-ChildItem -Path $AssetsWww -Recurse -File | ForEach-Object {
        $rel = $_.FullName.Substring($AssetsWww.Length).TrimStart('\') -replace '\\', '/'
        $entryName = "assets/www/$rel"
        $ext = [System.IO.Path]::GetExtension($_.Name).ToLowerInvariant()
        $level = if ($NoCompressExts -contains $ext) {
            [System.IO.Compression.CompressionLevel]::NoCompression
        } else {
            [System.IO.Compression.CompressionLevel]::Optimal
        }
        [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($ZipArchive, $_.FullName, $entryName, $level) | Out-Null
    }
} finally {
    $ZipArchive.Dispose()
}

# 9) Zipalign & sign APK (release keystore vs explicit -DebugSign)
$AlignedApk = Join-Path $BuildOut "aligned.apk"
& $Zipalign -p -f 4 $UnalignedApk $AlignedApk
if ($LASTEXITCODE -ne 0) { throw "zipalign failed for $Target" }

if ($DebugSign) {
    $OutFolder = if ($OutputDir) { $OutputDir } else { Join-Path $AndroidDir "build-debug" }
    New-Item -ItemType Directory -Path $OutFolder -Force | Out-Null
    $OutApk = Join-Path $OutFolder "$ApkBaseName-debug.apk"
    $DebugDir = Join-Path $env:USERPROFILE ".android"
    New-Item -ItemType Directory -Path $DebugDir -Force | Out-Null
    $Keystore = Join-Path $DebugDir "debug.keystore"
    $KsAlias = "androiddebugkey"
    $KsPass = "android"
    if (-not (Test-Path $Keystore)) {
        & $Keytool -genkeypair -v -keystore $Keystore -alias $KsAlias -keyalg RSA -keysize 2048 -validity 10000 -storepass $KsPass -keypass $KsPass -dname "CN=Android Debug,O=Android,C=US"
        if ($LASTEXITCODE -ne 0) { throw "debug keytool failed" }
    }
} else {
    $KeystorePass = $env:UNS_KEYSTORE_PASS
    if ([string]::IsNullOrWhiteSpace($KeystorePass)) {
        throw "Set UNS_KEYSTORE_PASS environment variable to sign release APK for '$Target', or pass -DebugSign for local test builds."
    }
    $OutFolder = if ($OutputDir) { $OutputDir } else { $Root }
    New-Item -ItemType Directory -Path $OutFolder -Force | Out-Null
    $OutApk = Join-Path $OutFolder "$ApkBaseName.apk"
    $Keystore = Join-Path $AndroidDir "uns-release.keystore"
    $KsAlias = "uns"
    $KsPass = $KeystorePass
    if (-not (Test-Path $Keystore)) {
        throw "Release keystore missing at $Keystore"
    }
}

if (Test-Path $OutApk) { Remove-Item $OutApk -Force }
& $Apksigner sign --ks $Keystore --ks-key-alias $KsAlias --ks-pass "pass:$KsPass" --key-pass "pass:$KsPass" --out $OutApk $AlignedApk
if ($LASTEXITCODE -ne 0) { throw "apksigner failed for $Target" }

& $Apksigner verify --verbose $OutApk | Out-Null
if ($LASTEXITCODE -ne 0) { throw "apksigner verify failed for $Target" }

# 10) Strict verification: POSIX slashes, target-only CSS, package name, critical assets
$apkEntries = @(& $JarExe tf $OutApk)
if ($LASTEXITCODE -ne 0) { throw "jar tf failed on $OutApk" }
$badEntries = @($apkEntries | Where-Object { $_ -like '*\*' })
if ($badEntries.Count -gt 0) {
    throw "APK contains Windows backslash entries for $Target"
}
foreach ($reqEntry in @(
    "assets/www/index.html",
    "assets/www/css/targets/$Target.css",
    "assets/www/js/main.js",
    "assets/www/data/quran.json",
    "assets/www/assets/ambient/rain.mp3"
)) {
    if ($apkEntries -notcontains $reqEntry) {
        throw "Required asset missing in $Target APK: $reqEntry"
    }
}
foreach ($other in @("mobile", "tablet", "tv", "linux")) {
    if ($other -ne $Target -and ($apkEntries -contains "assets/www/css/targets/$other.css")) {
        throw "Leakage detected: $Target APK accidentally bundled $other.css!"
    }
}
if ($apkEntries -contains "assets/www/css/responsive_tv.css") {
    throw "Leakage detected: $Target APK still contains merged responsive_tv.css!"
}

$badgingAll = & $Aapt2 dump badging $OutApk
$badging = $badgingAll | Select-Object -First 3
$global:LASTEXITCODE = 0
$apkInfo = Get-Item $OutApk
$sha = (Get-FileHash $OutApk -Algorithm SHA256).Hash.ToLowerInvariant()
Write-Host ("BUILT {0}: {1} ({2:N2} MB) sha256={3}" -f $Target.ToUpper(), $apkInfo.FullName, ($apkInfo.Length / 1MB), $sha)
Write-Host ($badging -join "`n")
