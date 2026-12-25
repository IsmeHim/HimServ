param(
    [string]$SourceRoot = "C:\HimServ",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"

# Ensure Cargo is available in PATH
if (Test-Path "$env:USERPROFILE\.cargo\bin") {
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
}

$projectRoot = Split-Path -Parent $PSScriptRoot
Set-Location $projectRoot

# Read version from package.json
$pkg = Get-Content (Join-Path $projectRoot "package.json") -Raw | ConvertFrom-Json
$version = $pkg.version

Write-Host "=== HimServ Portable Packager (v$version) ===" -ForegroundColor Cyan

# 1. Build Release binary
if (-not $SkipBuild) {
    Write-Host "[1/4] Building HimServ release binary (npm run tauri build)..." -ForegroundColor Yellow
    npm run tauri build
    if ($LASTEXITCODE -ne 0) {
        throw "Build failed with exit code $LASTEXITCODE"
    }
} else {
    Write-Host "[1/4] Skipping build (-SkipBuild)" -ForegroundColor DarkGray
}

$exePath = Join-Path $projectRoot "src-tauri\target\release\himserv.exe"
if (-not (Test-Path $exePath)) {
    throw "ไม่พบไฟล์ $exePath — กรุณารันแบบไม่ใส่ -SkipBuild เพื่อสร้างไฟล์ Release ก่อน"
}

if (-not (Test-Path (Join-Path $SourceRoot "bin"))) {
    throw "ไม่พบโฟลเดอร์ $SourceRoot\bin — กรุณาวางไฟล์ Apache, PHP, MySQL, Mailpit ใน $SourceRoot ก่อน"
}

# 2. Prepare clean staging directory
$releaseRoot = Join-Path $projectRoot "dist-release"
$stageDir = Join-Path $releaseRoot "HimServ"
$zipPath = Join-Path $releaseRoot "HimServ-v$version-Portable-Win64.zip"

Write-Host "[2/4] Preparing clean portable folder in $stageDir..." -ForegroundColor Yellow
if (Test-Path $stageDir) { Remove-Item $stageDir -Recurse -Force }
if (Test-Path $zipPath) { Remove-Item $zipPath -Force }

New-Item -ItemType Directory -Force -Path $stageDir | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $stageDir "data\mysql") | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $stageDir "www") | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $stageDir "logs") | Out-Null

# Copy release executable, README, and default Localhost Dashboard
Copy-Item -Path $exePath -Destination (Join-Path $stageDir "himserv.exe") -Force
Copy-Item -Path (Join-Path $projectRoot "README.md") -Destination (Join-Path $stageDir "README.md") -Force
Copy-Item -Path (Join-Path $projectRoot "src-tauri\src\templates\welcome_index.php") -Destination (Join-Path $stageDir "www\index.php") -Force

# 3. Copy runtime binaries (bin/ and etc/apps/phpMyAdmin) without personal data or logs
Write-Host "[3/4] Copying runtime binaries from $SourceRoot..." -ForegroundColor Yellow
Copy-Item -Path (Join-Path $SourceRoot "bin") -Destination (Join-Path $stageDir "bin") -Recurse -Force

$pmaSrc = Join-Path $SourceRoot "etc\apps\phpMyAdmin"
if (Test-Path $pmaSrc) {
    New-Item -ItemType Directory -Force -Path (Join-Path $stageDir "etc\apps") | Out-Null
    Copy-Item -Path $pmaSrc -Destination (Join-Path $stageDir "etc\apps\phpMyAdmin") -Recurse -Force
    $pmaTmp = Join-Path $stageDir "etc\apps\phpMyAdmin\tmp"
    if (Test-Path $pmaTmp) {
        Get-ChildItem -Path $pmaTmp -Force | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
    }
}

# Clean any auto-generated configs/logs inside staged bin/ so end-users generate fresh portable paths
Remove-Item -Path (Join-Path $stageDir "bin\mysql\my.ini") -Force -ErrorAction SilentlyContinue

# 4. Compress into distributable ZIP using fast .NET ZipFile
Write-Host "[4/4] Creating $zipPath..." -ForegroundColor Yellow
Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory(
    $stageDir,
    $zipPath,
    [System.IO.Compression.CompressionLevel]::Optimal,
    $true
)

# Copy standalone updater executable alongside the ZIP for existing users
$standaloneExe = Join-Path $releaseRoot "himserv.exe"
Copy-Item -Path $exePath -Destination $standaloneExe -Force

$sizeMB = [math]::Round((Get-Item $zipPath).Length / 1MB, 1)
$exeSizeMB = [math]::Round((Get-Item $standaloneExe).Length / 1MB, 2)
Write-Host ""
Write-Host "สำเร็จ! สร้างไฟล์พร้อมอัปโหลดขึ้น GitHub Releases เรียบร้อยแล้ว:" -ForegroundColor Green
Write-Host "  1. ตัวเต็มสำหรับผู้ใช้ใหม่ : $zipPath ($sizeMB MB)" -ForegroundColor White
Write-Host "  2. ตัวอัปเดตสำหรับผู้ใช้เดิม: $standaloneExe ($exeSizeMB MB)" -ForegroundColor Cyan
