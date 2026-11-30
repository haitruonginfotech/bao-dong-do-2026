#!/usr/bin/env python3
"""Tạo mã nguồn engine Hai Truong IT từ mã nguồn VERA20K (một lần, tái lập được).

    python3 scripts/migrate-from-vera20k.py <thư-mục-VERA20K-sạch> <thư-mục-đích>

Thư mục nguồn phải là bản `git archive` sạch của VERA20K đúng commit ghi trong
engine/UPSTREAM.md. Script:

1. Chép mọi file sang thư mục đích, đổi tên file/thư mục có chữ "vera".
2. Đổi tên trong nội dung file văn bản theo ranh giới từ (không đụng "several",
   "average", "coverage"...):
       VERA20K_xxx -> HAITRUONG_xxx      (biến môi trường, hằng số)
       vera20k     -> haitruongit        (crate, exe, file ngôn ngữ)
       Vera20k     -> HaiTruongIT
       VERA20K / VERA20k (đứng riêng) -> HAI TRUONG IT / Hai Truong IT
       VERA / Vera / vera -> HAITRUONG / Haitruong / haitruong
3. Giữ NGUYÊN: LICENSE-GPL, LICENSES/, LEGAL.md (thông báo bản quyền bắt buộc)
   và file nhị phân. Địa chỉ của dự án gốc đổi sang của Hai Truong IT:
   *.vera20k.org -> *.haitruongit.com, github.com/YuriPlanet/vera20k -> repo này.
4. Trong file giao diện (src/i18n/*.ini): chữ hiển thị thành "Hai Truong IT";
   dòng bản quyền giữ ghi công VERA20K theo GPL.
5. Đặt phiên bản 0.1.0, đường dẫn mã nguồn trỏ về repo Báo Động Đỏ 2026,
   và chép biểu tượng Hai Truong IT (assets/icon.png, assets/icon.ico) thay logo VERA20K.

In ra danh sách các thay thế để kiểm tra.
"""

from __future__ import annotations

import collections
import re
import shutil
import sys
from pathlib import Path

KEEP_VERBATIM_FILES = {"LICENSE-GPL", "LEGAL.md"}
KEEP_VERBATIM_DIRS = {"LICENSES"}
BINARY_EXT = {
    ".png", ".ttf", ".otf", ".bin", ".mix", ".csf", ".webp", ".ico", ".sig", ".pub",
    ".jpg", ".jpeg", ".gif", ".wasm", ".zip", ".gz", ".icns", ".aud", ".wav", ".shp", ".pal",
}

# Chuỗi được bảo vệ (URL/tên miền của dự án gốc) — đổi ở bước "máy chủ riêng".
PROTECT = [
    re.compile(r"[A-Za-z0-9.-]*vera20k\.(?:org|com|net)[^\s\"'`)<>\]\\,;]*"),
    re.compile(r"(?:https?://)?(?:github\.com|gitee\.com)/[A-Za-z0-9_.-]+/vera20k[A-Za-z0-9_./#-]*"),
    re.compile(r"YuriPlanet/vera20k[A-Za-z0-9_./#-]*"),
    re.compile(r"paypal\.me/vera20k"),
]

TOKEN = re.compile(r"[A-Za-z0-9_]+")
VARIANTS = ("vera", "Vera", "VERA")
stats: collections.Counter[tuple[str, str]] = collections.Counter()


def at_boundary(tok: str, i: int, variant: str, prev_char: str) -> bool:
    if i == 0:
        return True
    before = tok[i - 1]
    # "\nVERA20K" trong chuỗi Rust: chữ n/t/r/0 là ký tự thoát.
    if i == 1 and prev_char == "\\" and tok[0] in "ntr0":
        return True
    if before == "_" or before.isdigit():
        return True
    if i == 3 and tok[:3] == "lib" and tok[i:i + 7] == "vera20k":
        return True  # libvera20k_android.so
    if variant in ("Vera", "VERA") and before.islower():
        return True  # camelCase: AresVeraX, LauncherVera
    return False


def rename_token(tok: str, prev_char: str) -> str:
    out = []
    i = 0
    changed = False
    while i < len(tok):
        piece = tok[i:i + 4]
        if piece in VARIANTS and at_boundary(tok, i, piece, prev_char):
            seven = tok[i:i + 7]
            escaped = i == 1 and prev_char == "\\" and tok[0] in "ntr0"
            whole = len(tok) == i + 7 and (i == 0 or escaped)
            if seven == "vera20k":
                rep, n = "haitruongit", 7
            elif seven in ("Vera20k", "Vera20K"):
                rep, n = "HaiTruongIT", 7
            elif seven == "VERA20K":
                if tok[i + 7:i + 8] == "_":
                    rep, n = "HAITRUONG", 7
                elif whole:
                    rep, n = "HAI TRUONG IT", 7
                else:
                    rep, n = "HAITRUONGIT", 7
            elif seven == "VERA20k":
                rep, n = ("Hai Truong IT" if whole else "HaiTruongIT"), 7
            else:
                rep, n = {"vera": "haitruong", "Vera": "Haitruong", "VERA": "HAITRUONG"}[piece], 4
            out.append(rep)
            i += n
            changed = True
        else:
            out.append(tok[i])
            i += 1
    new = "".join(out)
    if changed:
        stats[(tok, new)] += 1
    return new


OUR_REPO = "haitruonginfotech/bao-dong-do-2026"
DOMAINS = [  # (tên miền gốc, tên miền Hai Truong IT) — cụ thể trước, chung sau
    ("downloads.vera20k.org", "downloads.haitruongit.com"),
    ("lobby.vera20k.org", "lobby.haitruongit.com"),
    ("wss.vera20k.com", "wss.haitruongit.com"),
    ("vera20k.org", "haitruongit.com"),
    ("vera20k.com", "haitruongit.com"),
    ("vera20k.net", "haitruongit.com"),
]


def map_link(link: str) -> str:
    """Địa chỉ của dự án gốc -> địa chỉ của Hai Truong IT."""
    m = re.search(r"YuriPlanet/vera20k", link)
    if m:
        rest = link[m.end():]
        if rest.startswith(("/pull/", "#")):
            return link  # trích dẫn lịch sử PR của dự án gốc: giữ đúng địa chỉ
        # .../blob/main/<đường dẫn> -> repo này, mã engine nằm trong engine/
        rest = re.sub(r"^/(blob|tree|commits)/main/", lambda g: f"/{g.group(1)}/main/engine/", rest)
        return link[:m.start()] + OUR_REPO + rename_text(rest)
    for old, new in DOMAINS:
        if old in link:
            return link.replace(old, new, 1)
    return link


def rename_text(text: str) -> str:
    saved: list[str] = []

    def stash(m: re.Match[str]) -> str:
        saved.append(map_link(m.group(0)))
        return f"\x00{len(saved) - 1}\x00"

    for pattern in PROTECT:
        text = pattern.sub(stash, text)
    text = TOKEN.sub(lambda m: rename_token(m.group(0), text[m.start() - 1] if m.start() else ""), text)
    return re.sub(r"\x00(\d+)\x00", lambda m: saved[int(m.group(1))], text)


DISPLAY = re.compile(r"(?:(?<=\\n)|(?<![\[\w.]))(HAITRUONG|Haitruong|haitruongit)(?![\w\]:]|\.[A-Za-z])")


def polish_i18n_value(value: str) -> str:
    # Chữ hiển thị: "restart HAITRUONG" -> "restart Hai Truong IT"; giữ HAITRUONG.INI, [HAITRUONG].
    return DISPLAY.sub("Hai Truong IT", value).replace("HAI TRUONG IT", "Hai Truong IT")


LEGAL_EN = "Hai Truong IT, based on VERA20K © 2026 VERA20K contributors"
LEGAL_VI = "Hai Truong IT, dựa trên VERA20K © 2026 những người đóng góp cho VERA20K"


def fix_i18n(path: Path, original: str) -> None:
    orig_legal = {}
    for line in original.split("\n"):
        if line.startswith("VERA:LegalCopyright="):
            orig_legal["v"] = line.split("=", 1)[1]
    lines = path.read_text(encoding="utf-8").split("\n")
    out = []
    lang = path.name.split(".")[1]
    for line in lines:
        if line.startswith(";") or "=" not in line:
            out.append(line)
            continue
        key, value = line.split("=", 1)
        if key == "HAITRUONG:LegalCopyright":
            if lang == "en":
                value = LEGAL_EN
            elif lang == "vi":
                value = LEGAL_VI
            else:
                value = "Hai Truong IT - " + orig_legal.get("v", "VERA20K © 2026 VERA20K contributors")
        else:
            value = polish_i18n_value(value)
        out.append(f"{key}={value}")
    path.write_text("\n".join(out), encoding="utf-8")


def is_binary(path: Path, data: bytes) -> bool:
    return path.suffix.lower() in BINARY_EXT or b"\x00" in data[:8192]


def rename_path(rel: Path) -> Path:
    return Path(*[rename_text(part) for part in rel.parts])


def sub_once(path: Path, old: str, new: str) -> None:
    text = path.read_text(encoding="utf-8")
    if old not in text:
        raise SystemExit(f"Không tìm thấy trong {path}: {old!r}")
    path.write_text(text.replace(old, new, 1), encoding="utf-8")


def main() -> None:
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    src, dst = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    if dst.exists() and any(dst.iterdir()):
        raise SystemExit(f"Thư mục đích phải trống: {dst}")
    i18n_originals: dict[Path, str] = {}
    files = sorted(p for p in src.rglob("*") if p.is_file())
    for path in files:
        rel = path.relative_to(src)
        verbatim = rel.parts[0] in KEEP_VERBATIM_DIRS or str(rel) in KEEP_VERBATIM_FILES
        target = dst / (rel if verbatim else rename_path(rel))
        target.parent.mkdir(parents=True, exist_ok=True)
        data = path.read_bytes()
        try:
            text = None if verbatim or is_binary(path, data) else data.decode("utf-8")
        except UnicodeDecodeError:
            text = None  # không phải UTF-8 (ví dụ bản đồ đóng gói) -> giữ nguyên byte
        if text is None:
            if not verbatim and not is_binary(path, data):
                # Bản đồ không phải UTF-8: chỉ đổi tên khoá INI đầu dòng (VeraIce=...),
                # không đụng dữ liệu nén base64.
                data = re.sub(
                    rb"(?m)^(vera|Vera|VERA)(\w*=)",
                    lambda m: {b"vera": b"haitruong", b"Vera": b"Haitruong", b"VERA": b"HAITRUONG"}[m.group(1)] + m.group(2),
                    data)
            target.write_bytes(data)
            continue
        target.write_text(rename_text(text), encoding="utf-8", newline="")
        if rel.parts[:2] == ("src", "i18n") and rel.suffix == ".ini":
            i18n_originals[target] = text
    for target, original in i18n_originals.items():
        fix_i18n(target, original)

    # Phiên bản riêng của Hai Truong IT.
    for manifest in (dst / "Cargo.toml", dst / "src" / "Cargo.toml"):
        sub_once(manifest, 'version = "0.4.4"', 'version = "0.1.0"')
    # Đường dẫn mã nguồn hiện ở màn hình khởi động (GPL): repo Báo Động Đỏ 2026.
    build_rs = dst / "build.rs"
    text = build_rs.read_text(encoding="utf-8")
    text = re.sub(
        r'let source = if commit\.is_empty\(\) \{.*?\n    \};',
        'let source = if commit.is_empty() {\n'
        '        "github.com/haitruonginfotech/bao-dong-do-2026".to_owned()\n'
        '    } else {\n'
        '        format!("github.com/haitruonginfotech/bao-dong-do-2026/tree/{commit}")\n'
        '    };',
        text, count=1, flags=re.S)
    build_rs.write_text(text, encoding="utf-8")
    # Các chỗ có độ dài cố định / tên thư mục: không dùng chuỗi có dấu cách.
    sub_once(dst / "src" / "sim" / "snapshot.rs",
             'const SNAPSHOT_PRODUCT_MAGIC: [u8; 8] = *b"HAI TRUONG IT\\0";',
             'const SNAPSHOT_PRODUCT_MAGIC: [u8; 8] = *b"HTITENG\\0";')
    sub_once(dst / "src" / "render" / "text_engine" / "fnt_font.rs",
             'os2.extend_from_slice(b"HAITRUONG");', 'os2.extend_from_slice(b"HTIT");')
    config_rs = dst / "src" / "util" / "config.rs"
    config_rs.write_text(config_rs.read_text(encoding="utf-8").replace(
        '.join("Hai Truong IT")', '.join("HaiTruongIT")'), encoding="utf-8")
    # Biểu tượng riêng thay logo VERA20K.
    # Biểu tượng riêng (assets/, vẽ bằng scripts/make-icon.py) thay logo VERA20K.
    assets = Path(__file__).resolve().parent.parent / "assets"
    shutil.copyfile(assets / "icon.png", dst / "src" / "app" / "haitruong_icon.png")
    release = dst / ".github" / "release"
    if release.is_dir():
        shutil.copyfile(assets / "icon.png", release / "icon.png")
        for old_ico in release.rglob("*.ico"):
            shutil.copyfile(assets / "icon.ico", old_ico)

    for (old, new), n in sorted(stats.items(), key=lambda kv: (-kv[1], kv[0])):
        print(f"{n:6d}  {old} -> {new}")
    print(f"Tổng: {sum(stats.values())} thay thế, {len(stats)} dạng khác nhau.", file=sys.stderr)


if __name__ == "__main__":
    main()
