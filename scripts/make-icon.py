#!/usr/bin/env python3
"""Vẽ biểu tượng Hai Truong IT / Báo Động Đỏ 2026: ba phe của Red Alert 2.

    python3 scripts/make-icon.py      # -> assets/icon.png (256), assets/icon-1024.png, assets/icon.ico

Ba huy hiệu xếp hình tam giác, nền #14191a, màu chủ đạo #d4fd52 (cần Pillow):
  - trên:       búa liềm            — phe Liên Xô
  - dưới trái:  quả địa cầu         — phe Đồng Minh (liên minh các quốc gia)
  - dưới phải:  con mắt tâm linh    — phe Yuri (điều khiển tâm trí)
Thiết kế riêng, không dùng lại logo phe của EA.
"""
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

BG = (0x14, 0x19, 0x1A, 255)
LIME = (0xD4, 0xFD, 0x52, 255)
CLEAR = (0, 0, 0, 0)
S = 1024          # vẽ lớn rồi thu nhỏ cho mịn
B = 400           # kích thước khung mỗi huy hiệu


def arc_points(cx, cy, r, a0, a1, n=64):
    return [(cx + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)),
             cy + r * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]


def rotated_rect(cx, cy, w, h, deg):
    a = math.radians(deg)
    ca, sa = math.cos(a), math.sin(a)
    pts = [(-w / 2, -h / 2), (w / 2, -h / 2), (w / 2, h / 2), (-w / 2, h / 2)]
    return [(cx + x * ca - y * sa, cy + x * sa + y * ca) for x, y in pts]


def badge_base() -> tuple[Image.Image, ImageDraw.ImageDraw]:
    img = Image.new("RGBA", (B, B), CLEAR)
    d = ImageDraw.Draw(img)
    d.ellipse((8, 8, B - 8, B - 8), fill=BG, outline=LIME, width=22)
    return img, d


def soviet() -> Image.Image:
    """Búa liềm."""
    img, d = badge_base()
    c = B / 2
    # Lưỡi liềm: giữa hai đường tròn lệch tâm — mũi nhọn ở trên trái, dày dần về dưới phải.
    ox, oy, R = c + 10, c - 2, 120
    ix, iy, r = ox - 20, oy - 20, 92
    d.polygon(arc_points(ox, oy, R, 236, 468) + arc_points(ix, iy, r, 468, 236), fill=LIME)
    # Cán liềm: chéo xuống dưới bên trái từ chân lưỡi.
    d.polygon(rotated_rect(c - 58, c + 120, 38, 82, 45), fill=LIME)
    # Búa: cán từ dưới phải lên trên trái, đầu búa vuông góc.
    d.polygon(rotated_rect(c + 18, c + 18, 30, 236, -45), fill=LIME)
    d.polygon(rotated_rect(c - 70, c - 70, 128, 52, -45), fill=LIME)
    return img


def allied() -> Image.Image:
    """Quả địa cầu."""
    img, d = badge_base()
    c, r, w = B / 2, 122, 17
    d.ellipse((c - r, c - r, c + r, c + r), outline=LIME, width=w)
    d.line((c - r, c, c + r, c), fill=LIME, width=w)          # xích đạo
    d.line((c, c - r, c, c + r), fill=LIME, width=w)          # kinh tuyến gốc
    for k in (0.55,):
        d.ellipse((c - r * k, c - r, c + r * k, c + r), outline=LIME, width=w - 4)
    for frac in (-0.55, 0.55):                                # vĩ tuyến
        y = c + r * frac
        half = r * math.sqrt(1 - frac * frac)
        d.line((c - half, y, c + half, y), fill=LIME, width=w - 4)
    # Vòng quỹ đạo nghiêng: tượng trưng liên minh toàn cầu.
    orbit = Image.new("RGBA", (B, B), CLEAR)
    ImageDraw.Draw(orbit).ellipse((c - 172, c - 56, c + 172, c + 56), outline=LIME, width=14)
    orbit = orbit.rotate(-28, resample=Image.BICUBIC, center=(c, c))
    img.alpha_composite(orbit)
    return img


def yuri() -> Image.Image:
    """Con mắt tâm linh phát sóng."""
    img, d = badge_base()
    c = B / 2
    cy = c + 34
    # Viền mắt (hai cung) — tô kín rồi khoét lòng mắt.
    top = arc_points(c, cy + 140, 214, 230, 310)
    bottom = arc_points(c, cy - 140, 214, 50, 130)
    d.polygon(top + bottom, fill=LIME)
    top_in = arc_points(c, cy + 150, 196, 236, 304)
    bottom_in = arc_points(c, cy - 150, 196, 56, 124)
    d.polygon(top_in + bottom_in, fill=BG)
    d.ellipse((c - 46, cy - 46, c + 46, cy + 46), fill=LIME)   # con ngươi
    d.ellipse((c - 18, cy - 18, c + 18, cy + 18), fill=BG)
    # Sóng tâm linh phía trên.
    for r, wdt in ((108, 15), (148, 13)):
        d.arc((c - r, cy - 40 - r, c + r, cy - 40 + r), 232, 308, fill=LIME, width=wdt)
    return img


def draw() -> Image.Image:
    img = Image.new("RGBA", (S, S), CLEAR)
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((16, 16, S - 16, S - 16), radius=200, fill=BG)
    c = S / 2
    # Vòng nối ba phe (mờ) phía sau.
    ring = Image.new("RGBA", (S, S), CLEAR)
    ImageDraw.Draw(ring).ellipse((c - 300, c - 270, c + 300, c + 330), outline=(0xD4, 0xFD, 0x52, 90), width=12)
    img.alpha_composite(ring)
    centers = [(c, c - 200), (c - 226, c + 186), (c + 226, c + 186)]
    for (x, y), make in zip(centers, (soviet, allied, yuri)):
        badge = make()
        glow = Image.new("RGBA", (S, S), CLEAR)
        ImageDraw.Draw(glow).ellipse((x - B / 2, y - B / 2, x + B / 2, y + B / 2), fill=(0xD4, 0xFD, 0x52, 60))
        img.alpha_composite(glow.filter(ImageFilter.GaussianBlur(22)))
        img.alpha_composite(badge, (int(x - B / 2), int(y - B / 2)))
    return img


def main() -> None:
    out = Path(__file__).resolve().parent.parent / "assets"
    out.mkdir(exist_ok=True)
    big = draw()
    big.save(out / "icon-1024.png")
    big.resize((256, 256), Image.LANCZOS).save(out / "icon.png")
    big.save(out / "icon.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    print("Đã tạo", out / "icon.png", out / "icon.ico")


if __name__ == "__main__":
    main()
