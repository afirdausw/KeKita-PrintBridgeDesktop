# Build rilis PrintBridge: satu exe portable di folder dist\.
# Jalankan dari root proyek:  powershell -ExecutionPolicy Bypass -File .\build.ps1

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

Write-Host "Build rilis (frontend + Rust)..." -ForegroundColor Cyan
npx tauri build --no-bundle
if ($LASTEXITCODE -ne 0) { throw "Build gagal" }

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
