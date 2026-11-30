//! Báo Động Đỏ 2026 — trình khởi chạy portable.
//!
//! File `BaoDongDo2026.exe` nằm ở thư mục gốc, cạnh thư mục `data\`:
//!
//! ```text
//! BaoDongDo2026.exe        <- trình khởi chạy này
//! data\engine\vera20k.exe  <- engine VERA20K (Rust)
//! data\engine\config.toml  <- cấu hình, đường dẫn TƯƠNG ĐỐI nên chép đi đâu cũng chạy
//! data\game\               <- file gốc của Red Alert 2 / Yuri's Revenge (*.mix, *.csf, bản đồ)
//! data\user\               <- VERA.INI, save, replay, log, Mods, Maps (được tạo khi chạy)
//! ```
//!
//! Vì mọi đường dẫn đều tính từ vị trí của chính file .exe, có thể chép cả
//! thư mục sang USB hay máy khác (ổ đĩa khác chữ cái) mà vẫn chơi được.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod game_data;
mod ui;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Tên hiển thị của trò chơi.
pub const APP_NAME: &str = "Báo Động Đỏ 2026";

#[cfg(windows)]
const ENGINE_EXE: &str = "vera20k.exe";
#[cfg(not(windows))]
const ENGINE_EXE: &str = "vera20k";

/// config.toml mặc định. Đường dẫn tương đối được VERA20K tính từ thư mục
/// chứa chính file config.toml (data\engine), nên không phụ thuộc ổ đĩa.
const DEFAULT_CONFIG: &str = r#"# Báo Động Đỏ 2026 — cấu hình engine VERA20K.
# Mọi đường dẫn tương đối được tính từ thư mục chứa file này (data\engine),
# vì vậy có thể chép cả thư mục game sang USB / máy khác mà vẫn chạy.

[paths]
# File gốc của Red Alert 2: Yuri's Revenge (ra2.mix, ra2md.mix, language.mix, langmd.mix ...)
ra2_dir = "../game"
# Nơi lưu VERA.INI, Mods, Maps, nhạc riêng... (phải nằm NGOÀI thư mục game)
settings_dir = "../user"

[ini]
profile = "yr"

[graphics]
extra_animations = true
translucent_fog = false
high_terrain_building_lift = false

[gameplay]
input_delay_ticks = 15
pause_on_focus_loss = false
"#;

/// Các thư mục của bản portable, tính từ vị trí file .exe.
pub struct Layout {
    pub root: PathBuf,
    pub engine_dir: PathBuf,
    pub game_dir: PathBuf,
    pub user_dir: PathBuf,
}

impl Layout {
    fn discover() -> Result<Self, String> {
        let exe = std::env::current_exe()
            .map_err(|e| format!("Không xác định được vị trí BaoDongDo2026.exe: {e}"))?;
        let root = exe
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| "BaoDongDo2026.exe không nằm trong thư mục nào.".to_string())?;
        let data = root.join("data");
        Ok(Self {
            engine_dir: data.join("engine"),
            game_dir: data.join("game"),
            user_dir: data.join("user"),
            root,
        })
    }

    fn engine_exe(&self) -> PathBuf {
        self.engine_dir.join(ENGINE_EXE)
    }
}

fn main() {
    if let Err(message) = run() {
        ui::error(&message);
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let layout = Layout::discover()?;
    let mut args: Vec<OsString> = std::env::args_os().skip(1).collect();

    match args.first().and_then(|a| a.to_str()) {
        Some("--nhap-du-lieu" | "--import") => {
            let source = args
                .get(1)
                .map(PathBuf::from)
                .ok_or("Thiếu thư mục game gốc sau --nhap-du-lieu.")?;
            let report = game_data::import(&source, &layout.game_dir)?;
            ui::info(&report.summary(&source, &layout.game_dir));
            Ok(())
        }
        Some("--kiem-tra" | "--check") => check(&layout),
        Some("--help" | "-h" | "/?" | "--tro-giup") => {
            ui::info(HELP);
            Ok(())
        }
        _ => {
            prepare(&layout)?;
            launch(&layout, std::mem::take(&mut args))
        }
    }
}

const HELP: &str = "Báo Động Đỏ 2026 — trình khởi chạy

BaoDongDo2026.exe
    Vào game.
BaoDongDo2026.exe --nhap-du-lieu \"D:\\duong\\dan\\game-goc\"
    Chép file gốc RA2/Yuri's Revenge (*.mix, *.csf, bản đồ) vào data\\game.
BaoDongDo2026.exe --kiem-tra
    Kiểm tra data\\game bằng chính engine, báo file còn thiếu.
BaoDongDo2026.exe -ra2
    Chơi chế độ Red Alert 2 gốc (không có Yuri). Các tham số khác được
    chuyển thẳng cho engine VERA20K.";

/// Đảm bảo engine, cấu hình và dữ liệu game đã sẵn sàng trước khi chạy.
fn prepare(layout: &Layout) -> Result<(), String> {
    if !layout.engine_exe().is_file() {
        return Err(format!(
            "Không thấy engine: {}\n\nHãy build engine bằng scripts\\build.ps1 \
             (xem docs\\HUONG-DAN.md) hoặc chép vera20k.exe vào data\\engine.",
            layout.engine_exe().display()
        ));
    }
    ensure_config(layout)?;
    std::fs::create_dir_all(&layout.user_dir)
        .map_err(|e| format!("Không tạo được {}: {e}", layout.user_dir.display()))?;

    let missing = game_data::missing_required(&layout.game_dir);
    if missing.is_empty() {
        return Ok(());
    }

    // Thiếu file gốc: thử tìm một bản cài RA2/YR có sẵn trên máy rồi hỏi người chơi.
    if let Some(found) = game_data::find_install(&layout.root, &layout.game_dir) {
        let question = format!(
            "Thư mục data\\game còn thiếu: {}.\n\nĐã tìm thấy game gốc tại:\n{}\n\n\
             Chép file cần thiết (khoảng 700 MB) vào data\\game ngay bây giờ?",
            missing.join(", "),
            found.display()
        );
        if ui::confirm(&question) {
            let report = game_data::import(&found, &layout.game_dir)?;
            let still = game_data::missing_required(&layout.game_dir);
            if still.is_empty() {
                return Ok(());
            }
            return Err(format!(
                "{}\n\nVẫn còn thiếu: {}",
                report.summary(&found, &layout.game_dir),
                still.join(", ")
            ));
        }
    }

    Err(format!(
        "Thư mục data\\game còn thiếu file gốc của Red Alert 2: Yuri's Revenge:\n  {}\n\n\
         Cách sửa: chép các file *.mix, *.csf từ thư mục game gốc vào\n{}\n\
         hoặc chạy:\n  BaoDongDo2026.exe --nhap-du-lieu \"<thư mục game gốc>\"",
        missing.join(", "),
        layout.game_dir.display()
    ))
}

/// Ghi config.toml mặc định nếu chưa có (người chơi có thể sửa sau).
fn ensure_config(layout: &Layout) -> Result<(), String> {
    let path = layout.engine_dir.join("config.toml");
    if path.is_file() {
        return Ok(());
    }
    std::fs::write(&path, DEFAULT_CONFIG)
        .map_err(|e| format!("Không ghi được {}: {e}", path.display()))
}

/// Chạy engine với thư mục làm việc là data\user, để log, save và replay
/// nằm cùng chỗ với VERA.INI, không bao giờ ghi vào data\game.
fn launch(layout: &Layout, args: Vec<OsString>) -> Result<(), String> {
    Command::new(layout.engine_exe())
        .args(args)
        .current_dir(&layout.user_dir)
        .spawn()
        .map(drop)
        .map_err(|e| format!("Không khởi động được {}: {e}", layout.engine_exe().display()))
}

/// Gọi `vera20k --check-game-data` — dùng đúng bộ đọc file mà engine dùng khi chơi.
fn check(layout: &Layout) -> Result<(), String> {
    if !layout.engine_exe().is_file() {
        return Err(format!("Không thấy engine: {}", layout.engine_exe().display()));
    }
    let report_dir = layout.user_dir.join("kiem-tra");
    let status = Command::new(layout.engine_exe())
        .arg("--check-game-data")
        .arg(&layout.game_dir)
        .arg(&report_dir)
        .current_dir(&layout.engine_dir)
        .status()
        .map_err(|e| format!("Không chạy được engine: {e}"))?;
    let read = |name: &str| std::fs::read_to_string(report_dir.join(name)).unwrap_or_default();
    let required = read("required.txt");
    let optional = read("optional.txt");
    let mut text = String::new();
    if status.success() && required.trim().is_empty() {
        text.push_str("✔ Dữ liệu game đầy đủ, có thể vào chơi.\n");
    } else {
        text.push_str("✘ Thiếu dữ liệu BẮT BUỘC:\n");
        text.push_str(required.trim());
        text.push('\n');
    }
    if !optional.trim().is_empty() {
        text.push_str("\nThiếu dữ liệu tùy chọn (vẫn chơi được):\n");
        text.push_str(optional.trim());
        text.push('\n');
    }
    text.push_str(&format!("\nBáo cáo chi tiết: {}", report_dir.display()));
    ui::info(&text);
    Ok(())
}
