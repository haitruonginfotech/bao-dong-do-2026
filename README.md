# Báo Động Đỏ 2026

Bản **Red Alert 2: Yuri's Revenge** chạy trên engine mới viết bằng **Rust**
([VERA20K](https://github.com/YuriPlanet/vera20k)), đóng gói **portable**: chép
cả thư mục vào USB, cắm sang máy khác là chơi được, không cần cài đặt.

> Đây là bản build không chính thức, dựa trên VERA20K. Đây không phải VERA20K
> chính thức và không được nhóm VERA20K xác nhận hay hỗ trợ.

## Cấu trúc thư mục

```text
bao-dong-do-2026\
├─ BaoDongDo2026.exe      <- BẤM VÀO ĐÂY ĐỂ CHƠI
├─ data\
│  ├─ engine\
│  │  ├─ vera20k.exe      <- engine VERA20K (Rust)
│  │  └─ config.toml      <- cấu hình, đường dẫn tương đối
│  ├─ game\               <- file gốc RA2/YR (*.mix, *.csf, bản đồ) — KHÔNG có trong git
│  └─ user\               <- VERA.INI, save, replay, log, Mods, Maps (tự tạo khi chạy)
├─ launcher\              <- mã nguồn trình khởi chạy (Rust)
├─ engine\ENGINE.toml     <- engine VERA20K dùng commit nào
├─ scripts\               <- script build
├─ docs\HUONG-DAN.md      <- hướng dẫn chi tiết
├─ CHANGELOG.md
└─ LICENSE                <- GPL-3.0
```

Mọi đường dẫn đều tính từ vị trí `BaoDongDo2026.exe`, nên đổi ổ đĩa (D: → E: của
USB) hay đổi tên thư mục đều không ảnh hưởng.

## Chơi nhanh

1. Có sẵn thư mục `data\engine\vera20k.exe` và `BaoDongDo2026.exe` (tự build — xem bên dưới).
2. Chép file gốc của game vào `data\game`, hoặc chạy:
   ```bat
   BaoDongDo2026.exe --nhap-du-lieu "D:\games\Ra2\ra2-yuris-revenge[taira2.org]"
   ```
   Nếu thiếu file, `BaoDongDo2026.exe` cũng tự tìm game gốc ở các thư mục bên
   cạnh và hỏi có chép vào không.
3. Bấm đúp `BaoDongDo2026.exe`.

Kiểm tra dữ liệu: `BaoDongDo2026.exe --kiem-tra`. Chơi chế độ RA2 gốc: `BaoDongDo2026.exe -ra2`.

## Build từ mã nguồn

Trên Windows (cần [Rust](https://rustup.rs/) ≥ 1.97, Git, Visual Studio Build Tools C++):

```bat
Build.bat
```

hoặc `powershell -ExecutionPolicy Bypass -File scripts\build.ps1 [-NhapDuLieu "<game gốc>"]`.

Từ Linux (cross-compile ra `.exe` Windows): `scripts/build-engine.sh`
(cần `mingw-w64` và `rustup target add x86_64-pc-windows-gnu`).

Script lấy mã nguồn VERA20K đúng commit trong `engine/ENGINE.toml` (ưu tiên bản
cục bộ `..\vera20k`) vào `engine\vera20k\` rồi build. Chi tiết: [docs/HUONG-DAN.md](docs/HUONG-DAN.md).

## Bản quyền

- Mã nguồn của dự án và engine VERA20K: **GPL-3.0** — xem [LICENSE](LICENSE) và
  [THONG-BAO-PHAP-LY.md](THONG-BAO-PHAP-LY.md).
- Dữ liệu game (*.mix, *.csf, bản đồ, nhạc, phim...) là của **Electronic Arts**,
  không nằm trong repo và không được phân phối kèm. Bạn cần có bản game hợp lệ.
