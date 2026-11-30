#!/usr/bin/env bash
# Build Báo Động Đỏ 2026 cho Windows từ Linux (cross-compile, target x86_64-pc-windows-gnu).
# Cần: rustup target add x86_64-pc-windows-gnu ; apt install mingw-w64 git
#
#   scripts/build-engine.sh            # engine + launcher
#   SKIP_ENGINE=1 scripts/build-engine.sh   # chỉ launcher
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TARGET=x86_64-pc-windows-gnu
val() { grep -E "^\s*$1\s*=" "$ROOT/engine/ENGINE.toml" | head -1 | sed -E 's/^[^=]*=\s*"?([^"#]*)"?.*$/\1/' | xargs; }
REPO="$(val repo)"; COMMIT="$(val commit)"; LOCAL="$ROOT/$(val local)"; SRC="$ROOT/engine/vera20k"

export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc
export CXX_x86_64_pc_windows_gnu=x86_64-w64-mingw32-g++
export AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-C target-feature=+crt-static"
unset VERA20K_COMMIT   # tắt updater tự cập nhật sang VERA20K chính thức

if [ -z "${SKIP_ENGINE:-}" ]; then
  echo "==> Engine VERA20K @ $COMMIT"
  if [ ! -d "$SRC/.git" ]; then
    if [ -d "$LOCAL/.git" ]; then git clone --no-checkout "$LOCAL" "$SRC"; git -C "$SRC" remote set-url origin "$REPO"
    else git clone --filter=blob:none --no-checkout "$REPO" "$SRC"; fi
  fi
  git -C "$SRC" cat-file -e "$COMMIT^{commit}" 2>/dev/null || git -C "$SRC" fetch origin
  git -C "$SRC" checkout --force "$COMMIT"
  (cd "$SRC" && cargo build --profile fast -p vera20k --no-default-features --bin vera20k \
      --target "$TARGET" --target-dir "$ROOT/target/engine")
  mkdir -p "$ROOT/data/engine"
  cp "$ROOT/target/engine/$TARGET/fast/vera20k.exe" "$ROOT/data/engine/vera20k.exe"
fi

echo "==> Trình khởi chạy"
(cd "$ROOT" && cargo build --release -p bao-dong-do-2026 --target "$TARGET")
cp "$ROOT/target/$TARGET/release/BaoDongDo2026.exe" "$ROOT/BaoDongDo2026.exe"
echo "Xong."
