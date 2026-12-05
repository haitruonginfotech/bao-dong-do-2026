# Hướng dẫn — Báo Động Đỏ 2026

## 1. Yêu cầu

- Windows 10/11 64-bit.
- Card đồ hoạ hỗ trợ DirectX 12 hoặc Vulkan (engine vẽ bằng GPU qua wgpu).
- Dữ liệu gốc của *Red Alert 2: Yuri's Revenge* (bản Steam, EA app, hoặc bản cài cũ).

## 2. Lần chạy đầu

1. Bấm đúp **`Game.exe`**.
2. Nếu `data\game` còn trống, trình khởi chạy tìm game gốc ở:
   - các thư mục nằm cạnh thư mục `bao-dong-do-2026` (ví dụ `D:\games\Ra2\...`),
   - `C:\Westwood\RA2`, thư mục Steam / EA / Origin mặc định.

   Tìm thấy thì hỏi **"Chép file cần thiết vào data\game?"** → chọn **Yes**
   (khoảng 700 MB, chỉ làm một lần).
3. Game mở menu chính. Cài đặt âm thanh, đồ hoạ, phím trong **Options**.

Không tìm thấy game gốc? Chép thủ công các file `*.mix`, `*.csf`, bản đồ
`*.mpr` / `*.yrm` / `*.map` từ thư mục game gốc vào `data\game`, hoặc:

```bat
Game.exe --nhap-du-lieu "D:\duong\dan\toi\game-goc"
```

Bắt buộc phải có: `ra2.mix`, `ra2md.mix`, `language.mix`, `langmd.mix`.

## 3. Mang đi chơi bằng USB

Chép **nguyên thư mục** `bao-dong-do-2026` (gồm `Game.exe` và `data\`)
sang USB hoặc máy khác rồi bấm `Game.exe`. Không cần cài gì thêm.

Mọi đường dẫn trong `data\engine\config.toml` là tương đối, nên đổi chữ ổ đĩa
hay đổi tên thư mục đều chạy được. Save và cài đặt nằm trong `data\user`, đi
theo USB.

> Muốn gọn nhẹ khi chép: chỉ cần `Game.exe` + `data\` (bỏ `launcher\`,
> `engine\`, `scripts\`, `target\` — đó là mã nguồn / file build).

## 4. Các lệnh của trình khởi chạy

| Lệnh | Tác dụng |
|---|---|
| `Game.exe` | Vào game (Yuri's Revenge) |
| `Game.exe -ra2` | Chơi Red Alert 2 gốc (không có phe Yuri) |
| `Game.exe --nhap-du-lieu "<thư mục>"` | Chép dữ liệu game gốc vào `data\game` |
| `Game.exe --kiem-tra` | Kiểm tra `data\game` bằng engine, báo file thiếu |
| `Game.exe --tro-giup` | Xem trợ giúp |

Các tham số khác được chuyển nguyên cho `haitruongit.exe`.

## 5. Dữ liệu người chơi (`data\user`)

| Thư mục / file | Nội dung |
|---|---|
| `HAITRUONG.INI` | Cài đặt trong menu Options (mục `[HAITRUONG]`) |
| `logs\` | Log engine — gửi kèm khi báo lỗi |
| `saves\`, `replays\` | Save game, replay |
| `Maps\` | Bản đồ thêm (`.map`, `.mpr`, `.yrm`) và bản đồ tải về khi chơi mạng |
| `Mods\` | Mod (mỗi mod một thư mục, xem Options → Mods) |
| `musics\` | Nhạc riêng (WAV/AUD) + `music.ini` có `[Music]` `enable=yes` |

Xoá `data\user` = đưa game về trạng thái mới cài (mất save).

## 6. Xử lý sự cố

- **Báo thiếu engine**: chưa build — chạy `Build.bat` (mục 7).
- **Báo thiếu file .mix**: xem mục 2; chạy `Game.exe --kiem-tra` để biết cụ thể.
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
1. Build engine trong `engine\` → `data\engine\haitruongit.exe` (lần đầu mất 20–60 phút).
2. Build trình khởi chạy → `Game.exe`.

Build engine thủ công:

```bat
cd engine
cargo build --profile fast -p haitruongit --no-default-features --bin haitruongit
```

### Linux → Windows (cross-compile)

```sh
sudo apt install mingw-w64 git
rustup target add x86_64-pc-windows-gnu
scripts/build-engine.sh          # máy ít RAM: JOBS=1 scripts/build-engine.sh
```

### Biểu tượng

`assets\icon.png` / `assets\icon.ico` (nền `#14191a`, màu chủ đạo `#d4fd52`) được vẽ bằng
`python3 scripts/make-icon.py` (cần Pillow). Sửa màu hay hình trong script rồi chạy lại,
sau đó chép `assets\icon.png` vào `engine\src\app\haitruong_icon.png` và build lại.

### Video mở đầu

Khi mới vào, game phát `data\engine\intro.htv` nếu có (Esc để bỏ qua). Tạo/đổi video:

```powershell
python scripts\make-intro.py "AI\Video\ra2-intro-final-20261201-v2.mp4"
```

Cần `ffmpeg` trong PATH. Script tách video thành ảnh JPEG 1024x768, 30 khung/giây kèm âm
thanh (tuỳ chọn `--fps`, `--size`, `--quality`). Không cần build lại engine — chỉ thay file.
File này không đưa lên git; thiếu nó game dùng intro dựng sẵn trong engine.

### Sửa engine

Mã nguồn engine Hai Truong IT nằm thẳng trong `engine\` — sửa trực tiếp như mọi dự án
Rust. Nguồn gốc (fork từ VERA20K) và những gì đã đổi: `engine\UPSTREAM.md`. Script đã
dùng để tạo fork (tái lập được): `scripts\migrate-from-vera20k.py`.

Biến môi trường của engine dùng tiền tố `HAITRUONG_` (ví dụ `HAITRUONG_COMMIT`).
Mọi thay đổi ghi vào `CHANGELOG.md`.

## 8. Git

`.gitignore` chặn toàn bộ dữ liệu gốc của game (`*.mix`, `*.csf`, bản đồ, save...),
`data\user\` và các file `.exe` đã build. Mã nguồn `engine\` được đưa lên git, kể cả
vài file `.mix` / `.csf` nhỏ dùng để chạy test (không phải dữ liệu của EA).
Kiểm tra trước khi push:

```bat
git status --ignored
```
