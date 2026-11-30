# Nhật ký thay đổi

Định dạng theo [Keep a Changelog](https://keepachangelog.com/vi/1.1.0/),
đánh số phiên bản theo [SemVer](https://semver.org/lang/vi/).

## [Chưa phát hành]

## [0.1.0] - 2026-11-30

### Engine Hai Truong IT (fork của VERA20K)
- Mã nguồn engine đưa thẳng vào `engine/`, tạo bằng `scripts/migrate-from-vera20k.py`
  từ VERA20K commit `d36d95b84` (xem `engine/UPSTREAM.md`).
- Đổi toàn bộ tên VERA20K → Hai Truong IT:
  - Package `vera20k` / `vera20k-core` → `haitruongit` / `haitruongit-core`
    (cùng các crate phụ `haitruongit-gui`, `-relay-protocol`, `-wasm-ext`, `-sdk`).
  - `vera20k.exe` → `haitruongit.exe`; `VERA.INI` mục `[VERA]` → `HAITRUONG.INI` mục
    `[HAITRUONG]` (cài đặt cũ đã được chuyển sang).
  - Biến môi trường `VERA20K_*` → `HAITRUONG_*`; mọi định danh `vera*` → `haitruong*`;
    file giao diện `vera20k.<ngôn ngữ>.ini` → `haitruongit.<ngôn ngữ>.ini`, khoá `VERA:` → `HAITRUONG:`.
  - Chữ hiển thị trong 13 ngôn ngữ: "Hai Truong IT"; tiêu đề cửa sổ "HAI TRUONG IT";
    phiên bản **0.1.0**.
  - Tuỳ chọn "VERA Icon" → "Hai Truong IT Icon" với biểu tượng riêng (chữ HT trên nền đỏ);
    tắt thì dùng ngôi sao đỏ của RA2 (mặc định).
  - Thư mục cài đặt mặc định khi chạy ngoài bản portable: `%LOCALAPPDATA%\HaiTruongIT`.
- Giữ nguyên theo GPL/LEGAL: `LICENSE-GPL`, `LEGAL.md`, `LICENSES/`, dòng ghi công
  "based on VERA20K © 2026 VERA20K contributors"; đường dẫn mã nguồn trỏ về repo này.
- Địa chỉ dịch vụ chuyển sang Hai Truong IT: `lobby.haitruongit.com`, `wss.haitruongit.com`,
  `downloads.haitruongit.com`, `haitruongit.com`; link GitHub trỏ về repo này. Các máy chủ
  này chưa dựng nên chơi online và tự cập nhật chưa hoạt động (tự cập nhật vẫn tắt).
- Thêm tài liệu engine (`engine/docs/`: modding, Ares, Phobos, Wasm...) đã đổi tên.

### Màn hình Skirmish và ngôn ngữ
- **Credits** chọn theo 8 mức cố định: 3.000 · 5.000 · 10.000 · 20.000 · 30.000 · 50.000 ·
  80.000 · 100.000 (giá trị cũ được đưa về mức gần nhất bên dưới). Áp dụng cả phòng LAN/online.
- **Game Speed** đánh số lại: 0 = Không giới hạn, 1 = 90 tick/giây, 2 = nhanh nhất … 7 = chậm nhất.
- Nút **Setups** đổi tên thành **Saved** (tiếng Việt: **Đã Lưu**) — nơi lưu sẵn bản đồ,
  người chơi và tuỳ chọn của trận Skirmish.
- Giao diện **mặc định tiếng Việt** khi chưa chọn ngôn ngữ; đổi trong
  Options → Enhancements & Debug → Language.
- **Bỏ mục Movies & Credits** khỏi menu chính (cùng Sneak Peeks, danh sách phim, cuộn
  Credits); nút Options lên thay chỗ. Hết chiến dịch thì về thẳng menu chính, không chạy
  cuộn Credits. Phim trong chiến dịch (mở đầu, giữa màn) vẫn giữ.

### Trình khởi chạy và biểu tượng
- Trình khởi chạy đổi tên thành **`Game.exe`** (trước là `BaoDongDo2026.exe`).
- Biểu tượng mới: ba huy hiệu cho ba phe — búa liềm (Liên Xô), quả địa cầu (Đồng Minh),
  con mắt tâm linh (Yuri); nền `#14191a`, màu chủ đạo `#d4fd52`; không dùng lại logo phe của EA:
  `assets/icon.png`, `assets/icon.ico`, vẽ bằng `scripts/make-icon.py`.
  - Nhúng vào `Game.exe` (kèm thông tin phiên bản) qua `launcher/build.rs`.
  - Dùng cho tuỳ chọn "Hai Truong IT Icon" trong game và file `.ico` của engine.

### Lưu ý
- Đổi tên làm thay đổi mã nhận diện bản build và các chuỗi giao thức mạng/relay: không
  chơi chung được với VERA20K, save/replay của VERA20K không mở được.

### Đập đi xây lại
- Bỏ toàn bộ nền OpenRA/.NET cũ (RA Reborn). Lịch sử cũ vẫn còn trong git
  (nhánh `ra2026-legacy` và các commit trước `cf89bb8`).
- Engine mới: [VERA20K](https://github.com/YuriPlanet/vera20k) viết bằng Rust,
  commit `d36d95b84` (VERA20K 0.4.4), tắt tự cập nhật.

### Thêm
- Trình khởi chạy `Game.exe` viết bằng Rust, không phụ thuộc thư viện ngoài:
  - Tự tìm thư mục `data\` cạnh file .exe → chạy được từ USB / ổ đĩa bất kỳ.
  - Tự tạo `data\engine\config.toml` (đường dẫn tương đối) nếu chưa có.
  - Thiếu dữ liệu game: tự tìm bản RA2/YR gốc ở thư mục bên cạnh và các vị trí cài
    phổ biến, hỏi rồi chép vào `data\game`.
  - `--nhap-du-lieu <thư mục>`: chép file gốc (*.mix, *.csf, *.mpr, *.yrm, *.map, *.mmx),
    bỏ qua file giả 4 byte, .exe, .dll và .ini rời.
  - `--kiem-tra`: kiểm tra dữ liệu bằng chính bộ đọc của engine (`haitruongit --check-game-data`).
  - Chạy engine với thư mục làm việc `data\user` để log/save/replay không ghi vào `data\game`.
- Bố cục portable: `data\engine`, `data\game`, `data\user`.
- Script build: `Build.bat` / `scripts\build.ps1` (Windows, MSVC) và
  `scripts/build-engine.sh` (Linux → Windows, mingw).
- `.gitignore` chặn mọi file gốc của game (*.mix, *.csf, bản đồ, save...) và file build.
- Tài liệu tiếng Việt: README, HUONG-DAN, CHANGELOG, THONG-BAO-PHAP-LY; giấy phép GPL-3.0.
