# Build rilis PrintBridge: Windows (installer + portable) dan Android (APK), plus latest.json untuk pembaruan otomatis.
#
#   powershell -ExecutionPolicy Bypass -File .\build.ps1 -Notes "Perbaikan…"   # rilis lengkap
#   powershell -ExecutionPolicy Bypass -File .\build.ps1 -SkipAndroid           # tanpa APK
#   powershell -ExecutionPolicy Bypass -File .\build.ps1 -PortableOnly          # cepat: hanya exe portable
#
# Hasil:
#   dist\PrintBridge.exe                 exe portable (untuk dipakai/dicoba langsung)
#   dist\release-v<versi>\               SEMUA file yang diunggah ke GitHub Release v<versi>:
#       PrintBridge_<versi>_x64-setup.exe    installer Windows
#       PrintBridge-<versi>.apk              APK Android
#       PrintBridge-<versi>-portable.exe     exe portable
#       latest.json                          info versi untuk pembaruan otomatis (Windows + Android)
#
# Pembaruan otomatis butuh kunci tanda tangan (lihat docs/release.md):
#   kunci rahasia : %USERPROFILE%\.tauri\printbridge-updater.key  (atau env PRINTBRIDGE_UPDATER_KEY)
#   kunci publik  : sama dengan "plugins.updater.pubkey" di src-tauri\tauri.conf.json
# APK juga ditandatangani keystore Android (src-tauri\gen\android\keystore.properties) supaya bisa
# memperbarui aplikasi yang sudah terpasang.

param(
    [string]$Notes = "",
    [switch]$PortableOnly,
    [switch]$SkipAndroid
)

$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
Set-Location $root

# Rust kadang belum ada di PATH sesi ini (baru dipasang).
$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if ((Test-Path $cargoBin) -and ($env:Path -notlike "*$cargoBin*")) { $env:Path += ";$cargoBin" }

# Lokasi hasil build Rust: ikuti CARGO_TARGET_DIR kalau di-set, selain itu src-tauri\target.
$targetDir = $env:CARGO_TARGET_DIR
if (-not $targetDir) { $targetDir = [Environment]::GetEnvironmentVariable("CARGO_TARGET_DIR", "User") }
if (-not $targetDir) { $targetDir = Join-Path $root "src-tauri\target" }
$env:CARGO_TARGET_DIR = $targetDir

if (-not (Test-Path "node_modules")) {
    Write-Host "Memasang dependensi npm..." -ForegroundColor Cyan
    npm install
    if ($LASTEXITCODE -ne 0) { throw "npm install gagal" }
}

$conf = Get-Content (Join-Path $root "src-tauri\tauri.conf.json") -Raw | ConvertFrom-Json
$version = $conf.version
$pubkey = "$($conf.plugins.updater.pubkey)".Trim()
$endpoint = $conf.plugins.updater.endpoints[0]
# https://github.com/<pemilik>/<repo>/releases/latest/download/latest.json → .../releases/download/v<versi>/<file>
function Get-AssetUrl($file) { $endpoint -replace "releases/latest/download/latest\.json$", "releases/download/v$version/$file" }

# File JSON sementara untuk menimpa sebagian tauri.conf.json (--config).
function Write-ConfigOverride($object) {
    $path = Join-Path $env:TEMP "printbridge-build-override.json"
    [IO.File]::WriteAllText($path, ($object | ConvertTo-Json -Depth 5 -Compress), (New-Object Text.UTF8Encoding $false))
    return $path
}

# True kalau folder JDK berisi Java versi minimal $min (dibaca dari file "release" milik JDK).
function Test-JavaAtLeast($jdk, [int]$min) {
    if (-not $jdk) { return $false }
    $release = Join-Path $jdk "release"
    if (-not (Test-Path $release)) { return $false }
    $line = Select-String -Path $release -Pattern '^JAVA_VERSION="(\d+)' | Select-Object -First 1
    return [bool]($line -and [int]$line.Matches[0].Groups[1].Value -ge $min)
}

# Lingkungan build Android (lokasi bawaan bisa ditimpa lewat env).
function Initialize-AndroidEnv {
    if (-not $env:ANDROID_HOME) { $env:ANDROID_HOME = "D:\SDK" }
    if (-not $env:NDK_HOME) {
        $ndk = Get-ChildItem (Join-Path $env:ANDROID_HOME "ndk") -Directory -ErrorAction SilentlyContinue | Sort-Object Name | Select-Object -Last 1
        if ($ndk) { $env:NDK_HOME = $ndk.FullName }
    }
    # Gradle butuh Java 17+. JAVA_HOME sistem bisa masih JDK lama (mis. 15 dari proyek Java), jadi kalau versinya
    # kurang, pakai JDK bawaan Android Studio khusus untuk proses build ini (JAVA_HOME sistem tidak diubah).
    $studioJdk = "C:\Program Files\Android\Android Studio\jbr"
    if (-not (Test-JavaAtLeast $env:JAVA_HOME 17) -and (Test-JavaAtLeast $studioJdk 17)) {
        if ($env:JAVA_HOME) { Write-Host "JAVA_HOME ($env:JAVA_HOME) di bawah Java 17; build Android memakai $studioJdk" -ForegroundColor Yellow }
        $env:JAVA_HOME = $studioJdk
    }
    $missing = @()
    if (-not (Test-Path $env:ANDROID_HOME)) { $missing += "Android SDK ($env:ANDROID_HOME)" }
    if (-not $env:NDK_HOME -or -not (Test-Path $env:NDK_HOME)) { $missing += "Android NDK" }
    if (-not (Test-JavaAtLeast $env:JAVA_HOME 17)) { $missing += "JDK 17+ (JAVA_HOME: $env:JAVA_HOME)" }
    if (-not (Test-Path (Join-Path $root "src-tauri\gen\android\keystore.properties"))) { $missing += "keystore.properties (tanda tangan rilis APK)" }
    return $missing
}

$signed = $false
$buildArgs = @("tauri", "build")

try {
    if ($PortableOnly) {
        $buildArgs += "--no-bundle"
    } else {
        $buildArgs += @("--bundles", "nsis")
        $keyPath = $env:PRINTBRIDGE_UPDATER_KEY
        if (-not $keyPath) { $keyPath = Join-Path $env:USERPROFILE ".tauri\printbridge-updater.key" }

        if ((Test-Path $keyPath) -and $pubkey) {
            $keyPub = (Get-Content "$keyPath.pub" -Raw -ErrorAction SilentlyContinue)
            if ($keyPub -and $keyPub.Trim() -ne $pubkey) {
                throw "Kunci publik di tauri.conf.json tidak cocok dengan $keyPath.pub. Jangan rilis dengan kunci yang salah: aplikasi terpasang akan menolak pembaruan."
            }
            $env:TAURI_SIGNING_PRIVATE_KEY = (Get-Content $keyPath -Raw).Trim()
            if ($null -eq $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD) {
                $secure = Read-Host "Password kunci updater (Enter kalau tanpa password)" -AsSecureString
                $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = [Runtime.InteropServices.Marshal]::PtrToStringAuto(
                    [Runtime.InteropServices.Marshal]::SecureStringToBSTR($secure))
            }
            $signed = $true
        } else {
            if (-not $pubkey) { Write-Warning "pubkey updater di tauri.conf.json masih kosong." }
            if (-not (Test-Path $keyPath)) { Write-Warning "Kunci updater tidak ditemukan: $keyPath" }
            Write-Warning "Dibuat TANPA tanda tangan: tidak ada latest.json, tidak bisa dipakai untuk pembaruan otomatis."
            $buildArgs += @("--config", (Write-ConfigOverride @{ bundle = @{ createUpdaterArtifacts = $false } }))
        }
    }

    # ---------------- Windows ----------------
    Write-Host "Build Windows v$version (frontend + Rust)..." -ForegroundColor Cyan
    npx @buildArgs
    if ($LASTEXITCODE -ne 0) { throw "Build Windows gagal" }

    $exe = Join-Path $targetDir "release\printbridge.exe"
    $dist = Join-Path $root "dist"
    New-Item -ItemType Directory -Force -Path (Join-Path $dist "config") | Out-Null
    Copy-Item $exe (Join-Path $dist "PrintBridge.exe") -Force

    # Logo contoh hanya disalin kalau dist belum punya logo (logo milik pengguna tidak ditimpa).
    $logo = Join-Path $root "config\logo.png"
    $distLogo = Join-Path $dist "config\logo.png"
    if ((Test-Path $logo) -and -not (Test-Path $distLogo)) { Copy-Item $logo $distLogo }

    $sizeMb = (Get-Item (Join-Path $dist "PrintBridge.exe")).Length / 1MB
    Write-Host ("Selesai: dist\PrintBridge.exe ({0:N1} MB)" -f $sizeMb) -ForegroundColor Green
    if ($PortableOnly) { return }

    $setupName = "PrintBridge_${version}_x64-setup.exe"
    $setup = Join-Path $targetDir "release\bundle\nsis\$setupName"
    if (-not (Test-Path $setup)) { throw "Installer tidak ditemukan: $setup" }

    # Folder rilis selalu dibuat ulang: hanya berisi file yang memang diunggah.
    $release = Join-Path $dist "release-v$version"
    if (Test-Path $release) { Remove-Item $release -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $release | Out-Null
    Copy-Item $setup (Join-Path $release $setupName) -Force
    Copy-Item $exe (Join-Path $release "PrintBridge-$version-portable.exe") -Force

    $platforms = [ordered]@{}
    if ($signed) {
        $winAsset = @{ signature = (Get-Content "$setup.sig" -Raw).Trim(); url = (Get-AssetUrl $setupName) }
        $platforms["windows-x86_64-nsis"] = $winAsset
        $platforms["windows-x86_64"] = $winAsset
    }

    # ---------------- Android ----------------
    $apkName = "PrintBridge-$version.apk"
    if ($SkipAndroid) {
        Write-Warning "Android dilewati (-SkipAndroid): perangkat Android tidak akan menerima pembaruan dari rilis ini."
    } else {
        $missing = Initialize-AndroidEnv
        if ($missing.Count -gt 0) {
            Write-Warning ("Android dilewati, belum ada: " + ($missing -join ", "))
        } else {
            Write-Host "Build Android v$version (APK arm64 + armv7)..." -ForegroundColor Cyan
            npx tauri android build --apk --target aarch64 --target armv7
            if ($LASTEXITCODE -ne 0) { throw "Build Android gagal" }
            $apk = Join-Path $root "src-tauri\gen\android\app\build\outputs\apk\universal\release\app-universal-release.apk"
            if (-not (Test-Path $apk)) { throw "APK tidak ditemukan: $apk" }
            Copy-Item $apk (Join-Path $release $apkName) -Force

            if ($signed) {
                npx tauri signer sign (Join-Path $release $apkName)
                if ($LASTEXITCODE -ne 0) { throw "Gagal menandatangani APK untuk pembaruan" }
                $apkSig = Join-Path $release "$apkName.sig"
                $platforms["android"] = @{ signature = (Get-Content $apkSig -Raw).Trim(); url = (Get-AssetUrl $apkName) }
                Remove-Item $apkSig  # isinya sudah masuk latest.json
            }
            $apkMb = (Get-Item (Join-Path $release $apkName)).Length / 1MB
            Write-Host ("APK: dist\release-v$version\$apkName ({0:N1} MB)" -f $apkMb) -ForegroundColor Green
        }
    }

    # ---------------- latest.json ----------------
    if ($signed) {
        $manifest = [ordered]@{
            version   = $version
            notes     = $Notes
            pub_date  = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
            platforms = $platforms
        }
        # UTF-8 tanpa BOM: BOM membuat updater gagal membaca JSON.
        [IO.File]::WriteAllText((Join-Path $release "latest.json"), ($manifest | ConvertTo-Json -Depth 5), (New-Object Text.UTF8Encoding $false))
    }

    $setupMb = (Get-Item (Join-Path $release $setupName)).Length / 1MB
    Write-Host ("Installer: dist\release-v$version\$setupName ({0:N1} MB)" -f $setupMb) -ForegroundColor Green
    if ($signed) {
        Write-Host ("latest.json siap untuk: " + (($platforms.Keys | Where-Object { $_ -ne "windows-x86_64" }) -join ", ")) -ForegroundColor Green
        Write-Host "Unggah SEMUA isi dist\release-v$version\ ke GitHub Release dengan tag v$version (target branch tauri-v2)." -ForegroundColor Green
    } else {
        Write-Host "Belum ditandatangani: jangan dipakai untuk rilis pembaruan otomatis." -ForegroundColor Yellow
    }
} finally {
    Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY, Env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD -ErrorAction SilentlyContinue
}
