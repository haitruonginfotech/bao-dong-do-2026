# Nguồn gốc engine Hai Truong IT

Thư mục `engine/` là engine **Hai Truong IT** — bản fork (đã sửa đổi) của
[VERA20K](https://github.com/YuriPlanet/vera20k).

| | |
|---|---|
| Dự án gốc | VERA20K © Halvor Nikolai Rusten và những người đóng góp |
| Commit gốc | `d36d95b84` (VERA20K 0.4.4, 2026-11) |
| Giấy phép | GPLv3 + điều khoản bổ sung theo mục 7 — xem `LICENSE-GPL`, `LEGAL.md`, `LICENSES/` |
| Cách tạo fork | `scripts/migrate-from-vera20k.py` (đổi tên tự động) — chỉ tạo bản khởi đầu; từ đó mã trong `engine/` được sửa trực tiếp (xem `CHANGELOG.md`) |

## Đã thay đổi so với VERA20K

- Đổi toàn bộ tên: `vera20k` → `haitruongit`, `vera20k-core` → `haitruongit-core`,
  `vera20k.exe` → `haitruongit.exe`, `VERA.INI` / `[VERA]` → `HAITRUONG.INI` /
  `[HAITRUONG]`, biến môi trường `VERA20K_*` → `HAITRUONG_*`, mọi định danh
  `vera*` → `haitruong*`, file giao diện `vera20k.<ngôn ngữ>.ini` → `haitruongit.<ngôn ngữ>.ini`.
- Chữ hiển thị: "Hai Truong IT" (tiêu đề cửa sổ: "HAI TRUONG IT"), phiên bản 0.1.0.
- Biểu tượng riêng Hai Truong IT thay logo VERA20K.
- Màn hình khởi động giữ dòng ghi công "based on VERA20K © 2026 VERA20K contributors"
  và trỏ mã nguồn về repo Báo Động Đỏ 2026 (theo GPL và LEGAL.md).

- Địa chỉ dịch vụ: `lobby.vera20k.org` → `lobby.haitruongit.com`, `wss.vera20k.com` →
  `wss.haitruongit.com`, `downloads.vera20k.org` → `downloads.haitruongit.com`,
  `vera20k.org` → `haitruongit.com`; link GitHub → repo này (tài liệu engine trong `engine/docs/`).
  Các máy chủ này chưa tồn tại — chơi online và tự cập nhật chưa hoạt động.
- Thêm thư mục `docs/` (tài liệu engine, modding, Ares/Phobos...) đã đổi tên.

## Giữ nguyên

- `LICENSE-GPL`, `LICENSES/`, `LEGAL.md` (nguyên văn) và dòng ghi công VERA20K ở màn hình
  khởi động — thông báo bản quyền mà GPL bắt buộc giữ.
- Khoá công khai của bộ cập nhật (`.github/release/update-key.pub`) vẫn là của dự án gốc;
  cần thay bằng khoá riêng trước khi bật tự cập nhật.
- Trích dẫn lịch sử pull request của dự án gốc trong `docs/` (`YuriPlanet/vera20k/pull/...`).

Mọi thay đổi tiếp theo ghi trong `CHANGELOG.md` ở thư mục gốc.
