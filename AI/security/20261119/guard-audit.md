# Soi lớp chặn ghi bằng REA — 19/11/2026

- **Mục tiêu:** `BINKW32.DLL` (lớp chặn, nguồn `AI/tools/src/portable-guard/portable.c`) so với bảng import thật của `game.exe`, `gamemd.exe`, `ddraw.dll`, `wsock32.dll`, `Blowfish.dll`, `binkw32_o.dll`.
- **Công cụ:** REA `inspect_pe_imports` (phân tích tĩnh, không chạy file) + script đối chiếu `imports.py`. Hai nguồn khớp nhau: `gamemd.exe` = 371 import / 15 DLL, `coverage: complete`.
- **Không làm được:** REA trên máy này **không có provider dịch ngược** (`GHIDRA_INSTALL_DIR` chưa đặt, IDA chưa cấu hình, Hopper không chạy trên Windows, Kuna không nhận PE). Nên không truy được từng điểm gọi (`find_xrefs_to_name` trả `provider_unavailable`). Kết luận dưới đây dựa trên bảng import + chuỗi trong file, không phải trên luồng thực thi.

## Đã kín

| Nhóm | Kết quả |
|---|---|
| Registry | `gamemd.exe` import đúng 9 hàm `Reg*`, **cả 9 đều đã hook**. Không có hàm `Reg*` nào lọt. |
| Ghi file trực tiếp | `CreateFileA/W`, `DeleteFile*`, `CopyFile*`, `MoveFile*`, `CreateDirectory*`, `RemoveDirectory*`, `SetFileAttributes*`, `WritePrivateProfile*`, `WriteProfileString*` đều đã hook. |
| `WriteFile`, `SetFilePointer`, `SetEndOfFile`, `SetFileTime` | Không cần hook: chỉ làm việc trên handle, mà handle chỉ ra từ `CreateFile*` đã hook. |
| DLL trong thư mục game | `patch_all()` vá IAT của **mọi** module có đường dẫn trong thư mục game, nên `ddraw.dll`, `wsock32.dll`, `Blowfish.dll`, `binkw32_o.dll` cũng bị chặn. |
| `GetProcAddress` (đường vòng lý thuyết) | Trong `game.exe`/`gamemd.exe` mỗi tên hàm nhạy cảm (`RegSetValueEx`, `RegCreateKey`, `CreateFileA`, `StgCreateDocfile`…) chỉ xuất hiện **đúng 1 lần** — tức là chuỗi trong bảng import, không phải chuỗi để tra `GetProcAddress`. Không thấy dấu hiệu game tự tra hàm để lách IAT. |

## Lỗ hổng tìm được (đã vá trong `portable.c`)

| # | API chưa hook | Vì sao lọt | Cách vá |
|---|---|---|---|
| 1 | `ole32!StgCreateDocfile`, `ole32!StgOpenStorage` | Hai hàm này nhận **đường dẫn** và `ole32.dll` tự gọi `CreateFile` qua IAT **của chính nó**; `ole32` nằm ở `system32` nên `patch_all()` không vá → ghi ra ngoài thư mục không ai thấy. | Hook: đường dẫn ngoài thư mục → trả `STG_E_ACCESSDENIED`, ghi `blocked.log`. `StgOpenStorage` chỉ chặn khi mở có quyền ghi. |
| 2 | `kernel32!GetTempFileNameA` | Với `uUnique = 0` hàm này **tạo sẵn file 0 byte** trong thư mục được truyền vào (thường là `%TEMP%`). | Hook: thư mục đích ngoài thư mục game → chuyển hướng sang `<game>\portable\temp`, ghi log `REDIRECT`. |
| 3 | `kernel32!CreateProcessA` | Tiến trình con **không có lớp chặn** (IAT của nó không được vá) nên muốn ghi gì cũng được. `gamemd.exe` có chuỗi `mphmd.exe`, `game.exe` có `mph.exe`, cả hai có `SUN.exe` → có đường gọi tiến trình con. | Hook: chỉ cho chạy file nằm trong thư mục game (đọc cả `lpApplicationName` và token đầu của dòng lệnh); ngoài thư mục → từ chối. Mỗi lần chạy ghi log `CHILD`. |
| 4 | `kernel32!SetCurrentDirectoryA` | `inside_w()` dùng `GetFullPathNameW`, vốn giải đường dẫn tương đối theo **thư mục hiện hành**. Đổi thư mục hiện hành ra ngoài không tạo lỗ hổng (mọi lệnh ghi tương đối sẽ bị **từ chối**), nhưng khiến lỗi khó hiểu. | Hook: vẫn cho đổi, ghi log `CWD-OUT` để giải thích được những dòng `BLOCKED` sau đó. |

Số hook: **48 → 56**.

## Không phải lỗ hổng

`DeviceIoControl` (truy vấn ổ CD), `CoRegisterClassObject` (class factory trong tiến trình, không ghi registry), `OleSaveToStream` (làm việc trên stream, không có đường dẫn), `GetWindowsDirectoryA` / `GetModuleHandleA` / `WriteConsoleA` / `RegisterClassA` / `RegisterHotKey` (không ghi ra đĩa hay registry).

## Trạng thái

- `portable.c` đã vá, **biên dịch sạch** (zig 0.17.1 `cc -target x86-windows-gnu`, chỉ một cảnh báo `_WIN32_WINNT` do zig đặt sẵn macro).
- **`BINKW32.DLL` trên đĩa CHƯA đổi** (vẫn SHA-256 `2800ed0b…`). Để dựng lại cần `i686-w64-mingw32-gcc`: container không vào được repo Debian, VM trên máy người dùng không có quyền root. Bản zig dựng thử link đúng 83 forward Bink nhưng import thêm `api-ms-win-crt-*` (UCRT), phá quy tắc "chỉ kernel32, advapi32, user32, msvcrt" của dự án → **không dùng**.
- Vì vậy 4 lỗ hổng trên **chưa được bịt trên máy**; chúng chỉ có tác dụng sau khi dựng lại DLL bằng mingw-w64.
