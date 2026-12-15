// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.1)** — một gốc duy nhất `$VIS_HOME` (mặc định `~/.vis`, Windows
//! `%USERPROFILE%\.vis`). Không còn `VISUP_HOME`/`~/.visup`; trong dự án không còn `.vis/store`
//! hay `.vis/pkg`.

use std::path::PathBuf;

/// Gốc `$VIS_HOME`: biến môi trường `VIS_HOME` (nếu không rỗng) thắng, rồi `$HOME/.vis`
/// (Windows: `%USERPROFILE%\.vis`), cuối cùng `./.vis`.
pub fn vis_home() -> PathBuf {
    if let Some(v) = std::env::var_os("VIS_HOME") {
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    if let Some(h) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        if !h.is_empty() {
            return PathBuf::from(h).join(".vis");
        }
    }
    PathBuf::from(".vis")
}

/// `$VIS_HOME/store/pkg` — kho gói toàn cục bất biến.
pub fn store_pkg() -> PathBuf {
    vis_home().join("store").join("pkg")
}

/// `$VIS_HOME/store/tmp` — cùng ổ đĩa với `store/pkg` để `rename` nguyên tử.
pub fn store_tmp() -> PathBuf {
    vis_home().join("store").join("tmp")
}

/// **ST-1178** — tệp khoá store dùng chung (`$VIS_HOME/store/.lock`, `File::lock`).
pub fn store_lock() -> PathBuf {
    vis_home().join("store").join(".lock")
}

/// **ST-883** — danh sách dự án đã dùng Global Store (mỗi dòng một gốc tuyệt đối) để `gc`
/// không xoá gói còn được `vis.lock` của dự án khác tham chiếu.
pub fn store_known_roots() -> PathBuf {
    vis_home().join("store").join("known-roots")
}

/// Tên thư mục kho cho gói: `<name>@<ver>-<tree_sha16>`.
pub fn ten_kho(name: &str, version: &str, tree_sha256: &str) -> String {
    let ngan: String = tree_sha256.chars().take(16).collect();
    format!("{name}@{version}-{ngan}")
}

/// Đường dẫn kho cho gói.
pub fn duong_kho(name: &str, version: &str, tree_sha256: &str) -> PathBuf {
    store_pkg().join(ten_kho(name, version, tree_sha256))
}
