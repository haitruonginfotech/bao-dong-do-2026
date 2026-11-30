//! Dữ liệu gốc của Red Alert 2 / Yuri's Revenge trong `data\game`.
//!
//! Dữ liệu này thuộc bản quyền Electronic Arts nên KHÔNG có trong git; người
//! chơi tự chép từ bản game của mình (hoặc để launcher tự tìm và chép).

use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Các archive bắt buộc để engine Hai Truong IT vào được menu chính (chế độ YR).
pub const REQUIRED: &[&str] = &["ra2.mix", "ra2md.mix", "language.mix", "langmd.mix"];

/// Đuôi file được chép từ game gốc. Không chép .exe/.dll (engine không cần)
/// và không chép .ini rời (tránh ghi đè luật chơi gốc bằng file đã mod).
const COPY_EXTENSIONS: &[&str] = &["mix", "csf", "mpr", "map", "yrm", "mmx", "bag", "idx"];

/// Archive nhỏ hơn mức này là file giả (bản rip cắt phim dùng file 4 byte).
const MIN_ARCHIVE_BYTES: u64 = 16;

/// Tên file (viết thường) có trong thư mục.
fn lowercase_names(dir: &Path) -> HashSet<String> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .filter_map(|e| e.file_name().to_str().map(str::to_ascii_lowercase))
        .collect()
}

/// Các file bắt buộc còn thiếu trong `dir` (so sánh không phân biệt hoa thường).
pub fn missing_required(dir: &Path) -> Vec<&'static str> {
    let names = lowercase_names(dir);
    REQUIRED.iter().copied().filter(|n| !names.contains(*n)).collect()
}

fn looks_like_install(dir: &Path) -> bool {
    dir.is_dir() && missing_required(dir).is_empty()
}

/// Tìm một bản cài RA2/YR: các thư mục anh em của thư mục game (ví dụ
/// `D:\games\Ra2\*`) rồi tới các vị trí cài đặt phổ biến.
pub fn find_install(root: &Path, own_game_dir: &Path) -> Option<PathBuf> {
    let own = own_game_dir.canonicalize().ok();
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(parent) = root.parent() {
        candidates.push(parent.to_path_buf());
        if let Ok(entries) = std::fs::read_dir(parent) {
            let mut siblings: Vec<PathBuf> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir() && p.as_path() != root)
                .collect();
            siblings.sort();
            candidates.extend(siblings);
        }
    }
    for base in [
        r"C:\Westwood\RA2",
        r"C:\Program Files (x86)\Steam\steamapps\common\Command & Conquer Red Alert II",
        r"C:\Program Files (x86)\EA Games\Command & Conquer Red Alert II",
        r"C:\Program Files (x86)\Origin Games\Command and Conquer Red Alert II",
        r"C:\Program Files (x86)\EA Games\Command & Conquer The First Decade\Command & Conquer(tm) Red Alert(tm) II",
        r"C:\Program Files\EA Games\Command & Conquer Red Alert II",
    ] {
        candidates.push(PathBuf::from(base));
    }
    candidates.into_iter().find(|dir| {
        looks_like_install(dir) && dir.canonicalize().ok() != own
    })
}

/// Kết quả chép dữ liệu.
#[derive(Default)]
pub struct ImportReport {
    pub copied: usize,
    pub skipped: usize,
    pub bytes: u64,
}

impl ImportReport {
    pub fn summary(&self, from: &Path, to: &Path) -> String {
        format!(
            "Đã chép {} file ({:.1} MB) từ\n{}\nvào\n{}\n({} file đã có sẵn, bỏ qua.)",
            self.copied,
            self.bytes as f64 / (1024.0 * 1024.0),
            from.display(),
            to.display(),
            self.skipped
        )
    }
}

/// Chép file cần thiết từ `source` (thư mục game gốc) vào `dest` (data\game).
/// File đã có cùng kích thước thì bỏ qua, nên chạy lại nhiều lần vẫn an toàn.
pub fn import(source: &Path, dest: &Path) -> Result<ImportReport, String> {
    if !source.is_dir() {
        return Err(format!("Không thấy thư mục: {}", source.display()));
    }
    let missing = missing_required(source);
    if !missing.is_empty() {
        return Err(format!(
            "{} không phải thư mục Red Alert 2: Yuri's Revenge (thiếu {}).",
            source.display(),
            missing.join(", ")
        ));
    }
    std::fs::create_dir_all(dest).map_err(|e| format!("Không tạo được {}: {e}", dest.display()))?;

    let mut report = ImportReport::default();
    let entries =
        std::fs::read_dir(source).map_err(|e| format!("Không đọc được {}: {e}", source.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else { continue };
        if !meta.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();
        if !COPY_EXTENSIONS.contains(&ext.as_str()) {
            continue;
        }
        if ext == "mix" && meta.len() < MIN_ARCHIVE_BYTES {
            continue;
        }
        let target = dest.join(entry.file_name());
        if std::fs::metadata(&target).map(|m| m.len() == meta.len()).unwrap_or(false) {
            report.skipped += 1;
            continue;
        }
        std::fs::copy(&path, &target)
            .map_err(|e| format!("Lỗi chép {} -> {}: {e}", path.display(), target.display()))?;
        report.copied += 1;
        report.bytes += meta.len();
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bdd2026-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn import_copies_game_files_only() {
        let src = temp("src");
        let dst = temp("dst");
        for name in ["RA2.MIX", "ra2md.mix", "Language.mix", "langmd.mix", "ra2md.csf", "a.mpr"] {
            std::fs::write(src.join(name), vec![0u8; 64]).unwrap();
        }
        std::fs::write(src.join("movies01.mix"), b"stub").unwrap();
        std::fs::write(src.join("gamemd.exe"), b"MZ").unwrap();
        std::fs::write(src.join("rules.ini"), b"[x]").unwrap();

        assert!(!missing_required(&dst).is_empty());
        let report = import(&src, &dst).unwrap();
        assert_eq!(report.copied, 6);
        assert!(missing_required(&dst).is_empty());
        assert!(!dst.join("movies01.mix").exists());
        assert!(!dst.join("gamemd.exe").exists());
        assert!(!dst.join("rules.ini").exists());

        let again = import(&src, &dst).unwrap();
        assert_eq!((again.copied, again.skipped), (0, 6));
    }

    #[test]
    fn import_rejects_non_game_folder() {
        let src = temp("bad");
        assert!(import(&src, &temp("bad-dst")).is_err());
    }
}
