$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$AndroidDir = $PSScriptRoot
$Sdk = Join-Path $env:LOCALAPPDATA "Android\Sdk"
$BuildTools = Join-Path $Sdk "build-tools\35.0.1"
$AndroidJar = Join-Path $Sdk "platforms\android-35\android.jar"

$JdkBin = "C:\Program Files\Java\jdk-21\bin"
$Javac = Join-Path $JdkBin "javac.exe"
$Keytool = Join-Path $JdkBin "keytool.exe"
$Aapt2 = Join-Path $BuildTools "aapt2.exe"
$D8 = Join-Path $BuildTools "d8.bat"
$Zipalign = Join-Path $BuildTools "zipalign.exe"
$Apksigner = Join-Path $BuildTools "apksigner.bat"

foreach ($tool in @($Javac, $Keytool, $Aapt2, $D8, $Zipalign, $Apksigner, $AndroidJar)) {
    if (-not (Test-Path $tool)) {
        throw "Required Android/JDK tool missing: $tool"
    }
}

$BuildOut = Join-Path $AndroidDir "build"
$ResDir = Join-Path $AndroidDir "res"
$AssetsWww = Join-Path $BuildOut "assets\www"
$ObjDir = Join-Path $BuildOut "obj"
$GenDir = Join-Path $BuildOut "gen"
$DexDir = Join-Path $BuildOut "dex"

if (Test-Path $BuildOut) {
    Remove-Item $BuildOut -Recurse -Force
}
New-Item -ItemType Directory -Path $AssetsWww, $ObjDir, $GenDir, $DexDir | Out-Null

# 1) Generate Android launcher mipmaps & Android TV Leanback banner from the genuine Uns icon
Add-Type -AssemblyName System.Drawing
$SourceIcon = Join-Path $Root "src-tauri\icons\icon.png"
if (-not (Test-Path $SourceIcon)) {
    throw "Missing source icon: $SourceIcon"
}
$SrcBmp = [System.Drawing.Image]::FromFile($SourceIcon)

$Densities = @{
    "mipmap-mdpi"    = 48
    "mipmap-hdpi"    = 72
    "mipmap-xhdpi"   = 96
    "mipmap-xxhdpi"  = 144
    "mipmap-xxxhdpi" = 192
}
foreach ($kv in $Densities.GetEnumerator()) {
    $dir = Join-Path $ResDir $kv.Key
    New-Item -ItemType Directory -Path $dir -Force | Out-Null
    $sz = $kv.Value
    $bmp = New-Object System.Drawing.Bitmap($sz, $sz)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.DrawImage($SrcBmp, 0, 0, $sz, $sz)
    $g.Dispose()
    $bmp.Save((Join-Path $dir "ic_launcher.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
}

# Android TV 320x180 banner using brand navy gradient + real icon + gold trim
$TvDir = Join-Path $ResDir "drawable"
New-Item -ItemType Directory -Path $TvDir -Force | Out-Null
$banner = New-Object System.Drawing.Bitmap(320, 180)
$bg = [System.Drawing.Graphics]::FromImage($banner)
$bg.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
$bg.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
$grad = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
    (New-Object System.Drawing.Rectangle(0, 0, 320, 180)),
    [System.Drawing.Color]::FromArgb(255, 10, 26, 46),
    [System.Drawing.Color]::FromArgb(255, 19, 44, 72),
    25
)
$bg.FillRectangle($grad, 0, 0, 320, 180)
$grad.Dispose()
$borderPen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(140, 231, 200, 115), 2)
$bg.DrawRectangle($borderPen, 3, 3, 313, 173)
$borderPen.Dispose()
$bg.DrawImage($SrcBmp, 182, 26, 116, 116)
$goldBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 240, 212, 136))
$subBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(220, 224, 236, 246))
$titleFont = New-Object System.Drawing.Font("Segoe UI", 26, [System.Drawing.FontStyle]::Bold)
$subFont = New-Object System.Drawing.Font("Segoe UI", 11, [System.Drawing.FontStyle]::Regular)
$bg.DrawString("أُنس", $titleFont, $goldBrush, 36, 46)
$bg.DrawString("Uns Quran TV", $subFont, $subBrush, 32, 106)
$titleFont.Dispose()
$subFont.Dispose()
$goldBrush.Dispose()
$subBrush.Dispose()
$bg.Dispose()
$SrcBmp.Dispose()
$banner.Save((Join-Path $TvDir "tv_banner.png"), [System.Drawing.Imaging.ImageFormat]::Png)
$banner.Dispose()

# 2) Stage web assets excluding bulky 360MB desktop .mp4 loop videos (keeping all .jpg thumbs, HD photos, audio & quran.json)
$SrcWeb = Join-Path $Root "src"
Get-ChildItem -Path $SrcWeb -Recurse -File | ForEach-Object {
    if ($_.FullName -like "*\assets\backgrounds\videos\*.mp4") {
        return
    }
    $rel = $_.FullName.Substring($SrcWeb.Length).TrimStart('\')
    $dest = Join-Path $AssetsWww $rel
    $destParent = Split-Path -Parent $dest
    if (-not (Test-Path $destParent)) {
        New-Item -ItemType Directory -Path $destParent -Force | Out-Null
    }
    Copy-Item $_.FullName $dest -Force
}

# 3) Compile resources & link APK with aapt2
$CompiledResZip = Join-Path $BuildOut "compiled_res.zip"
& $Aapt2 compile --dir $ResDir -o $CompiledResZip
if ($LASTEXITCODE -ne 0) { throw "aapt2 compile failed" }

$UnalignedApk = Join-Path $BuildOut "unaligned.apk"
$Manifest = Join-Path $AndroidDir "AndroidManifest.xml"
& $Aapt2 link -o $UnalignedApk -I $AndroidJar --manifest $Manifest --java $GenDir $CompiledResZip --auto-add-overlay
if ($LASTEXITCODE -ne 0) { throw "aapt2 link failed" }

# 4) Compile MainActivity + R.java
$JavaFiles = @(Get-ChildItem -Path $GenDir, (Join-Path $AndroidDir "src") -Recurse -Filter "*.java" | ForEach-Object { $_.FullName })
& $Javac --release 11 -classpath $AndroidJar -d $ObjDir @JavaFiles
if ($LASTEXITCODE -ne 0) { throw "javac failed" }

# 5) Dex via d8
$ClassFiles = @(Get-ChildItem -Path $ObjDir -Recurse -Filter "*.class" | ForEach-Object { $_.FullName })
& $D8 --min-api 24 --lib $AndroidJar --output $DexDir @ClassFiles
if ($LASTEXITCODE -ne 0) { throw "d8 failed" }

# 6) Insert classes.dex & assets/www/* with strict POSIX forward-slash ZIP paths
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

# 7) Zipalign & sign APK
$AlignedApk = Join-Path $BuildOut "aligned.apk"
& $Zipalign -p -f 4 $UnalignedApk $AlignedApk
if ($LASTEXITCODE -ne 0) { throw "zipalign failed" }

$KeystorePass = $env:UNS_KEYSTORE_PASS
if ([string]::IsNullOrWhiteSpace($KeystorePass)) {
    throw "Set UNS_KEYSTORE_PASS environment variable before signing the APK."
}

$Keystore = Join-Path $AndroidDir "uns-release.keystore"
if (-not (Test-Path $Keystore)) {
    & $Keytool -genkeypair -v -keystore $Keystore -alias uns -keyalg RSA -keysize 2048 -validity 10000 -storepass $KeystorePass -keypass $KeystorePass -dname "CN=Uns Quran, OU=Uns, O=Uns App, C=EG"
    if ($LASTEXITCODE -ne 0) { throw "keytool failed" }
}

$OutApk = Join-Path $Root "uns-android.apk"
if (Test-Path $OutApk) { Remove-Item $OutApk -Force }
& $Apksigner sign --ks $Keystore --ks-key-alias uns --ks-pass "pass:$KeystorePass" --key-pass "pass:$KeystorePass" --out $OutApk $AlignedApk
if ($LASTEXITCODE -ne 0) { throw "apksigner failed" }

& $Apksigner verify --verbose $OutApk
if ($LASTEXITCODE -ne 0) { throw "apksigner verify failed" }

& $Aapt2 dump badging $OutApk | Select-Object -First 20

# 8) Verify strict POSIX forward-slash ZIP entries and critical web assets
$JarExe = Join-Path $JdkBin "jar.exe"
if (-not (Test-Path $JarExe)) { throw "Missing jar.exe for APK verification: $JarExe" }
$apkEntries = @(& $JarExe tf $OutApk)
if ($LASTEXITCODE -ne 0) { throw "jar tf failed on $OutApk" }
$badEntries = @($apkEntries | Where-Object { $_ -like '*\*' })
if ($badEntries.Count -gt 0) {
    throw ("APK contains Windows backslash entries (first 5): " + (($badEntries | Select-Object -First 5) -join ", "))
}
foreach ($reqEntry in @(
    "assets/www/index.html",
    "assets/www/js/main.js",
    "assets/www/data/quran.json",
    "assets/www/assets/ambient/rain.mp3"
)) {
    if ($apkEntries -notcontains $reqEntry) {
        throw "Required asset missing from APK ZIP entries: $reqEntry"
    }
}

$apkInfo = Get-Item $OutApk
Write-Host ("BUILT APK SUCCESSFULLY: {0} ({1:N2} MB)" -f $apkInfo.FullName, ($apkInfo.Length / 1MB))
