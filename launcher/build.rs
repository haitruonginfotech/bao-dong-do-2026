//! Nhúng biểu tượng và thông tin phiên bản vào Game.exe khi build cho Windows.

fn main() {
    println!("cargo:rerun-if-changed=../assets/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let version = env!("CARGO_PKG_VERSION");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../assets/icon.ico")
        .set("ProductName", "Báo Động Đỏ 2026")
        .set("FileDescription", "Báo Động Đỏ 2026 - Hai Truong IT")
        .set("CompanyName", "Hai Truong IT")
        .set("OriginalFilename", "Game.exe")
        .set("LegalCopyright", "GPL-3.0-or-later")
        .set("ProductVersion", version)
        .set("FileVersion", version);
    if let Err(error) = res.compile() {
        // Thiếu rc.exe / windres: vẫn build được, chỉ không có biểu tượng.
        println!("cargo:warning=Không nhúng được biểu tượng vào Game.exe: {error}");
    }
}
