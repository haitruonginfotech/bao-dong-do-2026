<#
.SYNOPSIS
    Build Báo Động Đỏ 2026 trên Windows: engine VERA20K + trình khởi chạy.

.DESCRIPTION
    1. Lấy mã nguồn VERA20K đúng commit ghi trong engine\ENGINE.toml
       (ưu tiên bản sao cục bộ ..\vera20k, không có thì clone từ GitHub)
       vào engine\vera20k (thư mục này bị .gitignore).
    2. cargo build engine  -> data\engine\vera20k.exe
    3. cargo build launcher -> BaoDongDo2026.exe (thư mục gốc)
    4. (tuỳ chọn) -NhapDuLieu <thư mục game gốc>: chép file *.mix ... vào data\game

    Yêu cầu: Rust (rustup) >= 1.97, Git, Visual Studio Build Tools (C++).

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File scripts\build.ps1
.EXAMPLE
    powershell -ExecutionPolicy Bypass -File scripts\build.ps1 -NhapDuLieu "D:\games\Ra2\ra2-yuris-revenge[taira2.org]"
#>
param(
    [string]$NhapDuLieu = "",
    [switch]$BoQuaEngine,
    [switch]$BoQuaLauncher,
    # fast = tối ưu như bản phát hành chính thức của VERA20K nhưng không LTO (build nhanh hơn).
    [ValidateSet("fast", "release")]
    [string]$CargoProfile = "fast"
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

function Doc-Engine-Toml([string]$Key) {
    $line = Get-Content "$Root\engine\ENGINE.toml" | Where-Object { $_ -match "^\s*$Key\s*=" } | Select-Object -First 1
    if (-not $line) { throw "engine\ENGINE.toml thiếu khoá '$Key'" }
    return ($line -replace '^[^=]*=\s*"?([^"#]*)"?.*$', '$1').Trim()
}

$Repo   = Doc-Engine-Toml "repo"
$Commit = Doc-Engine-Toml "commit"
$Local  = Join-Path $Root (Doc-Engine-Toml "local")
$Src    = Join-Path $Root "engine\vera20k"

if (-not $BoQuaEngine) {
    Write-Host "==> Engine VERA20K @ $Commit" -ForegroundColor Cyan
    if (-not (Test-Path "$Src\.git")) {
        if (Test-Path "$Local\.git") {
            Write-Host "    clone từ bản cục bộ: $Local"
            git clone --no-checkout "$Local" "$Src"
            git -C "$Src" remote set-url origin $Repo
        } else {
            Write-Host "    clone từ $Repo"
            git clone --filter=blob:none --no-checkout $Repo "$Src"
        }
    }
    cmd /c "git -C `"$Src`" cat-file -e $Commit^^{commit} 2>nul"
    if ($LASTEXITCODE -ne 0) { git -C "$Src" fetch origin }
    git -C "$Src" checkout --force $Commit
    if ($LASTEXITCODE -ne 0) { throw "Không checkout được commit $Commit" }

    $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = "-C target-feature=+crt-static"
    Remove-Item Env:VERA20K_COMMIT -ErrorAction SilentlyContinue   # tắt updater tự cập nhật sang VERA20K chính thức
    Push-Location $Src
    try {
        cargo build --profile $CargoProfile -p vera20k --no-default-features --bin vera20k --target-dir "$Root\target\engine"
        if ($LASTEXITCODE -ne 0) { throw "Build engine thất bại" }
    } finally { Pop-Location }
    New-Item -ItemType Directory -Force "$Root\data\engine" | Out-Null
    Copy-Item "$Root\target\engine\$CargoProfile\vera20k.exe" "$Root\data\engine\vera20k.exe" -Force
    Write-Host "    -> data\engine\vera20k.exe" -ForegroundColor Green
}

if (-not $BoQuaLauncher) {
    Write-Host "==> Trình khởi chạy BaoDongDo2026.exe" -ForegroundColor Cyan
    cargo build --release -p bao-dong-do-2026
    if ($LASTEXITCODE -ne 0) { throw "Build launcher thất bại" }
    Copy-Item "$Root\target\release\BaoDongDo2026.exe" "$Root\BaoDongDo2026.exe" -Force
    Write-Host "    -> BaoDongDo2026.exe" -ForegroundColor Green
}

if ($NhapDuLieu) {
    Write-Host "==> Nhập dữ liệu game gốc từ $NhapDuLieu" -ForegroundColor Cyan
    & "$Root\BaoDongDo2026.exe" --nhap-du-lieu "$NhapDuLieu" | Out-Null
}

Write-Host "`nXong. Chạy game: BaoDongDo2026.exe" -ForegroundColor Green
