//! Hộp thoại thông báo. Trên Windows dùng MessageBoxW trực tiếp (không cần
//! crate ngoài); nơi khác in ra terminal.

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;

    const MB_OK: u32 = 0x0000_0000;
    const MB_YESNO: u32 = 0x0000_0004;
    const MB_ICONERROR: u32 = 0x0000_0010;
    const MB_ICONQUESTION: u32 = 0x0000_0020;
    const MB_ICONINFORMATION: u32 = 0x0000_0040;
    const MB_SETFOREGROUND: u32 = 0x0001_0000;
    const IDYES: i32 = 6;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(hwnd: *mut c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn show(text: &str, kind: u32) -> i32 {
        let text = wide(text);
        let caption = wide(crate::APP_NAME);
        // SAFETY: hai chuỗi UTF-16 kết thúc bằng 0 sống tới hết lời gọi.
        unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), kind | MB_SETFOREGROUND) }
    }

    pub fn error(text: &str) {
        show(text, MB_OK | MB_ICONERROR);
    }
    pub fn info(text: &str) {
        show(text, MB_OK | MB_ICONINFORMATION);
    }
    pub fn confirm(text: &str) -> bool {
        show(text, MB_YESNO | MB_ICONQUESTION) == IDYES
    }
}

#[cfg(not(windows))]
mod imp {
    use std::io::{BufRead, Write};

    pub fn error(text: &str) {
        eprintln!("[{}] LỖI: {text}", crate::APP_NAME);
    }
    pub fn info(text: &str) {
        println!("[{}] {text}", crate::APP_NAME);
    }
    pub fn confirm(text: &str) -> bool {
        print!("[{}] {text} [c/K] ", crate::APP_NAME);
        let _ = std::io::stdout().flush();
        let mut line = String::new();
        let _ = std::io::stdin().lock().read_line(&mut line);
        matches!(line.trim(), "c" | "C" | "y" | "Y" | "co" | "có")
    }
}

pub fn error(text: &str) {
    imp::error(text);
}
pub fn info(text: &str) {
    imp::info(text);
}
pub fn confirm(text: &str) -> bool {
    imp::confirm(text)
}
