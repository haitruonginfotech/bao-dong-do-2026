# Hướng dẫn — Báo Động Đỏ 2026

## 1. Yêu cầu

- Windows 10/11 64-bit.
- Card đồ hoạ hỗ trợ DirectX 12 hoặc Vulkan (engine vẽ bằng GPU qua wgpu).
- Dữ liệu gốc của *Red Alert 2: Yuri's Revenge* (bản Steam, EA app, hoặc bản cài cũ).

## 2. Lần chạy đầu

1. Bấm đúp **`BaoDongDo2026.exe`**.
2. Nếu `data\game` còn trống, trình khởi chạy tìm game gốc ở:
   - các thư mục nằm cạnh thư mục `bao-dong-do-2026` (ví dụ `D:\games\Ra2\...`),
   - `C:\Westwood\RA2`, thư mục Steam / EA / Origin mặc định.

   Tìm thấy thì hỏi **"Chép file cần thiết vào data\game?"** → chọn **Yes**
   (khoảng 700 MB, chỉ làm một lần).
3. Game mở menu chính. Cài đặt âm thanh, đồ hoạ, phím trong **Options**.

Không tìm thấy game gốc? Chép thủ công các file `*.mix`, `*.csf`, bản đồ
`*.mpr` / `*.yrm` / `*.map` từ thư mục game gốc vào `data\game`, hoặc:

```bat
BaoDongDo2026.exe --nhap-du-lieu "D:\duong\dan\toi\game-goc"
```

Bắt buộc phải có: `ra2.mix`, `ra2md.mix`, `language.mix`, `langmd.mix`.

## 3. Mang đi chơi bằng USB

Chép **nguyên thư mục** `bao-dong-do-2026` (gồm `BaoDongDo2026.exe` và `data\`)
sang USB hoặc máy khác rồi bấm `BaoDongDo2026.exe`. Không cần cài gì thêm.

Mọi đường dẫn trong `data\engine\config.toml` là tương đối, nên đổi chữ ổ đĩa
hay đổi tên thư mục đều chạy được. Save và cài đặt nằm trong `data\user`, đi
theo USB.

> Muốn gọn nhẹ khi chép: chỉ cần `BaoDongDo2026.exe` + `data\` (bỏ `launcher\`,
> `engine\`, `scripts\`, `target\` — đó là mã nguồn / file build).

## 4. Các lệnh của trình khởi chạy

| Lệnh | Tác dụng |
|---|---|
| `BaoDongDo2026.exe` | Vào game (Yuri's Revenge) |
| `BaoDongDo2026.exe -ra2` | Chơi Red Alert 2 gốc (không có phe Yuri) |
| `BaoDongDo2026.exe --nhap-du-lieu "<thư mục>"` | Chép dữ liệu game gốc vào `data\game` |
| `BaoDongDo2026.exe --kiem-tra` | Kiểm tra `data\game` bằng engine, báo file thiếu |
| `BaoDongDo2026.exe --tro-giup` | Xem trợ giúp |

Các tham số khác được chuyển nguyên cho `vera20k.exe`.

## 5. Dữ liệu người chơi (`data\user`)

| Thư mục / file | Nội dung |
|---|---|
| `VERA.INI` | Cài đặt trong menu Options |
| `logs\` | Log engine — gửi kèm khi báo lỗi |
| `saves\`, `replays\` | Save game, replay |
| `Maps\` | Bản đồ thêm (`.map`, `.mpr`, `.yrm`) và bản đồ tải về khi chơi mạng |
| `Mods\` | Mod (mỗi mod một thư mục, xem Options → Mods) |
| `musics\` | Nhạc riêng (WAV/AUD) + `music.ini` có `[Music]` `enable=yes` |

Xoá `data\user` = đưa game về trạng thái mới cài (mất save).

## 6. Xử lý sự cố

- **Báo thiếu engine**: chưa build — chạy `Build.bat` (mục 7).
- **Báo thiếu file .mix**: xem mục 2; chạy `BaoDongDo2026.exe --kiem-tra` để biết cụ thể.
- **Không có nhạc**: thiếu `theme.mix` / `thememd.mix` (một số bản rip bỏ nhạc) — vẫn chơi được.
- **Không có phim**: bản rip thay phim bằng file 4 byte, trình khởi chạy bỏ qua chúng — vẫn chơi được.
- **Màn hình đen / thoát ngay**: cập nhật driver card đồ hoạ; xem `data\user\logs\`.

## 7. Build từ mã nguồn

### Windows

Cần: [Rust](https://rustup.rs/) ≥ 1.97, [Git](https://git-scm.com/),
Visual Studio Build Tools (gói *Desktop development with C++*).

```bat
Build.bat
```

Hoặc chi tiết hơn:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build.ps1 `
    -NhapDuLieu "D:\games\Ra2\ra2-yuris-revenge[taira2.org]"
```

Tuỳ chọn: `-BoQuaEngine` (chỉ build launcher), `-BoQuaLauncher`,
`-CargoProfile release` (bật LTO, build lâu hơn).

Script sẽ:
1. Lấy mã nguồn VERA20K đúng commit trong `engine\ENGINE.toml` vào `engine\vera20k\`
   (ưu tiên clone từ bản cục bộ `..\vera20k`, không có thì từ GitHub).
2. Build engine → `data\engine\vera20k.exe` (lần đầu mất 20–60 phút).
3. Build trình khởi chạy → `BaoDongDo2026.exe`.

### Linux → Windows (cross-compile)

```sh
sudo apt install mingw-w64 git
rustup target add x86_64-pc-windows-gnu
scripts/build-engine.sh
```

### Đổi phiên bản engine

Sửa `commit` trong `engine/ENGINE.toml`, build lại, ghi vào `CHANGELOG.md`.

## 8. Git

`.gitignore` chặn toàn bộ dữ liệu gốc của game (`*.mix`, `*.csf`, bản đồ, save...),
`data\user\`, file `.exe` đã build và `engine\vera20k\`. Kiểm tra trước khi push:

```bat
git status --ignored
```
