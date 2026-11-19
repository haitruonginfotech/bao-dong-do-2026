# Mã nguồn công cụ — dự án Ra2026 (`D:\games\Ra2\Ra2026`)

## portable-guard/ (đang chạy trong Ra2026)
- `portable.c` → biên dịch thành `Ra2026\BINKW32.DLL` (proxy của binkw32; bản gốc đổi tên `binkw32_o.dll`).
  Vá IAT của game.exe/gamemd.exe: registry ảo (lưu `Ra2026\portable\registry.txt`), chặn ghi file ngoài thư mục game (log `Ra2026\portable\blocked.log`).
  COM không đăng ký: chặn `ole32!CoCreateInstance`; khi Windows báo lớp chưa đăng ký (game chỉ đăng ký Blowfish.dll vào registry ảo) thì đọc `HKCR\CLSID\{…}\InprocServer32` trong registry ảo, nạp DLL **trong thư mục game** và gọi `DllGetClassObject` (ghi dòng `COM-PORTABLE` vào blocked.log). Thiếu phần này, Windows thật báo “String Manager failed to initialize properly”.
  19/11/2026: thêm hook cho `ole32!StgCreateDocfile` / `StgOpenStorage` (ole32 gọi CreateFile qua IAT của chính nó nên `patch_all()` không thấy), `GetTempFileName*` (chuyển hướng sang `portable\temp`), `CreateProcess*` (chỉ cho chạy file trong thư mục game, ghi log `CHILD`) và `SetCurrentDirectory*` (ghi log `CWD-OUT`). 48 → 56 hook. **Chưa dựng lại DLL** — xem `AI/security/20261119/guard-audit.md`.
- `launcher.c` → `Play_RA2.exe` (GAME_EXE="game.exe") và `Play_YR.exe` (GAME_EXE="gamemd.exe"); tạo mutex 48BC11BD-… mà game đòi rồi chạy game.
- `binkw32.def` → bảng forward 83 export sang `binkw32_o.dll`.
- Build (Linux, mingw-w64 i686):
  ```
  i686-w64-mingw32-gcc -O2 -s -shared -o binkw32.dll portable.c binkw32.def -Wl,--enable-stdcall-fixup -static-libgcc -ladvapi32 -lole32 -luuid
  i686-w64-mingw32-gcc -O2 -s -mwindows -DGAME_EXE='"gamemd.exe"' -o Play_YR.exe launcher.c yr.res
  ```

## mod-editor/
- `template.html` — mã của `AI\tools\RA2_Mod_Editor.html`; dòng `/*DATA*/` được thay bằng `window.RA2DATA=…` (luật gốc/mod gzip+base64, bảng art→cameo, tên CSF, icon cameo JPEG).
- Dữ liệu trích từ: expandmd01.mix (rulesmd chính thức YR), expandmd03.mix (rulesmd/artmd mod YR), local.mix/localmd.mix, cameo.mix, cameomd.mix, ecache03/04/5.mix, ra2.csf, ra2md.csf, art.ini, rules.ini (rời).
- `cameo/extract.py` — đọc mọi file .mix (kể cả mix lồng nhau) trong thư mục game, gom các `*.shp` có tên trong `keys.json` (khóa `RA2DATA.icons`) và `cameo.pal` → `cameos.pkl`. Cần `ra2mix`.
- `cameo/build_png.py` — giải mã SHP khung 0 thành PNG 8-bit (giữ bảng màu gốc, màu 0 trong suốt). Ảnh có ở nhiều mix thì chọn bản gần ảnh cũ nhất → `new_icons.json` để thay `icons` trong data.js. 434/434 ảnh, ~1,55 MB base64.
- `cameo/upscale_esrgan.py` — phóng cameo ×4 bằng Real-ESRGAN x4plus (cần `torch` CPU, `spandrel`; trọng số `RealESRGAN_x4plus.pth` tải từ https://github.com/xinntao/Real-ESRGAN/releases/tag/v0.1.0, không lưu trong repo). Tô vùng trong suốt bằng màu kề bên trước khi phóng để không loang màu nền xanh. `python upscale_esrgan.py RealESRGAN_x4plus.pth up4b ""`.
- `cameo/pack_webp.py` — đóng gói `up4b/*.png` thành WebP q80 base64, thay `icons` trong data.js.
- `test_changes.js` — kiểm thử bảng Thay đổi (nhóm, ảnh, giải thích, Hoàn lại, Xem).
- `test1.js`, `test2.js` — kiểm thử Playwright (mở, sửa, mod nhanh, hoàn tác, nhân bản, tải file, chuyển RA2).
- `test_layout.js` — đo bố cục ở 9 cỡ màn hình (2560 → 390 px): số ô mỗi hàng, cuộn ngang, nút Lưu có hiện không. Chạy: `node test_layout.js ../../RA2_Mod_Editor.html`.
- `test_sharp.js` — kiểm thử phần **Độ nét hình** (giả lập màn 1920×1080; tự đưa fixture `ddraw.ini` về trạng thái mờ nên không phụ thuộc cấu hình hiện tại của máy): nút Hình nét nhất, xBRZ tự chuyển OpenGL, chỉ sửa `[ddraw]`, `[game]`, `[gamemd]`.
- `test_lint.js` — kiểm thử nút **Kiểm tra luật** (số lỗi/cảnh báo, các phát hiện chính, nút Xem điều hướng, giá trị đã dịch trong bảng Thay đổi). Chạy: `node test_lint.js ../../RA2_Mod_Editor.html`.
- `test_perf.js` — kiểm thử hộp **Hiệu năng**: thư mục game giả lập bằng OPFS (`navigator.storage.getDirectory()`), cần chạy qua http (vd `python3 -m http.server 8765`) và đặt `ddraw.ini`, `RA2MD.INI`, `RA2.INI` thật vào `fx/`.

## guide/
- `build2.py` + `content.py` → HTML sổ tay; `pdf.js` (Playwright) → PDF A4.
- `data.py` (đọc INI/CSF), `shp.py` (giải mã SHP TS/RA2).
- Cần thư viện Python `ra2mix`, `Pillow`; dữ liệu MIX trích ra file pickle tạm (không lưu kèm).
