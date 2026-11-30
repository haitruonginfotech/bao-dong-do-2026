# Nhật ký thay đổi

Định dạng theo [Keep a Changelog](https://keepachangelog.com/vi/1.1.0/),
đánh số phiên bản theo [SemVer](https://semver.org/lang/vi/).

## [Chưa phát hành]

## [0.1.0] - 2026-11-30

### Đập đi xây lại
- Bỏ toàn bộ nền OpenRA/.NET cũ (RA Reborn). Lịch sử cũ vẫn còn trong git
  (nhánh `ra2026-legacy` và các commit trước `cf89bb8`).
- Engine mới: [VERA20K](https://github.com/YuriPlanet/vera20k) viết bằng Rust,
  commit `d36d95b84` (VERA20K 0.4.4), build không đổi mã nguồn, tắt tự cập nhật.

### Thêm
- Trình khởi chạy `BaoDongDo2026.exe` viết bằng Rust, không phụ thuộc thư viện ngoài:
  - Tự tìm thư mục `data\` cạnh file .exe → chạy được từ USB / ổ đĩa bất kỳ.
  - Tự tạo `data\engine\config.toml` (đường dẫn tương đối) nếu chưa có.
  - Thiếu dữ liệu game: tự tìm bản RA2/YR gốc ở thư mục bên cạnh và các vị trí cài
    phổ biến, hỏi rồi chép vào `data\game`.
  - `--nhap-du-lieu <thư mục>`: chép file gốc (*.mix, *.csf, *.mpr, *.yrm, *.map, *.mmx),
    bỏ qua file giả 4 byte, .exe, .dll và .ini rời.
  - `--kiem-tra`: kiểm tra dữ liệu bằng chính bộ đọc của engine (`--check-game-data`).
  - Chạy engine với thư mục làm việc `data\user` để log/save/replay không ghi vào `data\game`.
- Bố cục portable: `data\engine`, `data\game`, `data\user`.
- Script build: `Build.bat` / `scripts\build.ps1` (Windows, MSVC) và
  `scripts/build-engine.sh` (Linux → Windows, mingw).
- `.gitignore` chặn mọi file gốc của game (*.mix, *.csf, bản đồ, save...) và file build.
- Tài liệu tiếng Việt: README, HUONG-DAN, CHANGELOG, THONG-BAO-PHAP-LY; giấy phép GPL-3.0.
