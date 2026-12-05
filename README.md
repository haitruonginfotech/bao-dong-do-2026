# Báo Động Đỏ 2026 — HAI TRUONG IT

Bản **Red Alert 2: Yuri's Revenge** chạy trên engine **Hai Truong IT** viết bằng
**Rust**, đóng gói **portable**: chép cả thư mục vào USB, cắm sang máy khác là chơi
được, không cần cài đặt.

> Engine Hai Truong IT là bản fork đã sửa đổi của
> [VERA20K](https://github.com/YuriPlanet/vera20k) (GPLv3) — xem
> [engine/UPSTREAM.md](engine/UPSTREAM.md). Đây không phải VERA20K và không được
> nhóm VERA20K xác nhận hay hỗ trợ.

## Cấu trúc thư mục

```text
bao-dong-do-2026\
├─ Game.exe               <- BẤM VÀO ĐÂY ĐỂ CHƠI
├─ data\
│  ├─ engine\
│  │  ├─ haitruongit.exe  <- engine Hai Truong IT (Rust)
│  │  ├─ config.toml      <- cấu hình, đường dẫn tương đối
│  │  └─ intro.htv        <- video mở đầu (tạo bằng scripts\make-intro.py)
│  ├─ game\               <- file gốc RA2/YR (*.mix, *.csf, bản đồ) — KHÔNG có trong git
│  └─ user\               <- HAITRUONG.INI, save, replay, log, Mods, Maps (tự tạo khi chạy)
├─ launcher\              <- mã nguồn trình khởi chạy (Rust)
├─ engine\                <- mã nguồn engine Hai Truong IT (Rust, GPLv3)
├─ assets\                <- biểu tượng (icon.png, icon.ico)
├─ scripts\               <- script build, vẽ icon, tạo fork engine
├─ docs\HUONG-DAN.md      <- hướng dẫn chi tiết
├─ CHANGELOG.md
└─ LICENSE                <- GPL-3.0
```

Mọi đường dẫn đều tính từ vị trí `Game.exe`, nên đổi ổ đĩa (D: → E: của
USB) hay đổi tên thư mục đều không ảnh hưởng.

## Chơi nhanh

1. Có sẵn `data\engine\haitruongit.exe` và `Game.exe` (tự build — xem bên dưới).
2. Chép file gốc của game vào `data\game`, hoặc chạy:
   ```bat
   Game.exe --nhap-du-lieu "D:\games\Ra2\ra2-yuris-revenge[taira2.org]"
   ```
   Nếu thiếu file, `Game.exe` cũng tự tìm game gốc ở các thư mục bên
   cạnh và hỏi có chép vào không.
3. Bấm đúp `Game.exe`.

Kiểm tra dữ liệu: `Game.exe --kiem-tra`. Chơi chế độ RA2 gốc: `Game.exe -ra2`.

## Build từ mã nguồn

Trên Windows (cần [Rust](https://rustup.rs/) ≥ 1.97, Git, Visual Studio Build Tools C++):

```bat
Build.bat
```

hoặc `powershell -ExecutionPolicy Bypass -File scripts\build.ps1 [-NhapDuLieu "<game gốc>"]`.

Từ Linux (cross-compile ra `.exe` Windows): `scripts/build-engine.sh`
(cần `mingw-w64` và `rustup target add x86_64-pc-windows-gnu`).

Script build engine trong `engine\` và trình khởi chạy trong `launcher\`.
Chi tiết: [docs/HUONG-DAN.md](docs/HUONG-DAN.md).

## Bản quyền

- Mã nguồn của dự án và engine Hai Truong IT (fork của VERA20K): **GPL-3.0** — xem [LICENSE](LICENSE) và
  [THONG-BAO-PHAP-LY.md](THONG-BAO-PHAP-LY.md).
- Dữ liệu game (*.mix, *.csf, bản đồ, nhạc, phim...) là của **Electronic Arts**,
  không nằm trong repo và không được phân phối kèm. Bạn cần có bản game hợp lệ.
