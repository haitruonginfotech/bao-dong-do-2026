#!/usr/bin/env bash
# Build Báo Động Đỏ 2026 cho Windows từ Linux (cross-compile, x86_64-pc-windows-gnu).
# Cần: rustup target add x86_64-pc-windows-gnu ; apt install mingw-w64
#   scripts/build-engine.sh                 # engine + launcher
#   SKIP_ENGINE=1 scripts/build-engine.sh   # chỉ launcher
# Máy ít RAM (<= 8 GB): JOBS=1 scripts/build-engine.sh
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TARGET=x86_64-pc-windows-gnu
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc
export CXX_x86_64_pc_windows_gnu=x86_64-w64-mingw32-g++
export AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-C target-feature=+crt-static"
unset HAITRUONG_COMMIT   # chưa có máy chủ cập nhật riêng

if [ -z "${SKIP_ENGINE:-}" ]; then
  echo "==> Engine Hai Truong IT"
  (cd "$ROOT/engine" && cargo build --profile fast -p haitruongit --no-default-features --bin haitruongit \
      --target "$TARGET" --target-dir "$ROOT/target/engine" ${JOBS:+-j "$JOBS"})
  mkdir -p "$ROOT/data/engine"
  cp "$ROOT/target/engine/$TARGET/fast/haitruongit.exe" "$ROOT/data/engine/haitruongit.exe"
fi

echo "==> Trình khởi chạy"
(cd "$ROOT" && cargo build --release -p bao-dong-do-2026 --target "$TARGET")
cp "$ROOT/target/$TARGET/release/Game.exe" "$ROOT/Game.exe"
echo "Xong."
