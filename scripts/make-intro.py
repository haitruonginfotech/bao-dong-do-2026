#!/usr/bin/env python3
"""Tạo data/engine/intro.htv (video mở đầu của Báo Động Đỏ 2026) từ một file video.

Engine không có bộ giải mã video, nên video được tách sẵn thành ảnh JPEG theo
từng khung hình cố định cộng với âm thanh PCM 16-bit, gói chung vào một file.
Cần ffmpeg trong PATH.

    python scripts/make-intro.py duong-dan/video.mp4
    python scripts/make-intro.py video.mp4 --fps 30 --size 1024x768 --quality 4

Không có intro.htv thì game dùng đoạn mở đầu dựng sẵn trong engine.
Định dạng file: xem engine/src/app/frontend/intro_video.rs.
"""
import argparse
import pathlib
import shutil
import struct
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
MAGIC = b"HTIVID01"
SAMPLE_RATE = 48_000
CHANNELS = 2


def run(*args):
    subprocess.run(["ffmpeg", "-v", "error", "-y", *args], check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("video", type=pathlib.Path)
    parser.add_argument("--out", type=pathlib.Path, default=ROOT / "data" / "engine" / "intro.htv")
    parser.add_argument("--fps", type=int, default=30)
    parser.add_argument("--size", default="1024x768", help="rộng x cao, giữ tỉ lệ 4:3 như menu")
    parser.add_argument("--quality", type=int, default=4, help="JPEG của ffmpeg: 2 (đẹp nhất) .. 31")
    args = parser.parse_args()

    if shutil.which("ffmpeg") is None:
        sys.exit("Không tìm thấy ffmpeg trong PATH.")
    width, height = (int(v) for v in args.size.lower().split("x"))

    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        run("-i", str(args.video), "-an",
            "-vf", f"fps={args.fps},scale={width}:{height}:flags=lanczos,format=yuvj420p",
            "-q:v", str(args.quality), str(tmp / "%05d.jpg"))
        frames = sorted(tmp.glob("*.jpg"))
        if not frames:
            sys.exit("ffmpeg không xuất được khung hình nào.")
        pcm_path = tmp / "audio.pcm"
        try:
            run("-i", str(args.video), "-vn", "-f", "s16le", "-acodec", "pcm_s16le",
                "-ar", str(SAMPLE_RATE), "-ac", str(CHANNELS), str(pcm_path))
            pcm = pcm_path.read_bytes()
        except subprocess.CalledProcessError:
            pcm = b""  # video không có tiếng
        blobs = [f.read_bytes() for f in frames]

    header = MAGIC + struct.pack(
        "<8I", width, height, args.fps, 1, SAMPLE_RATE, CHANNELS, len(blobs), len(pcm))
    header += b"".join(struct.pack("<I", len(b)) for b in blobs)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    with open(args.out, "wb") as out:
        out.write(header)
        out.write(pcm)
        for blob in blobs:
            out.write(blob)
    seconds = len(blobs) / args.fps
    size_mb = args.out.stat().st_size / 1_048_576
    print(f"{args.out}: {len(blobs)} khung hình {width}x{height} @ {args.fps}fps, "
          f"{seconds:.1f}s, {size_mb:.1f} MB")


if __name__ == "__main__":
    main()
