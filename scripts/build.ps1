<#
.SYNOPSIS
    Build Báo Động Đỏ 2026 trên Windows: engine Hai Truong IT + trình khởi chạy.

.DESCRIPTION
    1. cargo build engine (thư mục engine\)   -> data\engine\haitruongit.exe
    2. cargo build launcher (thư mục launcher\) -> Game.exe
    3. (tuỳ chọn) -NhapDuLieu <thư mục game gốc>: chép *.mix ... vào data\game

    Yêu cầu: Rust (rustup) >= 1.97, Visual Studio Build Tools (C++).

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File scripts\build.ps1
.EXAMPLE
    powershell -ExecutionPolicy Bypass -File scripts\build.ps1 -NhapDuLieu "D:\games\Ra2\ra2-yuris-revenge[taira2.org]"
#>
param(
    [string]$NhapDuLieu = "",
    [switch]$BoQuaEngine,
    [switch]$BoQuaLauncher,
    # fast = tối ưu như bản phát hành nhưng không LTO (build nhanh hơn); release = có LTO.
    [ValidateSet("fast", "release")]
    [string]$CargoProfile = "fast"
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

if (-not $BoQuaEngine) {
    Write-Host "==> Engine Hai Truong IT" -ForegroundColor Cyan
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = "-C target-feature=+crt-static"
    Remove-Item Env:HAITRUONG_COMMIT -ErrorAction SilentlyContinue   # chưa có máy chủ cập nhật riêng
    Push-Location "$Root\engine"
    try {
        cargo build --profile $CargoProfile -p haitruongit --no-default-features --bin haitruongit --target-dir "$Root\target\engine"
        if ($LASTEXITCODE -ne 0) { throw "Build engine thất bại" }
    } finally { Pop-Location }
    New-Item -ItemType Directory -Force "$Root\data\engine" | Out-Null
    Copy-Item "$Root\target\engine\$CargoProfile\haitruongit.exe" "$Root\data\engine\haitruongit.exe" -Force
    Write-Host "    -> data\engine\haitruongit.exe" -ForegroundColor Green
}

if (-not $BoQuaLauncher) {
    Write-Host "==> Trình khởi chạy Game.exe" -ForegroundColor Cyan
    cargo build --release -p bao-dong-do-2026
    if ($LASTEXITCODE -ne 0) { throw "Build launcher thất bại" }
    Copy-Item "$Root\target\release\Game.exe" "$Root\Game.exe" -Force
    Write-Host "    -> Game.exe" -ForegroundColor Green
}

if ($NhapDuLieu) {
    Write-Host "==> Nhập dữ liệu game gốc từ $NhapDuLieu" -ForegroundColor Cyan
    & "$Root\Game.exe" --nhap-du-lieu "$NhapDuLieu" | Out-Null
}

Write-Host "`nXong. Chạy game: Game.exe" -ForegroundColor Green
