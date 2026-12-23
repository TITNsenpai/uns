param(
    [switch]$DebugSign,
    [string]$OutputDir = ""
)

$ErrorActionPreference = "Stop"
$Script = Join-Path $PSScriptRoot "build_apk.ps1"

foreach ($t in @("mobile", "tablet", "tv")) {
    Write-Host "=== Building separate Android APK: $t ==="
    if ($DebugSign) {
        & $Script -Target $t -DebugSign -OutputDir $OutputDir
    } else {
        & $Script -Target $t -OutputDir $OutputDir
    }
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
Write-Host "ALL 3 SEPARATE ANDROID APKS BUILT & VERIFIED!"
